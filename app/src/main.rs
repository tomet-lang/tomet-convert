//! `tomet-convert`: converts Tomet documents to and from other formats.
//!
//! Which way a conversion goes is named with `--to` / `--from`, or read from
//! the file extensions when they name it: a `.md` or `.json` input is read
//! into Tomet, and a Tomet input is written as the format `--out`'s extension
//! names. How the input is read and where the result goes is `convert`'s.

mod convert;
mod util;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;

use convert::{Direction, HtmlOptions, Plan, Source, Target};

#[derive(Parser, Debug)]
#[command(
    name = "tomet-convert",
    version,
    about = "Convert Tomet documents to and from other formats"
)]
struct Cli {
    /// A file, a directory, or `-` for standard input.
    path: PathBuf,

    /// Write this format: md (markdown, commonmark), html, typst (typ) or
    /// pandoc (json, Pandoc's JSON AST, which `pandoc -f json` reads).
    #[arg(long, value_name = "FORMAT", conflicts_with = "from")]
    to: Option<String>,

    /// Read this format into Tomet: md (markdown, commonmark) or pandoc
    /// (json, from `pandoc -t json`).
    #[arg(long, value_name = "FORMAT")]
    from: Option<String>,

    /// Write here instead of standard output: a file, or a directory (a file
    /// keeps its name there; a directory keeps its structure there).
    #[arg(short, long, value_name = "PATH", conflicts_with = "in_place")]
    out: Option<PathBuf>,

    /// Write next to each source, with the new extension.
    #[arg(short, long)]
    in_place: bool,

    /// Convert and check, and write nothing.
    #[arg(long)]
    dry_run: bool,

    /// Delete each source once its result is written. Only when reading into
    /// Tomet, and only with --out or --in-place.
    #[arg(long)]
    remove_original: bool,

    /// HTML: number headings by nesting level (1, 1.1, 1.2, 2, ...) and give
    /// them anchors.
    #[arg(long)]
    advanced: bool,

    /// HTML: the `<html lang="...">` of the page.
    #[arg(long, value_name = "LANG")]
    lang: Option<String>,

    /// HTML: the rendered body alone, with no `<html>`/`<head>` around it.
    #[arg(long)]
    body: bool,
}

/// Exit code for a command line that asks for something that cannot be done.
const USAGE: u8 = 2;

fn main() -> ExitCode {
    let cli = Cli::parse();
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
    match convert::run(&cli.path, &direction, &plan) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Which way to convert, from the flags or else the extensions, with the
/// options that only one way can take refused on the other.
fn direction(cli: &Cli) -> Result<Direction, String> {
    let direction = if let Some(name) = &cli.to {
        Direction::To(Target::parse(name).ok_or_else(|| {
            format!("unknown format `{name}` for --to: use md, html, typst or pandoc")
        })?)
    } else if let Some(name) = &cli.from {
        Direction::From(
            Source::parse(name)
                .ok_or_else(|| format!("unknown format `{name}` for --from: use md or pandoc"))?,
        )
    } else {
        inferred(cli).ok_or(
            "name the format with --to <FORMAT> or --from <FORMAT>, \
             or give a file whose extension names it",
        )?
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

/// The direction the extensions name: a Markdown or Pandoc JSON file is read
/// into Tomet; a Tomet file is written as the format of the `--out` file.
fn inferred(cli: &Cli) -> Option<Direction> {
    if !util::is_stdin(&cli.path) && cli.path.is_file() {
        if let Some(source) = extension(&cli.path).and_then(Source::from_extension) {
            return Some(Direction::From(source));
        }
    }
    let out = cli.out.as_deref().filter(|out| !out.is_dir())?;
    extension(out)
        .and_then(Target::from_extension)
        .map(Direction::To)
}

fn extension(path: &Path) -> Option<&str> {
    path.extension().and_then(|ext| ext.to_str())
}
