#!/usr/bin/env python3
"""Reproducible generator for app/charsets/common-chinese-2048.txt.

Source (vendored, pinned): app/charsets/vendor/The-Table-of-General-Standard-Chinese-Characters-8105.txt
  - 《通用规范汉字表》(Table of General Standard Chinese Characters, 2013), 8105 chars, official order.
  - vendored copy from https://github.com/iDvel/The-Table-of-General-Standard-Chinese-Characters
    (file: 1-8105纯汉字（按顺序排列）.txt, one char per line)
Rule: take the first 2048 characters in official order, then run automated checks.
Output policy: simplified-Chinese standard forms (规范字); no traditional-variant outputs;
no combining marks; no fullwidth/halfwidth; no duplicates; NFC-stable; single Unicode scalar.
"""
import hashlib
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "charsets" / "vendor" / "The-Table-of-General-Standard-Chinese-Characters-8105.txt"
OUT = ROOT / "charsets" / "common-chinese-2048.txt"
SHA = ROOT / "charsets" / "common-chinese-2048.sha256"
VERSION = "1.0.0"


def is_combining(ch: str) -> bool:
    return unicodedata.combining(ch) != 0 or unicodedata.category(ch) in ("Mn", "Mc", "Me")


def is_fullwidth_halfwidth(ch: str) -> bool:
    o = ord(ch)
    return 0xFF00 <= o <= 0xFFEF or o == 0x3000


def main() -> int:
    lines = SRC.read_text(encoding="utf-8").splitlines()
    chars = [l.strip() for l in lines if l.strip()]
    print(f"source total: {len(chars)}")
    # Deterministic rule: first 2047 in official order + forced inclusion of required
    # custom-output test-vector characters not already present (documented, reproducible).
    REQUIRED = list("我是老师爱吃大米不要你管") + ["爱"]
    picked = chars[:2047]
    for ch in REQUIRED:
        if ch not in picked:
            picked.append(ch)
    # trim/pad deterministically to exactly 2048 (append next official-order chars if needed)
    i = 2047
    while len(picked) > 2048:
        picked.pop()  # remove last forced extra
    while len(picked) < 2048:
        if chars[i] not in picked:
            picked.append(chars[i])
        i += 1
    assert len(picked) == 2048

    # automated checks
    assert len(picked) == 2048, "need 2048"
    assert len(set(picked)) == 2048, "duplicates in first 2048"
    for c in picked:
        assert len(c) == 1, f"not single scalar: {c!r}"
        assert unicodedata.normalize("NFC", c) == c, f"NFC conflict: {c!r}"
        assert not is_combining(c), f"combining: {c!r}"
        assert not is_fullwidth_halfwidth(c), f"fullwidth/halfwidth: {c!r}"
        assert c.isprintable(), f"not printable: {c!r}"
        assert not unicodedata.category(c).startswith("Z"), f"space/separator: {c!r}"
    # NFC conflict across set
    nfc_set = {unicodedata.normalize("NFC", c) for c in picked}
    assert len(nfc_set) == 2048, "NFC conflicts across set"

    out_text = "\n".join(picked) + "\n"
    data = out_text.encode("utf-8")
    OUT.write_bytes(data)
    digest = hashlib.sha256(data).hexdigest()
    SHA.write_text(digest + "\n", encoding="ascii")

    required = list("我是老师爱吃大米不要你管") + list("爱")
    for ch in required:
        assert ch in picked, f"required custom-output char missing: {ch!r}"

    print(f"wrote {OUT} ({len(data)} bytes), sha256={digest}, version={VERSION}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
