<!-- Generated from tmtroot/readme.tmt. Edit that, then `tomet export .`. -->

# Tomet Convert

Converts Tomet (`.tmt`) documents to and from other formats: CommonMark, HTML, Typst and Pandoc's JSON AST (the bridge to every format Pandoc reads or writes).

`tomet` is the language: its syntax, what a document means, and the vault. `tomet-convert` is everything that knows another format. The split is written down in `tmtroot/docs/design.tmt`.

## Usage

```bash
tomet-convert doc.tmt --to md               # CommonMark on standard output
tomet-convert doc.tmt -o doc.html           # the format is the one --out's extension names
tomet-convert notes.md -o notes.tmt         # a .md or .json input is read into Tomet
tomet-convert docs/ --to html --out site/   # a directory, with its structure kept
pandoc -t json report.docx | tomet-convert - --from pandoc
tomet-convert doc.tmt --to pandoc | pandoc -f json -o doc.docx
```

The input is a file, a directory, or `-` for standard input. The result goes to standard output, to `--out` (a file, or a directory), or next to each source with the new extension (`--in-place`). `--dry-run` converts and writes nothing. What goes to standard output is exactly what a file would hold.

Formats: `md` (also `markdown`, `commonmark`), `html`, `typst` (`typ`), `pandoc` (`json`). Without `--to` or `--from`, a `.md` or `.json` input is read into Tomet, and a Tomet input is written as the format of the `--out` file's extension.

HTML takes `--advanced` (numbered headings with anchors), `--lang` and `--body` (the body alone, without the page around it). Reading into Tomet takes `--remove-original`, with `--out` or `--in-place`.

Exit codes: `0` when it did what was asked, `1` when it could not (a file that does not parse, one that could not be written), `2` for a command line that asks for something that cannot be done.

## Workspace Layout

- `app` (`tomet-convert`) -- The command. Layer 2.
- `crates/tomet-convert-markdown` (`tomet-convert-markdown`) -- CommonMark to and from Tomet. Layer 1.
- `crates/tomet-convert-pandoc` (`tomet-convert-pandoc`) -- Pandoc's JSON AST to and from Tomet. Layer 1.
- `crates/tomet-convert-html` (`tomet-convert-html`) -- Tomet to HTML. Layer 0.
- `crates/tomet-convert-typst` (`tomet-convert-typst`) -- Tomet to Typst markup. Layer 0.

## Building and Testing

```bash
just build
just test
just clippy
just docs-check
```

