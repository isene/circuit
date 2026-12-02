# Changelog

## 0.3.0 (2026-12-02)

- `circuit --find TEXT` opens a ready-built example, powered on: an LED
  and its resistor, a voltage divider, a capacitor charging, a
  transistor switch or an AND gate. A challenge's name ("blink", "555",
  "stopwatch") opens that challenge. If nothing matches, circuit opens
  as usual and says so. An example is never saved over your boards.
- `circuit --png FILE [--find TEXT] [--size COLSxROWS]` draws the screen
  into a picture with the live voltages and exits. No terminal needed.
  Left out of the web build.
