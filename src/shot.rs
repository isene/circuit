//! `--png`: the screen as a picture, cell for cell. The letters come from
//! a monospaced font on the system, stretched to fill a cell of 10 × 20
//! pixels as a terminal does, so the wire lines join up.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};

/// A cell in pixels, wide and tall.
pub const CELL: (usize, usize) = (10, 20);

const REGULAR: [&str; 4] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
    "/System/Library/Fonts/Menlo.ttc",
];
const BOLD: [&str; 3] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf",
    "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono-Bold.ttf",
];

type Rgb = (u8, u8, u8);

#[derive(Clone, Copy)]
struct Cell {
    ch: char,
    fg: Rgb,
    bg: Rgb,
    bold: bool,
}

pub struct Screen {
    cols: usize,
    rows: usize,
    cells: Vec<Cell>,
}

impl Screen {
    pub fn new(cols: usize, rows: usize) -> Screen {
        let blank = Cell { ch: ' ', fg: xterm(252), bg: xterm(16), bold: false };
        Screen { cols, rows, cells: vec![blank; cols * rows] }
    }

    /// Write `text` and its colour codes from column `x` of row `y`, at
    /// most `w` cells, and fill the rest of them. A reset goes back to
    /// `fg` on `bg`, as in a crust pane.
    pub fn write(&mut self, x: usize, y: usize, w: usize, text: &str, fg: u8, bg: u8) {
        let base = (xterm(fg), xterm(bg));
        let (mut f, mut b, mut bold, mut dim) = (base.0, base.1, false, false);
        let mut col = 0;
        let mut it = text.chars().peekable();
        while let Some(c) = it.next() {
            if c == '\x1b' {
                if it.next_if_eq(&'[').is_none() { continue; }
                let mut params = String::new();
                for d in it.by_ref() {
                    if d.is_ascii_digit() || d == ';' { params.push(d) } else {
                        if d == 'm' { sgr(&params, base, (&mut f, &mut b, &mut bold, &mut dim)); }
                        break;
                    }
                }
                continue;
            }
            if col < w && x + col < self.cols && y < self.rows {
                let fg = if dim { mix(f, b) } else { f };
                self.cells[y * self.cols + x + col] = Cell { ch: c, fg, bg: b, bold };
            }
            col += 1;
        }
        for k in col..w.min(self.cols.saturating_sub(x)) {
            if y < self.rows { self.cells[y * self.cols + x + k] = Cell { ch: ' ', fg: base.0, bg: base.1, bold: false }; }
        }
    }

    /// The picture, as a PNG.
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let load = |paths: &[&str]| paths.iter().find_map(|p| std::fs::read(p).ok().and_then(|b| FontVec::try_from_vec(b).ok()));
        let regular = load(&REGULAR).ok_or("no monospaced font found: install DejaVu Sans Mono (fonts-dejavu)")?;
        let bold = load(&BOLD);
        let (cw, ch) = CELL;
        let (w, h) = (self.cols * cw, self.rows * ch);
        let mut px = vec![0u8; w * h * 3];
        for (i, c) in self.cells.iter().enumerate() {
            let (x0, y0) = (i % self.cols * cw, i / self.cols * ch);
            for y in y0..y0 + ch {
                for x in x0..x0 + cw {
                    px[(y * w + x) * 3..][..3].copy_from_slice(&[c.bg.0, c.bg.1, c.bg.2]);
                }
            }
        }
        // Letters after every background, so a line that runs a hair past
        // its own cell is not painted over by the next one.
        for (i, c) in self.cells.iter().enumerate() {
            if c.ch == ' ' { continue; }
            let font = if c.bold { bold.as_ref().unwrap_or(&regular) } else { &regular };
            // The font's own cell, ascent to descent and one advance, stretched to ours.
            let em = font.height_unscaled();
            let scale = PxScale { x: cw as f32 * em / font.h_advance_unscaled(font.glyph_id('M')), y: ch as f32 };
            let (x0, y0) = ((i % self.cols * cw) as f32, (i / self.cols * ch) as f32);
            let glyph = font.glyph_id(c.ch).with_scale_and_position(scale, ab_glyph::point(x0, y0 + font.as_scaled(scale).ascent()));
            let Some(outline) = font.outline_glyph(glyph) else { continue };
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, cover| {
                let (x, y) = (bounds.min.x as i64 + gx as i64, bounds.min.y as i64 + gy as i64);
                if x < 0 || y < 0 || x as usize >= w || y as usize >= h { return; }
                let o = (y as usize * w + x as usize) * 3;
                let a = cover.clamp(0.0, 1.0);
                for (k, v) in [c.fg.0, c.fg.1, c.fg.2].into_iter().enumerate() {
                    px[o + k] = (v as f32 * a + px[o + k] as f32 * (1.0 - a)).round() as u8;
                }
            });
        }
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&px).map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
        Ok(out)
    }
}

/// Apply one `ESC [ … m`: reset, bold, dim, and 256-colour or true-colour
/// fore- and background, the codes crust's style writes.
fn sgr(params: &str, base: (Rgb, Rgb), (f, b, bold, dim): (&mut Rgb, &mut Rgb, &mut bool, &mut bool)) {
    let n: Vec<u32> = params.split(';').map(|p| p.parse().unwrap_or(0)).collect();
    let mut i = 0;
    while i < n.len() {
        match n[i] {
            0 => { (*f, *b, *bold, *dim) = (base.0, base.1, false, false); }
            1 => *bold = true,
            2 => *dim = true,
            22 => { *bold = false; *dim = false; }
            39 => *f = base.0,
            49 => *b = base.1,
            code @ (38 | 48) => {
                let colour = match n.get(i + 1) {
                    Some(5) => { i += 2; n.get(i).map(|&c| xterm(c as u8)) }
                    Some(2) => { i += 4; (i < n.len()).then(|| (n[i - 2] as u8, n[i - 1] as u8, n[i] as u8)) }
                    _ => None,
                };
                if let Some(c) = colour { if code == 38 { *f = c } else { *b = c } }
            }
            _ => {}
        }
        i += 1;
    }
}

/// Halfway from `a` to `b`: dim text.
fn mix(a: Rgb, b: Rgb) -> Rgb {
    let m = |x: u8, y: u8| ((x as u16 + y as u16) / 2) as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// An xterm 256-colour number as red, green and blue.
fn xterm(n: u8) -> Rgb {
    const BASIC: [Rgb; 16] = [
        (0, 0, 0), (205, 0, 0), (0, 205, 0), (205, 205, 0), (0, 0, 238), (205, 0, 205), (0, 205, 205), (229, 229, 229),
        (127, 127, 127), (255, 0, 0), (0, 255, 0), (255, 255, 0), (92, 92, 255), (255, 0, 255), (0, 255, 255), (255, 255, 255),
    ];
    const STEP: [u8; 6] = [0, 95, 135, 175, 215, 255];
    match n {
        0..=15 => BASIC[n as usize],
        16..=231 => {
            let k = n - 16;
            (STEP[(k / 36) as usize], STEP[(k / 6 % 6) as usize], STEP[(k % 6) as usize])
        }
        _ => {
            let g = 8 + (n - 232) * 10;
            (g, g, g)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_codes_land_in_the_cells() {
        let mut s = Screen::new(6, 1);
        s.write(0, 0, 6, &format!("a{}b{}c", crust::style::set_fg(46), crust::style::RESET), 252, 234);
        assert_eq!(s.cells[0].fg, xterm(252));
        assert_eq!((s.cells[1].ch, s.cells[1].fg), ('b', (0, 255, 0)));
        assert_eq!((s.cells[2].ch, s.cells[2].fg, s.cells[2].bg), ('c', xterm(252), xterm(234)));
        assert_eq!((s.cells[5].ch, s.cells[5].bg), (' ', xterm(234)), "the rest of the row takes the background");
        assert_eq!(xterm(16), (0, 0, 0));
        assert_eq!(xterm(196), (255, 0, 0));
        assert_eq!(xterm(244), (128, 128, 128));
    }
}
