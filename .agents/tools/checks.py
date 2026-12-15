"""Git reads shared by the development-only checks. Run at the checkout root."""
import os
import subprocess

PRIVATE = (".agents", ".codex", ".specify", "specs", "AGENTS.md", "CODING_STANDARDS.md",
           "docs/agents", "docs/speckit-minimal")


def internal(path):
    return any(path == name or path.startswith(name + "/") for name in PRIVATE)


def git(*args):
    return os.fsdecode(subprocess.check_output(["git", "--no-optional-locks", *args]))


def paths(*args):
    return set(filter(None, git(*args).split("\0")))


def revision(ref):
    return git("rev-parse", "--verify", "--end-of-options", ref + "^{commit}").strip()


def changed(*refs):
    return paths("diff", "--no-renames", "--name-only", "-z", *refs, "--")


def root():
    if git("rev-parse", "--show-prefix").strip():
        raise SystemExit("Run from the root of the checkout being verified.")
