/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.445558
+ Revised: 	2026/12/26 23:00:49.219942
*/

//! Network access: plain HTTPS requests with failures named in words a user can read.
//!
//! Knows nothing about releases; the updater uses it through [`HttpClient`].
//! Proxies are not supported: Trebris connects directly (see `docs/design-decisions.md`).

mod http;

pub use http::{HttpBody, HttpClient, HttpError, HttpOptions, UreqHttp};
