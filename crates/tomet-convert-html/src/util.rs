//! Attribute, value and escaping helpers shared by the renderers.

use tomet_ast::{Bindings, Block, Id, Inline, Tuple};
use tomet_semantics::{EXACT_DATA_KEY, flatten_data, is_attribute_key};
use tomet_tree::ValueExt;

/// Flattens inline content to plain text -- used for the `alt` attribute,
/// which can't itself carry markup.
#[deny(clippy::wildcard_enum_match_arm)]
pub(crate) fn inlines_to_plain(inlines: &[Inline]) -> String {
    let mut s = String::new();
    for (idx, inline) in inlines.iter().enumerate() {
        match inline {
            Inline::Text(t) => s.push_str(&t.value),
            Inline::Raw(t) => s.push_str(&t.value),
            Inline::SoftBreak(_) => {
                let before = s.chars().last();
                let after = inlines.get(idx + 1).and_then(Inline::first_char);
                s.push_str(tomet_ast::softbreak_join(before, after));
            }
            Inline::LineBreak(_) => s.push(' '),
            Inline::Element(el) => {
                if let Some(content) = &el.content {
                    s.push_str(&blocks_to_plain(content));
                }
            }
            Inline::Expr(_) => {}
            Inline::Hole(hole) => s.push_str(&tomet_printer::hole_to_tm(hole)),
            Inline::TypeSlot(seat) => s.push_str(&seat.to_string()),
        }
    }
    s
}

/// [`inlines_to_plain`] over `Element.content`'s `Vec<Block>` shape.
#[deny(clippy::wildcard_enum_match_arm)]
pub(crate) fn blocks_to_plain(blocks: &[Block]) -> String {
    let mut s = String::new();
    for block in blocks {
        match block {
            Block::Paragraph(p) => s.push_str(&inlines_to_plain(&p.content)),
            Block::Element(el) => {
                if let Some(content) = &el.content {
                    s.push_str(&blocks_to_plain(content));
                }
            }
            Block::Section(sec) => {
                s.push_str(&inlines_to_plain(&sec.title));
                s.push_str(&blocks_to_plain(&sec.blocks));
            }
            Block::List(list) => {
                for item in &list.items {
                    s.push_str(&blocks_to_plain(&item.content));
                }
            }
            Block::Expr(_) => {}
            Block::Hole(hole) => s.push_str(&tomet_printer::hole_to_tm(hole)),
            Block::TypeSlot(seat) => s.push_str(&seat.to_string()),
        }
    }
    s
}

/// The `cssclass` and the `data-*` pairs of a `{value}` group.
pub(crate) fn split_attrs(meta: Option<&Bindings>) -> (Option<String>, Vec<(String, String)>) {
    let mut class = None;
    let mut data = Vec::new();
    if let Some(bindings) = meta {
        for (k, v) in bindings.named_values() {
            match k {
                "cssclass" => class = Some(v.plain_text()),
                _ => data.push((k.to_string(), v.plain_text())),
            }
        }
    }
    (class, data)
}

/// The HTML `id` attribute sourced from an element/section/list-item's
/// own `#(id)`, not from any attribute key -- a literal `id:` key in
/// `(args)`/`{value}` is ordinary data, not this.
pub(crate) fn id_attr(id: Option<&Id>) -> Option<String> {
    id.map(|id| id.0.clone())
}

pub(crate) fn push_named_attrs(
    out: &mut String,
    id: &Option<String>,
    class: &Option<String>,
    data: &[(String, String)],
) {
    if let Some(id) = id {
        out.push_str(&format!(" id=\"{}\"", escape_attr(id)));
    }
    if let Some(class) = class {
        out.push_str(&format!(" class=\"{}\"", escape_attr(class)));
    }
    for (k, v) in data {
        push_data_attr(out, k, v);
    }
}

/// Appends ` data-{key}="{value}"`, or nothing when `key` cannot be part of an
/// attribute name (see [`tomet_semantics::is_attribute_key`]): a key such as
/// `"a onclick=x"` would otherwise add attributes of its own. `flatten_data`
/// keeps such a key in the exact copy; the paths that do not go through it
/// drop it.
pub(crate) fn push_data_attr(out: &mut String, key: &str, value: &str) {
    if is_attribute_key(key) {
        out.push_str(&format!(" data-{key}=\"{}\"", escape_attr(value)));
    }
}

/// Writes an element's `(args)` and `{value}` as `data-*` attributes.
///
/// Follows the shared projection rule (`tomet_semantics::flatten`): a
/// scalar or a sequence of scalars gets its own readable attribute, and
/// when that projection would lose something -- a nested map -- both
/// groups are added once as JSON under `data-tomet-data`.
///
/// `{}` is always data, and this is where data goes in HTML -- the same
/// shelf `(args)` uses, invisible to the reader. Its pairs are not dropped
/// in silence: `plain_text` answers `""` for every map, so a `tm-value`
/// span built from the group would never be written.
///
/// A key `(args)` already spent is skipped rather than written twice,
/// which would be invalid HTML. `(args)` wins because it is the group the
/// reader wrote closer to the name. A key in `skip` is not written.
pub(crate) fn push_data_attrs(
    out: &mut String,
    args: Option<&Tuple>,
    meta: Option<&Bindings>,
    skip: &[&str],
) {
    if args.is_none() && meta.is_none() {
        return;
    }
    let data = flatten_data(args, meta);

    let mut written: Vec<&str> = Vec::new();
    for (k, v) in &data.pairs {
        if skip.contains(&k.as_str()) || written.contains(&k.as_str()) {
            continue;
        }
        written.push(k);
        push_data_attr(out, k, v);
    }
    if !skip.contains(&"target") {
        if let Some(text) = data.positional.as_ref().filter(|t| !t.is_empty()) {
            out.push_str(&format!(" data-value=\"{}\"", escape_attr(text)));
        }
    }

    if let Some(exact) = data.exact {
        out.push_str(&format!(
            " data-{}=\"{}\"",
            EXACT_DATA_KEY,
            escape_attr(&exact)
        ));
    }
}

pub(crate) fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    out
}

pub(crate) fn escape_attr(s: &str) -> String {
    escape_html(s).replace('"', "&quot;")
}
