<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/09/30 08:42:44.915465
+ Revised: 	2026/12/26 18:32:02.110649
-->

# CaixaB

<p align="center">
  <img src="media/logo/caixab_logo_text_horizontal.svg" width="360" alt="CaixaB">
</p>

<p align="center"><strong>Personal finance, with a clearer picture of where value is held and how it moves.</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/Status-Early_build-orange" alt="Status: early build">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-PayBack_v2.0-blue" alt="PayBack License v2.0"></a>
</p>

> **Project status:** CaixaB is an early desktop build. The current application is a navigable Dioxus shell with an overview dashboard and a first transaction-entry interaction; persistence and the full ledger are being built incrementally.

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

## What CaixaB is for

CaixaB is a proposed personal-finance tool for recording accounts, transactions, assets, and currencies in one coherent model. The design focuses on keeping enough history to explain how balances and asset values change over time. It covers familiar money, digital currencies, and precious metals.

## Proposed model

- **Transaction groups and postings:** a group describes one real-world event; its signed postings record changes to individual accounts.
- **Balances:** account balances are calculated from postings instead of stored as a second source of truth.
- **Currencies:** each account currently has one fixed currency. Amounts and exchange rates use exact decimal values.
- **Currency exchange:** a conversion links its source and destination postings and records the rate actually used, separately from historical market rates.
- **Assets and labels:** asset valuations are kept by currency and date; tags can be attached to accounts, transaction groups, and assets.
- **Normalization:** the proposed relations have been reviewed against Boyce-Codd normal form (BCNF).

Read the [data model](docs/data-model.md#entity-relationship-diagram) for the diagram and constraints, and the [open design decisions](docs/data-model.md#decisions-still-needed) for assumptions that still need product input. The model is a proposal, not an implemented database schema.

## Contributing

The project is in an early stage. Read the [data model](docs/data-model.md) before proposing structural changes, then follow the [contributing guide](CONTRIBUTING.md).

## Logo files

The SVG logo assets are in `media/logo/`: the icon, stacked logo, horizontal logo and text-only wordmark each have a standard version and a matching `_dark.svg` version for dark backgrounds.

## Support the project

If you would like to support CaixaB's development, choose a currency and copy its donation address.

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

CaixaB is licensed under the [PayBack License (PBL) v2.0](LICENSE). Personal and non-commercial use is free; commercial use requires a revenue-share agreement under the license terms.
