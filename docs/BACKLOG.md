# GitHub engineering backlog

All 24 issues are proposed; starter functionality is not considered accepted until verified locally. Work in order unless prerequisites are deliberately changed.

| ID | Milestone | Issue | Acceptance |
|---|---|---|---|
| CA-001 | v0.1 | Verify starter build | All existing tests pass; CLI scan prints 10 symbols; CI passes on both OSes |
| CA-002 | v0.1 | Add kind-filtered symbol output | Invalid kinds rejected; JSON and text tests agree |
| CA-003 | v0.1 | Exercise scanner failure paths | No symlink traversal; skipped warnings preserved; failed explicit path nonzero |
| CA-004 | v0.1 | Harden namespace and position extraction | Coordinates match byte spans; syntax errors visible |
| CA-005 | v0.2 | Design symbol identity | Duplicate definitions represented; PHP case behavior tested |
| CA-006 | v0.2 | Resolve namespace imports | Aliased and fully qualified references resolve; unresolved names retained |
| CA-007 | v0.2 | Extract inheritance and traits | Edges include exact evidence spans and known targets |
| CA-008 | v0.2 | Resolve direct static references | Ambiguous and dynamic calls not assumed confirmed |
| CA-009 | v0.3 | Implement graph core | Stable IDs; duplicates and isolated nodes tested |
| CA-010 | v0.3 | Forward and reverse path queries | Cycles terminate; results compared to oracle |
| CA-011 | v0.3 | Architecture rules and SCC | Known cycle and acyclic fixtures tested |
| CA-012 | v0.3 | Git-aware impact | Deletion and rename cases produce conservative reports |
| CA-013 | v0.4 | Establish benchmark harness | Record version, hardware, timing, RSS and errors |
| CA-014 | v0.4 | Introduce embedded storage | Reopen produces same graph; rollback test |
| CA-015 | v0.4 | Incremental invalidation | Incremental equals clean rebuild across change sequence |
| CA-016 | v0.4 | File watcher and parallel parsing | Overflow rescan; deterministic output; benchmark comparison |
| CA-017 | v0.5 | VS Code extension skeleton | Installable extension and clear startup errors |
| CA-018 | v0.5 | Source navigation protocol | Unicode navigation test; bounded requests |
| CA-019 | v0.5 | Dependency explorer | User can navigate each edge to evidence |
| CA-020 | v0.5 | User feedback and scale UX | Document three usage scenarios; prioritize problems |
| CA-021 | v1.0 | Laravel adapter prototype | Supported pattern test; dynamic routes unresolved |
| CA-022 | v1.0 | Bounded read-only MCP | No edit or execution; enforced path and result limits |
| CA-023 | v1.0 | Security and docs review | No proprietary fixtures; documented limitations; CI green |
| CA-024 | v1.0 | Portfolio release | Clean install verified; benchmarks reproducible; release checklist complete |

## Import to GitHub

The JSON file is the canonical source. The script requires Python 3 and, for actual creation, GitHub CLI authenticated to a repository you own. It does not create milestones or labels; the planned milestone is recorded in the issue body. Create milestones v0.1 through v1.0 separately if desired.

```sh
python3 scripts/seed-issues.py
python3 scripts/seed-issues.py --milestone v0.1
# Only when ready: creates real issues in YOUR repository
python3 scripts/seed-issues.py --repo OWNER/REPO --milestone v0.1 --apply
```

The script is not idempotent; do not rerun an applied batch without checking for existing CA-IDs. Stop if a command fails and inspect which issues already exist. Nothing is created merely by extracting this ZIP.
