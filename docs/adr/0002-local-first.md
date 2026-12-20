# ADR 0002: Local-first analysis

Status: Accepted

## Context
Source can be confidential; tool must work offline once built.

## Decision
No network at runtime; read local source only; never execute analyzed code.

## Alternatives
Hosted indexing: easier collaboration but raises privacy and operational risks.

## Consequences
Local CPU/storage required; sharing outputs must be explicit.
