use hexd::{dump_bytes, DumpOptions};

#[test]
fn offset_base_survives_multiple_rows() {
    let data = vec![0u8; 12];
    let opts = DumpOptions {
        width: 4,
        offset_base: 0x200,
        ..Default::default()
    };
    let text = dump_bytes(&data, &opts).expect("dump");
    let offsets: Vec<&str> = text.lines().map(|line| &line[..8]).collect();
    assert_eq!(offsets, ["00000200", "00000204", "00000208"]);
}

#[test]
fn upper_case_rows_stay_aligned() {
    let opts = DumpOptions {
        width: 4,
        upper: true,
        ..Default::default()
    };
    let text = dump_bytes(b"\xde\xad\xbe\xef", &opts).expect("dump");
    assert!(text.starts_with("00000000  DE AD BE EF  "));
}

#[test]
fn empty_input_produces_no_rows() {
    let text = dump_bytes(b"", &DumpOptions::default()).expect("dump");
    assert!(text.is_empty());
}
