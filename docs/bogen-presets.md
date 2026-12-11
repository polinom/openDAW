# Bogen starting points

Bogen ships no presets. The display's instrument menu sets each instrument's construction (strings, tuning, body,
material, finger, mode, sympathy); these are the playing settings that complete them. The native tests
(`crates/stock-devices/device-bogen/tests/common/mod.rs`, `patches`) keep every one in tune over its range.
Knobs not listed stay at their defaults.

| Instrument | Range | Pressure | Contact | Brightness | Finger | Rosin | Vibrato | Rate | Slide | Other |
|---|---|---|---|---|---|---|---|---|---|---|
| Violin | G3–E6 | 0.55 | 0.4 | 0.55 | 0.1 | 0.3 | 0.25 | 5.5 | 0.2 | |
| Viola | C3–A5 | 0.55 | 0.4 | 0.5 | 0.1 | 0.3 | 0.25 | 5.5 | 0.2 | |
| Cello | C2–C5 | 0.6 | 0.45 | 0.55 | 0.1 | 0.3 | 0.22 | 5.2 | 0.2 | |
| Double Bass | E1–C4 | 0.65 | 0.45 | 0.45 | 0.1 | 0.3 | 0.15 | 4.8 | 0.2 | |
| Viola da Gamba | D2–D5 | 0.55 | 0.4 | 0.55 | 0.05 | 0.3 | 0.05 | 5.5 | 0.2 | Gut |
| Hardanger Fiddle | A3–E6 | 0.55 | 0.4 | 0.55 | 0.1 | 0.3 | 0.25 | 5.5 | 0.2 | Sympathy 0.9 |
| Erhu | D4–A6 | 0.55 | 0.4 | 0.6 | 0.7 | 0.3 | 0.45 | 6.0 | 0.45 | Mono |
| Gaohu | G4–C7 | 0.55 | 0.4 | 0.65 | 0.7 | 0.3 | 0.4 | 6.5 | 0.4 | Mono |
| Zhonghu | G3–C6 | 0.55 | 0.4 | 0.5 | 0.7 | 0.3 | 0.4 | 5.5 | 0.45 | Mono |
| Banhu | A4–C7 | 0.55 | 0.4 | 0.8 | 0.6 | 0.3 | 0.35 | 6.5 | 0.35 | Mono |
| Morin Khuur | F3–A5 | 0.65 | 0.4 | 0.45 | 0.5 | 0.6 | 0.2 | 5.0 | 0.3 | Horsehair, Mono |
| Sarangi | C3–G5 | 0.55 | 0.4 | 0.55 | 0.8 | 0.3 | 0.3 | 5.0 | 0.5 | Gut, Sympathy 0.8 |
| Kemenche | D4–G6 | 0.55 | 0.4 | 0.6 | 0.8 | 0.3 | 0.35 | 6.5 | 0.3 | Turkish tuning on D |
| Rababa | D4–A5 | 0.55 | 0.4 | 0.55 | 0.6 | 0.6 | 0.3 | 5.5 | 0.35 | One horsehair string, Maqam Rast on D |

For erhu and gaohu add **Scoop** 0.2–0.4 for the slides into notes. For a section, switch **Mode** to Poly and raise
**Detune** to 0.3.
