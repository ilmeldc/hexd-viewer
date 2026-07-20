//! Row formatting and streaming dump logic for the `hexd` viewer.
//!
//! The crate is standard library only. Formatting is kept apart from argument
//! parsing so row layout can be tested against in-memory buffers.

use std::io::{self, Read, Write};

pub mod cli;

/// Row width used when the caller omits `--width`.
pub const DEFAULT_WIDTH: usize = 16;

/// Largest accepted row width.
pub const MAX_WIDTH: usize = 64;

/// Layout settings for one dump run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumpOptions {
    /// Bytes rendered per row.
    pub width: usize,
    /// Value added to the running offset of the first row.
    pub offset_base: u64,
    /// Append the printable ASCII gutter when true.
    pub ascii: bool,
    /// Render hex digits in upper case.
    pub upper: bool,
}

impl Default for DumpOptions {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            offset_base: 0,
            ascii: true,
            upper: false,
        }
    }
}

impl DumpOptions {
    /// Reject widths outside `1..=MAX_WIDTH`.
    pub fn validate(&self) -> Result<(), String> {
        if self.width == 0 || self.width > MAX_WIDTH {
            return Err(format!(
                "width must be between 1 and {MAX_WIDTH}, got {}",
                self.width
            ));
        }
        Ok(())
    }
}

fn gutter_byte(byte: u8) -> char {
    if (0x20..=0x7e).contains(&byte) {
        byte as char
    } else {
        '.'
    }
}

/// Render one row: offset column, padded hex columns, optional ASCII gutter.
pub fn format_row(offset: u64, bytes: &[u8], options: &DumpOptions) -> String {
    let mut row = String::with_capacity(24 + options.width * 4);
    if options.upper {
        row.push_str(&format!("{offset:08X}"));
    } else {
        row.push_str(&format!("{offset:08x}"));
    }
    row.push_str("  ");
    for column in 0..options.width {
        if column == 8 {
            row.push(' ');
        }
        match bytes.get(column) {
            Some(byte) if options.upper => row.push_str(&format!("{byte:02X}")),
            Some(byte) => row.push_str(&format!("{byte:02x}")),
            None => row.push_str("  "),
        }
        if column + 1 < options.width {
            row.push(' ');
        }
    }
    if options.ascii {
        row.push_str("  |");
        for column in 0..options.width {
            match bytes.get(column) {
                Some(byte) => row.push(gutter_byte(*byte)),
                None => row.push(' '),
            }
        }
        row.push('|');
    }
    row
}

fn fill<R: Read>(reader: &mut R, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match reader.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(filled)
}

/// Stream `reader` into `writer`, one formatted row per `options.width` bytes.
///
/// Returns the number of bytes consumed. Offsets start at `options.offset_base`.
pub fn dump<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    options: &DumpOptions,
) -> io::Result<u64> {
    options
        .validate()
        .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))?;
    let mut buffer = vec![0u8; options.width];
    let mut consumed = 0u64;
    loop {
        let filled = fill(reader, &mut buffer)?;
        if filled == 0 {
            break;
        }
        let row = format_row(options.offset_base + consumed, &buffer[..filled], options);
        writeln!(writer, "{row}")?;
        consumed += filled as u64;
        if filled < buffer.len() {
            break;
        }
    }
    Ok(consumed)
}

/// Dump an in-memory slice and return the rendered text.
pub fn dump_bytes(data: &[u8], options: &DumpOptions) -> io::Result<String> {
    let mut cursor = data;
    let mut out = Vec::new();
    dump(&mut cursor, &mut out, options)?;
    String::from_utf8(out).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}
