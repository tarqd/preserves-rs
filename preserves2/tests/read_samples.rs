use std::io::Read;
use std::sync::Arc;

use preserves2::*;

#[test]
fn read_samples_text() -> Result<(), Box<dyn std::error::Error>> {
    let mut fh = std::fs::File::open("./tests/samples.pr")?;
    let mut contents = String::new();
    fh.read_to_string(&mut contents)?;
    println!("{:#?}", IOValue::read_from_str(&contents, true)?);
    Ok(())
}

#[test]
fn read_samples_bin() -> Result<(), Box<dyn std::error::Error>> {
    let mut fh = std::fs::File::open("./tests/samples.bin")?;
    let mut contents = Vec::new();
    fh.read_to_end(&mut contents)?;
    println!("{:#?}", IOValue::read_from_bytes(&contents, true)?);
    Ok(())
}

#[test]
fn read_samples_view() -> Result<(), Box<dyn std::error::Error>> {
    let mut fh = std::fs::File::open("./tests/samples.bin")?;
    let mut contents = Vec::new();
    fh.read_to_end(&mut contents)?;
    let v = packed::view::View::new::<IOValueDomainDecode>(Arc::from(contents), None)?;
    println!("{:#?}", IOValue::new(v));
    Ok(())
}
