# ADR 0006: Typed dependency graph

Status: Proposed

## Context
Need explainable dependency paths and architecture cycles.

## Decision
Consumer-to-dependency edges with typed evidence; evaluate Petgraph, BFS and SCC.

## Alternatives
Unstructured search: hard to traverse; graph database: premature service dependency.

## Consequences
Reverse edges needed for impact, graph storage should not conflate names with unique IDs.
