<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/09/30 08:42:44.915465
+ Revised: 	2026/12/26 19:15:58.193953
-->

# Trebris

<p align="center">
  <img src="media/logo/trebris_logo_text_horizontal.svg" width="360" alt="Trebris">
</p>

<p align="center"><strong>Personal finance, with a clearer picture of where value is held and how it moves.</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/Status-Early_build-orange" alt="Status: early build">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-PayBack_v2.1-blue" alt="PayBack License v2.1"></a>
</p>

> **Project status:** Trebris is an early desktop build. The current application is a navigable Dioxus shell with an overview dashboard and a first transaction-entry interaction; persistence and the full ledger are being built incrementally.

**Start here:** [Data model](docs/data-model.md) · [Documentation index](docs/README.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

## Run the app

You need Rust and a desktop webview runtime installed for your platform.

```text
cargo run
```

The current build uses Dioxus Desktop and includes the Dioxus mobile feature. For Android development, install the Dioxus CLI and Android SDK/NDK, install an Android Rust target, start an emulator, then run:

```text
dx serve --platform android
```

The UI switches to a phone composition with bottom navigation, safe-area spacing, and a bottom-sheet transaction editor. The current build still uses sample data until the SQLite persistence layer is connected.

## What Trebris is for

Trebris shows what everything you own is worth, minus what you owe: accounts and cash, property and its loans, shares, crypto, metals and valuable cards. You write what you spend and receive with your own categories and tags, move money between your accounts, and see in graphs where it goes.

- **Private:** your finances are encrypted on your device. Later, syncing sends only sealed data that the server can't read.
- **Always worked out:** balances, worth and ownership come from what you wrote, so they can't go stale.
- **Exact:** amounts are never rounded floating-point numbers.

Read the [data model](docs/data-model.md), [privacy and sync](docs/privacy-and-sync.md) and [price sources](docs/price-sources.md) for the design being built.

## Contributing

The project is in an early stage. Read the [data model](docs/data-model.md) before proposing structural changes, then follow the [contributing guide](CONTRIBUTING.md).

## Logo files

The SVG logo assets are in `media/logo/`: the icon, horizontal logo and text-only wordmark each have a standard version and a matching `_dark.svg` version for dark backgrounds.

## Support the project

If you would like to support Trebris's development, choose a currency and copy its donation address.

<details>
<summary><img src="https://raw.githubusercontent.com/Ran-n/media/main/currencies/bitcoin/bitcoin_0.svg" width="20" alt="Bitcoin"> Bitcoin (BTC)</summary>

<pre><code>bc1q79vja8jzr27dxaf3ylu7e49ady8zq0jsm5qfk6</code></pre>
</details>

<details>
<summary><img src="https://raw.githubusercontent.com/Ran-n/media/main/currencies/monero/monero_0.svg" width="20" alt="Monero"> Monero (XMR)</summary>

<pre><code>88Rezd6ZQzaCb1s7K1tRCiCaDzuHrfYsn4q348jJuePpLs84JNsWEghMAZZgzpDPrqD4PBxk7hwMkSdNQ4CLqFHyPVLdX1D</code></pre>
</details>

<details>
<summary><img src="https://raw.githubusercontent.com/Ran-n/media/main/currencies/wownero/wownero_0.svg" width="20" alt="Wownero"> Wownero (WOW)</summary>

<pre><code>WW2RheTNrq8goAi42Dz5AKUj1qLSaTSSgi7H7sHR2qRqojg238EXP3MM3xuUgswriET7UrpkEoYaCkecBhnU49oxM1dZyYoSmm</code></pre>
</details>

## License

Trebris is licensed under the [PayBack License (PBL) v2.1](LICENSE). Personal and non-commercial use is free; commercial use requires a revenue-share agreement under the license terms.
