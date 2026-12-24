#!/usr/bin/env python3
"""回归对照：新二进制重抽的前 12 页 vs 既有 pages/*.jsonl（token 总数与文本逐页比对）。

用法：
  python regress.py --old <dir> --new <dir> --copies vol1_1923_umich vol6_arlima
"""
import argparse, json
from pathlib import Path


def load(path):
    return {json.loads(x)["scan_page"]: json.loads(x) for x in Path(path).open(encoding="utf-8") if x.strip()}


def toks(text):
    return len(text.split())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--old", default="specs/001-critical-en-base-text/results/001-k1-tool/pages")
    ap.add_argument("--new", required=True)
    ap.add_argument("--copies", nargs="+", default=["vol1_1923_umich", "vol6_arlima"])
    args = ap.parse_args()
    report = {}
    for cid in args.copies:
        old = load(Path(args.old) / f"{cid}.jsonl")
        new = load(Path(args.new) / f"{cid}.jsonl")
        pages = sorted(set(old) | set(new))
        diffs = []
        for p in pages:
            a, b = old.get(p), new.get(p)
            if a is None or b is None:
                diffs.append(dict(scan_page=p, missing=("old" if a is None else "new")))
                continue
            d = dict(scan_page=p, tokens_old=toks(a["text"]), tokens_new=toks(b["text"]),
                     chars_old=a["chars"], chars_new=b["chars"],
                     status_old=a["status"], status_new=b["status"], text_equal=a["text"] == b["text"])
            if d["tokens_old"] != d["tokens_new"] or d["chars_old"] != d["chars_new"] or not d["text_equal"]:
                suf = ""
                if not d["text_equal"]:
                    ot, nt = a["text"], b["text"]
                    i = next((i for i in range(min(len(ot), len(nt))) if ot[i] != nt[i]), min(len(ot), len(nt)))
                    suf = f" first_diff@{i}: old={ot[max(0, i-30):i+30]!r} new={nt[max(0, i-30):i+30]!r}"
                d["note"] = suf
                diffs.append(d)
        report[cid] = dict(pages=len(pages), token_total_old=sum(toks(r["text"]) for r in old.values()),
                           token_total_new=sum(toks(r["text"]) for r in new.values()),
                           diff_pages=len(diffs), diffs=diffs[:12])
    print(json.dumps(report, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
