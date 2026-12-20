# ADR 0001: Rust core

Status: Accepted

## Context
Learn systems engineering while maintaining a portable, performant tool.

## Decision
Use stable Rust, owned data and explicit error types. Start with synchronous code.

## Alternatives
PHP/Python: faster initial development but less systems learning; Go: simpler concurrency but different learning priorities.

## Consequences
Learning curve and native build dependencies; memory safety helps but does not guarantee semantic correctness.
