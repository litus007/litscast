#!/usr/bin/env python3
"""Build the Litscast icon set from the supplied artwork.

Removes the white background around the rounded tile, crops to the tile and
exports every size the project uses (PNG, SVG wrapper and ICO).
"""
import os
import sys
from collections import deque
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, ".cloud-attachments",
                   "cd56deb82b42e895115a6a98a5929a6a0e0bf4b476b0b0cb3c42c3e028d914ca.jpg")


def remove_white(img, tol=28):
    """Flood-fill from the border and clear near-white background pixels."""
    img = img.convert("RGBA")
    w, h = img.size
    px = img.load()
    seen = bytearray(w * h)
    q = deque()
    for x in range(w):
        q.append((x, 0)); q.append((x, h - 1))
    for y in range(h):
        q.append((0, y)); q.append((w - 1, y))
    while q:
        x, y = q.popleft()
        if x < 0 or y < 0 or x >= w or y >= h:
            continue
        i = y * w + x
        if seen[i]:
            continue
        r, g, b, a = px[x, y]
        if r >= 255 - tol and g >= 255 - tol and b >= 255 - tol:
            seen[i] = 1
            px[x, y] = (r, g, b, 0)
            q.append((x + 1, y)); q.append((x - 1, y))
            q.append((x, y + 1)); q.append((x, y - 1))
    # Soften the one-pixel fringe left around the tile.
    alpha = img.getchannel("A")
    edge = alpha.filter(ImageFilter.MinFilter(3))
    img.putalpha(edge)
    return img


def crop_to_tile(img):
    bbox = img.getchannel("A").getbbox()
    x0, y0, x1, y1 = bbox
    side = max(x1 - x0, y1 - y0)
    cx, cy = (x0 + x1) // 2, (y0 + y1) // 2
    half = side // 2
    return img.crop((cx - half, cy - half, cx + half, cy + half))


def save_png(img, rel, size):
    out = img.resize((size, size), Image.LANCZOS)
    path = os.path.join(ROOT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    out.save(path)
    print("png", rel)


def main():
    if not os.path.exists(SRC):
        sys.exit(f"source image not found: {SRC}")
    src = Image.open(SRC)
    logo = crop_to_tile(remove_white(src))
    master = logo.resize((1024, 1024), Image.LANCZOS)
    master.save(os.path.join(ROOT, "assets/litscast-logo.png"))
    print("png assets/litscast-logo.png")

    targets = {
        "website/public/img/icon-{s}.png": None,
        "docs/images/icon.png": [512],
    }
    for size in (16, 24, 32, 48, 64, 128, 192, 256, 512):
        save_png(master, f"website/public/img/icon-{size}.png", size)
    save_png(master, "website/public/img/apple-touch-icon.png", 180)
    save_png(master, "docs/images/icon.png", 512)

    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    imgs = [master.resize((s, s), Image.LANCZOS) for s in ico_sizes]
    os.makedirs(os.path.join(ROOT, "crates/litscast-rune/windows"), exist_ok=True)
    imgs[-1].save(os.path.join(ROOT, "crates/litscast-rune/windows/litscast.ico"),
                  format="ICO", sizes=[(s, s) for s in ico_sizes], append_images=imgs[:-1])
    print("ico crates/litscast-rune/windows/litscast.ico")
    fav = [master.resize((s, s), Image.LANCZOS) for s in (16, 32, 48, 64)]
    fav[-1].save(os.path.join(ROOT, "website/public/favicon.ico"),
                 format="ICO", sizes=[(s, s) for s in (16, 32, 48, 64)], append_images=fav[:-1])
    print("ico website/public/favicon.ico")
    # Window icon for the desktop app (Windows).
    save_png(master, "assets/windows/litscast-256.png", 256)


if __name__ == "__main__":
    main()
