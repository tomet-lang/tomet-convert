//! The formats a document can be exported to, read from the names `::export` writes.
//!
//! Moved from `tomet-semantics` (tomet `27f19852`): `tomet` keeps the format names as written,
//! and what a name means is decided here.

/// Supported target format for document exports.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExportType {
    CommonMark,
    Html,
    Typst,
    /// Pandoc's own AST, JSON-encoded -- not a rendering, but the input
    /// `pandoc -f json` takes, and so the route to every format Pandoc
    /// writes.
    Pandoc,
    Custom(String),
}

impl ExportType {
    /// Parse an [`ExportType`] from a format name string (e.g. `"commonmark"`, `"html"`, `"typst"`).
    pub fn parse(s: &str) -> Self {
        let trimmed = s.trim();
        match trimmed.to_lowercase().as_str() {
            "commonmark" | "markdown" | "md" => ExportType::CommonMark,
            "html" | "htm" => ExportType::Html,
            "typst" | "typ" => ExportType::Typst,
            "pandoc" | "json" => ExportType::Pandoc,
            other => ExportType::Custom(other.to_string()),
        }
    }
}

/// The formats `config` declares, each once and in the order written; CommonMark when it declares
/// none.
pub fn declared_types(config: &tomet_semantics::DocumentConfig) -> Vec<ExportType> {
    let mut types: Vec<ExportType> = Vec::new();
    for name in &config.export_type {
        let parsed = ExportType::parse(name);
        if !types.contains(&parsed) {
            types.push(parsed);
        }
    }
    if types.is_empty() {
        types.push(ExportType::CommonMark);
    }
    types
}

/// The path `config` declares for `target`: the one given under a name of that format, else the one
/// path given for every format.
pub fn declared_path<'a>(
    config: &'a tomet_semantics::DocumentConfig,
    target: &ExportType,
) -> Option<&'a str> {
    config
        .export_paths
        .iter()
        .find(|(name, _)| ExportType::parse(name) == *target)
        .map(|(_, path)| path.as_str())
        .or(config.export_path.as_deref())
}
