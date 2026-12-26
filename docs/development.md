<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:59:25.861656
+ Revised: 	2026/12/26 21:10:23.211481
-->

# Development

[Documentation](README.md) · [Design decisions](design-decisions.md) · [Data model](data-model.md) · **Development**

## What you need

- Rust, in the version `rust-toolchain.toml` names, with the target `wasm32-unknown-unknown`
- [`dx`](https://dioxuslabs.com/learn/0.7/) 0.7.10
- [`uv`](https://docs.astral.sh/uv/) for the Python scripts, and `cargo-audit` for the checks
- For Android: the SDK, NDK and a JDK, in `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`

## Run

```text
cd crates/app/trebris
dx serve --platform desktop
dx serve --platform web
dx build --platform android --target aarch64-linux-android
```

`TREBRIS_DATA_DIR` puts the ledger in another folder, so a trial never touches a real one. `TREBRIS_HIDDEN_WINDOW` starts the desktop app without showing its window, for tests.

## A ledger to try things on

```text
cargo run -p trebris-sample -- target/sample.txt
```

writes five invented years as a backup file and says its recovery code; `gl` at the end writes it in Galician. Open it from the first screen.

## Checks

`bash packaging/ci.sh` runs them all; `scripts`, `rust` or `web` after it runs one part.

| Part | What it does |
| --- | --- |
| `scripts` | Lint and format of the Python scripts |
| `rust` | Format, lint for this system, the desktop and the web, tests, known vulnerabilities |
| `web` | Builds the web app and walks through it in Chromium: `tests/web/flow.py` |

The walk has three parts that run side by side. `keep` keeps a month of money from nothing, changes it and reloads. `back` saves a backup and opens it on a new device. `look` opens every screen at seven widths, in both languages and themes, and fails if anything sticks out.

`uv run --no-project --with playwright python tests/web/pictures.py target/dx/trebris/debug/web/public target/samples` draws the README's pictures again.
