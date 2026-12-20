#!/usr/bin/env python3
"""Print the issue backlog or create selected issues in an explicit GitHub repo."""
import argparse
import json
from pathlib import Path
import subprocess

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", help="OWNER/REPO on GitHub")
    parser.add_argument("--milestone", help="Filter by release, e.g. v0.1")
    parser.add_argument("--apply", action="store_true", help="Create issues; default is dry-run")
    args = parser.parse_args()
    if args.apply and not args.repo:
        parser.error("--apply requires --repo OWNER/REPO")
    issues = json.loads((Path(__file__).resolve().parent.parent / "docs/issues.json").read_text())
    selected = [i for i in issues if not args.milestone or i["milestone"] == args.milestone]
    for issue in selected:
        title = f'{issue["id"]}: {issue["title"]}'
        body = (f'**Planned milestone:** {issue["milestone"]}\n\n'
                f'**Learning objective:** {issue["learning"]}\n\n'
                f'**Scope:** {issue["scope"]}\n\n'
                '## Acceptance criteria\n' +
                '\n'.join(f'- [ ] {c}' for c in issue["acceptance"]))
        print(title, flush=True)
        if args.apply:
            # No shell evaluation. IDs appear in titles; check for duplicates before rerunning.
            subprocess.run(["gh", "issue", "create", "--repo", args.repo, "--title", title, "--body", body], check=True)
    print(f"{len(selected)} planned issues ({'submitted' if args.apply else 'dry-run'})")

if __name__ == "__main__":
    main()
