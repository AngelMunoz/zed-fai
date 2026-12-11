/**
 * @file Provisional Tree-sitter grammar for Fai.
 *
 * Fai's hand-written parser (`fai-syntax`) is the canonical source of truth.
 * This grammar lives provisionally inside `zed-fai` until an official
 * `tree-sitter-fai` grammar lands in Fai itself.
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

const PREC = {
  // Expressions (lowest to highest)
  MATCH: 1,
  LAMBDA: 1,
  IF: 1,
  INFIX: 3,
  APP: 5,
  PREFIX: 6,
  FIELD: 7,

  // Patterns
  PAT_AS: 1,
  PAT_OR: 2,
  PAT_CONS: 3,
  PAT_CTOR: 4,

  // Types
  TY_ARROW: 1,
  TY_EFFECT: 2,
  TY_TUPLE: 3,
  TY_APP: 4,
};

function sepBy1(sep, rule) {
  return seq(rule, repeat(seq(sep, rule)));
}

function sepBy(sep, rule) {
  return optional(sepBy1(sep, rule));
}

export default grammar({
  name: "fai",

  word: ($) => $.lower_ident,

  extras: ($) => [/[ \t\r\n]/, $.doc_comment, $.line_comment, $.block_comment],

  externals: ($) => [
    $._layout_open,
    $._layout_sep,
    $._layout_close,
    $.block_comment,
    $._string_content,
  ],

  conflicts: ($) => [
    [$.variant_declaration, $.qualified_type_ident],
    [$._atomic_expression, $.record_field_init],
    [$.qualified_type_ident, $._atomic_expression],
  ],

  supertypes: ($) => [$._declaration, $._expression, $._pattern, $._type],

  rules: {
    source_file: ($) =>
      sepBy(
        $._layout_sep,
        choice($.module_header, $.import_declaration, $._declaration),
      ),

    // --- Header & Imports --------------------------------------------------

    module_header: ($) =>
      seq("module", field("name", $.upper_ident)),

    import_declaration: ($) =>
      seq(
        optional(field("visibility", alias("public", $.visibility_modifier))),
        "import",
        field("path", $.import_path),
        optional(seq("as", field("alias", $.upper_ident))),
      ),

    import_path: ($) =>
      seq(
        choice($.lower_ident, $.upper_ident),
        repeat1(seq(".", choice($.upper_ident, $.lower_ident))),
      ),

    // --- Top-level & Nested Declarations -----------------------------------

    _declaration: ($) =>
      choice(
        $.signature_declaration,
        $.let_declaration,
        $.foreign_declaration,
        $.type_declaration,
        $.interface_declaration,
        $.nested_module_declaration,
        $.example_declaration,
        $.forall_declaration,
      ),

    visibility_modifier: (_) => choice("public", "internal"),

    binding_name: ($) => choice($.lower_ident, $.operator_name),

    signature_declaration: ($) =>
      seq(
        optional(field("visibility", $.visibility_modifier)),
        field("name", $.binding_name),
        ":",
        field("type", $._type),
      ),

    let_declaration: ($) =>
      seq(
        optional(field("visibility", $.visibility_modifier)),
        "let",
        field("name", $.binding_name),
        repeat(field("parameter", $._param_pattern)),
        "=",
        field("body", $._body),
      ),

    foreign_declaration: ($) =>
      seq(
        optional(field("visibility", $.visibility_modifier)),
        "foreign",
        field("symbol", $.string_literal),
        field("name", $.binding_name),
        ":",
        field("type", $._type),
      ),

    type_declaration: ($) =>
      seq(
        optional(field("visibility", $.visibility_modifier)),
        optional(field("opaque", alias("opaque", $.opaque_modifier))),
        "type",
        field("name", $.upper_ident),
        repeat(field("type_parameter", $.type_variable)),
        "=",
        field("definition", choice($.union_type_definition, $.alias_type_definition)),
      ),

    union_type_definition: ($) =>
      choice(
        // Leading `|` (single or multiple variants)
        repeat1(seq("|", $.variant_declaration)),
        // Without leading `|` (must have at least two variants to distinguish from alias)
        seq($.variant_declaration, repeat1(seq("|", $.variant_declaration))),
      ),

    variant_declaration: ($) =>
      prec.right(
        seq(
          field("name", $.upper_ident),
          repeat(field("field", $._atomic_type)),
        ),
      ),

    alias_type_definition: ($) => $._type,

    interface_declaration: ($) =>
      seq(
        optional(field("visibility", $.visibility_modifier)),
        "interface",
        field("name", $.upper_ident),
        repeat(field("type_parameter", $.type_variable)),
        "=",
        choice(
          seq(
            $._layout_open,
            sepBy1($._layout_sep, $.method_signature),
            $._layout_close,
          ),
          $.method_signature,
        ),
      ),

    method_signature: ($) =>
      seq(
        field("name", $.binding_name),
        ":",
        field("type", $._type),
      ),

    nested_module_declaration: ($) =>
      seq(
        "module",
        field("name", $.upper_ident),
        "=",
        $._layout_open,
        sepBy1($._layout_sep, $._declaration),
        $._layout_close,
      ),

    example_declaration: ($) =>
      seq("example", ":", field("body", $._body)),

    forall_declaration: ($) =>
      seq(
        "forall",
        repeat1(field("binder", $.lower_ident)),
        ":",
        field("body", $._body),
      ),

    // --- Types & Effect Rows -----------------------------------------------

    _type: ($) =>
      choice(
        $.function_type,
        $.tuple_type,
        $.type_application,
        $._atomic_type,
      ),

    function_type: ($) =>
      prec.right(
        PREC.TY_ARROW,
        seq(
          field("from", choice($.tuple_type, $.type_application, $._atomic_type)),
          "->",
          field("to", $._type),
          optional(field("effect", $.effect_annotation)),
        ),
      ),

    effect_annotation: ($) =>
      prec(
        PREC.TY_EFFECT,
        seq("/", choice($.effect_row, $.type_variable)),
      ),

    tuple_type: ($) =>
      prec.left(
        PREC.TY_TUPLE,
        seq(
          choice($.type_application, $._atomic_type),
          repeat1(seq("*", choice($.type_application, $._atomic_type))),
        ),
      ),

    type_application: ($) =>
      prec.left(
        PREC.TY_APP,
        seq(
          field("function", choice($.type_application, $.qualified_type_ident, $.parenthesized_type)),
          field("argument", $._atomic_type),
        ),
      ),

    _atomic_type: ($) =>
      choice(
        $.type_variable,
        $.qualified_type_ident,
        $.unit_type,
        $.parenthesized_type,
        $.record_type,
        $.effect_row,
      ),

    unit_type: (_) => seq("(", ")"),

    parenthesized_type: ($) => seq("(", $._type, ")"),

    qualified_type_ident: ($) =>
      seq($.upper_ident, repeat(seq(".", $.upper_ident))),

    record_type: ($) =>
      seq(
        "{",
        sepBy1(",", $.record_field_type),
        optional(","),
        optional(seq("|", $.row_tail)),
        "}",
      ),

    record_field_type: ($) =>
      seq(field("name", $.lower_ident), ":", field("type", $._type)),

    effect_row: ($) =>
      choice(
        seq("{", "}"),
        seq(
          "{",
          sepBy1(",", $.qualified_type_ident),
          optional(","),
          optional(seq("|", $.row_tail)),
          "}",
        ),
        seq("{", "|", $.row_tail, "}"),
      ),

    row_tail: ($) => choice($.wildcard_pattern, $.type_variable),

    // --- Patterns ----------------------------------------------------------

    _pattern: ($) =>
      choice(
        $.as_pattern,
        $.or_pattern,
        $.cons_pattern,
        $.constructor_pattern,
        $._atomic_pattern,
      ),

    as_pattern: ($) =>
      prec.left(
        PREC.PAT_AS,
        seq(field("pattern", $._pattern), "as", field("name", $.lower_ident)),
      ),

    or_pattern: ($) =>
      prec.left(
        PREC.PAT_OR,
        seq($._pattern, "|", $._pattern),
      ),

    cons_pattern: ($) =>
      prec.right(
        PREC.PAT_CONS,
        seq(field("head", $._pattern), "::", field("tail", $._pattern)),
      ),

    constructor_pattern: ($) =>
      prec.left(
        PREC.PAT_CTOR,
        seq(
          field("constructor", $.qualified_type_ident),
          repeat1(field("argument", $._atomic_pattern)),
        ),
      ),

    _param_pattern: ($) => $._atomic_pattern,

    _atomic_pattern: ($) =>
      choice(
        $.wildcard_pattern,
        $.boolean_literal,
        $.lower_ident,
        $.qualified_type_ident,
        $.unit_literal,
        $.tuple_pattern,
        $.parenthesized_pattern,
        $.list_pattern,
        $.record_pattern,
        $.signed_number_pattern,
        $.integer_literal,
        $.float_literal,
        $.string_literal,
        $.char_literal,
      ),

    wildcard_pattern: (_) => "_",

    signed_number_pattern: ($) =>
      seq("-", choice($.integer_literal, $.float_literal)),

    parenthesized_pattern: ($) => seq("(", $._pattern, ")"),

    tuple_pattern: ($) =>
      seq("(", $._pattern, repeat1(seq(",", $._pattern)), optional(","), ")"),

    list_pattern: ($) =>
      seq("[", sepBy(",", $._pattern), optional(","), "]"),

    record_pattern: ($) =>
      seq(
        "{",
        sepBy(",", $.record_field_pattern),
        optional(","),
        optional(seq("|", $.wildcard_pattern)),
        "}",
      ),

    record_field_pattern: ($) =>
      seq(
        field("name", $.lower_ident),
        optional(seq("=", field("pattern", $._pattern))),
      ),

    // --- Expressions & Blocks ----------------------------------------------

    _body: ($) => choice($.block_expression, $._expression),

    block_expression: ($) =>
      seq(
        $._layout_open,
        repeat(seq($.local_let_statement, $._layout_sep)),
        $._expression,
        $._layout_close,
      ),

    local_let_statement: ($) =>
      seq(
        "let",
        field("pattern", choice($.operator_name, $._pattern)),
        repeat(field("parameter", $._param_pattern)),
        "=",
        field("value", $._body),
      ),

    _expression: ($) =>
      choice(
        $.if_expression,
        $.lambda_expression,
        $.match_expression,
        $.infix_expression,
        $.application_expression,
        $.prefix_expression,
        $._atomic_expression,
      ),

    if_expression: ($) =>
      prec.right(
        PREC.IF,
        seq(
          "if",
          field("condition", $._expression),
          "then",
          field("consequence", $._body),
          "else",
          field("alternative", $._body),
        ),
      ),

    lambda_expression: ($) =>
      prec.right(
        PREC.LAMBDA,
        seq(
          "fun",
          repeat1(field("parameter", $._param_pattern)),
          "->",
          field("body", $._body),
        ),
      ),

    match_expression: ($) =>
      prec.right(
        PREC.MATCH,
        seq(
          "match",
          field("scrutinee", $._expression),
          "with",
          repeat1($.match_arm),
        ),
      ),

    match_arm: ($) =>
      prec.right(
        seq(
          "|",
          field("pattern", $._pattern),
          "->",
          field("body", $._body),
        ),
      ),

    infix_expression: ($) =>
      prec.left(
        PREC.INFIX,
        seq(
          field("left", $._expression),
          field("operator", $.infix_operator),
          field("right", $._expression),
        ),
      ),

    prefix_expression: ($) =>
      prec(
        PREC.PREFIX,
        seq(
          field("operator", $.prefix_operator),
          field("operand", choice($.prefix_expression, $.application_expression, $._atomic_expression)),
        ),
      ),

    application_expression: ($) =>
      prec.left(
        PREC.APP,
        seq(
          field("function", choice($.application_expression, $._atomic_expression)),
          field("argument", $._atomic_expression),
        ),
      ),

    _atomic_expression: ($) =>
      choice(
        $.field_expression,
        $.boolean_literal,
        $.lower_ident,
        $.upper_ident,
        $.operator_name,
        $.unit_literal,
        $.integer_literal,
        $.float_literal,
        $.string_literal,
        $.char_literal,
        $.parenthesized_expression,
        $.tuple_expression,
        $.list_expression,
        $.array_expression,
        $.record_expression,
        $.record_update_expression,
        $.interface_instance_expression,
      ),

    field_expression: ($) =>
      prec.left(
        PREC.FIELD,
        seq(
          field("base", $._atomic_expression),
          ".",
          field("field", choice($.lower_ident, $.upper_ident)),
        ),
      ),

    parenthesized_expression: ($) => seq("(", $._body, ")"),

    tuple_expression: ($) =>
      seq("(", $._expression, repeat1(seq(",", $._expression)), optional(","), ")"),

    list_expression: ($) =>
      seq("[", sepBy(",", $._expression), optional(","), "]"),

    array_expression: ($) =>
      seq("[|", sepBy(",", $._expression), optional(","), "|]"),

    record_expression: ($) =>
      seq("{", sepBy(",", $.record_field_init), optional(","), "}"),

    record_field_init: ($) =>
      seq(field("name", $.lower_ident), "=", field("value", $._body)),

    record_update_expression: ($) =>
      seq(
        "{",
        field("base", $._expression),
        "with",
        sepBy1(",", $.record_field_init),
        optional(","),
        "}",
      ),

    interface_instance_expression: ($) =>
      seq(
        "{",
        field("interface", $.qualified_type_ident),
        "with",
        sepBy(",", $.method_implementation),
        optional(","),
        "}",
      ),

    method_implementation: ($) =>
      seq(
        field("name", $.binding_name),
        repeat(field("parameter", $._param_pattern)),
        "=",
        field("body", $._body),
      ),

    // --- Operators & Lexical Tokens ----------------------------------------

    infix_operator: ($) => choice($.operator, "=", "::", "*", "/", "-"),

    prefix_operator: ($) => choice($.operator, "-", "*", "/"),

    operator_name: ($) =>
      seq("(", choice($.operator, "=", "::", "*", "/", "-"), ")"),

    unit_literal: (_) => seq("(", ")"),

    boolean_literal: (_) => choice("true", "false"),

    lower_ident: (_) => /[a-z_][A-Za-z0-9_]*/,

    upper_ident: (_) => /[A-Z][A-Za-z0-9_]*/,

    type_variable: (_) => token(seq("'", /[A-Za-z_][A-Za-z0-9_]*/)),

    integer_literal: (_) =>
      token(
        choice(
          /0[xX][0-9A-Fa-f][0-9A-Fa-f_]*/,
          /0[oO][0-7][0-7_]*/,
          /0[bB][01][01_]*/,
          /[0-9][0-9_]*/,
        ),
      ),

    float_literal: (_) =>
      token(
        choice(
          /[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)?/,
          /[0-9][0-9_]*[eE][+-]?[0-9][0-9_]*/,
        ),
      ),

    string_literal: ($) =>
      seq(
        '"',
        repeat(choice($.escape_sequence, $._string_content)),
        token.immediate('"'),
      ),

    escape_sequence: (_) =>
      token.immediate(seq("\\", choice(seq("u{", /[0-9A-Fa-f]+/, "}"), /[ntr0\\"']/))),

    char_literal: (_) =>
      token(
        seq(
          "'",
          choice(
            seq("\\", choice(seq("u{", /[0-9A-Fa-f]+/, "}"), /[ntr0\\"']/)),
            /[^'\\\r\n]/,
          ),
          "'",
        ),
      ),

    operator: (_) => token(/[!$%&*+\-/:<=>?@^|~]+/),

    doc_comment: (_) => token(seq("///", optional(seq(/[^/\r\n]/, /[^\r\n]*/)))),

    line_comment: (_) =>
      token(
        choice(
          seq("////", /[^\r\n]*/),
          seq("//", optional(seq(/[^/\r\n]/, /[^\r\n]*/))),
        ),
      ),
  },
});
