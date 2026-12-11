; Zed text objects (`af`/`if`, `ac`/`ic`, `gc`).

(let_declaration
  body: (_) @function.inside) @function.around

(foreign_declaration) @function.around

(method_signature) @function.around

(method_implementation
  body: (_) @function.inside) @function.around

(nested_module_declaration) @class.around

(type_declaration
  definition: (_) @class.inside) @class.around

(interface_declaration) @class.around

(line_comment)+ @comment.around
(doc_comment)+ @comment.around
(block_comment) @comment.around
