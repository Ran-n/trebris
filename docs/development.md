<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:59:25.861656
+ Revised: 	2026/12/27 04:47:12.137781
-->

# Development

[Documentation](README.md) · [Design decisions](design-decisions.md) · [Data model](data-model.md) · **Development**

## What you need

- Rust, in the version `rust-toolchain.toml` names, with the target `wasm32-unknown-unknown`
- [`dx`](https://dioxuslabs.com/learn/0.7/) 0.7.10
- [`uv`](https://docs.astral.sh/uv/) for the Python scripts, and `cargo-audit` for the checks
- For the Windows installer: Inno Setup 6 (`winget install JRSoftware.InnoSetup`)
- For Android: the SDK, NDK and a JDK, in `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`

## Run

```text
cd crates/app/trebris
dx serve --platform desktop
dx serve --platform web
dx build --platform android --target aarch64-linux-android
```

`TREBRIS_DATA_DIR` puts the ledger in another folder, so a trial never touches a real one. `TREBRIS_HIDDEN_WINDOW` starts the desktop app without showing its window, for tests, and `TREBRIS_TEST_KEYS` keeps a debug build's key in a folder instead of the Credential Manager.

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

When a dependency changes, `bash packaging/licences/make.sh` writes again the third-party licences that About offers. It needs `cargo install cargo-about --locked`.

## Trying the apps themselves

```text
uv run --no-project --with blake3 --with playwright python tests/desktop/update.py
uv run --no-project --with blake3 --with playwright python tests/desktop/letters.py
uv run --no-project --with blake3 --with websockets python tests/android/update.py emulator-5554
uv run --no-project python tests/android/units.py emulator-5554
```

`tests/desktop/update.py` builds two versions, serves the newer one from this computer, and lets a portable and an installed copy with a ledger update themselves. It refuses to run where Trebris is installed. `letters.py` types fast in the Windows app and expects every letter there. The Android ones do the same on an emulator, and run the storage and updater tests on Android itself.

`tests/desktop/first_look.py` films the finished program from a cold start and checks that a ledger is there again after closing. It runs only in the `release` workflow, which keeps its pictures for three days.

## Releases

A release has seven files, each with a BLAKE3 checksum (`.b3`) and a signature (`.minisig`) beside it. Their names come from one place, `ReleaseFile` in `crates/platform/updater/src/target.rs`; `cargo run -p trebris-sign -- names` lists them.

| Made by | Files |
| --- | --- |
| The `release` workflow, on a tag | `…-windows-x86_64-setup.exe`, `…-windows-x86_64-portable.exe`, `…-web.zip` |
| The maintainer's computer | `…-android-universal.apk`, and one for each of `arm64-v8a`, `armeabi-v7a` and `x86_64` |

Running the workflow by hand on `main` rehearses all of it but the draft. The scripts work the same on any Windows computer:

```text
uv run --no-project --with blake3 python packaging/windows/build.py
python packaging/windows/test_installer.py
uv run --no-project --with blake3 --with pillow python packaging/web/build.py
uv run --no-project --with playwright python tests/web/release.py
uv run --no-project --with blake3 --with pillow python packaging/android/build.py
```

The last one needs the Android key; `TREBRIS_ANDROID_TEST_KEY=1` signs with the SDK's debug key, for a try on an emulator, and naming a processor (`… build.py x86_64`) builds only its package.

1. Set `version` in `Cargo.toml` and give the changelog's section its number and date.
2. Run `bash packaging/ci.sh` and the four scripts of "Trying the apps themselves", commit, and push the commit. Start the workflow by hand and look at its pictures. Build an Android package (`packaging/android/build.py arm64-v8a`) and open it on a phone: the checks try the page in a browser and on Windows, and Android has stopped where both went on. Then push the tag `vX.Y.Z` to both remotes: the workflow builds and tries the Windows and web files, and drafts a release.
3. From the tag's checkout, build the Android packages, and install one over the last release.
4. Download the draft's files into `dist/`. For each, run `b3sum --check` on its `.b3` and `gh attestation verify <file> -R Ran-n/trebris`. Never sign one that fails.
5. `uv run --no-project --with blake3 python packaging/release_files.py sign dist/*.exe dist/*.apk dist/*.zip`
6. `python packaging/release_notes.py vX.Y.Z notes.md`, then `python packaging/publish.py --repo trebris --tag vX.Y.Z --title "Trebris X.Y.Z" --notes notes.md dist/*.exe dist/*.apk dist/*.zip`. GitHub's draft goes public once GitLab holds every file too, because the app asks both.
7. `gh workflow run update.yml -f from=<the version before>`: a portable and an installed copy of the older version update themselves from the real download sites on GitHub's machine (`tests/desktop/real_update.py`).

### Keys

None of them is ever in the repository or in a workflow. Their holder keeps them in `~/.release-keys`, encrypted to their GPG key:

- **The release key** signs every file. The app and the README carry its public half, and that of a backup key kept apart, for the day the first is lost.
- **The Android key** signs the packages. Android takes an update only from the key the app was installed with, so without it every phone would have to uninstall, and lose its ledger.
