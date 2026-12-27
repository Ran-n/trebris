<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/09/30 08:42:44.915465
+ Revised: 	2026/12/27 02:18:05.252855
-->

<div align="center">

<img src="media/logo/trebris_logo_text_horizontal.svg" width="360" alt="Trebris">

### What everything you own is worth

Accounts, cash, a home and its loan, shares, coins and cards in one place, with what you spend and receive. It stays on
your device, encrypted.

<a href="https://github.com/Ran-n/trebris/releases/latest"><img src="media/badges/download.svg" alt="Download Trebris" height="40"></a>

[![GitHub releases](media/badges/github-releases.svg)](https://github.com/Ran-n/trebris/releases)
[![GitLab releases](media/badges/gitlab-releases.svg)](https://gitlab.com/Ran-n/trebris/-/releases)

[![Latest version](https://img.shields.io/github/v/release/Ran-n/trebris?label=version&style=flat-square)](https://github.com/Ran-n/trebris/releases/latest)
[![Runs on Android, Windows and the web](media/badges/platforms.svg)](#download-and-install)
[![License: PBL v2.1](media/badges/license.svg)](LICENSE)

<img src="media/screenshots/overview.png" width="720" alt="The overview: worth over time, what changed it this year, where it is, and money in and out">

[Why Trebris?](#why-trebris) · [A closer look](#a-closer-look) · [A month](#a-month-in-trebris) · [Download](#download-and-install) · [Privacy](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

> [!NOTE]
> Trebris is young. Everything is written down by hand and in one main currency; bank files, syncing between devices and
> live prices come next. [What changed](CHANGELOG.md).

## Why Trebris?

A bank shows one account. A spending app shows what went out. Neither says what you have in all, or why it changed.
Trebris puts it together: what you own, minus what you owe, and where each month went.

- **Every account.** Banks, savings, cash; moving money between them is neither spending nor income.
- **Your own categories and tags.** Transport with Car fuel and Bus inside it, and `Paris 2026` for all that a trip cost.
- **More than money.** A home with its loan, a car that loses value, shares, coins, metal and cards.
- **Graphs that answer something.** What raised or lowered your worth, where the month went, when a goal is reached.
- **Private.** No account, no advertising; the ledger is encrypted on your device.
- **Galician and English,** light and dark.

## A closer look

<table>
  <tr>
    <td width="70%" valign="top"><img src="media/screenshots/money.png" alt="Money: each account, and where the month's money went" width="100%"><br><b>Money</b><br>Each account, and where the month went.</td>
    <td width="30%" valign="top"><img src="media/screenshots/phone.png" alt="The overview on a phone, in the dark theme and in Galician" width="100%"><br><b>On a phone</b><br>In the dark theme, in Galician.</td>
  </tr>
</table>

The figures are invented.

## A month in Trebris

1. The first time, write what is in each account today. Older money doesn't have to be written.
2. **Add** what you spend: the amount, a category, the account, and a tag if it belongs to a trip.
3. Add the salary and say it repeats: **Coming up** reminds you of the next one.
4. Move some to savings. Your worth doesn't change, and it doesn't count as spending.
5. At the end of the month, look at what changed your worth and which category grew.
6. Save a backup file, and keep its recovery code apart from it.

## Download and install

Every version is on [GitHub](https://github.com/Ran-n/trebris/releases/latest) and [GitLab](https://gitlab.com/Ran-n/trebris/-/releases).

| On | Get |
| --- | --- |
| **Windows** 10 (1809) or 11 | **`trebris-X.Y.Z-windows-x86_64-setup.exe`, the installer.** It installs for everybody on the computer and asks for an administrator; choose "only for me" to do without. `…-portable.exe` is the same app in one file, with nothing to install |
| **Android** 7 or later | **`trebris-X.Y.Z-android-universal.apk`.** Open it, and allow your browser to install apps if Android asks. The others are smaller, each for one kind of processor |
| **Your own web server** | `trebris-X.Y.Z-web.zip`, to serve over HTTPS at an address of its own |

The Windows and Android apps update themselves: they say when there is a new version, and you choose. Your ledger and
settings stay, also when the app is uninstalled from Windows. **Uninstalling it from Android deletes them:** save a
backup first.

> [!NOTE]
> Trebris is not code-signed for Windows, so SmartScreen may say "Windows protected your PC". Press **More info**, then
> **Run anyway**. Android's Play Protect may ask too.

<details>
<summary><b>Check that a download is genuine</b></summary>

Every file has a BLAKE3 checksum (`.b3`) and a signature (`.minisig`) beside it, for
[minisign](https://jedisct1.github.io/minisign/):

```text
b3sum --check <file>.b3
minisign -Vm <file> -P RWSkWb5quxnwdM1dxPd8TUK3U+I0bMNT6WuyK34Vg+BNMbcCy7Dsnhuf
```

A second key is kept for the day the first is lost: `RWRJT3Rl11cLmshxM67Uc1V2zSdbBJaQohw7u8793YNJeBW73xfMqpdc`.
The Windows and web files also carry a build attestation: `gh attestation verify <file> -R Ran-n/trebris`.

</details>

## Privacy and your data

- **Your finances never leave the device.** There is no account and no telemetry.
- **One thing goes over the network:** when it opens, and hourly while open, the app asks GitHub and GitLab for the newest
  version. They see your network address, as with any page. **You, Updates** turns it off, except on the first
  screen and when the ledger can't be opened. The web app doesn't ask.
- **Encrypted where it is kept.** The key stays with Windows, the Android Keystore or the browser.

> [!WARNING]
> If the device is lost and there is no backup file, nobody can bring the ledger back. Nor can anyone open a backup
> without its recovery code.

More in [privacy and sync](docs/privacy-and-sync.md).

## Questions

<details><summary><b>Is it free?</b></summary>

For personal and non-commercial use, yes. Commercial use needs a revenue-share agreement: see [License](#license).
</details>

<details><summary><b>Does it connect to my bank?</b></summary>

Not yet. You write it down. Bank files come next.
</details>

<details><summary><b>Can I have it on my phone and my computer?</b></summary>

Each keeps its own ledger for now. A backup file opens on another device, but what you write afterwards stays where you wrote it.
</details>

<details><summary><b>How do I update it?</b></summary>

It says when there is a new version. **You, Updates** also has **Check now**. Installing a newer file over the old one works too.
</details>

<details><summary><b>What does the name mean?</b></summary>

It is a made-up word from two Celtic roots: *\*trebā*, home and all that belongs to it, and *\*brīgo-*, power; in Old Irish, also worth.
</details>

<details><summary><b>How do I report a problem?</b></summary>

[Reporting bugs](CONTRIBUTING.md#reporting-bugs) says what to write; open it on [GitHub](https://github.com/Ran-n/trebris/issues) or [GitLab](https://gitlab.com/Ran-n/trebris/-/issues). Leave your own figures out of it.
</details>

## Run from source

You need Rust and [`dx`](https://dioxuslabs.com/learn/0.7/) 0.7.10.

```text
git clone https://github.com/Ran-n/trebris.git
cd trebris/crates/app/trebris
dx serve --platform desktop
```

`--platform web` runs it in the browser. The [development guide](docs/development.md) has Android, the checks and the releases.

## Contributing

Contributions are welcome: [CONTRIBUTING.md](CONTRIBUTING.md) explains how. People who contributed are in [CONTRIBUTORS](CONTRIBUTORS), which is also the license's revenue-share record.

## Technical details

| Document | What's in it |
| --- | --- |
| [User guide](docs/user-guide.md) | Using the app, from the first account to a backup |
| [Development](docs/development.md) | Building, trying, checking and releasing it |
| [Design decisions](docs/design-decisions.md) | How the code is laid out, and why |
| [Data model](docs/data-model.md) | Tables, relationships and rules |
| [Privacy and sync](docs/privacy-and-sync.md) | Keys, recovery, and what a server would learn |
| [Price sources](docs/price-sources.md) | Where prices will come from and what they cost |
| [Changelog](CHANGELOG.md) | What changed in each version |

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

<p align="center"><a href="https://breren.com"><img src="media/breren-logo.svg" width="72" alt="Breren"></a><br>Made by Ran# at Breren</p>
