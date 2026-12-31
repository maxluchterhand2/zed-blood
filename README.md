# Blood for Zed

[Blood](https://blood-lang.org) support for Zed: highlighting, brackets, indentation, outline and the `blood lsp` language server (diagnostics, hover, go to definition, symbols, folding).

This is an unofficial extension. It is not made or supported by Anomaly, the makers of Blood.

Find references and completion need a patched `blood` from the [`lsp-references-completion`](https://github.com/maxluchterhand2/blood/tree/lsp-references-completion) branch, set as `lsp.blood.binary.path`.

## Install

1. Install Blood: see [Get started](https://github.com/anomalyco/blood#get-started).
2. Install Rust through `rustup`. Zed uses it to compile the extension.
3. In Zed, run `zed: install dev extension` and choose this directory.

## Finding `blood`

The extension uses the first of these:

1. `lsp.blood.binary.path` in the Zed settings
2. `blood` on `PATH`
3. `~/.blood/bin/blood`, where the official installer puts it

```json
{ "lsp": { "blood": { "binary": { "path": "/path/to/blood", "arguments": ["lsp"] } } } }
```

## Theme

Run `theme selector: toggle` and choose **Blood**. The colors follow the code samples on blood-lang.org.

## Origin

`languages/blood/` is copied from [`editors/zed`](https://github.com/anomalyco/blood/tree/HEAD/editors/zed) in the Blood repository (MIT, see `LICENSE`), with two changes in `highlights.scm`: `ALL_CAPS` names are constants, and method calls are colored as functions. The grammar is pinned in `extension.toml`; to update it, set `rev` to a newer commit of [`tree-sitter-blood`](https://github.com/anomalyco/tree-sitter-blood) and copy the matching query files.
