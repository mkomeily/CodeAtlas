# ADR 0004: Tree-sitter for parsing

Status: Accepted

## Context
PHP is dynamic and projects may contain incomplete code.

## Decision
Use pinned Tree-sitter 0.25.10 and PHP grammar 0.24.2; retain syntax diagnostics.

## Alternatives
Regex: unreliable with nested syntax; write a parser: huge scope.

## Consequences
C grammar build; syntax does not resolve runtime semantics.
