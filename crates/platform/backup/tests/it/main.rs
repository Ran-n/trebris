/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:02:48.587984
+ Revised: 	2026/12/26 21:10:18.373905
*/

//! The code and the file.

use trebris_backup::{BackupError, Code, CodeError, check, make, open};

fn lines() -> Vec<String> {
    ["{\"v\":1}", "{\"v\":1,\"name\":\"Ñandú\"}"]
        .map(str::to_owned)
        .to_vec()
}

#[test]
fn a_code_is_read_however_it_was_written_down() {
    for _ in 0..200 {
        let code = Code::random().expect("random numbers");
        let text = code.to_string();
        assert_eq!((code.groups().len(), text.len()), (6, 35), "{text}");
        assert_eq!(Code::read(&text), Ok(code.clone()));
        assert_eq!(Code::read(&text.to_lowercase().replace(' ', "-")), Ok(code.clone()));
        assert_eq!(
            Code::read(&text.replace('0', "o").replace('1', "l").replace('V', "u")),
            Ok(code)
        );
    }
}

#[test]
fn a_mistake_in_the_code_is_noticed() {
    let text = Code::random().expect("random numbers").to_string();
    for (at, sign) in text.char_indices().filter(|(_, sign)| *sign != ' ') {
        let other = if sign == '7' { '8' } else { '7' };
        let mut wrong = text.clone();
        wrong.replace_range(at..=at, &other.to_string());
        assert_eq!(Code::read(&wrong), Err(CodeError), "{at}");
    }
    assert_eq!(Code::read(&text[1..]), Err(CodeError));
    assert_eq!(Code::read(""), Err(CodeError));
}

#[test]
fn the_code_never_shows_in_a_log() {
    let code = Code::random().expect("random numbers");
    assert_eq!(format!("{code:?}"), "Code(…)");
    let kept = code.to_kept().expect("a key");
    assert_eq!(Code::from_kept(&kept), Some(code));
}

#[test]
fn only_its_code_opens_a_backup() {
    let code = Code::random().expect("random numbers");
    let file = make(&code, &lines()).expect("a file");
    assert!(!file.contains("name"), "nothing can be read in it");
    assert_eq!(check(&file), Ok(()));
    assert_eq!(open(&code, &file), Ok(lines()));
    let mangled = format!("\u{feff}{}", file.replace('\n', "\r\n"));
    assert_eq!(open(&code, &mangled), Ok(lines()), "other line ends do no harm");
    let other = Code::random().expect("random numbers");
    assert_eq!(open(&other, &file), Err(BackupError::WrongCode));
}

#[test]
fn something_else_is_no_backup() {
    assert_eq!(check("hello"), Err(BackupError::NotABackup));
    assert_eq!(check("trebris backup 1\n%%%"), Err(BackupError::NotABackup));
    assert_eq!(check("trebris backup 2\nAAAA"), Err(BackupError::Newer));
    assert_eq!(check(""), Err(BackupError::NotABackup));
}

/// Made by the first version. If this breaks, so do people's backups.
#[test]
fn a_backup_of_the_first_version_still_opens() {
    let code = Code::read(CODE).expect("a code");
    assert_eq!(open(&code, FILE), Ok(lines()));
}

const CODE: &str = "48KEH G0754 GX5PN 5M2M3 0Z3N7 1NB7X";
const FILE: &str = "trebris backup 1\nAevz7yhHL97/jTBbHgxR5a2QQIxB1etA68zjUJpJ072fXQyA8WQpp+hmGyShY+0VnGSwC9jvUk9OCgjSa8TPb5poRkrplfLlWehQpw7LTQsMuoIDNWYb5WVxhcuaEgT1rDBM0yAqHpYij0wefM0aFA1PPfbGb2qNWovdxuRsNllX6llZeBpc1m2kziy4lEIBTmlodDPN+8gmzCGtd+vfeUqnyEw2KX3BSHnDte64me2FV2ezloBh2GEGWV223lk80b3diRUXenjIm28Cyw3FI+rukGh17mulclyyE/KWj1UFithT87sfzqDPcfMf/MmePUNiiate02lZDFbgPob63S+xgjyBaFlJh3rEKgthIw2yDmJFHtXPJDYT+uIY7asBvYZc4lI0cWrd\n";
