"""Compare the independently built scalar and Metal drawings at the same phase."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
from report import write_report

CASES = ("01", "02", "03", "04a", "04b", "05", "06", "07", "08", "09",
         "10", "11", "12", "13", "14", "15")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--case", nargs="+", choices=CASES, default=CASES)
    parser.add_argument("--frame", nargs="+", type=int, default=[0])
    parser.add_argument("--size", type=int, default=256)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[3]
    target = root / "target/debug/examples"
    out = Path(tempfile.mkdtemp(prefix="sdf-audits-"))
    print(out, flush=True)
    failed = False
    for frame in args.frame:
        for case in args.case:
            identity = f"audit-{case}"
            images = []
            for name in ("sdf_reference", "sdf_ui_showcase"):
                path = out / f"{identity}-{frame}-{name}.rgba"
                result = subprocess.run(
                    [target / name, "--capture-v1", identity, "--size",
                     f"{args.size}x{args.size}", "--frame", str(frame)],
                    cwd=root, env=dict(os.environ, WGPU_BACKEND="metal", DUMP=str(path)),
                    capture_output=True, timeout=90, check=False,
                )
                if result.returncode or b"ERROR" in result.stderr:
                    raise RuntimeError(result.stderr.decode(errors="replace"))
                data = path.read_bytes()
                if len(data) != args.size * args.size * 4:
                    raise ValueError(f"{path} has incomplete output")
                images.append(data)
            errors = [abs(a-b) for a,b in zip(*images, strict=True)]
            bad = sum(max(errors[i:i+4]) > 1 for i in range(0,len(errors),4))
            print(f"{identity} frame {frame} max {max(errors)} bad pixels {bad}", flush=True)
            failed |= bad > 0
    write_report(out, args.size)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
