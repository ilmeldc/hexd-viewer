# hexd-viewer

A small hex dump viewer. `hexd` prints fixed-width rows of offsets, hex bytes,
and a printable ASCII gutter so binary layouts and ABI artifacts are easier to
compare by eye.

## Quick start

```sh
cargo build --release
./target/release/hexd blob.bin --width 16
```

Sample output for a 20 byte header:

```text
00000000  7f 45 4c 46 02 01 01 00  00 00 00 00 00 00 00 00  |.ELF............|
00000010  03 00 3e 00                                       |..>.            |
```

## Flags

| Flag | Argument | Default | Meaning |
| --- | --- | --- | --- |
| `--width` | `1`..`64` | `16` | Bytes rendered per row. |
| `--skip` | bytes | `0` | Seek forward before dumping. |
| `--limit` | bytes | whole file | Stop after this many bytes. |
| `--offset-base` | number | `0` | Offset printed for the first row. |
| `--no-ascii` | none | off | Drop the ASCII gutter. |
| `--upper` | none | off | Print hex digits in upper case. |
| `-h`, `--help` | none | | Print usage and exit. |

Both `--width 32` and `--width=32` are accepted. Widths outside `1`..`64` are
rejected with exit code `2`.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Dump finished. |
| `1` | The input file could not be opened or read. |
| `2` | Usage error: unknown flag, missing value, or a rejected width. |

## Notes

Rows are padded with spaces so the gutter always starts at the same column.
Bytes outside printable ASCII are shown as `.` in the gutter. Offsets are
printed in lower case unless `--upper` is given, and the offset column grows
past eight digits for files larger than 4 GiB.

## Tests

```sh
cargo test
cargo check --all-targets
```

## License

MIT. See [LICENSE](LICENSE) for the full text. Source:
https://github.com/ilmeldc/hexd-viewer
