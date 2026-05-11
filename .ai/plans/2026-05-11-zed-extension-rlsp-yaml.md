**Repository:** root
**Status:** Completed (2026-05-11)
**Created:** 2026-05-11

# Zed Extension for rlsp-yaml

## Goal

Add a Zed editor extension at `rlsp-yaml/integrations/zed/` that wires rlsp-yaml as a
language server for YAML files in Zed. The extension downloads the matching rlsp-yaml
binary from GitHub Releases automatically, so users do not need to install it separately.
This gives Zed users first-class rlsp-yaml support, mirroring the existing VS Code
integration.

## Context

- **VS Code integration** lives at `rlsp-yaml/integrations/vscode/` (TypeScript, uses
  `vscode-languageclient`). The Zed integration is structurally parallel but implemented
  in Rust using the `zed_extension_api` crate.
- **Zed extensions are Rust cdylib crates** compiled to WASM (`wasm32-wasip2`). They
  must NOT be added to the root Cargo workspace — the workspace targets native binaries
  with workspace-wide lints that are incompatible with a WASM cdylib.
- **Release artifact naming** (from `.github/workflows/release-plz.yml`):
  - Linux/macOS: `rlsp-yaml-{target}.tar.gz`
  - Windows: `rlsp-yaml-{target}.zip`
  - GitHub Release tag format: `rlsp-yaml-v{version}` (e.g. `rlsp-yaml-v0.11.0`)
  - Targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
    `riscv64gc-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`,
    `x86_64-pc-windows-msvc`
- **LSP initialization options** should default to the same values as the VS Code
  extension (`config.ts`): `customTags: []`, `keyOrdering: false`,
  `kubernetesVersion: "master"`, `schemaStore: true`, `formatValidation: true`,
  `formatPrintWidth: 80`, `formatSingleQuote: false`, `formatPreserveQuotes: false`,
  `formatBracketSpacing: true`, `httpProxy: ""`, `colorDecorators: true`,
  `schemas: {}`, `yamlVersion: "1.2"`, `validate: true`, `flowStyle: "warning"`,
  `formatEnforceBlockStyle: false`, `duplicateKeys: "error"`,
  `formatRemoveDuplicateKeys: false`, `formatIndentSequences: true`.
- **Zed already has built-in YAML language support** (syntax highlighting, grammar).
  The extension only adds the language server; no custom grammar or tree-sitter queries
  are needed.
- **YAML language name in Zed** is `"YAML"` (uppercase).
- `zed_extension_api` version: `0.7.0` (latest as of 2026-05-11).
- `extension.toml` `id` field must be lowercase-hyphenated.
- Reference: `zed_lsp.md` in repo root (Zed language extension docs).
- Reference: Zed extension API docs at `https://docs.rs/zed_extension_api`.

## Non-Goals

- Custom tree-sitter grammar for YAML (already provided by Zed).
- Publishing to the Zed extension registry (requires PR to `zed-industries/extensions`;
  manual step after this plan, not automated here).
- Zed extension settings UI (Zed users configure LSP settings in their `settings.json`
  under `lsp`; the extension only supplies defaults via `language_server_initialization_options`).

## Steps

- [x] Clarify requirements with user
- [x] Read VS Code extension structure and release CI
- [x] Implement Zed extension crate (Task 1)
- [x] Write documentation (Task 2)
- [x] Add CI workflow (Task 3)

## Tasks

### Task 1: Zed extension crate

Create the extension crate at `rlsp-yaml/integrations/zed/` that implements the Zed
Extension trait. This is a standalone Rust project (not in the root workspace) that
compiles to a WASM cdylib.

**Files to create:**

- `rlsp-yaml/integrations/zed/Cargo.toml` — cdylib crate, `zed_extension_api = "0.7"`
  and `serde_json = "1"` dependencies; standalone (no `workspace = true` fields).
- `rlsp-yaml/integrations/zed/extension.toml` — extension metadata with
  `[language_servers.rlsp-yaml]` pointing at `languages = ["YAML"]`; no grammar
  section (YAML grammar is built in to Zed).
- `rlsp-yaml/integrations/zed/src/lib.rs` — implements `zed::Extension`:
  - `language_server_command`: checks `worktree.which("rlsp-yaml")` first; if not
    found, downloads the matching release artifact from GitHub Releases using
    `zed::latest_github_release` + `zed::download_file` + `zed::make_file_executable`;
    maps `zed::current_platform()` `(Os, Architecture)` to the Rust target triple used
    in release artifact filenames.
  - `language_server_initialization_options`: returns the default settings JSON
    matching the VS Code extension defaults listed in Context above.

**Acceptance criteria:**

- `cargo check --target wasm32-wasip2` from `rlsp-yaml/integrations/zed/` exits 0
  with zero warnings or errors.
- All six target triples from the release CI are handled (error with a clear message for
  unsupported platform/arch combinations).
- Initialization options JSON contains all 19 keys listed in Context, with correct
  default values matching `config.ts`.

**Commit:** 55ef0af65ae8a8497f8b2d8994ea46349ac803f0

### Task 2: Documentation

Update documentation to reflect the new Zed integration.

**Files to create/modify:**

- `rlsp-yaml/integrations/zed/README.md` — self-contained user guide: what the extension
  does, how to install from the Zed extension marketplace, how to configure (link to
  `docs/configuration.md`), note that the binary is downloaded automatically.
- `rlsp-yaml/README.md` — add a "Zed" subsection under "Editor Setup" parallel to the
  existing VS Code subsection; mention the extension at `integrations/zed/`.
- `rlsp-yaml/docs/feature-log.md` — add a Tier 1 entry for Zed editor support.
- `CLAUDE.md` (root) — add row for `rlsp-yaml/integrations/zed/` in the Components
  table.

**Acceptance criteria:**

- `rlsp-yaml/integrations/zed/README.md` exists and describes installation and
  configuration.
- `rlsp-yaml/README.md` Zed section is present, parallel in structure to the VS Code
  section.
- `feature-log.md` has a new entry for Zed integration.
- `CLAUDE.md` Components table includes the `rlsp-yaml/integrations/zed/` row.

**Commit:** 2d631d84d601c500a2ffaadc2ef16056ada27d7a

### Task 3: CI workflow

Add a GitHub Actions workflow that verifies the Zed extension compiles.

**File to create:**

- `.github/workflows/zed-extension.yml` — triggers on push to `main` when
  `rlsp-yaml/integrations/zed/**` changes, and on `workflow_dispatch`. Single job:
  install `wasm32-wasip2` target, run `cargo check --target wasm32-wasip2` from
  `rlsp-yaml/integrations/zed/`, run `cargo clippy --target wasm32-wasip2 -- -D warnings`.
  Use explicit `permissions: contents: read`. Follow the action version conventions in
  `rules/github-workflows.md` (latest stable versions, explicit permissions).

**Acceptance criteria:**

- Workflow file is valid YAML and passes `actionlint`.
- Workflow triggers on the correct path filter and on `workflow_dispatch`.
- All jobs have explicit `permissions:` blocks.
- Action versions are consistent with the other workflows in `.github/workflows/`.

**Commit:** ea1a124beac3acd683c257947f41577d9116215f

## Decisions

- **Standalone Cargo project, not workspace member:** Zed extensions compile to
  `wasm32-wasip2` (cdylib). Adding them to the root workspace would apply workspace
  lints to a WASM target and complicate `cargo check` for the main crates. The VS Code
  integration is also not a workspace member (it's TypeScript). Consistency and
  isolation both favor standalone.
- **GitHub Releases binary download (not PATH-only):** User confirmed this preference.
  Mirrors how most Zed LSP extensions work and avoids requiring users to install the
  binary separately.
- **No publishing automation in this plan:** Publishing to the Zed extension registry
  requires a PR to `zed-industries/extensions`. That's a one-time manual step separate
  from this implementation plan.
- **Initialization options as defaults only:** Zed users customize LSP settings via
  `settings.json` `lsp` section. The extension provides defaults; it does not read
  from a Zed-specific settings API (no equivalent to VS Code's `workspace.getConfiguration`).
