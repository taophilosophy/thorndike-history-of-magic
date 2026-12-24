#!/usr/bin/env python3
"""001-K2 wave2 报告数字汇总（一次性）：从 parity/*.jsonl、logs、audit 汇总出报告用表。"""
import json, statistics
from collections import Counter
from pathlib import Path

RES = Path("specs/001-critical-en-base-text/results/001-k2-wave2")
MAN = json.load(open(RES / "manifest.json", encoding="utf-8"))
SUM = json.load(open(RES / "parity/summary.json", encoding="utf-8"))
NOOP = {c["copy_id"] for c in MAN["copies"] if c["text_layer_probe"] == "no"}


def pctl(vals, q):
    v = sorted(vals)
    if not v:
        return None
    return round(v[min(len(v) - 1, int(round(q * (len(v) - 1))))], 4)


def per_copy():
    out = {}
    for c in MAN["copies"]:
        cid = c["copy_id"]
        rows = [json.loads(x) for x in open(RES / "parity" / f"{cid}.jsonl", encoding="utf-8")]
        text = [r for r in rows if not r["blank_a"] and not r["blank_b"]]
        d = dict(volume=c["volume"], role=c["role"], copy_id=cid, pages=len(rows),
                 text_pages=len(text),
                 char_min=min((r["cov_char_b_over_a"] for r in text if r["cov_char_b_over_a"] is not None), default=None),
                 char_median=statistics.median([r["cov_char_b_over_a"] for r in text if r["cov_char_b_over_a"] is not None]) if text else None,
                 content_missing=sum("content_missing" in r["labels"] for r in rows),
                 one_side_empty=sum("one_side_empty" in r["labels"] for r in rows),
                 labels=dict(Counter(l for r in rows for l in r["labels"])))
        if text:
            for k, name in (("cov_l5_b_over_a", "l5"), ("cov_l6_b_over_a", "l6"), ("cov_l6k_b_over_a", "l6k"),
                            ("cov_l6s_b_over_a", "l6s")):
                vals = [r[k] for r in text if r[k] is not None]
                d[name] = dict(median=round(statistics.median(vals), 6), p10=pctl(vals, 0.10), p25=pctl(vals, 0.25),
                               p90=pctl(vals, 0.90), min=min(vals),
                               ge099=round(100 * sum(v >= 0.99 for v in vals) / len(vals), 2),
                               ge0985=round(100 * sum(v >= 0.985 for v in vals) / len(vals), 2),
                               ge095=round(100 * sum(v >= 0.95 for v in vals) / len(vals), 2),
                               lt090=round(100 * sum(v < 0.90 for v in vals) / len(vals), 2))
        out[cid] = d
    return out


def main():
    pc = per_copy()
    vals = {k: v for k, v in pc.items()}
    json.dump(dict(per_copy=vals, volumes=SUM["volumes"]), open(RES / "report_stats.json", "w", encoding="utf-8"),
              ensure_ascii=False, indent=2)
    # 打印紧凑表
    print("| 副本 | 卷 | 角色 | 页 | 文本页 | L5中位 | L6中位 | L6k中位 | L6 p10 | L6≥0.99% | L6<0.90% | 字符覆盖min | 缺内容页 |")
    for cid, d in vals.items():
        if d["text_pages"] == 0:
            print(f'| `{cid}` | {d["volume"]} | {d["role"]} | {d["pages"]} | 0 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | 0 |')
            continue
        print(f'| `{cid}` | {d["volume"]} | {d["role"]} | {d["pages"]} | {d["text_pages"]} | {d["l5"]["median"]} | '
              f'{d["l6"]["median"]} | {d["l6k"]["median"]} | {d["l6"]["p10"]} | {d["l6"]["ge099"]} | '
              f'{d["l6"]["lt090"]} | {d["char_min"]} | {d["content_missing"]} |')
    # 卷汇总
    print("\n卷汇总：")
    for vol in ("3", "4", "5", "7", "8"):
        cop = [d for d in vals.values() if str(d["volume"]) == vol]
        pages = sum(d["pages"] for d in cop)
        tp = sum(d["text_pages"] for d in cop)
        cm = sum(d["content_missing"] for d in cop)
        ose = sum(d["one_side_empty"] for d in cop)
        chmin = min((d["char_min"] for d in cop if d["char_min"] is not None), default=None)
        lbl = Counter()
        for d in cop:
            lbl.update(d["labels"])
        print(vol, "copies", len(cop), "pages", pages, "text", tp, "content_missing", cm,
              "one_side_empty", ose, "char_min", chmin, dict(lbl))
    # 逐卷字母数字量
    print("\nchar totals")
    for vol in ("3", "4", "5", "7", "8"):
        ca = sum(SUM["copies"][d["copy_id"]]["chars_a"] for d in vals.values() if str(d["volume"]) == vol)
        cb = sum(SUM["copies"][d["copy_id"]]["chars_b"] for d in vals.values() if str(d["volume"]) == vol)
        print(vol, ca, cb)


if __name__ == "__main__":
    main()
