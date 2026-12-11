//! Pure `CodeLabel` builders for Fai completions and workspace/document symbols.
//!
//! `fai lsp` returns:
//! - Completion kinds: `Function`, `Variable` (values), `Constructor`, `Field`, `Module`,
//!   with an eager rendered type signature in `detail` (docs/contracts resolved lazily).
//! - Symbol kinds: `Function`, `Variable` (values), `Module`.

use zed_extension_api::lsp::{Completion, CompletionKind, Symbol, SymbolKind};
use zed_extension_api::{CodeLabel, CodeLabelSpan, Range};

/// Returns `true` when `name` is a bare symbolic operator (e.g. `+`, `|>`, `<>`),
/// which must be parenthesized (`(+)`) to parse as a Fai `binding_name`.
fn is_symbolic_operator(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|c| {
            matches!(
                c,
                '!' | '$'
                    | '%'
                    | '&'
                    | '*'
                    | '+'
                    | '-'
                    | '/'
                    | ':'
                    | '<'
                    | '='
                    | '>'
                    | '?'
                    | '@'
                    | '^'
                    | '|'
                    | '~'
            )
        })
}

/// Formats a binding name so Tree-sitter parses it cleanly in signature/let position.
fn format_binding_name(name: &str) -> (String, usize, usize) {
    if is_symbolic_operator(name) {
        let wrapped = format!("({name})");
        (wrapped, 1, 1 + name.len())
    } else {
        (name.to_string(), 0, name.len())
    }
}

/// Builds a syntax-highlighted completion label for Zed's completion menu.
pub fn completion_label(completion: &Completion) -> Option<CodeLabel> {
    build_completion_label(
        &completion.label,
        completion.kind,
        completion.detail.as_deref(),
    )
}

/// Pure helper for [`completion_label`].
pub fn build_completion_label(
    label: &str,
    kind: Option<CompletionKind>,
    detail: Option<&str>,
) -> Option<CodeLabel> {
    if label.is_empty() {
        return None;
    }

    let detail = detail.map(str::trim).filter(|d| !d.is_empty() && *d != label);

    match kind {
        Some(CompletionKind::Module) => {
            let prefix = "module ";
            let code = format!("{prefix}{label}");
            let start = u32::try_from(prefix.len()).ok()?;
            let end = u32::try_from(code.len()).ok()?;
            Some(CodeLabel {
                spans: vec![CodeLabelSpan::code_range(Range { start, end })],
                filter_range: Range {
                    start: 0,
                    end: u32::try_from(label.len()).ok()?,
                },
                code,
            })
        }
        Some(CompletionKind::Constructor) => {
            // Parse the constructor inside an expression (`let _ = Name`) so it
            // highlights as `@constructor`, and parse its type inside a valid
            // signature (`x : <detail>`) on the next line.
            let expr_prefix = "let _ = ";
            let ctor_start = u32::try_from(expr_prefix.len()).ok()?;
            let ctor_end = u32::try_from(expr_prefix.len() + label.len()).ok()?;
            let filter_end = u32::try_from(label.len()).ok()?;

            if let Some(detail) = detail {
                let sig_prefix = "\nx : ";
                let code = format!("{expr_prefix}{label}{sig_prefix}{detail}");
                let ty_start =
                    u32::try_from(expr_prefix.len() + label.len() + sig_prefix.len()).ok()?;
                let ty_end = u32::try_from(code.len()).ok()?;
                Some(CodeLabel {
                    spans: vec![
                        CodeLabelSpan::code_range(Range {
                            start: ctor_start,
                            end: ctor_end,
                        }),
                        CodeLabelSpan::literal(" : ", Some("punctuation.delimiter".to_string())),
                        CodeLabelSpan::code_range(Range {
                            start: ty_start,
                            end: ty_end,
                        }),
                    ],
                    filter_range: Range {
                        start: 0,
                        end: filter_end,
                    },
                    code,
                })
            } else {
                let code = format!("{expr_prefix}{label}");
                Some(CodeLabel {
                    spans: vec![CodeLabelSpan::code_range(Range {
                        start: ctor_start,
                        end: ctor_end,
                    })],
                    filter_range: Range {
                        start: 0,
                        end: filter_end,
                    },
                    code,
                })
            }
        }
        _ => {
            let detail = detail?;
            let (formatted_name, name_start, name_end) = format_binding_name(label);
            let code = format!("{formatted_name} : {detail}");
            let total = u32::try_from(code.len()).ok()?;
            Some(CodeLabel {
                spans: vec![CodeLabelSpan::code_range(Range {
                    start: 0,
                    end: total,
                })],
                filter_range: Range {
                    start: u32::try_from(name_start).ok()?,
                    end: u32::try_from(name_end).ok()?,
                },
                code,
            })
        }
    }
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

    let (formatted_name, rel_start, rel_end) = if prefix == "let " {
        format_binding_name(name)
    } else {
        (name.to_string(), 0, name.len())
    };

    let code = format!("{prefix}{formatted_name}");
    let end = u32::try_from(code.len()).ok()?;
    let filter_start = u32::try_from(prefix.len() + rel_start).ok()?;
    let filter_end = u32::try_from(prefix.len() + rel_end).ok()?;

    Some(CodeLabel {
        spans: vec![CodeLabelSpan::code_range(Range { start: 0, end })],
        filter_range: Range {
            start: filter_start,
            end: filter_end,
        },
        code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_completion_formats_signature() {
        let label = build_completion_label(
            "map",
            Some(CompletionKind::Function),
            Some("('a -> 'b / 'e) -> List 'a -> List 'b / 'e"),
        )
        .expect("should produce label");
        assert_eq!(label.code, "map : ('a -> 'b / 'e) -> List 'a -> List 'b / 'e");
        assert_eq!((label.filter_range.start, label.filter_range.end), (0, 3));
    }

    #[test]
    fn operator_completion_wraps_binding_name() {
        let label = build_completion_label(
            "|>",
            Some(CompletionKind::Function),
            Some("'a -> ('a -> 'b / 'e) -> 'b / 'e"),
        )
        .expect("should produce label");
        assert_eq!(label.code, "(|>) : 'a -> ('a -> 'b / 'e) -> 'b / 'e");
        assert_eq!((label.filter_range.start, label.filter_range.end), (1, 3));
    }

    #[test]
    fn constructor_completion_separates_ctor_and_type() {
        let label = build_completion_label(
            "Some",
            Some(CompletionKind::Constructor),
            Some("'a -> Option 'a"),
        )
        .expect("should produce label");
        assert_eq!(label.code, "let _ = Some\nx : 'a -> Option 'a");
        assert_eq!(label.spans.len(), 3);
        assert_eq!((label.filter_range.start, label.filter_range.end), (0, 4));
    }

    #[test]
    fn nullary_constructor_and_module_completions_work_without_detail() {
        let ctor = build_completion_label("None", Some(CompletionKind::Constructor), None)
            .expect("should produce constructor label");
        assert_eq!(ctor.code, "let _ = None");
        assert_eq!((ctor.filter_range.start, ctor.filter_range.end), (0, 4));

        let module = build_completion_label("List", Some(CompletionKind::Module), None)
            .expect("should produce module label");
        assert_eq!(module.code, "module List");
        assert_eq!((module.filter_range.start, module.filter_range.end), (0, 4));
    }

    #[test]
    fn value_completion_returns_none_without_useful_detail() {
        assert!(build_completion_label("x", Some(CompletionKind::Variable), None).is_none());
        assert!(build_completion_label("x", Some(CompletionKind::Variable), Some("  ")).is_none());
        assert!(build_completion_label("x", Some(CompletionKind::Variable), Some("x")).is_none());
    }

    #[test]
    fn symbol_label_handles_types_modules_and_operators() {
        let ty = build_symbol_label("Option", SymbolKind::Enum).expect("type label");
        assert_eq!(ty.code, "type Option");
        assert_eq!((ty.filter_range.start, ty.filter_range.end), (5, 11));

        let op = build_symbol_label("<>", SymbolKind::Function).expect("operator label");
        assert_eq!(op.code, "let (<>)");
        assert_eq!((op.filter_range.start, op.filter_range.end), (5, 7));

        let mod_sym = build_symbol_label("Collections", SymbolKind::Module).expect("module label");
        assert_eq!(mod_sym.code, "module Collections");
        assert_eq!(
            (mod_sym.filter_range.start, mod_sym.filter_range.end),
            (7, 18)
        );
    }
}
