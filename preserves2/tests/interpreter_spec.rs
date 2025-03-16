use preserves2::*;

#[test]
fn read_interpreter_specification() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!("@<interpreter \"foo bar zot\"> quux",
               format!("{:#?}", IOValue::read_from_str(&"#!foo bar zot\nquux", true)?));
    Ok(())
}
