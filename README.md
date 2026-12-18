# 🐍 A Simple Snake Game

A classic snake game written in **Rust** with **[macroquad](https://macroquad.rs)** — built with [Craft Anything](https://craftanything.ai) and **Qwen4**.

![Snake game screenshot](docs/Screenshot%20From%202026-12-18%2022-41-23.png)

| | |
|---|---|
| ⏱️ Built in | **21 minutes** |
| 🔢 Tokens used | **62.8M** |
| 🖥️ Hardware | **NVIDIA RTX 3090** |
| 🦀 Stack | Rust + macroquad |

## Gameplay

- 20 × 20 grid, 640 × 640 window
- Eat the red pellets to grow and score (+1 per pellet)
- Hit a wall or yourself and it's game over
- Fill the whole board (400 cells) and you win
- HUD shows your score and snake length

## How to run

You can play it right from the project's `app` folder like this:

```bash
cd "/home/praveen/Documents/Craft Anything/a-simple-snake-game/app"
export CARGO_HOME="$PWD/.cargo-home"
cargo run
```

The first line opens the folder, the second tells the build tools where to keep
their downloaded pieces (this sandbox's default spot is read-only), and the
third builds and starts the game — a window opens and you steer with the arrow
keys or **W/A/S/D**, pressing **SPACE** to restart after a game over.

> **Note:** the `CARGO_HOME` line is only needed inside the Craft Anything
> sandbox (its default cargo cache is read-only). On a normal machine, just
> `cd app && cargo run` — cargo will fetch `macroquad` and `miniquad` from
> crates.io automatically.

### Extras

Two extras you can use instead of plain play:

- `cargo run -- --self-test result.json` — runs a quick automated check
  (scripted ~8 s of play: move, eat, HUD) and writes the results to a JSON file.
- `cargo run -- --screenshot pic.png` — draws a short demo and saves a picture.

If you'd rather not build each time, the finished program is already at
`target/debug/snake`, so you can just run `./target/debug/snake`.

## Controls

| Key | Action |
|---|---|
| ↑ / ↓ / ← / → or W / A / S / D | Steer the snake |
| SPACE | Restart after game over / win |

## Requirements

See [requirements.txt](requirements.txt) — short version: a Rust toolchain
(`rustc` + `cargo`), a C compiler for build scripts/linking, and an X11 or
Wayland display with OpenGL drivers.

## Project layout

```
app/
├── Cargo.toml        # crate manifest (macroquad 0.4, miniquad 0.4)
├── Cargo.lock        # pinned dependency versions
├── src/main.rs       # the whole game: logic, rendering, self-test, PNG writer
├── MECHANICS.md      # mechanics sheet (grid, speed, rules, controls)
└── mechanics.json    # machine-readable mechanics values
docs/Screenshot From 2026-12-18 22-41-23.png   # in-game screenshot
```

The game is a single ~600-line Rust file — including a dependency-free PNG
encoder for the `--screenshot` mode and unit tests for it.

## Built with

- **[Craft Anything](https://craftanything.ai)** — AI app builder
- **Qwen4** — the model that wrote the code
- 21 minutes, 62.8M tokens, on an RTX 3090

## License

[MIT](LICENSE) © Praveen
