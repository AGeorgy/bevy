"""Exercise the development tools without compiling Bevy or using a GPU."""
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
VERIFY = runpy.run_path(str(TOOLS / "verify-changes.py"))
RENDER = TOOLS / "render-verification"


class Verification(unittest.TestCase):
    def simulate(self, *args, logs):
        package = dict(name="demo", manifest_path=str(Path.cwd() / "Cargo.toml"),
                       targets=[dict(name="scene", kind=["test"], src_path=str(Path.cwd() / "tests/scene.rs"))])
        with patch.object(sys, "argv", ["verify", "tests/scene.rs", *args]), \
             patch.object(subprocess, "check_output", return_value=json.dumps(dict(packages=[package]))), \
             patch.dict(VERIFY["main"].__globals__, root=lambda: None, run=unittest.mock.Mock(side_effect=logs)):
            VERIFY["main"]()

    def test_empty_selection(self):
        with self.assertRaisesRegex(ValueError, "zero tests"):
            self.simulate(logs=["", "test result: ok. 0 passed"])

    def test_wrong_test(self):
        with self.assertRaisesRegex(ValueError, "Expected tests"):
            self.simulate("--expect", "requested", logs=["", "test unrelated ... ok"])

    def test_ignored_requires_execution(self):
        ignored = "test scene ... ignored, requires GPU"
        with self.assertRaisesRegex(ValueError, "zero tests"):
            self.simulate(logs=["", ignored])
        self.simulate("--gpu-test", "scene", "--expect", "scene", logs=["", ignored, "test scene ... ok"])

    def test_registered_target(self):
        cwd = Path.cwd()
        package = dict(name="demo", manifest_path=str(cwd / "Cargo.toml"), targets=[
            {"kind": ["example"], "name": "public", "src_path": str(cwd / "examples/path/sample.rs"),
             "required-features": ["ui"]},
            dict(kind=["test"], name="scene", src_path=str(cwd / "tests/scene.rs"))])
        self.assertEqual(VERIFY["affected"](["examples/path/sample.rs", "tests/scene/helper.rs"], [package]),
                         [("demo", "example", "public", ("ui",)), ("demo", "test", "scene", ())])


class LocalRepo(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q", "-b", "main")
        self.commit("app", "original")

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.org",
                        "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", *args],
                       cwd=self.root, check=True, stdout=subprocess.PIPE)

    def commit(self, path, text):
        (self.root / path).write_text(text)
        self.git("add", path)
        self.git("commit", "-qm", "test")

    def tool(self, tool, *args, error=None):
        proc = subprocess.run([sys.executable, "-B", tool, *args], cwd=self.root, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if error is None:
            self.assertEqual(proc.returncode, 0, proc.stdout)
        else:
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn(error, proc.stdout)
        return proc.stdout


class Branches(LocalRepo):
    def setUp(self):
        super().setUp()
        self.git("switch", "-qc", "feature/demo")
        self.commit("app", "feature")
        self.commit("AGENTS.md", "internal")
        self.git("switch", "-qc", "pr/demo", "main")
        self.commit("app", "feature")

    def verify(self, error=None):
        self.tool(TOOLS / "pr-branch.py", "verify", "demo", error=error)

    def test_parity_and_drift(self):
        self.verify()
        self.commit("app", "different")
        self.verify("Different contents")
        self.commit("other", "unexpected")
        self.verify("Unexpected PR files")

    def test_private_history(self):
        self.commit("AGENTS.md", "private")
        self.git("revert", "--no-edit", "HEAD")
        self.verify("Forbidden in PR history")

    def test_missing_and_dirty(self):
        self.git("switch", "-q", "feature/demo")
        self.commit("extra", "missing")
        self.verify("Feature changes missing")
        (self.root / "untracked").touch()
        self.verify("uncommitted changes")

    def test_linked_dirty(self):
        self.git("worktree", "add", "-q", "other", "feature/demo")
        self.git("switch", "-q", "main")
        (self.root / "other/app").write_text("new")
        with (self.root / ".git/info/exclude").open("a") as exclusions:
            exclusions.write("\n/other/\n")
        self.verify("other has uncommitted changes")


class Rendering(LocalRepo):
    def capture(self, name, data):
        self.tool(RENDER / "capture.py", name, "--size", "1", "1", "--backend", "test",
                  "--scene", "fixture", "--revision", "HEAD", "--", sys.executable, "-c",
                  f'import os,pathlib; pathlib.Path(os.environ["DUMP"]).write_bytes({data!r})')

    def test_tolerance_and_integrity(self):
        self.capture("a", bytes([1, 0, 0, 255]))
        self.capture("b", bytes([0, 0, 0, 255]))
        self.capture("c", bytes(4))
        compare = RENDER / "compare_pixels.py"
        self.tool(compare, "a", "b", "ab", "--tolerance", "1")
        self.tool(compare, "a", "c", "ac", error="1 pixels over")
        self.assertTrue((self.root / "ac/diff-0000.png").read_bytes().startswith(b"\x89PNG"))
        (self.root / "b/frames.rgba").write_bytes(bytes(4))
        self.tool(compare, "a", "b", "tampered", error="modified capture")

    def test_balanced_replay(self):
        self.commit("app", "candidate")
        tool = RENDER / "benchmark.py"
        report = dict(adapter="test", backend="test", dimensions=[1, 1], profile="debug",
                      warmup_frames=1, clock="ms", runs=[dict(frames_ms=[1, 2, 3])])
        self.tool(tool, "out", "--baseline", "HEAD~", "--candidate", "HEAD", "--scene", "fixture",
                  "--", sys.executable, "-c", 'import os,pathlib; '
                  f'(pathlib.Path(os.environ["RESULT"])/"report.json").write_text({json.dumps(report)!r})')
        result = json.loads(self.tool(tool, "out", "--summarize"))
        self.assertEqual(result["median_ms"]["paired_change"], 0)
        self.assertEqual(result["median_ms"]["rounds"], 6)
        report["profile"] = "release"
        (self.root / "out/001-X/report.json").write_text(json.dumps(report))
        self.tool(tool, "out", "--summarize", error="mismatched environment")
        self.tool(tool, "other", "--baseline", "HEAD", "--candidate", "HEAD", "--scene", "fixture",
                  "--rounds", "5", "--", "unused", error="multiple of six")
