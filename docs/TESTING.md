# Testing and benchmarks

## Validation commands
```sh
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p codeatlas-cli -- scan fixtures/php --json
```

Existing tests cover class/method declarations, namespace forms, class-like types, syntax errors, spans, anonymous class methods, CLI JSON, missing paths and AST output. They are written but not executed in the creation environment (see VERIFICATION.md). The fixture has 3 files and 10 named declarations.

## Expand the corpus
Add paired source files and expected JSON records for multiple namespaces, imports, aliases, inheritance, trait methods, global functions, Unicode and CRLF coordinates, malformed syntax, class names differing only by case, dynamic references and duplicates. Treat recovered parse trees as partial. Use synthetic code or explicitly permitted open-source code with attribution.

## Test layers
- Unit: pure syntax extraction, namespace scope, symbol IDs and name resolution.
- Integration: deterministic CLI JSON, file pruning, symlinks, oversize and invalid UTF-8, exit codes.
- Graph (future): exact and reverse queries, cycles, isolated vertices; compare with independent reachability oracle.
- Incremental (future): compare after random sequences of file changes, deletions and renames against a clean rebuild.
- IDE/MCP (future): workspace isolation, bounded responses, Unicode positions and read-only operation.

## Benchmark protocol (month 4)
Generate 100, 1,000, and 10,000 files with fixed seed, sizes and known relationships. Record OS, CPU, RAM, Rust compiler, Cargo.lock and git SHA. Build --release. Run cold and warm scans 5 times each, record median and p95 (use more samples for useful p95), peak RSS, number of declarations/edges and errors. Measure queries independently of parse time. Compare incremental update versus full scan on identical content. On macOS use /usr/bin/time -l; on Linux use /usr/bin/time -v. Do not publish performance claims without the raw data and reproduction commands.
