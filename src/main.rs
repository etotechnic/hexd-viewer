//! Command line front end for the hex dump renderer.

use std::env;
use std::fs;
use std::process::ExitCode;

use hexd::{dump, parse_width, HexError, Options};

const USAGE: &str = "\
hexd - print a hex dump with an ASCII gutter

usage: hexd <file> [--width N] [--no-ascii]
       hexd --help

options:
  --width N    bytes per row, even number from 2 to 64 (default 16)
  --no-ascii   hide the ASCII gutter
  -h, --help   print this text and exit
";

/// What the argument parser decided to do.
enum Command {
    Help,
    Run { path: String, opts: Options },
}

fn parse_args(args: &[String]) -> Result<Command, HexError> {
    let mut path: Option<String> = None;
    let mut width: Option<usize> = None;
    let mut ascii = true;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Ok(Command::Help),
            "--no-ascii" => ascii = false,
            "--width" => {
                index += 1;
                let raw = args.get(index).ok_or(HexError::MissingValue {
                    flag: "--width".to_string(),
                })?;
                width = Some(parse_width(raw)?);
            }
            _ if arg.starts_with("--width=") => {
                width = Some(parse_width(&arg["--width=".len()..])?);
            }
            _ if arg.starts_with('-') && arg.len() > 1 => {
                return Err(HexError::UnknownFlag {
                    flag: arg.to_string(),
                });
            }
            _ => {
                if path.is_some() {
                    return Err(HexError::TooManyInputs);
                }
                path = Some(arg.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or(HexError::MissingInput)?;
    let opts = Options::new(width.unwrap_or(16), ascii)?;
    Ok(Command::Run { path, opts })
}

fn run(args: &[String]) -> Result<(), HexError> {
    match parse_args(args)? {
        Command::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Command::Run { path, opts } => {
            let bytes = fs::read(&path).map_err(|err| HexError::ReadFailed {
                path: path.clone(),
                detail: err.to_string(),
            })?;
            let text = dump(&bytes, &opts);
            if !text.is_empty() {
                println!("{text}");
            }
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("hexd: {err}");
            ExitCode::from(2)
        }
    }
}
