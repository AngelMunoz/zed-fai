//! Pure `CodeLabel` builders for Fai completions and workspace/document symbols.
//!
//! `fai lsp` returns completion items with `label`, `kind`, and an eager
//! rendered type signature in `detail` (e.g. `('a -> 'b / 'e) -> List 'a -> List 'b / 'e`),
//! resolving `///` docs and contracts lazily in `completionItem/resolve`.

use zed_extension_api::lsp::{Completion, Symbol, SymbolKind};
use zed_extension_api::{CodeLabel, CodeLabelSpan, Range};

/// Builds a syntax-highlighted completion label (`name : Type`) when `detail`
/// is present and adds information beyond `label`.
pub fn completion_label(completion: &Completion) -> Option<CodeLabel> {
    build_completion_label(&completion.label, completion.detail.as_deref())
}

/// Pure helper for [`completion_label`].
pub fn build_completion_label(label: &str, detail: Option<&str>) -> Option<CodeLabel> {
    if label.is_empty() {
        return None;
    }
    let detail = detail.map(str::trim).filter(|d| !d.is_empty())?;
    if detail == label {
        return None;
    }

    // Wrap as a top-level Fai signature (`label : detail`) so the Tree-sitter
    // grammar highlights both the identifier and its type/effect row cleanly.
    let code = format!("{label} : {detail}");
    let total = u32::try_from(code.len()).ok()?;
    let label_end = u32::try_from(label.len()).ok()?;

    Some(CodeLabel {
        spans: vec![CodeLabelSpan::code_range(Range {
            start: 0,
            end: total,
        })],
        filter_range: Range {
            start: 0,
            end: label_end,
        },
        code,
    })
}

/// Builds a syntax-highlighted symbol label for Zed's symbol search.
pub fn symbol_label(symbol: &Symbol) -> Option<CodeLabel> {
    build_symbol_label(&symbol.name, symbol.kind)
}

/// Pure helper for [`symbol_label`].
pub fn build_symbol_label(name: &str, kind: SymbolKind) -> Option<CodeLabel> {
    if name.is_empty() {
        return None;
    }
    let prefix = match kind {
        SymbolKind::Module | SymbolKind::Namespace => "module ",
        SymbolKind::Interface => "interface ",
        SymbolKind::Enum | SymbolKind::Struct | SymbolKind::Class | SymbolKind::TypeParameter => {
            "type "
        }
        SymbolKind::Function | SymbolKind::Method | SymbolKind::Constant | SymbolKind::Variable => {
            "let "
        }
        _ => return None,
    };

    let code = format!("{prefix}{name}");
    let start = u32::try_from(prefix.len()).ok()?;
    let end = u32::try_from(code.len()).ok()?;

    Some(CodeLabel {
        spans: vec![CodeLabelSpan::code_range(Range { start: 0, end })],
        filter_range: Range { start, end },
        code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_label_formats_signature() {
        let label = build_completion_label("map", Some("('a -> 'b) -> List 'a -> List 'b"))
            .expect("should produce label");
        assert_eq!(label.code, "map : ('a -> 'b) -> List 'a -> List 'b");
        assert_eq!((label.filter_range.start, label.filter_range.end), (0, 3));
    }

    #[test]
    fn completion_label_returns_none_without_detail() {
        assert!(build_completion_label("map", None).is_none());
        assert!(build_completion_label("map", Some("   ")).is_none());
        assert!(build_completion_label("map", Some("map")).is_none());
    }

    #[test]
    fn symbol_label_prefixes_declaration_keyword() {
        let sym = build_symbol_label("Option", SymbolKind::Enum).expect("should produce label");
        assert_eq!(sym.code, "type Option");
        assert_eq!((sym.filter_range.start, sym.filter_range.end), (5, 11));
    }
}
