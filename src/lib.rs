//! Hex dump rendering shared by the `hexd` binary and the tests.

use std::fmt;

/// Lowest row width accepted by [`Options::new`].
pub const MIN_WIDTH: usize = 2;
/// Highest row width accepted by [`Options::new`].
pub const MAX_WIDTH: usize = 64;

/// Every way a dump can fail before any bytes are printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// Row width fell outside `MIN_WIDTH..=MAX_WIDTH`.
    InvalidWidth { width: usize },
    /// Row width was odd, which breaks the two digit grouping.
    MisalignedWidth { width: usize },
    /// The command line carried no input path.
    MissingInput,
    /// More than one input path was supplied.
    TooManyInputs,
    /// A flag that needs a value was left bare.
    MissingValue { flag: String },
    /// A flag value did not parse as a number.
    InvalidNumber { value: String },
    /// A flag was not recognised.
    UnknownFlag { flag: String },
    /// The input file could not be opened or read.
    ReadFailed { path: String, detail: String },
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::InvalidWidth { width } => {
                write!(f, "width {width} is out of range ({MIN_WIDTH}..={MAX_WIDTH})")
            }
            HexError::MisalignedWidth { width } => {
                write!(f, "width {width} must be a multiple of 2")
            }
            HexError::MissingInput => write!(f, "no input file given"),
            HexError::TooManyInputs => write!(f, "only one input file is allowed"),
            HexError::MissingValue { flag } => write!(f, "flag {flag} needs a value"),
            HexError::InvalidNumber { value } => write!(f, "{value} is not a number"),
            HexError::UnknownFlag { flag } => write!(f, "unknown flag {flag}"),
            HexError::ReadFailed { path, detail } => {
                write!(f, "could not read {path}: {detail}")
            }
        }
    }
}

impl std::error::Error for HexError {}

/// Options controlling how a dump is rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Bytes shown on each row.
    pub width: usize,
    /// Whether the ASCII gutter is printed.
    pub ascii: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            width: 16,
            ascii: true,
        }
    }
}

impl Options {
    /// Build options, rejecting widths the renderer cannot lay out.
    pub fn new(width: usize, ascii: bool) -> Result<Self, HexError> {
        if !(MIN_WIDTH..=MAX_WIDTH).contains(&width) {
            return Err(HexError::InvalidWidth { width });
        }
        if width % 2 != 0 {
            return Err(HexError::MisalignedWidth { width });
        }
        Ok(Options { width, ascii })
    }
}

/// Parse a width argument, mapping parse failures to [`HexError::InvalidNumber`].
pub fn parse_width(raw: &str) -> Result<usize, HexError> {
    raw.parse::<usize>()
        .map_err(|_| HexError::InvalidNumber {
            value: raw.to_string(),
        })
}

/// Render one byte as a printable ASCII character or a dot.
pub fn ascii_byte(byte: u8) -> char {
    if (0x20..=0x7e).contains(&byte) {
        byte as char
    } else {
        '.'
    }
}

/// Render a single dump row: offset, hex bytes, then the ASCII gutter.
pub fn format_row(offset: usize, chunk: &[u8], opts: &Options) -> String {
    let mut out = format!("{offset:08x}  ");
    for index in 0..opts.width {
        match chunk.get(index) {
            Some(byte) => out.push_str(&format!("{byte:02x} ")),
            None => out.push_str("   "),
        }
        if index % 8 == 7 && index + 1 < opts.width {
            out.push(' ');
        }
    }
    if opts.ascii {
        out.push_str(" |");
        for index in 0..opts.width {
            out.push(chunk.get(index).copied().map(ascii_byte).unwrap_or(' '));
        }
        out.push('|');
    }
    out
}

/// Render the whole buffer as a multi line dump.
pub fn dump(bytes: &[u8], opts: &Options) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let mut lines = Vec::new();
    for (index, chunk) in bytes.chunks(opts.width).enumerate() {
        lines.push(format_row(index * opts.width, chunk, opts));
    }
    lines.join("\n")
}
