#!/usr/bin/env python3
"""Lucide icons for the Android app and the mockup, from one list of names.

    npm i lucide-static            # anywhere outside the repository
    python3 mobile/tools/icons.py <…>/node_modules/lucide-static/icons

Android has no icon set in the platform, and Google's Compose one is a 30 MB dependency, so
the ones used are kept as vector drawables. iOS uses SF Symbols and needs nothing from here.
"""

import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRAWABLES = ROOT / "mobile/android/app/src/main/res/drawable"
MOCKUP = ROOT / "docs/mobile/mockup/icons.js"

ICONS = """house search library disc-3 users settings play pause skip-back skip-forward
shuffle repeat repeat-1 heart thumbs-down ellipsis-vertical list-music mic-vocal chevron-down
chevron-left chevron-right x plus download check timer share-2 radio user circle-user
trash-2 log-out history mic triangle-alert cloud-off refresh-cw copy music list-plus list-end
circle-check arrow-down-to-line grip-vertical""".split()

# Drawn solid: outlined, a play button reads as empty.
SOLID = {"play", "pause", "skip-back", "skip-forward"}
# Both, for on and off.
ALSO_SOLID = {"heart", "thumbs-down"}


def num(v):
    return f"{float(v):.3f}".rstrip("0").rstrip(".")


def path_of(e):
    """An SVG shape as path data."""
    tag, a = e.tag.split("}")[-1], e.attrib
    f = lambda k, d=0.0: float(a.get(k, d))
    if tag == "path":
        return a["d"]
    if tag in ("circle", "ellipse"):
        rx, ry = (f("r"), f("r")) if tag == "circle" else (f("rx"), f("ry"))
        x, y = f("cx"), f("cy")
        return f"M{num(x - rx)} {num(y)}a{num(rx)} {num(ry)} 0 1 0 {num(2 * rx)} 0a{num(rx)} {num(ry)} 0 1 0 {num(-2 * rx)} 0Z"
    if tag == "line":
        return f"M{num(f('x1'))} {num(f('y1'))}L{num(f('x2'))} {num(f('y2'))}"
    if tag in ("polyline", "polygon"):
        n = re.findall(r"-?[\d.]+", a["points"])
        return "M" + "L".join(f"{num(x)} {num(y)}" for x, y in zip(n[::2], n[1::2])) + ("Z" if tag == "polygon" else "")
    if tag == "rect":
        x, y, w, h = f("x"), f("y"), f("width"), f("height")
        r = min(float(a.get("rx", a.get("ry", 0))), w / 2, h / 2)
        if not r:
            return f"M{num(x)} {num(y)}h{num(w)}v{num(h)}h{num(-w)}Z"
        c = lambda dx, dy: f"a{num(r)} {num(r)} 0 0 1 {num(dx)} {num(dy)}"
        return f"M{num(x + r)} {num(y)}h{num(w - 2 * r)}{c(r, r)}v{num(h - 2 * r)}{c(-r, r)}h{num(2 * r - w)}{c(-r, -r)}v{num(2 * r - h)}{c(r, -r)}Z"
    raise SystemExit(f"unknown shape {tag}")


def drawable(paths, solid):
    fill = '\n        android:fillColor="#FFFFFFFF"' if solid else ""
    body = "".join(
        f"""    <path{fill}
        android:pathData="{p}"
        android:strokeColor="#FFFFFFFF"
        android:strokeLineCap="round"
        android:strokeLineJoin="round"
        android:strokeWidth="2" />
"""
        for p in paths
    )
    return f"""<?xml version="1.0" encoding="utf-8"?>
<!-- Lucide, ISC. Made by mobile/tools/icons.py. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="24dp"
    android:height="24dp"
    android:viewportWidth="24"
    android:viewportHeight="24">
{body}</vector>
"""


def main():
    source = Path(sys.argv[1])
    DRAWABLES.mkdir(parents=True, exist_ok=True)
    sheet = {}
    for name in ICONS:
        paths = [path_of(e) for e in ET.parse(source / f"{name}.svg").getroot()]
        sheet[name] = {"d": paths, "solid": name in SOLID}
        file = "ic_" + name.replace("-", "_")
        (DRAWABLES / f"{file}.xml").write_text(drawable(paths, name in SOLID))
        if name in ALSO_SOLID:
            (DRAWABLES / f"{file}_fill.xml").write_text(drawable(paths, True))
    MOCKUP.write_text("// Lucide, ISC. Made by mobile/tools/icons.py.\nconst ICONS = " + json.dumps(sheet) + ";\n")
    print(f"{len(ICONS)} icons")


if __name__ == "__main__":
    main()
