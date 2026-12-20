# ADR 0008: CLI before IDE and MCP

Status: Accepted

## Context
Core reasoning matters more than dashboards.

## Decision
Expose versioned JSON and text via CLI; later reuse query core in IDE and bounded read-only MCP.

## Alternatives
VS Code-first: UI drives design; LLM-first: weaker evidence.

## Consequences
Fast reproducible demos; later position encoding/protocol integration must be tested.
