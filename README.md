# Fai for Zed

Language support for [Fai](https://github.com/fai-lang/fai) in [Zed](https://zed.dev/), backed by `fai lsp` and a bundled Tree-sitter grammar.

> [!NOTE]
> **Provisional Tree-sitter support:** Fai does not yet ship an official Tree-sitter grammar upstream (the compiler's hand-written `fai-syntax` crate is the single source of truth, and VS Code currently uses a TextMate grammar). The grammar in [`grammar/`](grammar/README.md) is **provisional** so Zed can provide syntax highlighting, indentation, brackets, outlines, text objects, and runnables today. Once an official `tree-sitter-fai` lands in Fai itself, `[grammars.fai]` in [`extension.toml`](extension.toml) will switch to pin the upstream grammar directly and `grammar/` can be retired.

## Features

- **Language Server (`fai lsp`):** diagnostics (including save-driven `example` contract checks), hover (types, `///` docs, contracts), go-to-definition (including stdlib sources), completion with lazy docs, signature help, document/workspace symbols, references, rename, quick fixes, inlay hints, semantic tokens, and formatting (document, range, on-type).
- **Syntax & structure (provisional Tree-sitter):** highlighting, nested `(* ... *)` comments, offside indentation, bracket matching (including `[| ... |]`), outlines, Vim text objects, and gutter runnables.
- **Tasks:** built-in Zed task templates for `fai run`, `fai test`, `fai check`, and `fai build`.

## Prerequisites

- The `fai` CLI installed on your `PATH` (or configured via `lsp.fai-lsp.binary.path` / `lsp.fai-lsp.settings.binary_path`).

## Configuration

In Zed's `settings.json` (or `.zed/settings.json`):

```jsonc
{
  "lsp": {
    "fai-lsp": {
      "binary": {
        // Optional: override the `fai` executable path
        "path": "fai",
        // Optional: extra arguments appended after `lsp --project <root>`
        "arguments": []
      },
      "initialization_options": {
        // Evaluate closed `example` contracts on save (default: true)
        "examples": true
      }
    }
  }
}
```

You can also set `binary_path`, `extra_args`, `examples`, `no_local`, `locked`, `offline`, `frozen`, or `no_vendor` under `lsp.fai-lsp.settings` (bootstrap and CLI flag keys are consumed by the extension and never forwarded inside `initialization_options`).

## Local Development

### 1. Extension WASM crate

```sh
cargo test
cargo build --target wasm32-wasip2
```

### 2. Provisional Tree-sitter grammar

```sh
cd grammar
npm install
npx tree-sitter generate
npx tree-sitter test
```

To verify zero `ERROR` nodes against the real Fai corpus (assuming `E:\fai` sits beside this repo):

```powershell
Get-ChildItem -Recurse E:\fai\samples -Filter *.fai | ForEach-Object {
  npx tree-sitter parse --quiet $_.FullName
}
```

### 3. Loading in Zed

`extension.toml` is already pinned to this local checkout (`file:///E:/zed-fai`) for immediate local testing (switch `[grammars.fai].repository` to your remote URL before publishing).

1. In Zed, open the Extensions view and run **Install Dev Extension**, selecting `E:\zed-fai`.
2. Ensure `fai` is on your `PATH` or configure `lsp.fai-lsp.binary.path` in Zed's `settings.json`.
3. If you later edit `grammar/`, commit the grammar changes (including regenerated `grammar/src/parser.c`) and update `[grammars.fai].commit` in `extension.toml`.

## Notes on `fai lsp`

- `fai lsp` is single-root and reads its workspace from `--project <root>` rather than LSP `rootUri`; this extension passes `worktree.root_path()` automatically.
- `fai lsp` reads `initializationOptions.examples` at startup (it does not handle `workspace/didChangeConfiguration`), so restart the language server after changing `examples`.
- `fai lsp` emits `$/fai/projectStatus` for background dependency restoration; Zed ignores custom notifications until `fai lsp` also exposes standard `window/workDoneProgress`.
