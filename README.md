# CodeAtlas

**Understand before you change.**

CodeAtlas is an educational, local-first PHP code intelligence engine in Rust. It starts with a syntax-aware CLI, then grows into an evidence-backed dependency and change-impact engine. The intended users are engineers maintaining complex PHP and Laravel systems.

## What works in the starter

- Parse a PHP file into a Tree-sitter syntax tree.
- Recursively scan PHP files and extract named classes, interfaces, traits, enums, functions and methods.
- Output readable declarations or versioned JSON with source positions.
- Flag syntax errors and report unreadable/oversized files; skip common dependency and build directories.

This is a prototype, not a type checker. Calls, dependencies, Laravel routes, Git diff analysis, incremental storage, LSP and MCP are roadmap items. No PHP is executed; no code is sent to an AI provider.

## macOS setup

On Apple Silicon or Intel Macs, install Apple's command line tools and the stable Rust toolchain. Follow [Rust's installation guide](https://rust-lang.org/install).

```sh
xcode-select --install # skip if already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

Extract this archive, open a terminal in its `codeatlas/` directory, then run:

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets
cargo run -p codeatlas-cli -- --help
cargo run -p codeatlas-cli -- parse fixtures/php/Cart.php
cargo run -p codeatlas-cli -- scan fixtures/php
cargo run -p codeatlas-cli -- symbols fixtures/php
cargo run -p codeatlas-cli -- scan fixtures/php --json > symbols.json
```

Cargo downloads dependencies the first time (and generates `Cargo.lock`). Commit the lockfile before sharing the repository; use `--locked` on later CI builds. Stable Rust is recommended; 1.85 is the declared source-language floor, not a verified dependency MSRV.

Optional installation for local use:

```sh
cargo install --path crates/codeatlas-cli
codeatlas scan fixtures/php
```

If compilation fails on a C compiler/linker error, run `xcode-select -p` and check the Command Line Tools installation. If cargo is not on PATH, open a new terminal or source the Rust environment as above.

### VS Code + Codex

Open the **repository root**, not an individual crate. Install the recommended extensions when prompted (rust-analyzer, CodeLLDB and Even Better TOML). If the `code` shell command is configured, run `code .`.

Use Tasks → Run Task → CodeAtlas: test or CodeAtlas: scan fixtures. Read `AGENTS.md` before starting Codex. The repository contains a mentorship prompt and learning checkpoints; prefer implementing one small task yourself and asking Codex to review.

## Sample output

Illustrative excerpt for the included fixture:

```text
Cart.php
     4  Interface  \Demo\Shop\Priced
     6  Method  \Demo\Shop\Priced::total
     9  Trait  \Demo\Shop\Currency
...
3 files, 10 symbols, 0 skipped
```

JSON output is one object with `schema_version`, `files` and `skipped`. Each file has `path`, `has_syntax_errors` and `symbols`. Each symbol contains kind, name, qualified_name, line and byte offsets. Directory scans use relative paths; single-file scans preserve the supplied path. Lines are one-based; byte offsets are zero-based and end-exclusive. Names are preserved as spelled, not canonical lookup keys.

## Scope and safety

Only regular UTF-8 .php files up to 2 MiB are supported. Directory traversal does not follow symlinks, and prunes .git, vendor, node_modules, target and .codeatlas (not a full .gitignore implementation). Use trusted, stable local directories; this is not a secure filesystem sandbox. A directory scan can succeed with skipped files or parse diagnostics; callers must inspect both. Recovered syntax may produce incomplete declarations. No credentials, proprietary company code or real patient/client data belong in this public project.

## Start here

1. [Product requirements](docs/PRD.md)
2. [Six-month roadmap](docs/ROADMAP.md)
3. [First month learning plan](docs/LEARNING.md)
4. [Architecture](docs/ARCHITECTURE.md)
5. [Testing and performance](docs/TESTING.md)
6. [Security](docs/SECURITY.md)
7. [ADRs](docs/adr/README.md)
8. [Engineering backlog](docs/BACKLOG.md)
9. [Codex mentorship](AGENTS.md)

## Publish your repository

After local checks pass, initialize Git, commit the project (including Cargo.lock), then create an empty GitHub repository and push. Choose the final name and license before publication; CodeAtlas is a working name and MIT is a proposed license.

```sh
git init -b main
git add .
git commit -m "chore: bootstrap CodeAtlas"
# git remote add origin https://github.com/YOUR_ACCOUNT/YOUR_REPO.git
# git push -u origin main
```

See `docs/BACKLOG.md` for creating GitHub issues. CI tests Rust on Linux and macOS.

**Verification note:** the creation environment did not have Rust/Cargo or package registry access, so the Rust build and tests were not executed there. The starter uses documented Tree-sitter crate APIs; run the commands above before trusting the implementation. See `docs/VERIFICATION.md`.
