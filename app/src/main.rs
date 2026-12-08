//! `tomet-convert`: converts Tomet documents to and from other formats.
//!
//! Without `--to` or `--from`, it writes what each document declares with
//! `::export` (`export`'s). With one of them, it converts on the spot,
//! whatever is declared (`convert`'s).

mod convert;
mod export;
mod export_links;
mod export_type;
mod util;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser};

use convert::{Direction, HtmlOptions, Plan, Source, Target};

#[derive(Parser, Debug)]
#[command(
    name = "tomet-convert",
    version,
    about = "Convert Tomet documents to and from other formats",
    group(ArgGroup::new("direction").args(["to", "from"]))
)]
struct Cli {
    /// A file, a directory, or `-` for standard input (defaults to ".").
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Write this format, whatever the documents declare: md (commonmark),
    /// html, typst or pandoc (Pandoc's JSON AST, which `pandoc -f json`
    /// reads).
    #[arg(long, value_name = "FORMAT")]
    to: Option<String>,

    /// Read this format into Tomet: md (commonmark) or pandoc (Pandoc's JSON
    /// AST, from `pandoc -t json`).
    #[arg(long, value_name = "FORMAT")]
    from: Option<String>,

    /// Write here instead of where the documents declare (or, with --to or
    /// --from, instead of standard output): a file, or a directory.
    #[arg(short, long, value_name = "PATH", conflicts_with = "in_place")]
    out: Option<PathBuf>,

    /// Compare each declared output with what its source renders to now,
    /// without writing anything. Exits 1 if any differ or are missing.
    #[arg(long)]
    check: bool,

    /// With --to or --from: write next to each source, with the new extension.
    #[arg(short, long)]
    in_place: bool,

    /// With --to or --from: convert and check, and write nothing.
    #[arg(long)]
    dry_run: bool,

    /// With --from: delete each source once its result is written, with
    /// --out or --in-place.
    #[arg(long)]
    remove_original: bool,

    /// HTML: number headings by nesting level (1, 1.1, 1.2, 2, ...) and give
    /// them anchors.
    #[arg(long)]
    advanced: bool,

    /// With --to html: the `<html lang="...">` of the page.
    #[arg(long, value_name = "LANG")]
    lang: Option<String>,

    /// With --to html: the rendered body alone, with no `<html>`/`<head>`
    /// around it.
    #[arg(long)]
    body: bool,
}

/// Exit code for a command line that asks for something that cannot be done.
const USAGE: u8 = 2;

fn main() -> ExitCode {
    let cli = Cli::parse();
    // SAFETY: before any other descriptor is opened or any other thread is started.
    if let Err(err) = unsafe { jobserver_pool::init_from_env(None) } {
        eprintln!(
            "warning: no jobserver could be set up, so documents are handled one at a time: {err}"
        );
    }

    let result = if cli.to.is_none() && cli.from.is_none() {
        if let Err(message) = declared_only(&cli) {
            eprintln!("error: {message}");
            return ExitCode::from(USAGE);
        }
        export::export_cmd(&cli.path, cli.out.as_deref(), cli.advanced, cli.check)
    } else {
        let direction = match direction(&cli) {
            Ok(direction) => direction,
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(USAGE);
            }
        };
        let plan = Plan {
            out: cli.out.as_deref(),
            in_place: cli.in_place,
            dry_run: cli.dry_run,
            remove_original: cli.remove_original,
        };
        convert::run(&cli.path, &direction, &plan)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Refuses what only a conversion asked for by name can take, when writing
/// what the documents declare.
fn declared_only(cli: &Cli) -> Result<(), String> {
    let named_only = [
        (cli.in_place, "--in-place"),
        (cli.dry_run, "--dry-run"),
        (cli.remove_original, "--remove-original"),
        (cli.lang.is_some(), "--lang"),
        (cli.body, "--body"),
    ];
    match named_only.iter().find(|(given, _)| *given) {
        Some((_, flag)) => Err(format!(
            "{flag} is for a conversion asked for with --to or --from"
        )),
        None => Ok(()),
    }
}

/// Which way to convert, from `--to` or `--from`, with the options that only
/// one way can take refused on the other.
fn direction(cli: &Cli) -> Result<Direction, String> {
    if cli.check {
        return Err("--check is for the outputs the documents declare: drop --to/--from".into());
    }
    let direction = match (&cli.to, &cli.from) {
        (Some(name), _) => Direction::To(Target::parse(name).ok_or_else(|| {
            format!("unknown format `{name}` for --to: use md, html, typst or pandoc")
        })?),
        (None, Some(name)) => Direction::From(
            Source::parse(name)
                .ok_or_else(|| format!("unknown format `{name}` for --from: use md or pandoc"))?,
        ),
        (None, None) => unreachable!("only called with --to or --from"),
    };

    let html_only = cli.advanced || cli.lang.is_some() || cli.body;
    match direction {
        Direction::To(Target::Html(_)) => {}
        _ if html_only => {
            return Err("--advanced, --lang and --body are for HTML output".to_string());
        }
        _ => {}
    }
    if cli.remove_original && !matches!(direction, Direction::From(_)) {
        return Err(
            "--remove-original is for reading into Tomet: a Tomet source is not thrown away"
                .to_string(),
        );
    }
    Ok(match direction {
        Direction::To(Target::Html(_)) => Direction::To(Target::Html(HtmlOptions {
            advanced: cli.advanced,
            lang: cli.lang.clone(),
            body: cli.body,
        })),
        other => other,
    })
}
