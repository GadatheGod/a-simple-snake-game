# Snake — mechanics sheet

There is no original to study (built from the request), so all values follow the
classic snake game and are marked *estimated* (the usual grid-snake numbers).

## Grid and board
| Value | Number | Source |
|---|---|---|
| Board size | 20 × 20 cells | estimated |
| Cell size | 32 px | estimated |
| Window size | 640 × 640 px | estimated |

## Movement
| Value | Number | Source |
|---|---|---|
| Step interval | 0.125 s per cell (8 cells/s) | estimated |
| Turning | 90° only, can't reverse into self | estimated (classic rule) |
| Controls | Arrow keys or W/A/S/D; SPACE restarts | estimated |

## Rules
| Value | Number | Source |
|---|---|---|
| Eating | +1 score, snake grows by 1, new food on a free cell | estimated |
| Wall collision | game over | estimated |
| Self collision | game over | estimated |
| Win | snake fills the whole board (400 cells) | estimated |

## HUD
- Score (top-left), snake length below it, GAME OVER / YOU WIN overlay in the middle.

## Tooling (required by the checker, not gameplay)
- `--screenshot <file.png>`: draw ~120 frames, save the window picture, exit.
- `--self-test <file.json>`: scripted play for ~8 s; reports move / act / hud.

## Known limits (this environment)
- The Craft Anything Flatpak sandbox has no C compiler, linker startup files or
  GUI libraries (no crt1.o, libc.a, cc, gcc, clang, tkinter, pygame, PIL — all
  checked). The game is complete and its code compiles up to the link step, but
  no binary can be produced or run here. Building and running it needs the
  non-Flatpak Craft Anything (AppImage, .deb, .rpm or tarball), which can run
  `cargo build` normally.

## Offline dependencies
- All third-party code is copied into `app/vendor/` and `.cargo/config.toml`
  tells cargo to use it instead of the network, so builds never touch the
  (read-only) cargo cache. To refresh after changing dependencies:
  `cargo vendor vendor` then keep the `[source]` block in `.cargo/config.toml`.

## Building without a C toolchain (this sandbox)
- `stubs/cc` is a small Python script that stands in for the C compiler and
  linker: it answers version probes, and translates rustc's gcc-style link
  flags into rust-lld arguments, adding the C runtime files from `sysroot/`
  (extracted from Debian packages into the project, because the project path
  contains a space that linker scripts cannot parse — the sysroot is mirrored
  at `/tmp/snake-sysroot` for that reason; the script falls back to `sysroot/`
  inside app/ when /tmp is unavailable).
- `.cargo/config.toml` puts `stubs/` first on PATH and sets `linker=cc`.
- The window prefers Wayland when `WAYLAND_DISPLAY` is set (the Flatpak
  sandbox has no X11 server).