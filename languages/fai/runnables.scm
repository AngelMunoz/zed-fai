; Gutter run buttons for Fai entry points and contracts.

; Run button on `let main ...`
(
  (let_declaration
    name: (binding_name
      (lower_ident) @run))
  (#eq? @run "main")
  (#set! tag fai-entrypoint)
)

; Test button on `example:` declarations
(
  (example_declaration
    "example" @run)
  (#set! tag fai-test)
)

; Test button on `forall ...:` declarations
(
  (forall_declaration
    "forall" @run)
  (#set! tag fai-test)
)

; Test button on `let tests = ...` named test suite root
(
  (let_declaration
    name: (binding_name
      (lower_ident) @run))
  (#eq? @run "tests")
  (#set! tag fai-test)
)
