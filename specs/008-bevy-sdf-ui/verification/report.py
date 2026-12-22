"""Package an audit run as a self-contained, local pixel inspector."""
import base64
import json
from pathlib import Path
import zlib


def write_report(folder: Path, size: int):
    rows = []
    for path in sorted(folder.glob("*-sdf_reference.rgba")):
        name = path.name.removesuffix("-sdf_reference.rgba")
        data = [path.read_bytes(), (folder / f"{name}-sdf_ui_showcase.rgba").read_bytes()]
        if any(len(frame) != 4 * size * size for frame in data):
            raise ValueError(f"{name} has invalid dimensions")
        case, frame = name.rsplit("-", 1)
        payload = [base64.b64encode(zlib.compress(image)).decode() for image in data]
        rows.append([case, int(frame), *payload])
    if not rows:
        raise ValueError("No reference pairs found")
    template = Path(__file__).with_name("report.html").read_text()
    encoded = json.dumps(rows).replace("<", r"\u003c")
    (folder / "report.html").write_text(
        template.replace("__SIZE__", str(size)).replace("__PAIRS__", encoded)
    )
