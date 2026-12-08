# hexd-viewer

hexd prints a hex dump of a binary file with a fixed width offset column and an ASCII gutter. It is a small learning project: everything is Rust std, no crates, and the whole renderer lives in one module.

Source: https://github.com/etotechnic/hexd-viewer

## Quick start

Build and dump a file with the default 16 byte rows:

```sh
cargo run -- file.bin
```

Use a narrower row when you want to compare two short buffers by eye:

```sh
cargo run -- file.bin --width 8
```

## Flags

| Flag | Default | Meaning |
| --- | --- | --- |
| `<file>` | required | File to dump |
| `--width N` | `16` | Bytes per row, even, 2 to 64 |
| `--no-ascii` | off | Hide the ASCII gutter |
| `-h`, `--help` | off | Print usage, exit 0 |

The width flag also accepts the `--width=N` form.

## Sample input and output

Create a small file and dump it with four byte rows:

```sh
printf 'AB\000C' > sample.bin
cargo run -- sample.bin --width 4
```

```text
00000000  41 42 00 43  |AB.C|
```

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Dump written to stdout |
| 2 | Bad flag, bad width, or unreadable file |

Messages go to stderr, for example:

```text
hexd: width 15 must be a multiple of 2
```

## Tests

```sh
cargo test
```

The suite covers width validation, offset stepping, gutter masking, empty input, and the width parser.

## Notes

- The final row is padded so the gutter stays aligned.
- Bytes outside `0x20..=0x7e` render as `.`.
- Only one input file is accepted per run.

## Known limitations

- The whole file is read into memory before the first row is printed.
- Offsets are zero padded to eight digits and grow wider past 4 GiB.

## License

MIT, see LICENSE.
