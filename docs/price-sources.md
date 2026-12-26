<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 18:38:23.314970
+ Revised: 	2026/12/26 18:49:39.129121
-->

# Price and bank sources

> **Status:** researched on 2026-12-26 from published terms; nothing was signed up for or tried. Terms change: read them again before building on a source.

The question for each source isn't only what it costs, but whether its prices may be **shown to other people**. Often a cheap plan covers only the person who pays.

## What Trebris uses

| Group | Shown to everyone | Cost | May today's price be shown? |
| --- | --- | --- | --- |
| Currencies | European Central Bank daily rates | Free | Yes, crediting "Source: ECB statistics" and leaving the figures as they are ([policy](https://www.ecb.europa.eu/stats/ecb_statistics/governance_and_quality_framework/html/usage_policy.en.html)) |
| Crypto | CoinMarketCap, Basic plan | Free, 15,000 credits a month | Yes, inside one product for people's personal use, also a paid one, with a credit; only stored for as long as showing it needs ([terms](https://coinmarketcap.com/legal/pro-api-terms-commercial/)) |
| Gold, silver, copper and other metals | metals.dev | Free for 100 requests a month; 1.79 USD a month for 2,000 | Yes, in web and mobile apps, commercial ones too, without credit, while the subscription is active ([terms](https://metals.dev/policy/terms)) |
| Shares and funds | **Typed by hand or read from the broker's file**, or the person's own key | Free | Not solved, see below |
| Cards | **Typed by hand** | Free | Not solved, see below |
| Banks | **The file a bank gives** | Free | Not needed |

**Past prices are another matter.** Only the European Central Bank's may be kept freely. CoinMarketCap allows temporary storage, and metals.dev ends the right to use its data when the subscription ends. So the server and the devices keep only the newest price from those two, and each device notes what its owner's holdings were worth each day ([data model](data-model.md)).

Metal prices must be the plain market ones. Figures from the London market (LBMA) need a licence that costs thousands a year, even for valuing what someone holds ([fees](https://www.ice.com/publicdocs/IBA_MLA_Licensing_Data_Fee_Schedule_2026.pdf)).

To confirm in writing before launch: that CoinMarketCap counts phone, web and desktop as one product; that metals.dev, whose terms name websites, web apps and mobile apps, includes desktop apps too, and that its "active subscription" includes the free plan; and that both accept a person keeping the daily worth of their own holdings.

## Shares and funds

No published plan clearly allows showing European closing prices to other people:

- **EODHD:** commercial plans start at 499 € a month, and that one is for internal use ([prices](https://eodhd.com/commercial-pricing)).
- **Twelve Data:** from 149 USD a month, with European prices and showing them to others agreed apart ([prices](https://twelvedata.com/pricing-business)).
- **Alpha Vantage, Finnhub, Tiingo, Financial Modeling Prep:** only by separate agreement.
- **Yahoo:** its terms forbid automated collection, so it is not used.

So Trebris starts with prices typed by hand, prices found in the broker's file, and an optional key of the person's own that is used only on their device. Whether a provider allows that last use has to be checked for each one. OpenFIGI identifies shares for free, for any use ([terms](https://www.openfigi.com/docs/terms-of-service)).

## Cards

- **Cardmarket** publishes price files for all its games, but its announcement says nothing about showing them elsewhere, and its general terms reportedly ask for written permission. The terms page couldn't be opened to confirm.
- **PriceCharting** has prices for graded cards and asks for a commercial licence.
- **Scrydex** (from 29 USD a month) forbids passing prices on without permission.
- **Pokémon TCG API** is closing and **TCGplayer** gives no new access.

The way forward is asking Cardmarket in writing. Until then values are typed by hand, which suits "only the few most valuable ones" and is the only honest way for graded cards anyway.

## Banks

[Enable Banking](https://enablebanking.com/docs/faq) is free for one's own accounts: a person registers their own application and links their accounts, and only those return data. It covers CaixaBank, BBVA, Santander, Abanca, ING, Revolut and N26, among many. Consent lasts 180 days at most banks, then it's asked again. This is for people who run their own copy, and it hasn't been tried.

Offering it to everyone needs a contract, whose price isn't published, with a monthly minimum. Enable Banking says its own licence would cover the app. It stays out of the first version.

## How prices are fetched

The server fetches once a day per group and hands out whole lists, so no provider learns about any person and no person's holdings reach the server ([Privacy and sync](privacy-and-sync.md)). Fetches go through a proxy and stop when it is down; they never fall back to a direct connection. Every price keeps its source and its time, and the app shows both.
