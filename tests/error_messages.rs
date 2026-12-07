use hexd::HexError;

#[test]
fn width_errors_have_readable_messages() {
    assert_eq!(
        HexError::InvalidWidth { width: 65 }.to_string(),
        "width 65 is out of range (2..=64)"
    );
    assert_eq!(
        HexError::MisalignedWidth { width: 15 }.to_string(),
        "width 15 must be a multiple of 2"
    );
}

#[test]
fn argument_errors_name_the_flag() {
    assert_eq!(HexError::MissingInput.to_string(), "no input file given");
    assert_eq!(
        HexError::TooManyInputs.to_string(),
        "only one input file is allowed"
    );
    assert_eq!(
        HexError::UnknownFlag {
            flag: "--bogus".to_string()
        }
        .to_string(),
        "unknown flag --bogus"
    );
    assert_eq!(
        HexError::MissingValue {
            flag: "--width".to_string()
        }
        .to_string(),
        "flag --width needs a value"
    );
}

#[test]
fn read_errors_name_the_path() {
    let err = HexError::ReadFailed {
        path: "a.bin".to_string(),
        detail: "not found".to_string(),
    };
    assert_eq!(err.to_string(), "could not read a.bin: not found");
}
