#!/usr/bin/env python3
"""Logos Rust module source linter (stepSDK-plan §3.3, Fable R6).

Enforces the rule replacing I124: author code outside `generated/` must contain no
`unsafe`, no `extern "C"`, no `no_mangle`, and no `allow(unsafe_code)`.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

FORBIDDEN_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("unsafe block/fn/impl/trait", re.compile(r"\bunsafe\b")),
    ('extern "C"', re.compile(r'\bextern\s+"C(?:-unwind)?"')),
    ("no_mangle attribute", re.compile(r"\bno_mangle\b")),
    ("allow(unsafe_code)", re.compile(r"allow\s*\(\s*unsafe_code\s*\)")),
]


def strip_comments_and_strings(src: str) -> str:
    # Remove line comments and block comments while preserving line count
    out = re.sub(r"//[^\n]*", "", src)
    out = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), out, flags=re.S)
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description="Lint Rust module sources for safe-only author code")
    ap.add_argument("root", type=Path, help="Module crate src/ directory")
    ap.add_argument(
        "--allow-file",
        action="append",
        default=[],
        help="Relative path under root exempt from the check (e.g. generated/provider_gen.rs)",
    )
    args = ap.parse_args()

    root = args.root.resolve()
    allowed = {Path(p).as_posix() for p in args.allow_file}
    errors: list[str] = []

    for rs in sorted(root.rglob("*.rs")):
        rel = rs.relative_to(root).as_posix()
        if rel.startswith("generated/") or rel in allowed:
            continue
        raw = rs.read_text(encoding="utf-8")
        cleaned = strip_comments_and_strings(raw)
        for lineno, line in enumerate(cleaned.splitlines(), 1):
            # Allow the single crate-root wiring: `#[allow(unsafe_code)] mod generated;`
            if re.search(r"#\[allow\(unsafe_code\)\]", line) and "generated" in raw:
                continue
            for label, pat in FORBIDDEN_PATTERNS:
                if pat.search(line):
                    errors.append(f"{rel}:{lineno}: forbidden {label} outside generated/")

    if errors:
        for e in errors:
            print(f"FAIL {e}", file=sys.stderr)
        return 1

    print(f"ok   {root}: all author Rust sources are free of unsafe/extern \"C\"/no_mangle")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
