use clap::Parser;
use simplelog::{ColorChoice, Config, LevelFilter, TermLogger, TerminalMode};

pub mod itertools;
mod macros;

#[derive(Parser, Debug)]
struct Args {
    /// Use data.txt instead of example.txt
    #[arg(short, long)]
    data: bool,

    /// Enable debug logging
    #[arg(short, long)]
    verbose: bool,
}

/// Parses the command line, sets up logging and picks which puzzle input to use.
///
/// Returns `data` when run with `--data`, `example` otherwise.
#[must_use]
pub fn init(example: &'static str, data: &'static str) -> &'static str {
    let args = Args::parse();

    let level = if args.verbose {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    TermLogger::init(
        level,
        Config::default(),
        TerminalMode::Mixed,
        ColorChoice::Auto,
    )
    .expect("logger should only be initialised once");

    if args.data { data } else { example }
}
