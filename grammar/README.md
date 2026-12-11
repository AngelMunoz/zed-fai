# Provisional `tree-sitter-fai` Grammar

> [!IMPORTANT]
> **This Tree-sitter grammar is provisional.**
> Fai's hand-written parser (`fai-syntax`) is the single source of truth for the language, and upstream Fai does not yet maintain a `tree-sitter-fai` grammar. This grammar is bundled inside `zed-fai` strictly so Zed can provide syntax highlighting, offside indentation, brackets, outlines, text objects, and runnables today.
>
> Once an official `tree-sitter-fai` grammar lands in Fai itself, `zed-fai` will switch `[grammars.fai]` in `../extension.toml` to pin the upstream repository and retire this copy.

## Design notes

- Mirrors Fai's restricted offside layout rule (`=`, `->`, `then`, `else` open indented blocks; `|`, `else`, `then`, `->`, `::`, `=`, and infix operators act as same-column continuations) via `src/scanner.c`.
- Handles nested `(* ... (* ... *) ... *)` block comments in `src/scanner.c`.
- Disambiguates `'a'` character literals from `'a` type variables via maximal munch, and `///` doc comments (exactly three slashes) from `//` line comments.

## Development

```sh
npm install
npx tree-sitter generate
npx tree-sitter test
```

To check against the real Fai repository corpus (pinning against drift):

```powershell
Get-ChildItem -Recurse E:\fai\samples -Filter *.fai | ForEach-Object {
  npx tree-sitter parse --quiet $_.FullName
}
```
