//! Hex dump rendering shared by the `hexd` binary and the tests.

/// Render one byte as a printable ASCII character or a dot.
pub fn ascii_byte(byte: u8) -> char {
    if (0x20..=0x7e).contains(&byte) {
        byte as char
    } else {
        '.'
    }
}
