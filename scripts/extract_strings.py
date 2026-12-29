#!/usr/bin/env python3
"""List candidate user-facing string literals for translation, per file."""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "crates", "litscast-rune", "src")

LIT = re.compile(r'"((?:[^"\\]|\\.)*)"')
SKIP_PREFIX = ("settings", "cover.", "stream.", "recording.", "wizard:", "transport", "menu/", "output/")


def main(patterns):
    seen = set()
    for pat in patterns:
        for path in sorted(glob.glob(os.path.join(SRC, pat))):
            rel = os.path.relpath(path, SRC).replace("\\", "/")
            out = []
            for m in LIT.finditer(open(path, encoding="utf-8").read()):
                s = m.group(1)
                if len(s) < 2 or "/" in s or s.startswith(SKIP_PREFIX):
                    continue
                if not re.search(r"[A-Za-z]{2}", s):
                    continue
                if s.islower() and " " not in s:
                    continue
                if s in seen:
                    continue
                seen.add(s)
                out.append(s)
            if out:
                print(f"## {rel} ({len(out)})")
                print(" | ".join(out))


if __name__ == "__main__":
    main(sys.argv[1:] or ["settings.rs", "settings/*.rs"])
