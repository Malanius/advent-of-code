use clap::Parser;
use simplelog::{ColorChoice, Config, LevelFilter, TermLogger, TerminalMode};

pub mod itertools;
mod macros;

/// Command line shared by every day: the common flags plus optional day-specific ones.
///
/// `about = None` keeps doc comments (this one, or a flattened day struct's) out of `--help`.
#[derive(Parser, Debug)]
#[command(about = None, long_about = None)]
struct Cli<E: clap::Args> {
    /// Use data.txt instead of example.txt
    #[arg(short, long)]
    data: bool,

    /// Enable debug logging
    #[arg(short, long)]
    verbose: bool,

    #[command(flatten)]
    extra: E,
}

/// Placeholder for days that don't add any arguments of their own.
#[derive(clap::Args, Debug)]
pub struct NoExtraArgs;

/// Parses the command line, sets up logging and picks which puzzle input to use.
///
/// Returns `data` when run with `--data`, `example` otherwise.
#[must_use]
pub fn init(example: &'static str, data: &'static str) -> &'static str {
    init_with::<NoExtraArgs>(example, data).0
}

/// Like [`init`], but also parses the day-specific arguments `E` and returns them.
///
/// ```ignore
/// #[derive(clap::Args)]
/// struct Extra {
///     /// Render the grid after each step
///     #[arg(long)]
///     visualize: bool,
/// }
///
/// let (puzzle_input, extra) = common::init_with::<Extra>(EXAMPLE, DATA);
/// ```
#[must_use]
pub fn init_with<E: clap::Args>(example: &'static str, data: &'static str) -> (&'static str, E) {
    let cli = Cli::<E>::parse();

    let level = if cli.verbose {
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

    let puzzle_input = if cli.data { data } else { example };
    (puzzle_input, cli.extra)
}
