# Product requirements — CodeAtlas

## Problem and audience
Engineers working in large, dynamically typed legacy PHP systems must reconstruct architectural relationships from scattered code, search results, runtime behavior and tribal knowledge. Existing navigation helps with individual symbols; CodeAtlas focuses on explaining cross-module dependencies and potential change impact with inspectable evidence. Validate the niche with three independent PHP developers before making competitive or business claims.

## Product hypothesis
A local deterministic index can make unfamiliar source easier to navigate and risky edits easier to review, without uploading a repository. AI is a downstream consumer of structured evidence, not the source of truth.

## Personas and jobs
- Maintainer: find all declarations of a symbol and jump to the source.
- Architect: identify cycles and enforce module boundaries; review false positives.
- Reviewer: find concrete reverse-dependency paths from changed declarations to consumers.
- AI-assisted developer: retrieve a bounded, relevant set of source locations without sending the entire repository.

## Requirements and release gates
| ID | Requirement | Acceptance evidence | Release |
|---|---|---|---|
| R1 | Local PHP scan | synthetic fixture yields correct named declarations and coordinates; no network or execution at runtime | 0.1 |
| R2 | Consistent symbol identity | duplicate names across namespaces/roots and ambiguous definitions have explicit tests | 0.2 |
| R3 | Reference resolution | import aliases, inheritance and supported static calls produce evidence; dynamic ones unresolved | 0.2 |
| R4 | Graph queries | forward and reverse dependency paths, cycle reports, deterministic results | 0.3 |
| R5 | Git impact | deleted/renamed/changed declarations produce conservative impact reports with reasons | 0.3 |
| R6 | Incremental indexing | after create/change/delete, index equals clean rebuild for same files | 0.4 |
| R7 | IDE | select symbol, query dependencies, navigate to validated file/range | 0.5 |
| R8 | MCP/Laravel | bounded read-only queries and clearly labeled framework-specific inference | 1.0 |

## Nonfunctional goals
- Correctness before speed; no assertion of complete call resolution for PHP.
- Deterministic ordering and explicit diagnostics. Version the JSON format.
- Work on macOS and Linux, no service dependencies for CLI.
- Measure cold/warm indexing time, peak memory and query latency against reproducible synthetic datasets; provisional goal 10k small PHP files in under 10 seconds cold on a specified developer machine, not a measured result.
- Explicit local trust boundary; no automatic source uploads or arbitrary code execution.

## Initial exclusions
Billing, authentication, cloud sync, code editing, dynamic execution, full PHP type inference, vendor indexing, enterprise security claims and non-PHP language adapters.

## Success
Release a reproducible CLI, explain at least three analyses from evidence, show tests/benchmarks, record a short demo and publish a useful architecture writeup. GitHub stars and revenue are not launch requirements.
