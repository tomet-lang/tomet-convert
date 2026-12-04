//! What comes back from Pandoc prints as clean text.
//!
//! The Pandoc half of `tomet`'s
//! `the_printer_writes_text_the_formatter_leaves_as_it_is`
//! (`tests/src/roundtrip.rs`): Pandoc's AST has shapes a parser does not give
//! (a list item that is a block element, an empty paragraph), and the printer
//! must still write text that `tomet-formatter` leaves as it is.

use tomet_convert_tests::parseable_corpus;

#[test]
fn the_printer_writes_clean_text_for_a_pandoc_round_trip() {
    for (rel, src) in parseable_corpus() {
        let doc = tomet_ast_parser::parse_document(&src)
            .unwrap_or_else(|e| panic!("{} failed to parse: {e}", rel.display()));
        let back = tomet_convert_pandoc::from_pandoc(&tomet_convert_pandoc::to_pandoc(
            &doc,
            &tomet_convert_tests::carried(&doc),
        ));
        let printed = tomet_printer::document_to_tmt(&back);
        assert_eq!(
            tomet_formatter::format_source(&printed),
            printed,
            "the printer's text for the Pandoc round trip of {} is not clean",
            rel.display()
        );
    }
}
