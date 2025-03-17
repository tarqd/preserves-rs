use preserves2::read_iovalue_packed;
use preserves2::read_iovalue_text;
use preserves2::write_iovalue_packed;
use preserves2::write_iovalue_text;
use preserves2::IOValue;

const TERM: &str = "#!test\n# comment\n@<ann @x 1> <underlying @z q>";

#[test]
fn test_annotation_reads() {
    let t: IOValue = TERM.parse().unwrap();
    let annotations = t.annotations().unwrap_or_default().to_owned();
    assert_eq!(annotations.len(), 3);
    assert_eq!(annotations[0], "<interpreter \"test\">".parse().unwrap());
    assert_eq!(annotations[1], IOValue::new("comment"));
    assert_eq!(annotations[2], "<ann 1>".parse().unwrap()); // Equality comparison ignores annotaitons
    let a2i0 = annotations[2].index(0);
    let inner_anns = a2i0.annotations().unwrap_or_default().to_owned();
    assert_eq!(inner_anns.len(), 1);
    assert_eq!(inner_anns[0], IOValue::symbol("x"));
    assert_eq!(t.index(0).annotations().unwrap_or_default()[0], IOValue::symbol("z"));
    assert_eq!(t, IOValue::record(IOValue::symbol("underlying"), vec![IOValue::symbol("q")]));
}

#[test]
fn test_annotation_nonreads() {
    let t = read_iovalue_text(TERM, false).unwrap();
    assert!(t.annotations().is_none());
    assert_eq!(t, TERM.parse().unwrap());
}

#[test]
fn test_annotation_text_writes_and_nonwrites() {
    let t: IOValue = TERM.parse().unwrap();
    assert_eq!(
        write_iovalue_text(&t, true).unwrap(),
        "@<interpreter \"test\"> @\"comment\" @<ann @x 1> <underlying @z q>");
        // ^ delicate
    assert_eq!(
        write_iovalue_text(&t, false).unwrap(),
        "<underlying q>");
}

#[test]
fn test_annotation_packed_writes_and_nonwrites() {
    let t: IOValue = TERM.parse().unwrap();
    let annotated_bs = write_iovalue_packed(&t, true).unwrap();
    assert_eq!(
        &annotated_bs,
        b"\x85\xb4\xb3\x0binterpreter\xb1\x04test\x84\x85\xb1\x07comment\x85\xb4\xb3\x03ann\x85\xb3\x01x\xb0\x01\x01\x84\xb4\xb3\x0aunderlying\x85\xb3\x01z\xb3\x01q\x84");
    assert_eq!(
        &write_iovalue_packed(&t, false).unwrap(),
        b"\xb4\xb3\x0aunderlying\xb3\x01q\x84");

    let t2 = read_iovalue_packed(&annotated_bs, true).unwrap();
    assert_eq!(t, t2);
    assert_eq!(
        write_iovalue_text(&t2, true).unwrap(),
        "@<interpreter \"test\"> @\"comment\" @<ann @x 1> <underlying @z q>");
    assert_eq!(
        &write_iovalue_packed(&t2, false).unwrap(),
        b"\xb4\xb3\x0aunderlying\xb3\x01q\x84");

    let t3 = read_iovalue_packed(&annotated_bs, false).unwrap();
    assert_eq!(t, t3);
    assert_eq!(
        write_iovalue_text(&t3, true).unwrap(),
        "<underlying q>");
    assert_eq!(
        &write_iovalue_packed(&t3, false).unwrap(),
        b"\xb4\xb3\x0aunderlying\xb3\x01q\x84");
}
