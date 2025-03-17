use preserves2::BinarySource;
use preserves2::IOBinarySource;
use preserves2::Reader;
use preserves2 as preserves;

use serde::Serialize;
use serde::Deserialize;
use std::fs::File;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
enum Fruit {
    Apple(Colour),
    Pear(Variety),
    Banana(Weight, Colour, u8),

    // Peach,

    #[serde(other)]
    Unknown,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename = "kilograms")]
struct Weight(f32);

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Colour {
    name: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
enum Variety {
    Conference,
    Bosc,
    European,
    Anjou,
}

fn try_file(kind: &str, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let fruits_value = IOBinarySource::new(&mut File::open(path)?).into_packed().next_iovalue(true)?;
    println!("{:#?}", fruits_value);

    let fruits1: Vec<Fruit> = preserves::serde::from_value(&fruits_value)?;
    println!("(via generic decoding) {}: {:?}", kind, fruits1);

    let fruits2: Vec<Fruit> = preserves::serde::from_read(&mut File::open(path)?)?;
    println!("(direct from binary)   {}: {:?}\n", kind, fruits2);

    assert_eq!(fruits1, fruits2);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    try_file("KNOWN", "examples/known-data.bin")?;
    try_file("UNKNOWN", "examples/unknown-data.bin")?;
    Ok(())
}
