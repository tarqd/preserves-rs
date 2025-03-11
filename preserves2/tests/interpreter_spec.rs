use std::io;

use preserves2::*;

#[test]
fn read_interpreter_specification() -> io::Result<()> {
    assert_eq!("@<interpreter \"foo bar zot\"> quux",
               format!("{:#?}", IOValue::read_from_str(&"#!foo bar zot\nquux", true)?));
    Ok(())
}
