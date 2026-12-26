<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/09 14:15:10.811839
+ Revised: 	2026/12/26 18:32:02.320322
-->

# Documentation

CaixaB is becoming **Trebris**: the design documents already use the new name, the application and the repositories do not yet.

CaixaB is in early implementation. The repository contains the runnable Dioxus desktop shell and the intended data model; persistence and the full ledger are still being implemented.

## Start here

- [Data model and design decisions](data-model.md) - tables, relationships, rules, normal-form check, and the decisions behind them
- [Privacy and sync](privacy-and-sync.md) - keys, recovery, sync, habit figures and the shared picture, and what the server still learns
- [Price and bank sources](price-sources.md) - where prices come from, what they cost and whether they may be shown to other people
- [Contributing guide](../CONTRIBUTING.md) - how to report issues and propose changes
- [Changelog](../CHANGELOG.md) - project history
- [License](../LICENSE) - PayBack License (PBL) v2.0

The data-model page is the canonical design document. Its Mermaid diagram is maintained in the same file as the explanations, so the model and its documentation stay together.
