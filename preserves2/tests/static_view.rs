use std::io;

use preserves2::*;

const TEST_DATA: &'static [u8] = &[0xb5, 0xb0, 1, 1, 0xb0, 1, 2, 0xb0, 1, 3, 0x84];

#[test]
fn static_view() -> io::Result<()> {
    let v = packed::view::View::new::<IOValueDomainDecode>(TEST_DATA, None)?;
    let v = IOValue::new(v);
    assert!(v.is_sequence());
    assert_eq!(v.len(), 3);
    assert_eq!(v.index(0), Value::new(1));
    assert_eq!(v.index(1), Value::new(2));
    assert_eq!(v.index(2), Value::new(3));
    println!("{:#?}", IOValue::new(v));
    Ok(())
}