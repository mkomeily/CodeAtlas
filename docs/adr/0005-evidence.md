# ADR 0005: Evidence-backed references

Status: Proposed

## Context
Dynamic PHP references cannot always be uniquely resolved.

## Decision
Represent candidate targets, source ranges and confirmed/inferred/unresolved confidence; keep duplicates.

## Alternatives
Best guesses as facts: misleading impact reports; omit unknowns: hides coverage gaps.

## Consequences
More complex output; deliberate soundness/precision trade-offs.
