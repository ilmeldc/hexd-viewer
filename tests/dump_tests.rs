use std::io::{self, Read};

use hexd::{dump, dump_bytes, format_row, DumpOptions, MAX_WIDTH};

fn options(width: usize) -> DumpOptions {
    DumpOptions {
        width,
        ..Default::default()
    }
}

#[test]
fn full_row_has_offset_hex_and_gutter() {
    let row = format_row(0, b"Hello, world!\n\x00\xff", &options(16));
    assert_eq!(
        row,
        "00000000  48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a 00 ff  |Hello, world!...|"
    );
}

#[test]
fn partial_row_pads_missing_columns() {
    let row = format_row(0x1f, b"abc", &options(8));
    assert!(row.starts_with("0000001f  61 62 63 "));
    assert!(row.ends_with("|abc     |"));
}

#[test]
fn upper_case_applies_to_offsets_and_bytes() {
    let opts = DumpOptions {
        width: 4,
        upper: true,
        ..Default::default()
    };
    let row = format_row(0x2a, &[0x4a, 0x0b], &opts);
    assert!(row.starts_with("0000002A  4A 0B"));
}

#[test]
fn ascii_gutter_can_be_disabled() {
    let opts = DumpOptions {
        width: 4,
        ascii: false,
        ..Default::default()
    };
    assert_eq!(format_row(0, b"abcd", &opts), "00000000  61 62 63 64");
}

#[test]
fn dump_splits_rows_and_ends_with_newline() {
    let data: Vec<u8> = (0u8..20).collect();
    let text = dump_bytes(&data, &options(8)).expect("dump");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].starts_with("00000008  "));
    assert!(lines[2].starts_with("00000010  "));
    assert!(text.ends_with('\n'));
}

#[test]
fn offset_base_shifts_first_row() {
    let opts = DumpOptions {
        offset_base: 0x100,
        ..Default::default()
    };
    let text = dump_bytes(b"xy", &opts).expect("dump");
    assert!(text.starts_with("00000100  78 79"));
}

#[test]
fn single_byte_reader_still_fills_rows() {
    struct Trickle<'a>(&'a [u8]);

    impl Read for Trickle<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.0.is_empty() || buffer.is_empty() {
                return Ok(0);
            }
            buffer[0] = self.0[0];
            self.0 = &self.0[1..];
            Ok(1)
        }
    }

    let mut reader = Trickle(b"0123456789");
    let mut out = Vec::new();
    dump(&mut reader, &mut out, &options(4)).expect("dump");
    assert_eq!(String::from_utf8(out).expect("utf8").lines().count(), 3);
}

#[test]
fn validate_rejects_out_of_range_width() {
    assert!(options(0).validate().is_err());
    assert!(options(MAX_WIDTH + 1).validate().is_err());
    assert!(options(MAX_WIDTH).validate().is_ok());
}
