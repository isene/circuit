# circuit

<img src="img/circuit.svg" align="right" width="150">

**Build circuits in the terminal and watch them work. Written in Rust.**

![Rust](https://img.shields.io/badge/language-Rust-f74c00) ![License](https://img.shields.io/badge/license-Unlicense-green) ![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS-blue) ![Stay Amazing](https://img.shields.io/badge/Stay-Amazing-important)

Put batteries, resistors, capacitors, LEDs, switches and transistors on a
grid, wire them up and power on. Then move on to logic chips: gates, a
clock, a counter, a digit display and the 555 timer.

Every voltage and current is worked out as you watch. Wires glow green
with voltage and turn to double lines where current flows. LEDs light
up with their current, and an LED with no resistor burns out. Challenges teach one idea at a time, and each one
ticks itself off when your circuit works.

The panel on the right names what the cursor is on, down to the pin, and
what it is doing.

Part of the [Fe₂O₃ suite](https://isene.github.io/fe2o3/). Built on
[crust](https://github.com/isene/crust).

![A two-transistor blinker: the lit LED's whole loop in double lines, the cursor on the wire after it](img/screenshot.png)

## The challenges

1. **Light an LED** without burning it out, and find out why it needs a
   resistor.
2. **A transistor as a switch**: a tiny current through a switch turns a
   big LED current on and off.
3. **Make it blink**: two transistors and two capacitors take turns, a
   third of a second each.
4. **Logic gates**: two switches and an AND gate, and the LED lights only
   when both are on.
5. **Count in binary**: a clock drives a counter, and four LEDs count
   from 0 to 15.
6. **Numbers on a display**: the counter's four outputs become a digit,
   0 to F.
7. **The 555 timer**: the classic chip blinks an LED with two resistors
   and a capacitor.
8. **A stopwatch**: an AND gate makes a counter stop at 9 and carry into
   the next digit.

![The stopwatch, the last challenge done](img/screenshot-stopwatch.png)

`n` steps through them, and a free board is always there for building
anything else. Every board is kept in `~/.circuit/` when you quit.

## Start on a circuit

```bash
circuit                                  # the free board, as you left it
circuit --find "voltage divider"         # open a ready-built example, powered on
circuit --find 555                       # open a challenge by name
circuit --png led.png --find led --size 160x45
```

`--find` opens one of five ready-built examples: an LED and its resistor,
a voltage divider, a capacitor charging, a transistor switch and an AND
gate. Any other word that names a challenge ("blink", "counter",
"display", "stopwatch") opens that challenge. If nothing matches, circuit
opens as usual and says so. An example is never saved over your boards.

`--png FILE` draws the screen into a picture, 10 × 20 pixels a cell, after
the circuit has run for a moment and shows its live voltages, then exits.
It needs no terminal, reads nothing from `~/.circuit/`, and uses the
DejaVu Sans Mono font. The size is in columns and rows, 120x50 when not
given.

## Keys

| Key | Action |
|---|---|
| `←` `↑` `↓` `→` / `h` `j` `k` `l` | move the cursor |
| `1` … `6` | add a battery, resistor, capacitor, LED, switch or transistor |
| `a` | pick any part: gates, clock, counter, display, 555, button |
| `w` | draw a wire: move to lay it, `w` again stops |
| `.` | join two wires that cross; crossing wires do not touch |
| `x` | delete the wire or part under the cursor |
| `o` | turn a part (chips do not turn) |
| `m` | move a part: the arrows carry it, `m` drops it |
| `+` `-` | change a value, an LED's colour or a clock's speed |
| `Space` | flip a switch, press a button |
| `r` | replace a burnt-out LED |
| `p` | power on or off |
| `Ctrl+A` | a Claude session about the board, each part and the challenge (`claude` on the PATH); `/exit` comes back |
| `n` `N` | next or previous challenge |
| `R` `R` | put the board back to its start |
| `?` | every key |
| `q` | quit |

Values are printed the way they are marked on real parts, with the unit
letter standing in for the decimal point: `4k7` is 4.7 kΩ, `10µ` is
10 µF, `9V0` is 9 V.

## How it works

Every junction's voltage is unknown. The currents flowing into a junction
must add up to zero, so each junction gives one equation, and they are
solved together. A capacitor remembers its voltage from one millisecond
to the next. LEDs and transistors bend the equations, so each step
repeats the solve until the numbers settle.

Every logic chip has a + pin on top and a − pin below, and does nothing
until both are wired to a battery. A high output joins its wire to the
chip's + through 100 Ω, a low one to its −. So the current comes from the
battery, and an LED on an output still needs its resistor. An input reads
high above 60% of the chip's voltage and low below 40%.

Real parts are never exactly their marked value, so each one is off by up
to 1%. That is also what lets a blinker pick a side and start.

A wire's colour shows its voltage, so the wire after a lit LED is gray:
the LED and its resistor have used up the battery's 9 volts. The same
current still flows through it back to the battery, and its double lines
show that.

The solver runs only while the power is on and something is still
changing. A circuit that has settled costs nothing. A blinking circuit or
the running stopwatch costs about 16 to 18 ms of processor time a second.

## Install

```bash
git clone https://github.com/isene/circuit
cd circuit
cargo build --release
```

`crust` is expected as a sibling checkout (`../crust`). Release binaries
for Linux and macOS are on the
[releases page](https://github.com/isene/circuit/releases).

## License

Public domain (Unlicense).
