; Provisional Tree-sitter highlights for Fai (Zed capture names).

; --- Comments ---
(doc_comment) @comment.doc
(line_comment) @comment
(block_comment) @comment

; --- Literals ---
(string_literal) @string
(escape_sequence) @string.escape
(char_literal) @string.special
(integer_literal) @number
(float_literal) @number.float
(boolean_literal) @boolean
(unit_literal) @constant.builtin
(unit_type) @type.builtin

; --- Keywords & Modifiers ---
[
  "module"
  "let"
  "fun"
  "type"
  "interface"
  "foreign"
  "as"
  "example"
  "forall"
] @keyword

"import" @keyword.control.import

[
  "if"
  "then"
  "else"
  "match"
  "with"
] @keyword.control

(visibility_modifier) @keyword.storage.modifier
(opaque_modifier) @keyword.storage.modifier

; --- Declarations ---
(module_header
  name: (upper_ident) @module)

(nested_module_declaration
  name: (upper_ident) @module)

(import_declaration
  path: (import_path) @module)

(import_declaration
  alias: (upper_ident) @module)

(signature_declaration
  name: (binding_name (lower_ident) @function))

(let_declaration
  name: (binding_name (lower_ident) @function))

(foreign_declaration
  name: (binding_name (lower_ident) @function))

(type_declaration
  name: (upper_ident) @type.definition)

(variant_declaration
  name: (upper_ident) @constructor)

(interface_declaration
  name: (upper_ident) @type.interface)

(method_signature
  name: (binding_name (lower_ident) @function.method))

(method_implementation
  name: (binding_name (lower_ident) @function.method))

; --- Types & Effects ---
(type_variable) @type.parameter
(qualified_type_ident (upper_ident) @type)
(effect_row (qualified_type_ident (upper_ident) @type.interface))
(interface_instance_expression
  interface: (qualified_type_ident (upper_ident) @type.interface))

(record_field_type
  name: (lower_ident) @property)

; --- Records & Fields ---
(record_field_init
  name: (lower_ident) @property)

(record_field_pattern
  name: (lower_ident) @property)

(field_expression
  field: (lower_ident) @property)

(field_expression
  base: (upper_ident) @module)

; --- Patterns & Constructors ---
(wildcard_pattern) @variable.special
(constructor_pattern
  constructor: (qualified_type_ident (upper_ident) @constructor))

(upper_ident) @constructor
(lower_ident) @variable

; --- Operators & Punctuation ---
[
  "->"
  "::"
  "="
  "|"
  "*"
  "/"
  "-"
] @operator

(operator) @operator
(infix_operator) @operator
(prefix_operator) @operator

(effect_annotation "/" @punctuation.special)

[
  ":"
  ","
  "."
] @punctuation.delimiter

[
  "("
  ")"
  "["
  "]"
  "[|"
  "|]"
  "{"
  "}"
] @punctuation.bracket
