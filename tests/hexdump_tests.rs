use hexd::{ascii_byte, dump, format_row, parse_width, HexError, Options};

#[test]
fn default_options_use_sixteen_columns() {
    let opts = Options::default();
    assert_eq!(opts.width, 16);
    assert!(opts.ascii);
}

#[test]
fn width_must_be_even() {
    let err = Options::new(15, true).unwrap_err();
    assert_eq!(err, HexError::MisalignedWidth { width: 15 });
    assert_eq!(err.to_string(), "width 15 must be a multiple of 2");
}

#[test]
fn width_must_stay_in_range() {
    assert_eq!(
        Options::new(1, true).unwrap_err(),
        HexError::InvalidWidth { width: 1 }
    );
    assert_eq!(
        Options::new(66, true).unwrap_err(),
        HexError::InvalidWidth { width: 66 }
    );
}

#[test]
fn offsets_advance_by_the_row_width() {
    let bytes: Vec<u8> = (0..32).collect();
    let opts = Options::new(16, true).unwrap();
    let text = dump(&bytes, &opts);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("00000000  "));
    assert!(lines[1].starts_with("00000010  "));
}

#[test]
fn gutter_masks_bytes_outside_printable_ascii() {
    let opts = Options::new(4, true).unwrap();
    let row = format_row(0, b"A\x00B\x7f", &opts);
    assert!(row.ends_with("|A.B.|"));
}

#[test]
fn gutter_can_be_turned_off() {
    let opts = Options::new(4, false).unwrap();
    let row = format_row(0, b"ABCD", &opts);
    assert!(!row.contains('|'));
    assert_eq!(row, "00000000  41 42 43 44 ");
}

#[test]
fn short_rows_are_padded() {
    let opts = Options::new(8, false).unwrap();
    let row = format_row(0, b"AB", &opts);
    assert_eq!(row.len(), 34);
    assert!(row.ends_with(' '));
}

#[test]
fn empty_input_renders_nothing() {
    assert_eq!(dump(&[], &Options::default()), "");
}

#[test]
fn printable_bytes_survive_the_gutter() {
    assert_eq!(ascii_byte(b'~'), '~');
    assert_eq!(ascii_byte(b' '), ' ');
    assert_eq!(ascii_byte(0x1f), '.');
}

#[test]
fn width_parser_reports_bad_numbers() {
    assert_eq!(parse_width("24").unwrap(), 24);
    assert_eq!(
        parse_width("wide").unwrap_err(),
        HexError::InvalidNumber {
            value: "wide".to_string()
        }
    );
}
