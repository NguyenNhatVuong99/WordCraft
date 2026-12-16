"""Capture real Debug UI fixtures and compare native-size reference regions.

Usage: python tools/visual/run_uda_quest.py --binary target/debug/examples/ui_shot --output /tmp/uda-visual-01
The output must be a new directory, so a failed capture cannot reuse stale evidence.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
DESIGN = ROOT / "docs/uda-quest/design"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--ppp", type=float, default=1.25,
                        help="Provisional pixels per point for full-window references 04–11")
    parser.add_argument("--ribbon-ppp", type=float, default=1.5,
                        help="Provisional pixels per point for reference 03")
    args = parser.parse_args()
    binary = args.binary.resolve()
    if not binary.is_file():
        parser.error(f"Debug screenshot executable not found: {binary}")
    if not (0.5 <= args.ppp <= 4 and 0.5 <= args.ribbon_ppp <= 4):
        parser.error("DPI scale must be in [0.5, 4]")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    dirs = {name: output / name for name in ("raw", "reference", "actual", "diff", "scenes")}
    for directory in dirs.values():
        directory.mkdir()
    manifest = []
    for scene in range(1, 12):
        name = f"{scene:02d}"
        reference = next(DESIGN.glob(f"{name}_*.png"))
        with Image.open(reference) as original:
            width, height = original.size
            size = (width, height)
            reference_crop = (0, 0, width, height)
            actual_crop = reference_crop
            ppp = args.ppp
            if scene == 1:
                size, ppp = (1040, 265), 1.0
                reference_crop = (200, 550, 1240, 815)
                actual_crop = (0, 0, 1040, 265)
            elif scene == 2:
                # A presentation sheet is not an application layout. Capture actual components
                # for review; never score the gallery against the annotated design board.
                ppp = 1.0
                reference_crop = actual_crop = None
            elif scene == 3:
                ppp = args.ribbon_ppp
                reference_crop = actual_crop = (0, 0, width, 325)
            if reference_crop is not None:
                original.crop(reference_crop).save(dirs["reference"] / f"{name}.png")
        raw = dirs["raw"] / f"{name}.png"
        script = dirs["scenes"] / f"{name}.jsonl"
        script.write_text(json.dumps({"udaQuestScene": scene, "width": size[0] / ppp,
                                      "height": size[1] / ppp, "ppp": ppp}) + "\n" +
                          json.dumps({"shot": str(raw)}) + "\n", encoding="utf-8")
        row = {"scene": name, "reference": reference.name, "pixels": size,
               "ppp": ppp, "dpi_verified": scene == 1,
               "reference_crop": reference_crop, "actual_crop": actual_crop}
        try:
            result = subprocess.run([str(binary), str(script)], cwd=ROOT, capture_output=True,
                                    text=True, errors="replace", timeout=120, check=False)
            (dirs["scenes"] / f"{name}.log").write_text(result.stdout + result.stderr, encoding="utf-8")
            row["exit_code"] = result.returncode
            if result.returncode or not raw.is_file():
                row["capture"] = "failed"
            else:
                with Image.open(raw) as image:
                    row["actual_pixels"] = image.size
                    if image.size != size:
                        row["capture"] = "size_mismatch"
                    elif actual_crop is None:
                        row["capture"] = "manual_review"
                    else:
                        image.crop(actual_crop).save(dirs["actual"] / f"{name}.png")
                        row["capture"] = "captured"
        except (OSError, subprocess.TimeoutExpired) as error:
            row.update(capture="failed", error=str(error))
        manifest.append(row)
        print(f"{name}: {row['capture']}", flush=True)
        (output / "capture_manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    comparison = subprocess.run([sys.executable, str(ROOT / "tools/visual/compare.py"),
                                 "--reference", str(dirs["reference"]),
                                 "--actual", str(dirs["actual"]), "--output", str(dirs["diff"])],
                                check=False)
    # Preserve compare.py's status; manual review and unverified DPI are not a pass.
    return comparison.returncode


if __name__ == "__main__":
    raise SystemExit(main())
