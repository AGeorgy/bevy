#!/usr/bin/env python3
"""Compare committed feature and submission trees without checking out either."""
import argparse
from pathlib import Path
import subprocess
import sys

from checks import changed, git, internal, paths, revision, root


def verify(slug, base):
    root()
    feature = "refs/heads/feature/" + slug
    pr = "refs/heads/pr/" + slug
    for ref in (feature, pr):
        subprocess.run(["git", "check-ref-format", ref], check=True)
    target, dev, head = map(revision, (base, feature, pr))
    fork = git("merge-base", target, head).strip()
    print(f"{base} {target}\n{feature} {dev}\n{pr} {head}\nMerge base {fork}")
    print(git("log", "--oneline", target + ".." + head), end="")
    submitted = changed(fork, head)
    # Detect private content even if a later commit removed it from the final diff.
    history = paths("log", "--format=", "--name-only", "--no-renames", "-m",
                    "-z", target + ".." + head, "--")
    expected = {p for p in changed(git("merge-base", target, dev).strip(), dev)
                if not internal(p)}
    issues = {
        "Forbidden in PR history or diff": {p for p in history | submitted if internal(p)},
        "Unexpected PR files": submitted - expected,
        "Feature changes missing from PR": expected - submitted,
        "Different contents or modes": changed(dev, head) & submitted & expected,
    }
    checkouts = {Path.cwd()}
    for entry in git("worktree", "list", "--porcelain", "-z").split("\0\0"):
        fields = entry.split("\0")
        if any("branch " + ref in fields for ref in (feature, pr)):
            checkouts.add(Path(fields[0].removeprefix("worktree ")))
    dirty = False
    for checkout in sorted(checkouts):
        status = git("-C", str(checkout), "status", "--porcelain", "--untracked-files=normal")
        if status:
            dirty = True
            print(f"{checkout} has uncommitted changes. Only committed refs compared.")
            print(status, end="")
    if not submitted:
        print("Empty PR diff.")
    for label, files in issues.items():
        if files:
            print(label, *sorted(files), sep="\n  ")
    subprocess.run(["git", "diff", "--check", fork, head], check=True)
    print(f"{len(submitted)} submitted files. Inspect git diff {fork} {head}")
    if dirty or not submitted or any(issues.values()):
        return 1
    print("PASS — committed feature and PR file sets and contents match.")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["verify"])
    parser.add_argument("slug")
    parser.add_argument("--base", default="main")
    args = parser.parse_args()
    try:
        sys.exit(verify(args.slug, args.base))
    except subprocess.CalledProcessError:
        sys.exit("Git preflight failed. Check local refs and the diff above.")
