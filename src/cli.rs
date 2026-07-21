//! Hand written argument parsing for the `hexd` binary.

use std::path::PathBuf;

use crate::DEFAULT_WIDTH;

/// Usage text printed for `-h` and `--help`.
pub const HELP: &str = "\
hexd - hex dump with offsets and an ASCII gutter

usage: hexd <file> [--width N] [--skip N] [--limit N] [--offset-base N]
                  [--no-ascii] [--upper]

  --width N        bytes per row, 1..=64 (default 16)
  --skip N         start N bytes into the file
  --limit N        stop after N bytes
  --offset-base N  first offset printed (default 0)
  --no-ascii       omit the ASCII gutter
  --upper          print hex digits in upper case
  -h, --help       show this text
";

/// Resolved invocation of the viewer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub path: PathBuf,
    pub width: usize,
    pub skip: u64,
    pub limit: Option<u64>,
    pub offset_base: u64,
    pub ascii: bool,
    pub upper: bool,
}

/// Reasons parsing can fail. `HelpRequested` is not an error for the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    HelpRequested,
    MissingFile,
    UnexpectedArgument(String),
    UnknownFlag(String),
    MissingValue(String),
    BadNumber { flag: String, value: String },
}

impl ParseError {
    /// Single line description for stderr.
    pub fn message(&self) -> String {
        match self {
            Self::HelpRequested => "help requested".into(),
            Self::MissingFile => "no input file given".into(),
            Self::UnexpectedArgument(arg) => format!("unexpected argument '{arg}'"),
            Self::UnknownFlag(flag) => format!("unknown flag '{flag}'"),
            Self::MissingValue(flag) => format!("flag '{flag}' needs a value"),
            Self::BadNumber { flag, value } => format!("'{value}' is not a number for {flag}"),
        }
    }
}

/// Parse the argument vector without the program name.
pub fn parse_args(args: &[String]) -> Result<Config, ParseError> {
    let mut path: Option<PathBuf> = None;
    let mut width = DEFAULT_WIDTH;
    let mut skip = 0u64;
    let mut limit: Option<u64> = None;
    let mut offset_base = 0u64;
    let mut ascii = true;
    let mut upper = false;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "-h" || arg == "--help" {
            return Err(ParseError::HelpRequested);
        }
        if let Some(rest) = arg.strip_prefix("--") {
            let (flag, inline) = match rest.split_once('=') {
                Some((flag, value)) => (flag, Some(value.to_string())),
                None => (rest, None),
            };
            match flag {
                "no-ascii" => {
                    flag_only(flag, inline)?;
                    ascii = false;
                }
                "upper" => {
                    flag_only(flag, inline)?;
                    upper = true;
                }
                "width" => {
                    let value = take_value(flag, inline, args, &mut index)?;
                    width = usize::try_from(parse_number(flag, &value)?).map_err(|_| {
                        ParseError::BadNumber {
                            flag: format!("--{flag}"),
                            value: value.clone(),
                        }
                    })?;
                }
                "skip" => {
                    let value = take_value(flag, inline, args, &mut index)?;
                    skip = parse_number(flag, &value)?;
                }
                "limit" => {
                    let value = take_value(flag, inline, args, &mut index)?;
                    limit = Some(parse_number(flag, &value)?);
                }
                "offset-base" => {
                    let value = take_value(flag, inline, args, &mut index)?;
                    offset_base = parse_number(flag, &value)?;
                }
                _ => return Err(ParseError::UnknownFlag(format!("--{flag}"))),
            }
        } else if arg.starts_with('-') && arg != "-" {
            return Err(ParseError::UnknownFlag(arg.to_string()));
        } else if path.is_some() {
            return Err(ParseError::UnexpectedArgument(arg.to_string()));
        } else {
            path = Some(PathBuf::from(arg));
        }
        index += 1;
    }

    let path = path.ok_or(ParseError::MissingFile)?;
    Ok(Config {
        path,
        width,
        skip,
        limit,
        offset_base,
        ascii,
        upper,
    })
}

fn flag_only(flag: &str, inline: Option<String>) -> Result<(), ParseError> {
    match inline {
        Some(value) => Err(ParseError::UnexpectedArgument(format!("--{flag}={value}"))),
        None => Ok(()),
    }
}

fn take_value(
    flag: &str,
    inline: Option<String>,
    args: &[String],
    index: &mut usize,
) -> Result<String, ParseError> {
    if let Some(value) = inline {
        return Ok(value);
    }
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| ParseError::MissingValue(format!("--{flag}")))
}

fn parse_number(flag: &str, value: &str) -> Result<u64, ParseError> {
    value.parse::<u64>().map_err(|_| ParseError::BadNumber {
        flag: format!("--{flag}"),
        value: value.to_string(),
    })
}
