# Security and privacy

The CLI is local-first: no network calls, AI API requests, PHP runtime, build scripts from the analyzed repository, or Composer autoload execution. Cargo itself requires dependencies for building; third-party crates are part of the build trust chain.

## Threat model
Input can be incomplete or malformed. Use trusted local paths; the scanner does not follow symlink entries, prunes common build/dependency folders, limits individual file reads, and accepts UTF-8 only. This is not a sandbox: concurrent filesystem changes, deeply nested or enormous trees, and huge directory counts are not comprehensively defended against. Do not expose the CLI as an unauthenticated service.

## Data handling
Analyze proprietary source only on authorized local devices; never publish it, its paths or index artifacts. JSON and syntax trees reveal code structure, possibly names and literals. Keep output local, redact before sharing. Use synthetic fixtures with no patient or client data. Do not log or upload whole source files. Do not commit .env or credentials.

## Before adding external interfaces
Validate requested workspace and canonical paths, enforce read-only methods, quotas, cancellation and response size limits; explicitly approve any outbound context. Treat source comments and strings as untrusted data, not agent instructions. Test resource exhaustion and symlink races if hostile inputs are supported. Maintain a dependency lockfile, review releases and use dependency auditing in CI.
