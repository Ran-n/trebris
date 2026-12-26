/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.987122
+ Revised: 	2026/12/26 21:10:22.599559
*/

//! The controls and the pieces of a screen that more than one uses.

mod bars;
mod dialog;
mod fields;
mod line;
mod screen;

pub use bars::{Bar, Bars, Meter};
pub use dialog::{Actions, Dialog, Failed};
pub(crate) use fields::is_open_money;
pub use fields::{AccountPick, Chips, Choice, DateField, Field, SelectField, icon_of};
pub use line::{Line, MovementLine, Movements};
pub use screen::{Buttons, Figure, Figures, Head, Legend, Logo, Panel, Segments};
