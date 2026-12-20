# ADR 0003: Small Cargo workspace

Status: Accepted

## Context
Avoid premature abstractions while allowing library reuse.

## Decision
Two crates: PHP syntax extraction and CLI; split on demonstrated need.

## Alternatives
Single binary: minimal but harder to reuse; many crates: excessive coordination.

## Consequences
Clear boundary; extraction crate currently PHP-specific.
