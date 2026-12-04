# charsets/

## `common-chinese-2048.txt`
Fixed **2048-character** Chinese output charset. One Unicode scalar per line. **NFC**; no combining; no fullwidth/halfwidth; no duplicate; no NFC conflict; no whitespace. Built-in; versioned; sha256-pinned; offline; **not runtime-downloaded**; not from system font; app-internal. These are **aliases**, not words, need not form meaningful Chinese. (Custom Output may use any member; natural sentences carry entropy risk — see `docs/SECURITY.md`.)

- `output_charset`: `common-chinese-2048`
- `output_charset_version`: `1.0.0`
- `output_charset_sha256`: see `common-chinese-2048.sha256` (also recorded in tables)
- `output_normalization`: `NFC`

## Source (reproducible, checked)
- **《通用规范汉字表》 (Table of General Standard Chinese Characters, 2013)**, 8105 chars, official order.
- Vendored source: `vendor/The-Table-of-General-Standard-Chinese-Characters-8105.txt` (one char per line), from `https://github.com/iDvel/The-Table-of-General-Standard-Chinese-Characters` (`1-8105纯汉字（按顺序排列）.txt`).
- **Policy:** simplified-Chinese standard forms (规范字). No traditional-variant outputs. (Unicode variants/traditional/fullwidth inputs rejected at match time.) Exact policy documented; reproducible.
- **Generation:** `python3 app/tools/build_charset.py` (or `app/tools/build_charset.py`). Deterministic rule: first **2047** in official order + forced inclusion of required custom-output test-vector chars not already present (incl. `爱`, `我是老师爱吃大米不要你管`), trim/pad to exactly 2048 from official order; automated checks; writes `common-chinese-2048.txt` + `common-chinese-2048.sha256`.
- **Automated checks** (also in Rust `load_charset` + tests): count==2048; no dup; single scalar; NFC; no combining; no fullwidth/halfwidth; no space/separator; sha256 match; required custom-output chars present.

Concrete final list source is DEVELOPMENT_PLAN "后续待决策" #1, but a reproducible checked list is fixed for Phase 1 here; pinned sha256 + version + source + reproducible generator.
