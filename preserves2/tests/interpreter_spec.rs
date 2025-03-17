use preserves2::*;

#[test]
fn read_interpreter_specification() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!("@<interpreter \"foo bar zot\"> quux",
               format!("{:#?}", read_iovalue_text(&"#!foo bar zot\nquux", true)?));
    Ok(())
}
