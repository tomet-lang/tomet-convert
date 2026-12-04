//! Markdown read into Tomet, then printed as `.tmt`.
//!
//! Moved from `tomet-printer`'s tests (tomet `27f19852`), which built their
//! documents with the Markdown importer.

use tomet_config::{FieldConfig, FormatConfig, MetaConfig, PrinterConfig};
use tomet_printer::{document_to_tmt, document_to_tmt_with_config};
use tomet_style::ContentLayout;

#[test]
fn test_iso8601_timestamp_rendering_in_meta() {
    let md = "---\nmodified: 2026-06-17T05:52:44\n---\n\n# Document\n";
    let doc = tomet_convert_markdown::from_markdown(md);
    let cfg = PrinterConfig {
        meta: MetaConfig {
            field_layout: Some(tomet_style::GroupLayout::OnePerLine),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed = document_to_tmt_with_config(&doc, &cfg);
    assert!(printed.contains("modified: 2026-06-17T05:52:44"));
    assert!(!printed.contains("modified: \"2026-06-17T05:52:44\""));
}

#[test]
fn test_wikilink_rendering() {
    let md = "Check [[name]] and [[name|display]] here.\n";
    let doc = tomet_convert_markdown::from_markdown(md);
    let printed = document_to_tmt(&doc);
    assert!(printed.contains("@link(target: \"ref:name\")"));
    assert!(printed.contains("@link(target: \"ref:name\")[display]"));
}

#[test]
fn test_rfc3339_and_aliases_always_newline_meta_field_formatting() {
    let md = "---\naliases:\n  - rust\n  - tomet\ncreated: 2026-06-17T05:52:44\nmodified: 2026-06-17T05:52:44\n---\n\n# Document\n";
    let doc = tomet_convert_markdown::from_markdown(md);

    let mut meta_fields = std::collections::BTreeMap::new();
    meta_fields.insert(
        "aliases".to_string(),
        FieldConfig {
            field_type: Some("list".to_string()),
            always_newline: true,
            ..Default::default()
        },
    );
    meta_fields.insert(
        "created".to_string(),
        FieldConfig {
            field_type: Some("datetime".to_string()),
            format: Some("rfc3339".to_string()),
            ..Default::default()
        },
    );
    meta_fields.insert(
        "modified".to_string(),
        FieldConfig {
            field_type: Some("datetime".to_string()),
            format: Some("rfc3339".to_string()),
            ..Default::default()
        },
    );

    let cfg = PrinterConfig {
        meta: MetaConfig {
            field_layout: Some(tomet_style::GroupLayout::OnePerLine),
            fields: meta_fields,
            ..Default::default()
        },
        ..Default::default()
    };

    let printed = document_to_tmt_with_config(&doc, &cfg);
    assert!(printed.contains("created: 2026-06-17T05:52:44Z"));
    assert!(printed.contains("modified: 2026-06-17T05:52:44Z"));
    assert!(printed.contains("aliases:\n    - rust\n    - tomet"));

    let md_empty = "---\naliases: []\nflags: []\n---\n\n# Document\n";
    let doc_empty = tomet_convert_markdown::from_markdown(md_empty);
    let printed_empty = document_to_tmt_with_config(&doc_empty, &cfg);
    // "aliases" has its own `always_newline` field config, which
    // special-cases an empty list to `[]`. "flags" has no field config, so
    // it falls through to the native `(...)` seq spelling.
    assert!(printed_empty.contains("aliases: []"));
    assert!(printed_empty.contains("flags: ()"));
}

#[test]
fn test_rfc3339_with_offset_formatting() {
    let md = "---\ncreated: 2026-06-17T05:52:44\n---\n\n# Document\n";
    let doc = tomet_convert_markdown::from_markdown(md);

    let mut meta_fields = std::collections::BTreeMap::new();
    meta_fields.insert(
        "created".to_string(),
        FieldConfig {
            field_type: Some("datetime".to_string()),
            format: Some("rfc3339".to_string()),
            offset: Some("+09:00".to_string()),
            ..Default::default()
        },
    );

    let cfg = PrinterConfig {
        meta: MetaConfig {
            field_layout: Some(tomet_style::GroupLayout::OnePerLine),
            fields: meta_fields,
            ..Default::default()
        },
        ..Default::default()
    };

    let printed = document_to_tmt_with_config(&doc, &cfg);
    assert!(printed.contains("created: 2026-06-17T05:52:44+09:00"));
}

#[test]
fn a_yaml_null_prints_as_none() {
    // A YAML `title:` is a null: written `title: none`, which the parser reads back. A bare
    // `title:` is "expected a value" to it.
    let md = "---\ntitle:\n---\n\n# Document\n";
    let doc = tomet_convert_markdown::from_markdown(md);
    let cfg = PrinterConfig {
        meta: MetaConfig {
            field_layout: Some(tomet_style::GroupLayout::OnePerLine),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed = document_to_tmt_with_config(&doc, &cfg);
    assert!(printed.contains("title: none\n"));
    assert!(!printed.contains("title: null"));
    assert!(!printed.contains("title: \"\""));
    tomet_ast_parser::parse_document(&printed).expect("what the printer wrote reads back");
}

#[test]
fn test_wikilink_no_space_setting() {
    let md = "Check [[target]] and [[target|display]].\n";
    let doc = tomet_convert_markdown::from_markdown(md);

    let cfg_default = PrinterConfig::default();
    let printed_default = document_to_tmt_with_config(&doc, &cfg_default);
    assert!(printed_default.contains("@link(target: \"ref:target\")"));
    assert!(printed_default.contains("@link(target: \"ref:target\")[display]"));

    let cfg_no_space = PrinterConfig {
        format: FormatConfig {
            link_target_colon: Some(tomet_style::ColonSpacing::Tight),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_no_space = document_to_tmt_with_config(&doc, &cfg_no_space);
    assert!(printed_no_space.contains("@link(target:\"ref:target\")"));
    assert!(printed_no_space.contains("@link(target:\"ref:target\")[display]"));
}

#[test]
fn test_obsidian_callout_blockquote_printing() {
    let md = "> [!info] 2025/04/29 11:09\n> コレさすがに草www\n";
    let doc = tomet_convert_markdown::from_markdown(md);
    let printed = document_to_tmt_with_config(&doc, &PrinterConfig::default());
    assert!(printed.contains("@callout(info, title: \"2025/04/29 11:09\")["));
    assert!(printed.contains("コレさすがに草www"));

    let md_plain = "> Plain quote text\n";
    let doc_plain = tomet_convert_markdown::from_markdown(md_plain);
    let printed_plain = document_to_tmt_with_config(&doc_plain, &PrinterConfig::default());
    assert!(printed_plain.contains("@quote["));
    assert!(printed_plain.contains("Plain quote text"));
    assert!(!printed_plain.contains("@quote("));
}

#[test]
fn test_callout_content_style_formatting() {
    let md = "> [!info] 2025/04/29 11:09\n> コレさすがに草www\n> お前なら[[2025-04-26|どうするんだ]]？\n";
    let doc = tomet_convert_markdown::from_markdown(md);

    // Test "block" style
    let cfg_block = PrinterConfig {
        format: FormatConfig {
            callout_content_style: Some(ContentLayout::Block),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_block = document_to_tmt_with_config(&doc, &cfg_block);
    assert!(printed_block.contains("@callout(info, title: \"2025/04/29 11:09\")\n[ コレさすがに草www\n  お前なら@link(target: \"ref:2025-04-26\")[どうするんだ]？\n]"));

    // Test "box" style
    let cfg_box = PrinterConfig {
        format: FormatConfig {
            callout_content_style: Some(ContentLayout::Box),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_box = document_to_tmt_with_config(&doc, &cfg_box);
    assert!(printed_box.contains("@callout(info, title: \"2025/04/29 11:09\")\n[ コレさすがに草www\n  お前なら@link(target: \"ref:2025-04-26\")[どうするんだ]？ ]"));

    // Test "expanded" style
    let cfg_expanded = PrinterConfig {
        format: FormatConfig {
            callout_content_style: Some(ContentLayout::Expanded),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_expanded = document_to_tmt_with_config(&doc, &cfg_expanded);
    assert!(printed_expanded.contains("@callout(info, title: \"2025/04/29 11:09\")[\n  コレさすがに草www\n  お前なら@link(target: \"ref:2025-04-26\")[どうするんだ]？\n]"));
}

#[test]
fn test_list_multiline_style_formatting() {
    let md = "1. いや、まずこういう話をするときの前提として、\n   Vtuberでくくってるやつがまず、ゴミだ。\n   確実に脳が言っている割合が高い。イメージだけで物事を語る。それってあなたの間奏ですよね。\n";
    let doc = tomet_convert_markdown::from_markdown(md);

    let cfg_box = PrinterConfig {
        format: FormatConfig {
            list_multiline_style_content: Some(ContentLayout::Box),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_box = document_to_tmt_with_config(&doc, &cfg_box);
    assert!(printed_box.contains("-. [ いや、まずこういう話をするときの前提として、\n     Vtuberでくくってるやつがまず、ゴミだ。\n     確実に脳が言っている割合が高い。イメージだけで物事を語る。それってあなたの間奏ですよね。 ]"));

    let cfg_block = PrinterConfig {
        format: FormatConfig {
            list_multiline_style_content: Some(ContentLayout::Block),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_block = document_to_tmt_with_config(&doc, &cfg_block);
    assert!(printed_block.contains("-. [ いや、まずこういう話をするときの前提として、\n     Vtuberでくくってるやつがまず、ゴミだ。\n     確実に脳が言っている割合が高い。イメージだけで物事を語る。それってあなたの間奏ですよね。\n     ]"));
}

#[test]
fn test_single_line_block_style_formatting() {
    let md_callout = "> [!info] Single Line\n> 一行テキスト\n";
    let doc_callout = tomet_convert_markdown::from_markdown(md_callout);
    let cfg = PrinterConfig {
        format: FormatConfig {
            callout_content_style: Some(ContentLayout::Block),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed = document_to_tmt_with_config(&doc_callout, &cfg);
    assert!(printed.contains("@callout(info, title: \"Single Line\")\n[ 一行テキスト ]"));
}

#[test]
fn test_link_no_space_setting() {
    let md = "[Google](https://google.com)\n";
    let doc = tomet_convert_markdown::from_markdown(md);

    let cfg_default = PrinterConfig::default();
    let printed_default = document_to_tmt_with_config(&doc, &cfg_default);
    assert!(printed_default.contains("@link(target: \"https://google.com\")[Google]"));

    let cfg_nospace = PrinterConfig {
        format: FormatConfig {
            link_target_colon: Some(tomet_style::ColonSpacing::Tight),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_nospace = document_to_tmt_with_config(&doc, &cfg_nospace);
    assert!(printed_nospace.contains("@link(target:\"https://google.com\")[Google]"));
}

#[test]
fn test_codeblock_formatting() {
    let md = "```shell\nirm \"https://christitus.com/win\" | iex\n```\n";
    let doc = tomet_convert_markdown::from_markdown(md);
    let printed = document_to_tmt(&doc);
    assert_eq!(
        printed.trim(),
        "```shell\n`` irm \"https://christitus.com/win\" | iex\n```"
    );

    let bare_config = PrinterConfig {
        format: tomet_config::FormatConfig {
            code_fence_lines: Some(tomet_style::FenceLines::Bare),
            ..Default::default()
        },
        ..Default::default()
    };
    let printed_bare = document_to_tmt_with_config(&doc, &bare_config);
    assert_eq!(
        printed_bare.trim(),
        "```shell\nirm \"https://christitus.com/win\" | iex\n```"
    );
}

#[test]
fn inline_raw_with_backtick_falls_back_to_at_raw() {
    let md = "Use `` `code` `` here.\n";
    let doc = tomet_convert_markdown::from_markdown(md);
    let printed = document_to_tmt(&doc);
    assert_eq!(printed.trim(), "Use @raw[\\`code`] here.");
    let reparsed = tomet_ast_parser::parse_document(&printed).expect("reparses cleanly");
    assert_eq!(document_to_tmt(&reparsed), printed);
}
