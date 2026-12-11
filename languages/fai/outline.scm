; Zed outline query (outline panel, breadcrumbs, in-file symbol search).

(doc_comment) @annotation

(module_header
  "module" @context
  name: (upper_ident) @name) @item

(nested_module_declaration
  "module" @context
  name: (upper_ident) @name) @item

(type_declaration
  (visibility_modifier)? @context
  (opaque_modifier)? @context
  "type" @context
  name: (upper_ident) @name) @item

(variant_declaration
  name: (upper_ident) @name) @item

(interface_declaration
  (visibility_modifier)? @context
  "interface" @context
  name: (upper_ident) @name) @item

(method_signature
  name: (binding_name) @name) @item

(let_declaration
  (visibility_modifier)? @context
  "let" @context
  name: (binding_name) @name) @item

(foreign_declaration
  "foreign" @context
  name: (binding_name) @name) @item
