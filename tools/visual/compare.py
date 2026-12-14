"""Compare native-size captures against explicitly prepared reference crops."""
import argparse
import json
from pathlib import Path
import numpy as np
from PIL import Image
from skimage.metrics import structural_similarity

def main():
    p = argparse.ArgumentParser()
    p.add_argument("--reference", type=Path, required=True)
    p.add_argument("--actual", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--threshold", type=float, default=.98)
    a = p.parse_args()
    a.output.mkdir(parents=True, exist_ok=True)
    rows = []
    for i in range(1, 12):
        name = f"{i:02d}.png"
        ref, actual = a.reference / name, a.actual / name
        row = {"mockup": name, "status": "missing"}
        if ref.is_file() and actual.is_file():
            x = np.asarray(Image.open(ref).convert("RGB"))
            y = np.asarray(Image.open(actual).convert("RGB"))
            if x.shape != y.shape:
                row.update(status="size_mismatch", reference=list(x.shape), actual=list(y.shape))
            elif min(x.shape[:2]) < 7:
                row.update(status="invalid_dimensions")
            else:
                delta = np.abs(x.astype(np.int16)-y.astype(np.int16))
                score = float(structural_similarity(x,y,channel_axis=2,data_range=255))
                row.update(status="pass" if score >= a.threshold else "fail", ssim=score,
                           changed_pixels=float(np.any(delta != 0,axis=2).mean()))
                Image.fromarray(np.clip(delta*4,0,255).astype(np.uint8)).save(a.output / name)
                Image.fromarray(((x.astype(np.uint16)+y.astype(np.uint16))//2).astype(np.uint8)).save(a.output / f"{i:02d}-overlay.png")
        rows.append(row)
    (a.output/"report.json").write_text(json.dumps(rows,indent=2),encoding="utf-8")
    print(json.dumps(rows,indent=2))
    return 0 if all(r["status"]=="pass" for r in rows) else 1

if __name__ == "__main__":
    raise SystemExit(main())
