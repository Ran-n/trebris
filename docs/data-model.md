<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/09 14:15:10.877057
+ Revised: 	2026/12/26 19:25:41.454397
-->

# Trebris data model

> **Status:** approved on 2026-12-26 and being built. Trebris is the new name of CaixaB. It replaces the first model, whose diagrams from 2020 and 2021 are in the git history under `doc/BD/`.

## The idea in four sentences

1. An **asset** is anything you can hold an amount of: euros, bitcoin, shares of a fund, grams of gold, your flat, one graded card.
2. An **account** is a place that holds assets: a bank account, a broker, a wallet, the drawer at home. A loan is an account whose balance is below zero.
3. An **event** is something that happened, and its **postings** are the amounts it added to or took from each account.
4. A **price** says what one unit of an asset was worth in another, when, and according to whom.

What you hold, what it cost, what you still owe and what you are worth are all worked out from those four. None of them is stored, so none can go stale. The one exception is what a holding was worth on past days, because some price sources don't allow keeping their old prices.

There are two separate databases. The **ledger** lives on the person's devices and holds everything about their money. The **server** holds sign-in data, sealed blocks it can't open, and public price tables. No key links one to the other; see [Privacy and sync](privacy-and-sync.md).

## Ledger: money and movements

```mermaid
erDiagram
    ACCOUNT ||--o{ POSTING : receives
    EVENT ||--|{ POSTING : contains
    ASSET ||--o{ POSTING : "is moved by"
    ASSET o|--o{ POSTING : "is the reason for"
    CATEGORY o|--o{ POSTING : classifies
    CATEGORY o|--o{ CATEGORY : "is part of"
    PARTY o|--o{ EVENT : "takes part in"
    ACCOUNT ||--o| LOAN : "can be"
    EVENT ||--o{ EVENT_TAG : carries
    TAG ||--o{ EVENT_TAG : "is put on"
    LOAN ||--|{ LOAN_RATE : charges
    LOAN ||--o{ LOAN_ASSET : pays_for
    ASSET ||--o{ LOAN_ASSET : "is paid by"
    ACCOUNT {
        uuid account_id PK
        string kind "bank, savings, cash, broker, wallet, things, credit card, loan"
        string name
        string institution
        string icon
        date opened_on
        date archived_on
    }
    EVENT {
        uuid event_id PK
        string kind "happened, opening, correction"
        date occurred_on
        time occurred_at "optional"
        string title
        string note
        uuid party_id FK
        int ttsn_seconds "optional"
    }
    POSTING {
        uuid posting_id PK
        uuid event_id FK
        uuid account_id FK
        string asset_id FK
        decimal amount "signed"
        int exchange_no "legs of one exchange share it"
        uuid category_id FK
        string about_asset_id FK "the flat a rent comes from"
    }
    CATEGORY {
        uuid category_id PK
        uuid parent_id FK
        string name
        string icon
        string kind "only on top-level ones"
    }
    PARTY {
        uuid party_id PK
        string name
    }
    TAG {
        uuid tag_id PK
        string name UK "Paris 2026"
    }
    EVENT_TAG {
        uuid event_id PK,FK
        uuid tag_id PK,FK
    }
    LOAN {
        uuid account_id PK,FK
        string repayment "level payment, interest only"
        date starts_on
        date ends_on
        int payment_day
    }
    LOAN_RATE {
        uuid account_id PK,FK
        date valid_from PK
        decimal yearly_rate
    }
    LOAN_ASSET {
        uuid account_id PK,FK
        string asset_id PK,FK
    }
```

## Ledger: what an asset is

```mermaid
erDiagram
    ASSET ||--o| CURRENCY : "can be"
    ASSET ||--o| COIN : "can be"
    ASSET ||--o| SHARE : "can be"
    ASSET ||--o| METAL : "can be"
    ASSET ||--o| CARD : "can be"
    ASSET ||--o| METAL_ITEM : "can be"
    ASSET ||--o| CARD_ITEM : "can be"
    ASSET ||--o| PROPERTY : "can be"
    ASSET ||--o| VEHICLE : "can be"
    ASSET ||--o{ ASSET_FILE : documents
    CURRENCY ||--o{ CURRENCY_UNIT : "divides into"
    CURRENCY ||--o{ CURRENCY_COUNTRY : "is legal in"
    SHARE ||--o{ LISTING : "trades as"
    METAL ||--o{ METAL_ITEM : "is made of"
    CARD o|--o{ CARD_ITEM : "is a copy of"
    ASSET {
        string asset_id PK
        string kind
        string name
        string symbol
        int decimals "smallest step"
        string icon
        date archived_on
    }
    CURRENCY {
        string asset_id PK,FK
        string iso_code UK
    }
    CURRENCY_UNIT {
        string asset_id PK,FK
        string name PK "cent"
        int units_per_currency
    }
    CURRENCY_COUNTRY {
        string asset_id PK,FK
        string country_code PK
        date valid_from PK
        date valid_to
    }
    COIN {
        string asset_id PK,FK
        string network
        string contract_address
    }
    SHARE {
        string asset_id PK,FK
        string isin UK
        string type "share, fund, bond"
    }
    LISTING {
        string exchange_mic PK
        string ticker PK
        string asset_id FK
        string currency_id FK
    }
    METAL {
        string asset_id PK,FK
        string element UK "one unit is a gram of pure metal"
    }
    CARD {
        string asset_id PK,FK
        string game
        string set_code
        string number
        string variant
    }
    METAL_ITEM {
        string asset_id PK,FK
        string metal_id FK
        string form "bar, coin, jewellery, raw"
        decimal weight_g
        decimal purity "0.9999"
        string certifier
        string certificate_no
        decimal market_percent "certified 100, raw 85"
    }
    CARD_ITEM {
        string asset_id PK,FK
        string card_id FK
        string language
        string condition
        string grader
        string grade
        string certificate_no
    }
    PROPERTY {
        string asset_id PK,FK
        string address
        string used_as "home, rented, other"
        decimal area_m2
    }
    VEHICLE {
        string asset_id PK,FK
        string make_and_model
        date first_registered_on
    }
    ASSET_FILE {
        uuid file_id PK
        string asset_id FK
        string kind "photo, certificate, deed"
        string name
    }
```

## Ledger: prices, repeating money, goals and imports

```mermaid
erDiagram
    ASSET ||--o{ PRICE : "is priced by"
    ASSET ||--o{ PRICE : "prices are in"
    SOURCE ||--o{ PRICE : gives
    ASSET ||--o| SOURCE_CHOICE : "trusts most"
    SOURCE ||--o{ SOURCE_CHOICE : "is chosen in"
    ASSET ||--o{ ESTIMATE : "drifts by"
    ASSET ||--o{ PAST_WORTH : "was worth"
    RECURRING ||--|{ RECURRING_AMOUNT : "is worth"
    RECURRING ||--o{ RECURRING_DONE : "came true as"
    EVENT ||--o| RECURRING_DONE : fulfils
    ACCOUNT ||--o{ RECURRING : "is paid into or from"
    ACCOUNT ||--o{ IMPORT : "is filled by"
    IMPORT ||--|{ BANK_LINE : contains
    EVENT ||--o{ BANK_LINE : explains
    BANK_CONSENT ||--|{ BANK_LINK : opens
    ACCOUNT ||--o| BANK_LINK : "updates through"
    ACCOUNT o|--o{ GOAL : measures
    PRICE {
        string asset_id PK,FK
        string in_asset_id PK,FK
        string source_id PK,FK
        datetime at PK
        decimal price
    }
    SOURCE {
        string source_id PK
        string name
        string kind "you, market, bank, central bank"
        string credit_line
        string url
        bool may_keep "false: only the newest price stays"
    }
    PAST_WORTH {
        string asset_id PK,FK
        date on_date PK
        string in_asset_id PK,FK
        decimal worth "of everything held of it"
    }
    SOURCE_CHOICE {
        string asset_id PK,FK
        string source_id FK
    }
    ESTIMATE {
        string asset_id PK,FK
        date valid_from PK
        decimal yearly_change_percent
    }
    RECURRING {
        uuid recurring_id PK
        string name
        uuid account_id FK
        string asset_id FK "what it is paid in"
        uuid category_id FK
        uuid party_id FK
        string about_asset_id FK
        int every
        string period "week, month, year"
        date first_due_on
        date ends_on
    }
    RECURRING_AMOUNT {
        uuid recurring_id PK,FK
        date valid_from PK
        decimal amount
    }
    RECURRING_DONE {
        uuid recurring_id PK,FK
        date due_on PK
        uuid event_id FK "unique"
    }
    GOAL {
        uuid goal_id PK
        string name
        string kind "worth, save each month, pay off"
        uuid account_id FK
        string in_asset_id FK
        decimal target_amount
        date starts_on
        date due_on
    }
    IMPORT {
        uuid import_id PK
        uuid account_id FK
        string format
        string file_hash "BLAKE3"
        datetime imported_at
    }
    BANK_LINE {
        string fingerprint PK "BLAKE3"
        uuid import_id FK
        uuid event_id FK
        string raw_text
    }
    BANK_CONSENT {
        uuid consent_id PK
        string provider
        string bank
        datetime valid_until
    }
    BANK_LINK {
        uuid account_id PK,FK
        uuid consent_id FK
        string remote_account_id
    }
```

Two smaller things are left out of the drawings. Accounts and assets can carry tags too, through `ACCOUNT_TAG` and `ASSET_TAG`, built like `EVENT_TAG`. `IMPORT_RULE` (text to look for, then category, party and asset to fill in) makes imports sort themselves.

## Server: what it can hold

```mermaid
erDiagram
    USER ||--|{ SIGN_IN : "proves with"
    USER ||--|{ DEVICE : uses
    USER ||--|| VAULT : owns
    USER ||--o{ SUBSCRIPTION : pays
    VAULT ||--|{ LOCKED_KEY : "is opened by"
    VAULT ||--o{ SEALED_CHANGE : collects
    VAULT ||--o{ SEALED_SNAPSHOT : "is packed into"
    PUBLIC_ASSET ||--o{ PUBLIC_PRICE : "is priced by"
    PUBLIC_SOURCE ||--o{ PUBLIC_PRICE : gives
    HABIT_QUESTION ||--o{ HABIT_ANSWER : "is answered by"
    HABIT_QUESTION ||--o{ HABIT_RESULT : "adds up to"
    USER {
        uuid user_id PK
        string email UK
        datetime created_at
    }
    SIGN_IN {
        uuid user_id PK,FK
        string proven_by PK "password or recovery code"
        bytes record "neither can be read from it"
    }
    DEVICE {
        uuid device_id PK
        uuid user_id FK
        bytes public_key
        bytes sealed_name
        datetime added_at
        datetime revoked_at
    }
    VAULT {
        uuid vault_id PK
        uuid user_id FK "unique"
    }
    LOCKED_KEY {
        uuid vault_id PK,FK
        string opened_by PK "password or recovery code"
        int key_version
        bytes locked_key
    }
    SEALED_CHANGE {
        uuid vault_id PK,FK
        int seq PK
        bytes sealed_block
        datetime received_at
    }
    SEALED_SNAPSHOT {
        uuid vault_id PK,FK
        int up_to_seq PK
        bytes sealed_block
    }
    SUBSCRIPTION {
        uuid user_id PK,FK
        datetime starts_at PK
        datetime ends_at
        string plan
    }
    PUBLIC_ASSET {
        string asset_id PK
        string kind
        string name
    }
    PUBLIC_SOURCE {
        string source_id PK
        string name
        string credit_line
    }
    PUBLIC_PRICE {
        string asset_id PK,FK
        string in_asset_id PK,FK
        string source_id PK,FK
        datetime at PK
        decimal price
    }
    HABIT_QUESTION {
        string question_id PK
        string wording
    }
    HABIT_ANSWER {
        bytes token_hash PK "linked to no user"
        string question_id FK
        string period
        string group_name
        string answer_range
    }
    HABIT_RESULT {
        string question_id PK,FK
        string period PK
        string group_name PK
        string answer_range PK
        int people "100 or more in the group"
    }
```

## How it works in practice

### Accounts, moves, categories and tags

People make their own **accounts**: one for each bank, one for the wallet, one for savings. Moving money between two of them is one event with two postings and no category, so it never counts as spending.

**Categories** answer "what kind of thing was it?". A payment has one, people create them, and each can hold subcategories: Transport holds car fuel, bus, train and parking. Statistics add subcategories up into their category. Only two levels are shown.

**Tags** answer "what was it for?" and cut across categories. A payment can have several. The flights, the hotel, the dinners and the metro of one trip sit in Holidays, Food and Transport, and all carry the tag "Paris 2026", so one tap shows what the trip cost, day by day and by category.

### A mortgage that builds up ownership

Buying a flat for 180,000 € with 36,000 € of your own money is one event with one exchange (`exchange_no` 1):

| Account | Asset | Amount |
| --- | --- | ---: |
| Bank | EUR | −36,000 |
| Mortgage | EUR | −144,000 |
| Home | The flat | +1 |

Each monthly payment splits into the part that pays off the loan and the part that is interest:

| Account | Asset | Amount | Category | About |
| --- | --- | ---: | --- | --- |
| Bank | EUR | −287.48 | none, a transfer | |
| Mortgage | EUR | +287.48 | none, a transfer | |
| Bank | EUR | −252.00 | Interest | The flat |

From that the app works out separate figures, never mixed: what it is **worth now** (latest price), what you **still owe** (the mortgage balance), what is **yours** (worth minus owed), and what you have **paid so far** (own money, loan paid off, and interest apart).

One loan can pay for several assets and one asset can have several loans. Owning half a flat is an amount of 0.5.

### Quantity and purchase cost

The quantity is the sum of the postings of that asset. The purchase cost is the other side of the exchange that brought it in, so buying twelve shares in three goes keeps three costs. Fees in the same exchange can be counted in or left out. When part of a holding is sold, the app assumes the oldest units go first and says so.

### Metals

`METAL` is a gram of pure metal and has a market price. `METAL_ITEM` is a piece you own. Its value is weight × purity × price per gram × `market_percent`. Certified pieces start at 100 % and raw metal at 85 %, both editable, because dealers pay less for metal they must test and melt. A price typed by the person beats the calculation.

### Cards

`CARD` is the printed card as a catalogue knows it, and `CARD_ITEM` is your copy. A graded copy has its own price, because a raw card's price says little about it. The app suggests adding only the few most valuable cards.

### Rent, salary and other repeating money

`RECURRING` describes what should happen, `RECURRING_AMOUNT` when the amount changed (a rent rise keeps the old figure), and `RECURRING_DONE` which real event fulfilled each due date, so a missing rent can be pointed out. Rent carries `about_asset_id`, so the flat shows what it earns; salary carries none.

### Prices

Currency rates and asset values are the same table, because both say "one of this is worth so much of that". The source is part of the key: two sources can disagree about the same moment, and both are kept. `SOURCE_CHOICE` says which one wins; without it a price typed by the person wins, then the newest market price. `ESTIMATE` moves a typed value by a yearly percentage, for cars and property without a market price.

Some sources allow showing today's price but not building an archive. For those (`may_keep` false) only the newest price stays, and the device notes once a day in `PAST_WORTH` what each holding was worth to the person. The line on the overview is drawn from that. Days before the first use have no line unless the person types a value or the source allows keeping prices.

## Rules nothing may break

`crates/model/ledger` checks them on every change, with a test for each ([why not a database](design-decisions.md#the-rules-are-in-the-code-not-in-a-database)).

- Amounts and prices are exact decimals, never floating point. Prices are above zero, and an asset has no price in itself.
- An event has at least one posting.
- Every posting is a transfer (no category, no `exchange_no`), a leg of an exchange, or income or spending with a category. A fee may be both a leg and have a category.
- Within an event, transfer postings of the same asset add up to zero. The two exceptions are what was there at the opening and a corrected balance.
- An exchange has at least one leg going out and one coming in, of different assets.
- A category has either a parent or a kind, never both and never neither. No category is its own ancestor.
- Subtype rows exist only for assets of that kind, and `LOAN` only for loan accounts.
- `(exchange_mic, ticker)`, `isin`, `(network, contract_address)`, `(game, set_code, number, variant)`, `(certifier, certificate_no)` and `(grader, certificate_no)` are unique when present. A second key of `LISTING` is `(asset_id, exchange_mic, currency_id)`.
- Categories have two levels: one on top, and those under it. Tags, parties and the categories of one level under one parent have names of their own.
- Country periods of one currency don't overlap, and an end never comes before its start.
- `fingerprint` covers account, date, amount, text and position among identical lines, so importing the same file twice adds nothing.
- A stored total is only ever a cache that can be rebuilt.

## Normal form check (BCNF)

Every column depends on the whole key of its table and on nothing else. These are the places where it was close:

| Risk | What the model does |
| --- | --- |
| The first design stored a balance beside its movements | Balances, quantity, cost and ownership are worked out |
| An exchange table would repeat its event on every leg | `exchange_no` counts exchanges inside an event, so `(event_id, exchange_no)` names one and nothing repeats |
| A child category would repeat its parent's kind | Only top-level categories store it |
| A bank consent covers several accounts | Its end date sits in `BANK_CONSENT`, not on each account |
| `BANK_LINE` could repeat the account | The account is reached through `IMPORT` |
| A metal item could store its worth | It is worked out from weight, purity, price and percentage |
| `PAST_WORTH` could be worked out from amount and price | Kept on purpose: it can't be rebuilt once an old price has to be deleted |
| `HABIT_RESULT` could be recounted from answers | Kept on purpose: the answers are deleted once counted |
| `PUBLIC_PRICE` looks like `PRICE` | Kept on purpose: two databases on two machines, and the device keeps only what it needs |

## The five open decisions, settled

| Question | Decision | Why |
| --- | --- | --- |
| May an account hold several currencies? | Yes, any assets | A broker or a wallet holds many. A posting names its asset, so nothing is repeated |
| Which kinds of currency, and custom ones? | Currency, coin, share, metal, card, property, vehicle, other; people can add their own | It is the list of things to track, plus room for the rest |
| What was `Taxa`? | A fee, as an amount of money | The first diagram drew it beside the amount, as a plain value on the movement. A fee is now its own posting; a tax is one too, with another category |
| Can one exchange split? | Yes, any number of legs | A house is paid from savings and a loan at once |
| Where does TTSN apply? | Any event, optional, and hidden until turned on in Settings | The first diagram put it on every movement |

TTSN is the socially necessary labour time of the thing paid for, in seconds. `Taxa` and TTSN are read from the first diagram, not confirmed by its author.
