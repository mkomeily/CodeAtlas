# First month: Rust through CodeAtlas

Schedule: 5 focused sessions per week, 60–100 minutes each; days 6/7 are review/rest or catch-up. Read [The Rust Book](https://doc.rust-lang.org/book/) and [Tree-sitter documentation](https://tree-sitter.github.io/tree-sitter/). The baseline intentionally gives you something to inspect; reimplement pieces in an experimental branch before adding features.

| Day | Learn | Hands-on exercise | Check |
|---|---|---|---|
| 1 | Cargo, workspace, compiler | Build starter; inspect manifests, run help | Explain workspace vs crate |
| 2 | Ownership and moves | Move a String, fix a compile error without unnecessary clones | Explain who drops it |
| 3 | Borrowing, &str | Rewrite a path/name function with borrowed inputs | Explain reference validity |
| 4 | Structs/enums, match | Add symbol kind filter on a branch | Exhaustive matches compile |
| 5 | Result/Option, ? | Handle a nonexistent file and invalid UTF-8 | No panic; useful error |
| 6–7 | Review | Recreate a tiny CLI from scratch | Explain code without Codex |
| 8 | Tokens, CST/AST | Parse Cart.php, sketch the tree | Identify named vs punctuation nodes |
| 9 | Tree-sitter cursor | Print node kind + depth | Source order reproducible |
| 10 | Lifetimes and slices | Extract source text by byte range | Return owned records, not dangling nodes |
| 11 | Error recovery | Construct malformed PHP fixture | Detect syntax flag |
| 12 | Testing | Write tests for Unicode spans and malformed code | Reproduce failure and fix |
| 13–14 | Review | Parse three public examples offline | Document unsupported syntax |
| 15 | Namespaces | Add semicolon/braced namespaces fixtures | Correct qualified names |
| 16 | Classes/methods | Test anonymous classes and nested declarations | No false outer owner |
| 17 | HashMap and equality | Group declarations by resolution domain/name | Duplicate candidates preserved |
| 18 | Serde | Add CSV-free JSON schema test | Deterministic output |
| 19 | Modules/traits | Extract small interface only if needed | Explain abstraction choice |
| 20–21 | Review | Write a test-driven improvement on branch | Review diff with Codex |
| 22 | Graph representation | Sketch consumer → dependency adjacency list | Distinguish edges from references |
| 23 | Name resolution | Resolve simple extends for same namespace | Unknown target stays unresolved |
| 24 | BFS/DFS | Implement forward/reverse reachability on synthetic graph | Cycle-safe visited set |
| 25 | Complexity | Measure graph runtime on generated graphs | Explain O(V+E) |
| 26 | Property-style tests | Compare reverse queries to a brute-force oracle | Test empty, duplicate and cyclic graphs |
| 27 | Tool quality | fmt, clippy, tests, README examples | Commands reproducible |
| 28 | Release review | Tag only after gates pass; record demo | Explain limitations |
| 29 | Reflect | Write one ADR based on real tradeoff | Describe rejected alternative |
| 30 | Plan month 2 | Prioritize import resolution and identity | Create next issue with acceptance checks |

## Weekly deliverable
- Week 1: explain current CLI and modify one subcommand yourself.
- Week 2: annotate a syntax tree, extract a name/range, handle invalid code.
- Week 3: robust declaration index and deterministic export.
- Week 4: small class dependency graph prototype; otherwise publish the syntax-only baseline first.

## Ritual for Codex
Ask for a concept explanation and a failing test, attempt the implementation, ask for code review, then explain the code back. Record one thing learned, one bug diagnosed and one question per session.
