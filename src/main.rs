//! `hexd` command line entry point.

use std::env;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::process::ExitCode;

use hexd::cli::{parse_args, Config, ParseError, HELP};
use hexd::{dump, DumpOptions};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let config = match parse_args(&args) {
        Ok(config) => config,
        Err(ParseError::HelpRequested) => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprintln!("hexd: {}", err.message());
            eprintln!("try 'hexd --help' for usage");
            return ExitCode::from(2);
        }
    };

    let options = DumpOptions {
        width: config.width,
        offset_base: config.offset_base,
        ascii: config.ascii,
        upper: config.upper,
    };
    if let Err(message) = options.validate() {
        eprintln!("hexd: {message}");
        return ExitCode::from(2);
    }

    match run(&config, &options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("hexd: {}: {err}", config.path.display());
            ExitCode::from(1)
        }
    }
}

fn run(config: &Config, options: &DumpOptions) -> io::Result<()> {
    let mut file = File::open(&config.path)?;
    if config.skip > 0 {
        file.seek(SeekFrom::Start(config.skip))?;
    }
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let mut reader = LimitedReader::new(BufReader::new(file), config.limit);
    dump(&mut reader, &mut writer, options)?;
    writer.flush()
}

/// Reader adapter that stops after an optional byte budget.
struct LimitedReader<R> {
    inner: R,
    remaining: Option<u64>,
}

impl<R: Read> LimitedReader<R> {
    fn new(inner: R, limit: Option<u64>) -> Self {
        Self {
            inner,
            remaining: limit,
        }
    }
}

impl<R: Read> Read for LimitedReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let cap = match self.remaining {
            Some(0) => return Ok(0),
            Some(left) => buffer.len().min(left.min(usize::MAX as u64) as usize),
            None => buffer.len(),
        };
        let count = self.inner.read(&mut buffer[..cap])?;
        if let Some(left) = self.remaining.as_mut() {
            *left -= count as u64;
        }
        Ok(count)
    }
}
