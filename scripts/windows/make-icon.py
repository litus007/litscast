#!/usr/bin/env python3
"""Builds crates/litscast-rune/windows/litscast.ico from assets/litscast-logo.png.

    python scripts/windows/make-icon.py      (needs Pillow)
"""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets" / "litscast-logo.png"
OUT = ROOT / "crates" / "litscast-rune" / "windows" / "litscast.ico"
SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]


def main():
    logo = Image.open(SRC).convert("RGBA")
    imgs = [logo.resize((s, s), Image.LANCZOS) for s in SIZES]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    imgs[-1].save(OUT, format="ICO", sizes=[(s, s) for s in SIZES], append_images=imgs[:-1])
    print("ico", OUT)


if __name__ == "__main__":
    main()
