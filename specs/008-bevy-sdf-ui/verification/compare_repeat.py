"""Full HD image gate for the bounded repetition screen. No timing is collected."""
import argparse
import ast
import math
import os
from pathlib import Path
import platform
import re
import subprocess

from baseline import SHOWCASE, digest, save
from repeat_screen import MATRIX, MODES, SIZES, SUBSET, receipt, scale_at

EXTRA = ("repeat-extra", "repeat-row", "repeat-infinite")


def capture(root, case, frame, mode):
    path = root / f"{case}-{frame}-{mode}.rgba"
    log = path.with_suffix(".log")
    cmd = [SHOWCASE, "--capture-v1", case, "--size", "1920x1080",
           "--frame", str(frame), "--variant", mode]
    env = dict(os.environ, WGPU_BACKEND="metal", RUST_LOG="warn",
               SDF_BOUNDED_CAPTURE="1", DUMP=str(path))
    with log.open("x") as stream:
        subprocess.run(cmd, check=True, stdout=stream, stderr=stream, env=env, timeout=90)
    message = log.read_text()
    stats = [line for line in message.splitlines() if line.startswith("requested=")][-1]
    if ("ERROR" in message or f"requested={mode} actual={mode} " not in stats
            or "fallback=None" not in stats or "Accounted for" not in message):
        raise ValueError(f"Check execution in {log}")

    def array(key):
        match = re.search(key + r": Some\((\[[0-9, ]+\])\)", stats)
        return ast.literal_eval(match[1]) if match else None

    storage = array("compact")
    fields = array("patterns") or [0] * 6
    if case in MATRIX:
        if not receipt(mode,int(case.split("-")[1]),storage,fields):
            raise ValueError(f"Unexpected storage or execution in {log}")
    elif mode == MODES[2]:
        expected = [5,4,512,0] if case == "repeat-extra" else [1,0,64,0]
        if storage != expected:
            raise ValueError(f"Unexpected fallback {storage} in {log}")
    image = path.read_bytes()
    if len(image) != 1920*1080*4 or max(image[::4]) < 100:
        raise ValueError(f"Missing foreground in {path}")
    return image, storage


def check_dots(image, count, scale):
    columns, rows = SIZES[count]
    pitch = 6 * scale
    x0 = 960 - (columns-1) * pitch / 2
    y0 = 540 - (rows-1) * pitch / 2
    for y in range(rows):
        for x in range(columns):
            cx,cy = int(x0 + x * pitch), int(y0 + y * pitch)
            if image[4*(1920*cy+cx)] < 100:
                raise ValueError(f"Missing dot at {x},{y}")
    for x in (x0 - pitch, x0 + columns * pitch):
        if image[4*(1920*int(y0)+int(x))] > 9:
            raise ValueError("Leaked copy past a finite endpoint")
    if scale != 1.:
        return
    # Analytic screen-space control independent of the renderer. At 1x every
    # center is integral. Check all pixels, including gaps and outer margins.
    expected = bytearray(bytes((8, 8, 8, 255)) * (1920 * 1080))
    for j in range(rows):
        for i in range(columns):
            cx, cy = int(x0)+6*i, int(y0)+6*j
            for y in range(cy-2,cy+2):
                for x in range(cx-2,cx+2):
                    dx,dy=x+0.5-cx,y+0.5-cy
                    d=math.hypot(dx,dy)
                    # The repeated field uses a 2x2 quad's distance differences
                    # as its AA spread. Adjacent samples stay in this dot's cell.
                    sx=math.hypot(dx+1-2*(x%2),dy)-d
                    sy=math.hypot(dx,dy+1-2*(y%2))-d
                    a=min(1.,max(0.,0.5-(d-2)/max(1e-6,math.hypot(sx,sy))))
                    for c,color in enumerate((0.85,0.15,0.1)):
                        expected[4*(1920*y+x)+c]=round(255*(0.03*(1-a)+color*a))
    error = max(abs(a-b) for a,b in zip(image,expected))
    if error > 1:
        raise ValueError(f"Analytic dot error {error}")
    return error


def check(root, case, modes):
    phases = range(9) if case.endswith("-animated") else [0]
    hashes = {}
    storage = {}
    oracle = None
    worst = different = 0
    for phase in phases:
        reference = None
        for mode in modes:
            image, storage[mode] = capture(root,case,phase,mode)
            if reference is None:
                reference=image
                hashes[phase]=digest(root / f"{case}-{phase}-{mode}.rgba")
                if case in MATRIX:
                    _, count, level = case.split("-")
                    oracle = check_dots(image,int(count),scale_at(level,phase*0.375))
            elif reference != image:
                errors = [abs(a-b) for a,b in zip(image,reference) if a!=b]
                worst=max(worst,max(errors))
                different=max(different,sum(image[i:i+4]!=reference[i:i+4] for i in range(0,len(image),4)))
                if worst>1 or case in MATRIX:
                    raise ValueError(f"{case} {phase} {mode}: {different} pixels differ by up to {worst}")
        print(case, phase, storage, "max error", worst, flush=True)
    if len(phases)>1 and (hashes[0]!=hashes[8] or len(set(hashes.values()))<5):
        raise ValueError(f"Motion or closure failed for {case}")
    return dict(passed=True,modes=list(modes),storage=storage,reference=hashes,
                max_error=worst,differing_pixels=different if len(modes)>1 else None,
                independent_max_error=oracle)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory",type=Path)
    parser.add_argument("--large-controls", action="store_true", help="Explicitly opt in to costly large-array controls")
    parser.add_argument("--cases",nargs="+",choices=MATRIX+list(EXTRA),default=(*EXTRA,*SUBSET))
    args = parser.parse_args()
    root = args.directory.resolve()
    if platform.system()!="Darwin" or root.is_relative_to(Path("target").resolve()):
        parser.error("Use a fresh output directory outside target on macOS")
    root.mkdir(parents=True,exist_ok=False)
    binary = digest(SHOWCASE)
    records = {}
    for case in args.cases:
        if case in EXTRA:
            modes = (MODES[0],MODES[2])
        elif not args.large_controls and int(case.split("-")[1])>100:
            if not case.endswith("-one"):
                parser.error("Large compact-only captures require the 1x independent oracle")
            modes = MODES[2:]
        else:
            modes = MODES
        records[case]=check(root,case,modes)
    if digest(SHOWCASE)!=binary:
        raise ValueError("Binary changed during capture")
    save(root/"images.json",dict(binary_sha256=binary,cases=records))


if __name__=="__main__":
    main()
