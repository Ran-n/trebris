[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/09 14:15:10.877057 )
[//]: # (+ Revised: 	2026/11/09 14:20:58.630723 )
[//]: # ( ---------------------------------------------------------------------- )

# CaixaB Data Model

> **Status:** Proposed design. The repository does not yet contain an application or a database schema. This document records the audited model to guide implementation.

## Purpose

CaixaB is intended to organize personal financial records across accounts, currencies, assets, and transactions. It should preserve the facts needed to explain balances and valuations over time, including exchanges between unlike currencies.

This is a conceptual model, not a database migration or implementation contract. Open product decisions are listed at the end.

## Core model

The key distinction is between a **transaction group** and a **posting**:

- A transaction group represents one real-world event, such as a purchase, transfer, or gift. Its date, title, description, tags, and optional TTSN belong to the group. TTSN means socially necessary labor time and is recorded in whole seconds when applicable.
- A posting is one signed change to one account. A group has one or more postings. A cross-account transfer usually has at least two.
- Each account currently has one currency. A posting gets its currency through its account, so the same currency identifier is not stored redundantly on every posting.
- A posting may optionally refer to one asset. This connects asset purchases, proceeds, income, and expenses to the asset they affect.

Amounts are exact decimal values, never binary floating-point values. A positive amount increases an account balance; a negative amount decreases it. The currency defines which fractional units are valid. Timestamps are stored as UTC instants; jurisdiction validity uses calendar dates.

## Entity relationship diagram

```mermaid
erDiagram
    CURRENCY {
        string currency_id PK
        string name
        string kind
        string symbol
        string abbreviation
    }
    ACCOUNT {
        string account_id PK
        string currency_id FK
        string name
        string type
        datetime created_at
        datetime archived_at
    }
    TRANSACTION_GROUP {
        string group_id PK
        datetime occurred_at
        string title
        string description
        integer ttsn_seconds
    }
    POSTING {
        string posting_id PK
        string group_id FK
        string account_id FK
        string asset_id FK
        decimal amount
    }
    ASSET {
        string asset_id PK
        string name
        string description
        datetime created_at
        datetime archived_at
    }
    CURRENCY_UNIT {
        string currency_id PK, FK
        string unit_id PK
        string name
        integer units_per_currency
    }
    CURRENCY_JURISDICTION {
        string currency_id PK, FK
        string jurisdiction_code PK
        date valid_from PK
        date valid_to
    }
    CURRENCY_RATE {
        string base_currency_id PK, FK
        string quote_currency_id PK, FK
        datetime effective_at PK
        decimal quote_rate
    }
    CURRENCY_CONVERSION {
        string conversion_id PK
        string source_posting_id FK
        string destination_posting_id FK
        decimal execution_rate
    }
    ASSET_VALUATION {
        string asset_id PK, FK
        string currency_id PK, FK
        datetime effective_at PK
        decimal amount
    }
    TAG {
        string tag_id PK
        string name
        string description
    }
    ACCOUNT_TAG {
        string account_id PK, FK
        string tag_id PK, FK
    }
    GROUP_TAG {
        string group_id PK, FK
        string tag_id PK, FK
    }
    ASSET_TAG {
        string asset_id PK, FK
        string tag_id PK, FK
    }

    CURRENCY ||--o{ ACCOUNT : denominates
    TRANSACTION_GROUP ||--|{ POSTING : contains
    ACCOUNT ||--o{ POSTING : receives
    ASSET o|--o{ POSTING : relates_to
    CURRENCY ||--o{ CURRENCY_UNIT : defines
    CURRENCY ||--o{ CURRENCY_JURISDICTION : legal_in
    CURRENCY ||--o{ CURRENCY_RATE : base_currency
    CURRENCY ||--o{ CURRENCY_RATE : quote_currency
    POSTING ||--o| CURRENCY_CONVERSION : source_posting
    POSTING ||--o| CURRENCY_CONVERSION : destination_posting
    ASSET ||--o{ ASSET_VALUATION : valued_as
    CURRENCY ||--o{ ASSET_VALUATION : valuation_currency
    ACCOUNT ||--o{ ACCOUNT_TAG : tagged_by
    TAG ||--o{ ACCOUNT_TAG : labels
    TRANSACTION_GROUP ||--o{ GROUP_TAG : tagged_by
    TAG ||--o{ GROUP_TAG : labels
    ASSET ||--o{ ASSET_TAG : tagged_by
    TAG ||--o{ ASSET_TAG : labels
```

## Entity rules

### Accounts and postings

An account has exactly one denomination in this version of the model. Its balance is derived by summing its postings; a stored balance would duplicate ledger data and could become stale. If a cached balance is later needed for performance, it must be treated as a rebuildable cache, never as the authoritative value.

A posting references its transaction group and account. It does not repeat the account's currency. This prevents a posting from claiming a currency that conflicts with its account. Cross-currency transfers use separate accounts and a currency-conversion record.

### Transaction groups

Facts that describe the real-world event belong to the group, not to every posting. In particular, the logical transaction number in the earlier diagram grouped multiple transaction rows, while title, description, timestamp, and TTSN were stored on those rows. That creates the dependency:

`group_id -> occurred_at, title, description, TTSN`

Because `group_id` did not identify an individual posting, storing those facts on each posting violated BCNF and allowed conflicting copies. The group table now owns them once.

A group must contain at least one posting. An income or expense may have one posting; an internal transfer normally has at least two. Same-currency transfer postings should net to zero, with fees recorded separately. A cross-currency transfer must link its source and destination postings through a conversion record. The model does not assume that amounts in different currencies sum to zero.

### Currency definitions and rates

A currency is a unit of value. Its kind (for example, fiat, cryptocurrency, or token) is recorded explicitly once the supported categories are agreed.

A currency may define zero or more subunits. Each subunit has a name and an exact positive number of units per main currency unit. This replaces the overly narrow “cent” entity and supports cents, satoshis, and other denominations.

Legal-tender status is represented by one row per currency, jurisdiction, and effective start date. The end date is optional for a currently valid interval. This keeps a multi-valued list of countries out of the currency row and allows historical changes.

A currency-rate row is directional: `quote_rate` means one unit of the base currency equals that many units of the quote currency at `effective_at`. The candidate key is `(base_currency_id, quote_currency_id, effective_at)`. Store exact decimal rates and reject non-positive rates and self-conversions. A reverse rate can be calculated when required. Timestamps are UTC instants.

A currency conversion links one source posting to one destination posting and records the exact rate applied: one source-currency unit equals the recorded number of destination-currency units. The source posting is an outflow and the destination posting is an inflow. It is separate from the market-rate history: a quoted market rate and the rate applied to a real exchange are different facts.

### Assets and valuations

An asset's description is stored once. Its value history is stored as rows keyed by `(asset_id, currency_id, effective_at)`. This allows the same asset to be valued in multiple currencies and at multiple times without overwriting earlier valuations.

Income, costs, and sale proceeds should be represented by postings linked to the asset. The model currently allows at most one asset per posting.

### Tags and lifecycle

Tags are attached through separate join tables for accounts, transaction groups, and assets. Each join table has a composite primary key made from the tagged object's identifier and the tag identifier. Separate joins preserve real foreign keys and avoid a polymorphic target field that the database cannot validate.

Use `archived_at` consistently for records hidden from normal views. Do not mix “deleted”, “destroyed”, and “end date” fields without defining distinct lifecycle meanings. Currency and jurisdiction validity dates describe historical validity; they are not archival timestamps.

## Normalization audit

The previous relational diagram had one direct BCNF violation and several related consistency problems:

1. **Transaction facts were duplicated across posting rows.** The logical transaction number determined the title, description, timestamp, and TTSN, but was not a key for an individual row. Moving those fields to `TRANSACTION_GROUP` removes the BCNF violation.
2. **Account balance was stored beside its source ledger.** This is a cross-table derived value and consistency risk, though not by itself a BCNF violation within the account relation. Balance should not be authoritative stored data.
3. **Posting currency duplicated the account's currency.** Since each account has one currency, account identity determines posting currency. In the posting relation, that makes account_id a non-key determinant of currency_id, violating BCNF. The revised model derives it through the account foreign key.
4. **Currency jurisdictions were inconsistent between the diagrams.** The ER diagram showed a multi-valued list, while the relational diagram had a junction table but no validity history. The revised model uses one row per currency, jurisdiction, and effective start date.

The proposed relations use these candidate keys:

| Relation | Candidate key(s) |
| --- | --- |
| Account | `account_id` |
| Transaction group | `group_id` |
| Posting | `posting_id` |
| Currency | `currency_id` |
| Currency unit | `(currency_id, unit_id)` |
| Currency jurisdiction | `(currency_id, jurisdiction_code, valid_from)` |
| Currency rate | `(base_currency_id, quote_currency_id, effective_at)` |
| Currency conversion | `conversion_id`, source posting, and destination posting (each unique) |
| Asset | `asset_id` |
| Asset valuation | `(asset_id, currency_id, effective_at)` |
| Tag | `tag_id` |
| Each tag join | the pair of foreign keys |

Under these keys, every non-key attribute depends on a candidate key, the whole key, and nothing but the key. This is a conceptual BCNF review; the eventual DDL must enforce these keys, foreign keys, uniqueness rules, and checks mechanically.

## Constraints to enforce

- A transaction group has at least one posting; enforce this at transaction commit so a group cannot be left empty.
- Posting amounts and currency rates use exact decimal arithmetic; rates and subunit ratios are positive.
- An account's currency is fixed for its lifetime. Changing it requires an explicit conversion or migration, not an in-place reinterpretation of old postings.
- A currency conversion links two distinct postings in the same transaction group and records the exact execution rate. The source and destination currencies come from their accounts. Enforce same-group membership with composite foreign keys or a constraint trigger. Cross-currency transfer groups must have conversion records for each exchange pair.
- Source and destination posting IDs must differ. Each posting may appear at most once in the source role and once in the destination role; a posting may not be split across several conversion pairs in this version.
- A currency rate cannot compare a currency with itself. Jurisdiction validity intervals for the same currency and jurisdiction cannot overlap, and an end date must follow its start date.
- Asset valuation timestamps are unique per asset and currency.
- Tag associations are unique per object/tag pair.
- Balance is calculated from postings. Any future cache must be rebuildable and periodically reconciled.

## Decisions still needed

These choices affect the final schema and should be resolved before implementation:

1. **Account scope:** may one account hold multiple currencies, or is one currency per account a firm rule?
2. **Currency kinds:** which categories are supported, and can users define custom currencies?
3. **Charges:** did the old `Taxa` field mean a fee amount, a tax amount, or a percentage? The revised model represents monetary charges as postings until this is specified.
4. **Conversion cardinality:** are one-to-one source/destination posting pairs sufficient, or must one exchange split across multiple accounts or destinations?
5. **TTSN:** should this optional measure apply to all transaction groups, or only selected kinds of real-world activity?

These are product-level questions, not unresolved normalization defects. The data model should not silently choose answers that the existing documentation does not establish.
