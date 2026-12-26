/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:24:50.423976
+ Revised: 	2026/12/26 21:10:16.879352
*/

//! Writes an invented ledger as a backup file: `trebris-sample <file> [gl]`. It is the same at every run, ends on
//! [`TODAY`], and opens with [`CODE`]. Nobody in it exists.

#![expect(clippy::too_many_lines, reason = "the sample is a list of what happened")]

mod life;
mod things;
mod writer;

use trebris_backup::{Code, make};
use trebris_i18n::Lang;
use writer::Writer;

/// The day the sample ends; whoever shows it sets the clock to it.
const TODAY: &str = "2026-12-26";
/// The code of the file. It is public, and opens nothing else.
const CODE: &str = "48KEH G0754 GX5PN 5M2M3 0Z3N7 1NB7X";

fn main() {
    let mut arguments = std::env::args().skip(1);
    let path = arguments.next().expect("where to write the file");
    let lang = if arguments.next().as_deref() == Some("gl") {
        Lang::Gl
    } else {
        Lang::En
    };
    let mut writer = Writer::new(lang);
    life::begin(&mut writer);
    things::begin(&mut writer);
    for month in Writer::months() {
        life::month(&mut writer, month);
        things::month(&mut writer, month);
    }
    life::plans(&mut writer);
    let code = Code::read(CODE).expect("the code is sound");
    let file = make(&code, writer.lines()).expect("random numbers");
    std::fs::write(&path, file).expect("the file is written");
    println!("{path}: {} lines, until {TODAY}, code {CODE}", writer.lines().len());
}
