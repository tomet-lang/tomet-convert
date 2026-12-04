//! A blueprint's own declarations are not content: no converter writes them.
//!
//! Moved from step 6 of `tomet`'s `test_blueprint_end_to_end_lifecycle`
//! (`tests/src/blueprint.rs`), with the blueprint it read.

const BLUEPRINT: &str = r#"::kind(blueprint)
::blueprint(daily-note){
  description: "Daily Standup & Plan"
}
::var(
  author: (type: string, default: "Anonymous")
  title: (type: string, default: "Daily")
)
::id(<$uuid(default: auto)>)
::meta(
  author: $(var.author)
  title: $(var.title)
  file: $(self::filename)
  created: <$datetime(default: auto)>
)

=[ Goals for $(var.title) ]#(goals)
- ( ) First goal

=[ Review ]#(review)
Reviewed on <$date(default: auto)>.
"#;

#[test]
fn converters_do_not_write_the_blueprint_declaration() {
    let doc = tomet_ast_parser::parse_document(BLUEPRINT).unwrap();
    let bindings = tomet_convert_tests::carried(&doc);

    let html = tomet_convert_html::render_body(&doc, &bindings);
    assert!(!html.contains("blueprint"));
    let md = tomet_convert_markdown::to_markdown(&doc, &bindings);
    assert!(!md.contains("blueprint"));
    let typst = tomet_convert_typst::to_typst(&doc, &bindings);
    assert!(!typst.contains("blueprint"));
}
