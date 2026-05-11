# rlsp-yaml for Zed

YAML language support powered by rlsp-yaml — fast, schema-aware, built in Rust.

## Features

**Core editing:**

- Hover information (schema-aware descriptions and formatted examples)
- Completion (structural + schema-driven with snippet support)
- Document symbols (outline view)
- Folding ranges
- Selection ranges (AST-based expand/shrink)
- On-type formatting (auto-indent after colons and block scalars)
- Rename symbol (anchors/aliases)
- Go-to-definition and find references (anchors/aliases)
- Document links (URL detection + `!include` file paths)
- Code actions (flow/block conversion, tab fix, unused anchor delete, quoted bool, block scalar)
- Code lens (schema title/URL at top of document)
- Semantic highlighting (keys, values, anchors, aliases, tags, comments)
- Full-document and range formatting
- Color picker integration for CSS color values

**Validation:**

- YAML syntax errors
- Duplicate key detection
- Unused anchor warnings
- Flow style warnings
- Key ordering enforcement (opt-in)
- Custom tag validation
- JSON Schema validation (required properties, type checking, enum constraints)

**Schema support:**

- SchemaStore.org integration (auto-detects schemas by filename)
- Kubernetes schema auto-detection
- Schema association via modeline (`# yaml-language-server: $schema=<url>`)
- Schema association via workspace settings (glob-based mapping)
- HTTP schema fetching with caching

## Installation

Install from the Zed extension marketplace: open the command palette (`Cmd+Shift+P` / `Ctrl+Shift+P`), run **zed: extensions**, and search for **rlsp-yaml**.

The extension downloads the `rlsp-yaml` binary automatically on first use — no separate installation required.

## Configuration

Zed users customize the language server via the `lsp` section of `~/.config/zed/settings.json` (global) or `.zed/settings.json` (project):

```json
{
  "lsp": {
    "rlsp-yaml": {
      "initialization_options": {
        "schemaStore": true,
        "kubernetesVersion": "master",
        "keyOrdering": false,
        "formatPrintWidth": 80,
        "formatSingleQuote": false,
        "schemas": {
          "https://json.schemastore.org/github-workflow": ".github/workflows/*.yml"
        }
      }
    }
  }
}
```

The extension supplies sensible defaults for all options — only add entries for settings you want to override.

See [docs/configuration.md](https://github.com/chdalski/rlsp/blob/main/rlsp-yaml/docs/configuration.md) for the full settings reference — modelines, validators, formatting, and schema fetching.
