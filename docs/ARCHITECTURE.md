# Architecture

## Current

```mermaid
flowchart LR
  FS[Local PHP files] --> CLI[codeatlas CLI]
  CLI --> P[codeatlas-php]
  P --> T[Tree-sitter PHP grammar]
  T --> AST[Syntax tree]
  AST --> P
  P --> S[Owned symbols + syntax diagnostics]
  S --> CLI
  CLI --> O[Text / JSON]
```

Cargo workspace: codeatlas-php is reusable library, codeatlas-cli is the executable. Tree-sitter nodes borrow a Tree; never expose borrowed nodes as long-lived index records. The analyzer extracts owned Strings and primitive positions, then drops the Tree. The CLI walks files sequentially in name order; it reuses the parser, limits input bytes and reports errors. No database, daemon, Tokio or network dependency at runtime.

## Data contract

Current Symbol: kind, name, qualified_name, line, start_byte, end_byte. FileReport attaches path and syntax flag. ScanReport is schema_version=1, files, skipped. Byte offsets refer to original UTF-8 bytes; end-exclusive. The exact declaration spelling is preserved. Duplicate declarations may appear; PHP has multiple resolution domains and case rules, so qualified_name is NOT a unique ID.

## Target modules (not yet implemented)

```mermaid
flowchart TD
  F[Filesystem snapshot + Git] --> A[Language adapters]
  A --> X[Syntax extraction]
  X --> S[Symbol table + lexical scopes]
  S --> R[Reference resolver]
  R --> G[Typed relationship graph]
  G --> Q[Query engine]
  S --> I[Persistence / incremental index]
  G --> I
  Q --> C[CLI]
  Q --> V[VS Code / LSP]
  Q --> M[Read-only MCP]
```

Add a crate only when boundaries are demonstrated. Candidate later components: core, graph, index, query, storage, lsp, mcp. Evaluate petgraph for graph traversal, SQLite for persistence, rayon for CPU-bound work, notify for watching, Tantivy only if exact/prefix search is insufficient. Avoid async until networking or background coordination creates a need.

## Future data model

- FileId: workspace-relative path + root identity, content hash and generation.
- SymbolId: stable opaque ID; allocate and reconcile across updates rather than hashing line numbers alone.
- Declaration: kind, spelling, PHP resolution domain, source range, scope, FileId.
- Reference: kind, source range, spelling, candidate target IDs.
- Edge: from, to or unresolved target, relation kind (extends, implements, uses_trait, calls, imports), evidence range, confidence (confirmed, inferred, unresolved/ambiguous), resolver version.
- Graph snapshot: generation, schema version, file fingerprints. Replace stale edges atomically.

## Resolver approach

Pass 1 collects declarations and scopes; pass 2 resolves references against complete symbol tables. Namespace aliases differ for functions/classes/constants. Model PHP lookup case behavior by domain; preserve original spelling. Handle self/parent and explicit static calls before receiver inference. Dynamic dispatch, reflection, facades and service container bindings may be ambiguous: label them, do not guess silently. Do not execute composer autoload or PHP.

## Queries

A dependency edge points from consumer to dependency. Forward traversal lists dependencies. Reverse traversal estimates potential impact, not proof of runtime effects. Use BFS with parent pointers for shortest explanation paths and visited set; strongly connected components for cycles. Complexity O(V+E) on visited subgraph for traversal and SCC. Set query limits for UI and MCP clients.

## Incremental consistency

Hash content; map file to emitted declarations/edges and references. On change, retract facts and re-resolve affected references; on delete remove stale facts. On rename reconcile identities where confidence permits. Use transactional generations; compare resulting graph to full rebuild in tests. A file watcher is only a hint: rescan on overflow. Document snapshot semantics and concurrent reader behavior.

## VS Code and MCP

Use one local core, multiple clients. LSP positions require explicit conversion from UTF-8 bytes to negotiated encoding (often UTF-16). Never leak entire source through an AI tool by default; scope workspace, bound output and include evidence paths. Start with read-only tools; no editing or command execution.

## Known limitations

PHP grammars parse syntax, not runtime meaning. Recovered trees can yield incomplete records. Filesystem traversal uses fixed exclusions and is not hardened against simultaneous hostile changes. Initial extractor skips anonymous class methods and does not model closure scope, conditional declarations, imports or properties.
