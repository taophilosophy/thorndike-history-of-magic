#!/usr/bin/env python3
"""001-K3 复测脚本：A 轨 witness pages.jsonl vs B 轨 Xpdf pages.jsonl。

口径逐项复刻 results/001-k2-wave2/parity_once.py（l5／l6／l6k／字符覆盖／token 计数），
只把 A 轨目录换成待测产物，并补两项本任务验收指标：
  token 比＝A 每页 token 数中位 ÷ B 每页 token 数中位（K2 报「A 1,451／B 803」同法）；
  L6 中位＝逐页 cov_l6_b_over_a（|B∩A|/|B|）在文本页上的中位（K2 报 0.216316 同法）。

用法：
  python compare.py --a-dir <A 的 pages.jsonl 所在目录> --pages 1-30 --out summary.json
"""
import argparse, json, re, statistics, unicodedata
from collections import Counter
from pathlib import Path

PUNCT_BEFORE = re.compile(r"\s+([.,;:!?…])")
BRACKET_AFTER = re.compile(r"([(\[{])\s+")
HYPHEN_EOL = re.compile(r"-\s*\n\s*")
DASHES = re.compile(r"[\u2010\u2011\u2012\u2013\u2014\u2015]")
EDGE = ".,;:!?…\"'“”‘’()[]{},-–—*†‡§¶¹²³⁴⁵⁶⁷⁸⁹⁰"
QUOTE_CHARS = "\"'“”‘’"
SPACE_BEFORE_QUOTE = re.compile(r"[ \t]+(?=[" + QUOTE_CHARS + r"])")
SPACE_AFTER_QUOTE = re.compile(r"(?<=[" + QUOTE_CHARS + r"])[ \t]+")
SPACE_ROUND_HYPHEN = re.compile(r"[ \t]*([-\u00ad\u2010\u2011])[ \t]*")
PUNCT_SPLIT = re.compile(r"([^\w\s])")


def nfc(s):
    return unicodedata.normalize("NFC", s.replace("\r\n", "\n").replace("\r", "\n"))


def l5(s):
    s = nfc(s)
    s = PUNCT_BEFORE.sub(r"\1", s)
    s = BRACKET_AFTER.sub(r"\1", s)
    return re.sub(r"\s+", " ", s).strip()


def lex(s):
    s = nfc(s)
    s = HYPHEN_EOL.sub("", s)
    s = DASHES.sub("-", s)
    parts = []
    for w in re.sub(r"\s+", " ", s).strip().split():
        for p in w.split("-"):
            p = p.strip(EDGE)
            if p:
                parts.append(p)
    return " ".join(parts)


def l6k(s):
    s = nfc(s)
    s = HYPHEN_EOL.sub("", s)
    s = SPACE_BEFORE_QUOTE.sub("", s)
    s = SPACE_AFTER_QUOTE.sub("", s)
    s = PUNCT_BEFORE.sub(r"\1", s)
    s = BRACKET_AFTER.sub(r"\1", s)
    s = SPACE_ROUND_HYPHEN.sub(r"\1", s)
    s = PUNCT_SPLIT.sub(r" \1 ", s)
    return re.sub(r"\s+", " ", s).strip()


def toks(s):
    return Counter(s.split())


def cover_pair(ca, cb):
    ab = (ca & cb).total()
    a = (ab / sum(ca.values())) if ca else None
    b = (ab / sum(cb.values())) if cb else None
    return a, b


def chars_bag(s):
    return Counter(ch for ch in nfc(s) if ch.isalnum())


def load_pages(path):
    rows = {}
    for line in Path(path).open(encoding="utf-8"):
        r = json.loads(line)
        rows[r["scan_page"]] = r
    return rows


def parse_range(spec, total):
    if not spec:
        return list(range(1, total + 1))
    out = []
    for part in spec.split(","):
        if "-" in part:
            a, b = part.split("-")
            out.extend(range(int(a), int(b) + 1))
        else:
            out.append(int(part))
    return out


def q(vals, p):
    v = sorted(vals)
    return round(v[min(len(v) - 1, int(round(p * (len(v) - 1))))], 6) if v else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--a-dir", required=True)
    ap.add_argument("--b-dir", default="_sources/critical/textlayer_b")
    ap.add_argument("--copy", default="vol4_1934_spread")
    ap.add_argument("--pages", default="")
    ap.add_argument("--out", default="")
    args = ap.parse_args()

    a_rows = load_pages(Path(args.a_dir) / "pages.jsonl")
    b_rows = load_pages(Path(args.b_dir) / args.copy / "pages.jsonl")
    pages = sorted(p for p in parse_range(args.pages, max(a_rows)) if p in a_rows and p in b_rows)
    rows = []
    for p in pages:
        at = nfc(a_rows[p].get("text", ""))
        bt = nfc(b_rows[p].get("text", ""))
        ca, cb = toks(at), toks(bt)
        r = dict(scan_page=p, chars_a=len(at), chars_b=len(bt),
                 tokens_a=sum(ca.values()), tokens_b=sum(cb.values()),
                 short_a=sum(v for k, v in ca.items() if len(k) <= 2),
                 status_a=a_rows[p].get("status"))
        if not ca and not cb:
            for k in ("cov_l5_b_over_a", "cov_l6_b_over_a", "cov_l6k_b_over_a", "cov_char_b_over_a"):
                r[k] = 1.0
        elif not ca or not cb:
            for k in ("cov_l5_b_over_a", "cov_l6_b_over_a", "cov_l6k_b_over_a", "cov_char_b_over_a"):
                r[k] = 0.0
        else:
            r["cov_l5_b_over_a"] = round(cover_pair(toks(l5(at)), toks(l5(bt)))[1], 6)
            r["cov_l6_b_over_a"] = round(cover_pair(toks(lex(at)), toks(lex(bt)))[1], 6)
            r["cov_l6k_b_over_a"] = round(cover_pair(toks(l6k(at)), toks(l6k(bt)))[1], 6)
            r["cov_char_b_over_a"] = round(cover_pair(chars_bag(at), chars_bag(bt))[1], 6)
        rows.append(r)

    text = [r for r in rows if r["tokens_a"] and r["tokens_b"]]
    ta = [r["tokens_a"] for r in text]
    tb = [r["tokens_b"] for r in text]
    med_a = statistics.median(ta) if ta else None
    med_b = statistics.median(tb) if tb else None
    l6_vals = [r["cov_l6_b_over_a"] for r in text]
    l6k_vals = [r["cov_l6k_b_over_a"] for r in text]
    char = [r["cov_char_b_over_a"] for r in text]
    short = sum(r["short_a"] for r in text)
    tot_a = sum(ta)
    summary = dict(
        a_dir=args.a_dir, pages=pages[0] if pages else None, pages_n=len(pages),
        text_pages=len(text),
        tokens_a_total=tot_a, tokens_b_total=sum(tb),
        tokens_a_median=med_a, tokens_b_median=med_b,
        token_ratio=(round(med_a / med_b, 4) if med_a and med_b else None),
        short_token_share=(round(100 * short / tot_a, 2) if tot_a else None),
        l6_median=round(statistics.median(l6_vals), 6) if l6_vals else None,
        l6_p10=q(l6_vals, 0.10), l6_min=round(min(l6_vals), 6) if l6_vals else None,
        l6_ge098_share=round(100 * sum(v >= 0.98 for v in l6_vals) / len(l6_vals), 2) if l6_vals else None,
        l6k_median=round(statistics.median(l6k_vals), 6) if l6k_vals else None,
        l5_median=round(statistics.median([r["cov_l5_b_over_a"] for r in text]), 6) if text else None,
        char_median=round(statistics.median(char), 6) if char else None,
        char_min=round(min(char), 6) if char else None,
    )
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    if args.out:
        Path(args.out).write_text(json.dumps(dict(summary=summary, rows=rows), ensure_ascii=False, indent=2),
                                  encoding="utf-8")
        Path(args.out).with_suffix(".jsonl").write_text(
            "".join(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n" for r in rows), encoding="utf-8")


if __name__ == "__main__":
    main()
