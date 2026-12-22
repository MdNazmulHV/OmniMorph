#!/usr/bin/env python3
"""Extract a slim catalog.json from src/lib/catalog.gen.ts.

Run from apps/web:  python3 tools/extract-catalog.py
Only slug, title, description, category and input/output extensions are kept,
plus an honest status field:
  live    - runs in the browser today (Canvas PNG/JPG/WebP conversion, resize)
  partial - a simpler browser version runs today (quality recompression)
  planned - registry entry only, no working engine yet
"""
import json
import re
import sys
from pathlib import Path

WEB_DIR = Path(__file__).resolve().parent.parent
SOURCE = WEB_DIR / "src" / "lib" / "catalog.gen.ts"
OUTPUT = WEB_DIR / "catalog.json"

LIVE = {
    "convert-jpg-to-png", "convert-jpg-to-webp",
    "convert-png-to-jpg", "convert-png-to-webp",
    "convert-webp-to-jpg", "convert-webp-to-png",
    "img-resize",
}
PARTIAL = {"img-compress-smart"}


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    marker = "export const TOOL_CATALOG"
    start = text.index(marker)
    array_start = text.index("= [", start) + 2
    # Bracket-match to the end of the array, ignoring brackets inside strings.
    depth = 0
    in_string = False
    escaped = False
    end = None
    for i in range(array_start, len(text)):
        ch = text[i]
        if in_string:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_string = False
            continue
        if ch == '"':
            in_string = True
        elif ch == "[":
            depth += 1
        elif ch == "]":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    if end is None:
        print("Could not find end of TOOL_CATALOG array", file=sys.stderr)
        return 1

    tools = json.loads(text[array_start:end])
    slim = []
    for tool in tools:
        slug = tool["slug"]
        status = "live" if slug in LIVE else "partial" if slug in PARTIAL else "planned"
        slim.append({
            "slug": slug,
            "title": tool["title"],
            "description": tool["description"],
            "category": tool["category"],
            "input_exts": tool.get("input_exts", []),
            "output_exts": tool.get("output_exts", []),
            "status": status,
        })

    payload = {
        "generated_from": "src/lib/catalog.gen.ts",
        "count": len(slim),
        "live_count": sum(1 for t in slim if t["status"] == "live"),
        "partial_count": sum(1 for t in slim if t["status"] == "partial"),
        "tools": slim,
    }
    OUTPUT.write_text(json.dumps(payload, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"Wrote {OUTPUT}: {len(slim)} tools, "
          f"{payload['live_count']} live, {payload['partial_count']} partial, "
          f"{len(slim) - payload['live_count'] - payload['partial_count']} planned")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
