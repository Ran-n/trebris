/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:53.378927
+ Revised: 	2026/12/26 21:10:17.607895
*/

//! The currencies people can choose from. The ledger takes any.

use trebris_ledger::{Asset, AssetId, AssetKind};

/// Code, name, symbol and decimals: Europe's first, then the ones most seen beside them.
pub const CURRENCIES: [(&str, &str, &str, u8); 20] = [
    ("EUR", "Euro", "€", 2),
    ("GBP", "Pound sterling", "£", 2),
    ("CHF", "Swiss franc", "CHF", 2),
    ("SEK", "Swedish krona", "kr", 2),
    ("NOK", "Norwegian krone", "kr", 2),
    ("DKK", "Danish krone", "kr", 2),
    ("PLN", "Polish złoty", "zł", 2),
    ("CZK", "Czech koruna", "Kč", 2),
    ("HUF", "Hungarian forint", "Ft", 2),
    ("RON", "Romanian leu", "lei", 2),
    ("ISK", "Icelandic króna", "kr", 0),
    ("RSD", "Serbian dinar", "din.", 2),
    ("BAM", "Bosnian mark", "KM", 2),
    ("ALL", "Albanian lek", "L", 2),
    ("MKD", "Macedonian denar", "den", 2),
    ("MDL", "Moldovan leu", "L", 2),
    ("UAH", "Ukrainian hryvnia", "₴", 2),
    ("TRY", "Turkish lira", "₺", 2),
    ("USD", "US dollar", "$", 2),
    ("CAD", "Canadian dollar", "$", 2),
];

/// The asset of the currency `code`; an unknown code names itself.
#[must_use]
pub fn currency(code: &str) -> Asset {
    let known = CURRENCIES.into_iter().find(|known| known.0 == code);
    let (code, name, symbol, decimals) = known.unwrap_or((code, code, code, 2));
    Asset {
        id: AssetId::new(code),
        name: name.to_owned(),
        symbol: symbol.to_owned(),
        decimals,
        archived_on: None,
        kind: AssetKind::Currency,
        tags: [].into(),
    }
}
