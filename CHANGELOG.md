<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/09/30 08:42:45.076190
+ Revised: 	2026/12/27 04:47:37.966235
-->

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1] — 2026-12-27

### Fixed

- Fixed the Android app stopping at its opening picture in 0.3.0, which was never published
- Fixed the Android build stopping, and being stopped by, other projects' builds on the same computer

## [0.3.0] — 2026-12-27

### Added

- Added a button with the flag of the language in the corner of the first screen, and of those that say the ledger can't be opened
- Added a check after each release that the version before updates itself from the real download sites

### Changed

- Changed the language list in the settings to flags with each language's own name
- Made the app look for a new version two seconds after every start and hourly while open, instead of once a day
- Made the screens without a way to the settings always look for a new version, a skipped one included

## [0.2.0] — 2026-12-27

### Added

- Added the screens, in Galician and English, light and dark: overview, money, what you own, analysis and settings
- Added spending, receiving, moving money between accounts and buying things, each with change, delete and undo
- Added categories with others inside and tags such as a trip, both made by the person, with what each cost over time
- Added a page for each thing owned, with its loan, the part that is yours and what paying more would save
- Added graphs of worth, what changed it, where each month's money went, saving, forecast and month-by-month growth
- Added goals, and money that repeats with a list of what is coming
- Added an encrypted backup file opened by a recovery code, and opening one on a new device
- Added a sample ledger of five invented years, a walk through the web app and one script for every check
- Added a user guide and a development guide
- Added a look at the finished Windows program from a cold start, by day and by night down to About, before each release is drafted
- Added the ledger: accounts, events, assets, prices, categories, tags, repeating money and goals, with every rule of the data model checked on each change
- Added the change log the ledger is rebuilt from, ready for syncing, with a format that later versions keep reading
- Added encryption of the ledger on the device, with its key kept by Windows, the Android Keystore or the browser
- Added the figures: worth over time and what changed it, purchase cost, spending by category, tag and month, loans, forecasts and what is due
- Added the design of encrypted sync, recovery, anonymous habit figures and the shared picture
- Added an installer for Windows, a portable program, Android packages for each kind of processor and one for all, and a web version to host
- Added an updater for Windows and Android that looks for a new version once a day, checks its signature before downloading and keeps the ledger as it was
- Added a BLAKE3 checksum and a minisign signature to every file of a release
- Added to About who makes Trebris, the releases, the changelog, where to report a problem and the licences of third parties
- Added a survey of price and bank sources with what each costs and whether its prices may be shown to others

### Changed

- Rebuilt the app as a workspace for Windows, Android and the web, replacing the early window with sample data
- Renamed CaixaB to Trebris, with a new logo
- Updated the PayBack License to v2.1, also in the record of owners
- Redesigned the data model around assets, accounts, events and prices, adding loans tied to an asset, purchase cost, metals, cards, repeating money, price sources and a separate server database
- Settled the five open decisions of the data model
- Made the design keep only the newest price of sources that forbid an archive, with the worth of each holding noted daily instead
- Made the recovery code able to set a new password without the old one
- Drew tags and their link to events in the data model, and described accounts, moves, categories and tags in everyday use
- Rewrote the README for people who download the app
- Made the walk through the web app pass on a busy computer, with longer waits and a server that refuses no file

### Fixed

- Fixed the light theme on Xiaomi phones in dark mode, which repainted it in dark greys of their own
- Fixed the Android icon, cut so close that the safe's door was lost
- Fixed the page showing through the phone's clock when scrolled, and white navigation buttons on a light screen
- Fixed the first day's graph of worth, which named the same value four times
- Fixed the indent of the note under "Worth knowing" while there is nothing to say yet

## [0.1.0] — 2026-11-09

### Added

- Added an English documentation index and a canonical Mermaid data-model document with a BCNF audit
- Added `CHANGELOG.md`, `CONTRIBUTING.md` and `CONTRIBUTORS`
- Added a License section and PBL badge to the READMEs
- Added night-mode SVG variants for the safe-box logo and wordmark

### Changed

- Rewrote the README in English to match the proposed model and design-stage status
- Clarified transaction groups, account postings, derived balances, and currency-conversion rules in the data model
- Updated contributor license references to name PBL v2.0
- Organized donation addresses by currency for easier copying
- Relicensed the project from GPL-3.0 to the PayBack License (PBL)
- Renamed the default branch from `master` to `main`
- Renamed `doc/` to `docs/`, `docs/BD/` to `docs/db/` and `docs/docu.{ms,pdf}` to `docs/design.{ms,pdf}`
- Renamed diagram files to English (`ER_atributos` → `ER_attributes`, `ER_simplificado` → `ER_simplified`)
- Renamed logo files to English (`caixab_logo_e_letras*` → `caixab_logo_text*`, `caixab_logo_só_letras` → `caixab_text`)
- Moved the legacy code archive `velho.7z` to `archive/legacy.7z`
- Expanded `.gitignore` with Python, database and editor entries
- Refined safe-box artwork, typography, palette and spacing across logo variants

### Removed

- Removed the obsolete Groff/PDF design files, duplicated diagram exports, translated README copies, archived legacy-code package, and outdated ignore rules

### Fixed

- Fixed broken language, currency and home icons after the `Ran-n/svgs` repo was merged into `Ran-n/media`
- Fixed broken donations link (`doazóns.md` → `donations.md`)
- Fixed English and Esperanto README wording
