# Six-month roadmap

Assumption: 8–12 hours/week outside work, approximately 200–290 hours. This is a learning project, not a fixed delivery commitment. Each month has a demonstrable milestone; stretch work waits for gates to pass.

| Month | Weekly objectives | Release gate |
|---|---|---|
| 1 — Syntax | W1 Rust/CLI; W2 trees; W3 symbols/scopes; W4 class-like dependencies and prototype graph | v0.1: reproducible scan; namespace/range tests; small dependency demo or defer graph |
| 2 — Semantics | W5 identity; W6 imports; W7 inheritance/traits; W8 explicit references and uncertainty | v0.2: evidence-backed resolution over fixture corpus |
| 3 — Graph | W9 graph representation; W10 traversal/SCC; W11 architecture rules; W12 Git diff impact | v0.3: explain a change with a path; detect cycle; test deletions |
| 4 — Scale | W13 metrics; W14 local SQLite persistence; W15 incremental invalidation; W16 watcher/parallel parsing | v0.4: clean/incremental equivalence and benchmark |
| 5 — IDE | W17 extension host; W18 local protocol; W19 tree/graph navigation; W20 usability testing | v0.5: installable extension with working navigation and limits |
| 6 — Release | W21 Laravel route adapter; W22 bounded MCP; W23 security and documentation; W24 demo and release | v1.0 candidate: tested, documented, public synthetic demo; narrow scope if needed |

## Monthly demos
1. Show syntax tree, declarations, source spans; optionally class inheritance edges.
2. Show why two identical class names resolve differently.
3. Introduce a circular relationship and explain callers impacted by a change.
4. Edit/delete one file; demonstrate incremental/full consistency and timings.
5. Navigate from a VS Code graph to a source declaration.
6. Ask an MCP client for a limited dependency explanation; cite source locations.

## Prioritization
Must: syntax, correctness, references, graph, CLI evidence and tests. Should: incremental persistence and IDE. Could: Laravel deep inference, MCP, additional languages. If time is tight, release a useful CLI at 0.3 instead of treating all six months as mandatory.

Every two weeks: review bugs, confidence labels, design decisions and a learning journal. Record actual time separately from estimates. A milestone is done only after its tests, documentation and reproducible demo are complete.
