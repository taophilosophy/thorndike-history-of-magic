#!/usr/bin/env python3
"""一次性探针：量 vol4_1934_spread 逐字形定位下「估算间距」的分布。

目的：为 witness.rs 的跨 span 拼接阈值 k 取值提供实测依据。
口径：est_width 与 witness.rs 的 estimate_width 同表（空格 0.25、大写 0.68、
小写/数字 0.5、ASCII 标点 0.35、>=U+2E80 1.0、其余 0.55，单位 em）。
对同一行相邻字符对：dt = x_next - x_cur（真实推进，em）；est = est_width(c)；
est_gap = dt - est。用 MuPDF 的 words 分词作词界真值（同 block/line 序号对齐）。
输出：同目录 probe_gap.json。
"""
import json
from collections import Counter, defaultdict
from pathlib import Path

import pymupdf

PDF = "_sources/vol4_1934_spread.pdf"
OUT = Path("specs/001-critical-en-base-text/results/001-k3-vol4fix/scripts/probe_gap.json")
PAGES = range(1, 31)


def est_em(c):
    if c in (" ", "\t"):
        return 0.25
    if c.isupper():
        return 0.68
    if c.islower() or c.isdigit():
        return 0.5
    if c in r"""!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~""":
        return 0.35
    if ord(c) >= 0x2E80:
        return 1.0
    return 0.55


def main():
    doc = pymupdf.open(PDF)
    intra, inter = [], []
    intra_by_char = defaultdict(list)
    inter_by_char = defaultdict(list)
    n_pairs = 0
    for pno in PAGES:
        page = doc[pno - 1]
        raw = page.get_text("rawdict")
        words = page.get_text("words")  # x0,y0,x1,y1,word,block,line,wordno
        by_line = defaultdict(list)
        for w in words:
            by_line[(w[5], w[6])].append((w[0], w[4]))
        for bno, b in enumerate(raw["blocks"]):
            for lno, line in enumerate(b.get("lines", [])):
                chars = []
                size = None
                for span in line["spans"]:
                    size = span["size"]
                    for ch in span["chars"]:
                        if ch["c"].strip():
                            chars.append((ch["origin"][0], ch["c"]))
                if len(chars) < 2 or not size:
                    continue
                ws = sorted(by_line.get((bno, lno), []))
                if not ws:
                    continue
                # 用 words 的 x0 标出词界：字符 x 落在某 word 的 x0 上（±0.3pt）即为该词首
                wstarts = [x0 for x0, _ in ws]
                # 逐对判界：若下一个字符 x 接近某词首且当前字符是上一词的末字符
                boundary_idx = set()
                ci = 0
                for _x0, wtext in ws:
                    ci += len([c for c in wtext if c.strip()])
                    boundary_idx.add(ci)  # 第 ci 个字符（0 基）是下一词首
                for i in range(len(chars) - 1):
                    x0, c0 = chars[i]
                    x1, _c1 = chars[i + 1]
                    dt = (x1 - x0) / size
                    g = dt - est_em(c0)
                    if (i + 1) in boundary_idx:
                        inter.append(g)
                        inter_by_char[c0].append(g)
                    else:
                        intra.append(g)
                        intra_by_char[c0].append(g)
                    n_pairs += 1
    doc.close()

    def q(vals, p):
        v = sorted(vals)
        return round(v[min(len(v) - 1, int(round(p * (len(v) - 1))))], 4) if v else None

    def stat(vals):
        if not vals:
            return None
        return dict(n=len(vals), min=round(min(vals), 4), p01=q(vals, 0.01), p05=q(vals, 0.05),
                    p10=q(vals, 0.10), p50=q(vals, 0.50), p90=q(vals, 0.90), p95=q(vals, 0.95),
                    p99=q(vals, 0.99), max=round(max(vals), 4))

    widest_intra = sorted(intra_by_char.items(), key=lambda kv: -max(kv[1]))[:12]
    narrowest_inter = sorted(inter_by_char.items(), key=lambda kv: min(kv[1]))[:12]
    result = dict(pages=list(PAGES), pairs=n_pairs,
                  intra_word=stat(intra), inter_word=stat(inter),
                  intra_worst_chars=[(c, round(max(v), 4), len(v)) for c, v in widest_intra],
                  inter_tightest_chars=[(c, round(min(v), 4), len(v)) for c, v in narrowest_inter],
                  share_intra=round(len(intra) / max(1, n_pairs), 4))
    OUT.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
