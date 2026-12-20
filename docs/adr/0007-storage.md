# ADR 0007: Incremental local storage

Status: Proposed

## Context
Repeated full scans may become expensive.

## Decision
Measure first; evaluate SQLite transactions and per-file fingerprints, compare incremental state to full rebuild.

## Alternatives
In-memory only: simple but slow restarts; external DB: unnecessary ops.

## Consequences
Invalidation and schema migrations add complexity; correctness gate required.
