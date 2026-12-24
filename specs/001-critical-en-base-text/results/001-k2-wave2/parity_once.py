#!/usr/bin/env python3
"""001-K2 wave2 一次性对拍脚本（A 轨 witness pages.jsonl vs B 轨 Xpdf 4.06 pages.jsonl）。

口径承 2026-12-24-k2-vi-i-ii.md 附录 A（逐项复刻），新增 ADR-0152 条 3.1 的 L6 层：
  l6  = 附录 A 的 `lex` 层（ADR-0152 四行已用其作 L6 代理，见条 3.4.1 附表说明）；本批作
        L6（代理）列，与 ADR 表逐项可比。
  l6s = 按 ADR-0152 条 3.1.1 ①② 的最小实现（引号旁空格删除＋行末连字符接合＋连字符两侧
        空格删除；不做词缘标点剥离、不拆复合词）。作敏感性对照：若 K3 正式 L6 取最小实现，
        门槛须按此列重定。
输出：results/001-k2-wave2/parity/<copy_id>.jsonl（逐页）
      results/001-k2-wave2/parity/summary.json（逐本＋逐卷）
"""
import json, re, statistics, sys, time, unicodedata
from collections import Counter
from pathlib import Path

ROOT = Path(".")
A_DIR = ROOT / "_sources/critical/textlayer_a"
B_DIR = ROOT / "_sources/critical/textlayer_b"
RES = ROOT / "specs/001-critical-en-base-text/results/001-k2-wave2"
OUT = RES / "parity"
MANIFEST = json.load(open(RES / "manifest.json", encoding="utf-8"))

PUNCT_BEFORE = re.compile(r"\s+([.,;:!?…])")
BRACKET_AFTER = re.compile(r"([(\[{])\s+")
HYPHEN_EOL = re.compile(r"-\s*\n\s*")
DASHES = re.compile(r"[\u2010\u2011\u2012\u2013\u2014\u2015]")
EDGE = ".,;:!?…\"'“”‘’()[]{},-–—*†‡§¶¹²³⁴⁵⁶⁷⁸⁹⁰"
QUOTE_CHARS = "\"'“”‘’"
SPACE_BEFORE_QUOTE = re.compile(r"[ \t]+(?=[" + QUOTE_CHARS + r"])")
SPACE_AFTER_QUOTE = re.compile(r"(?<=[" + QUOTE_CHARS + r"])[ \t]+")
SPACE_ROUND_HYPHEN = re.compile(r"[ \t]*([-\u00ad\u2010\u2011])[ \t]*")


def crlf(s):
    return s.replace("\r\n", "\n").replace("\r", "\n")


def nfc(s):
    return unicodedata.normalize("NFC", crlf(s))


def l5(s):
    s = nfc(s)
    s = PUNCT_BEFORE.sub(r"\1", s)
    s = BRACKET_AFTER.sub(r"\1", s)
    return re.sub(r"\s+", " ", s).strip()


def quote_trim(s):
    out = []
    for w in l5(s).split():
        w2 = w.strip(EDGE)
        if w2:
            out.append(w2)
    return " ".join(out)


def lex(s):
    """L6 代理（ADR-0152 四行同款）：去连字符断词、拆连字符复合词、剥词缘标点与脚注符号。"""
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


def l6s(s):
    """ADR-0152 条 3.1.1 ①② 的最小实现（敏感性对照的下界）。"""
    s = nfc(s)
    s = SPACE_BEFORE_QUOTE.sub("", s)
    s = SPACE_AFTER_QUOTE.sub("", s)
    s = HYPHEN_EOL.sub("", s)
    s = SPACE_ROUND_HYPHEN.sub(r"\1", s)
    return re.sub(r"\s+", " ", s).strip()


PUNCT_SPLIT = re.compile(r"([^\w\s])")


def l6k(s):
    """ADR-0152 条 3.1.1 的本批正式实现（①②③ 全做，标点仍计入分母）：

    ① 引号旁空格删除（`“”‘’"`）；② 行末连字符接合＋连字符两侧空格删除；
    ③ 词界归一：字母与标点／数字之间不并——即把标点拆成独立 token（`fiery,not`
    与 `fiery ,not` 两侧同形），字母／字母间不插空格（不拆复合词以外的东西）。
    另承 L5 的标点前空格归一（`past .`→`past.`），因该形态属同一“空白切错边界”。
    """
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


def r6(x):
    return None if x is None else round(x, 6)


def cover_pair(ca, cb):
    ab = (ca & cb).total()
    a = (ab / sum(ca.values())) if ca else None
    b = (ab / sum(cb.values())) if cb else None
    return a, b


def lines_counter(s):
    return Counter(x.strip() for x in nfc(s).split("\n") if x.strip())


def line_cover(cb, ca):
    if not cb:
        return 1.0
    return sum((cb & ca).values()) / sum(cb.values())


def chars_bag(s):
    return Counter(ch for ch in nfc(s) if ch.isalnum())


def bigrams(s):
    t = lex(s).split()
    return Counter(zip(t, t[1:]))


def core_missing(a, b):
    da = toks(lex(a))
    db = toks(lex(b))
    diff = db - da
    words = [w for w in diff if len(w) >= 3 and any(ch.isalpha() for ch in w) and not w.isdigit()]
    return sum(diff[w] for w in words), words[:12], sum(diff.values())


COV_KEYS = ("cov_a_over_b", "cov_b_over_a", "cov_l5_a_over_b", "cov_l5_b_over_a",
            "cov_l6_a_over_b", "cov_l6_b_over_a", "cov_l6k_a_over_b", "cov_l6k_b_over_a",
            "cov_l6s_a_over_b", "cov_l6s_b_over_a",
            "cov_char_a_over_b", "cov_char_b_over_a", "bigram_a_over_b", "bigram_b_over_a")


def classify(a, b, rec):
    labels = []
    if rec["exact_l1"]:
        return labels, {}
    ca, cb = toks(nfc(a)), toks(nfc(b))
    if not ca and not cb:
        return labels, {}
    if not ca or not cb:
        return ["content_missing", "one_side_empty"], {"one_side_empty": True}
    lb, la = toks(l5(b)), toks(l5(a))
    miss_raw = (cb - ca).total()
    miss_l5 = (lb - la).total()
    miss_q = (toks(quote_trim(b)) - toks(quote_trim(a))).total()
    miss_hy = (toks(HYPHEN_EOL.sub("", l5(b)).replace(" - ", "-"))
               - toks(HYPHEN_EOL.sub("", l5(a)).replace(" - ", "-"))).total()
    total_b = sum(lb.values()) or 1
    if miss_raw and miss_l5 <= 0.7 * miss_raw:
        labels.append("punct_space")
    if miss_l5 and miss_q <= 0.7 * miss_l5:
        labels.append("quote_space")
    if HYPHEN_EOL.search(nfc(b)) and miss_l5 and miss_hy <= 0.95 * miss_l5:
        labels.append("hyphen_eol")
    if (rec["cov_l6_b_over_a"] or 0) >= 0.999 and (rec["bigram_b_over_a"] or 0) < 0.90 and total_b >= 30:
        labels.append("footnote_reorder")
    n_missing, sample, miss_lex = core_missing(a, b)
    lex_b = rec["cov_l6_b_over_a"] or 1.0
    if lex_b < 0.995:
        if (rec["cov_char_b_over_a"] or 0) >= 0.99:
            labels.append("token_boundary")
        elif n_missing >= max(2, 0.002 * total_b):
            labels.append("content_missing")
            return labels, {"content_missing_tokens": n_missing, "missing_core_sample": sample,
                            "miss_lex_tokens": miss_lex}
    return labels, {}


def load_pages(path):
    if not path.is_file():
        return None
    rows = {}
    for line in path.open(encoding="utf-8"):
        r = json.loads(line)
        rows[r["scan_page"]] = r
    return rows


def page_rows(entry):
    cid = entry["copy_id"]
    a_rows = load_pages(A_DIR / cid / "pages.jsonl")
    b_rows = load_pages(B_DIR / cid / "pages.jsonl")
    if a_rows is None or b_rows is None:
        return None, "missing-source-pages"
    common = sorted(set(a_rows) & set(b_rows))
    only_a = sorted(set(a_rows) - set(b_rows))
    only_b = sorted(set(b_rows) - set(a_rows))
    rows = []
    for p in common:
        at = nfc(a_rows[p].get("text", ""))
        bt = nfc(b_rows[p].get("text", ""))
        ca, cb = toks(at), toks(bt)
        rec = dict(scan_page=p, chars_a=len(at), chars_b=len(bt),
                   blank_a=(not ca), blank_b=(not cb),
                   status_a=a_rows[p].get("status"),
                   status_b=("blank" if b_rows[p].get("blank") else "text"))
        if not ca and not cb:
            for k in COV_KEYS:
                rec[k] = 1.0
        elif not ca or not cb:
            for k in COV_KEYS:
                rec[k] = 0.0
        else:
            rec["cov_a_over_b"], rec["cov_b_over_a"] = [r6(x) for x in cover_pair(ca, cb)]
            rec["cov_l5_a_over_b"], rec["cov_l5_b_over_a"] = [r6(x) for x in cover_pair(toks(l5(at)), toks(l5(bt)))]
            rec["cov_l6_a_over_b"], rec["cov_l6_b_over_a"] = [r6(x) for x in cover_pair(toks(lex(at)), toks(lex(bt)))]
            rec["cov_l6k_a_over_b"], rec["cov_l6k_b_over_a"] = [r6(x) for x in cover_pair(toks(l6k(at)), toks(l6k(bt)))]
            rec["cov_l6s_a_over_b"], rec["cov_l6s_b_over_a"] = [r6(x) for x in cover_pair(toks(l6s(at)), toks(l6s(bt)))]
            rec["cov_char_a_over_b"], rec["cov_char_b_over_a"] = [r6(x) for x in cover_pair(chars_bag(at), chars_bag(bt))]
            rec["bigram_a_over_b"], rec["bigram_b_over_a"] = [r6(x) for x in cover_pair(bigrams(at), bigrams(bt))]
        rec["exact_l1"] = at == bt
        rec["exact_l2"] = re.sub(r"\s+", " ", at).strip() == re.sub(r"\s+", " ", bt).strip()
        rec["exact_l5"] = l5(at) == l5(bt)
        rec["line_set_cover"] = round(line_cover(lines_counter(bt), lines_counter(at)), 6)
        labels, extra = classify(at, bt, rec)
        rec["labels"] = labels
        rec.update(extra)
        rec["missing_a_tokens"] = sum((ca - cb).values())
        rec["missing_b_tokens"] = sum((cb - ca).values())
        rows.append(rec)
    return dict(rows=rows, only_a=only_a, only_b=only_b), None


def pct(x):
    return None if x is None else round(100 * x, 4)


def summarize(rows):
    text_rows = [r for r in rows if not r["blank_a"] and not r["blank_b"]]
    out = dict(pages=len(rows), text_pages=len(text_rows),
               both_blank=sum(r["blank_a"] and r["blank_b"] for r in rows),
               a_empty_b_text=sum(r["blank_a"] and not r["blank_b"] for r in rows),
               b_empty_a_text=sum((not r["blank_a"]) and r["blank_b"] for r in rows),
               chars_a=sum(r["chars_a"] for r in rows), chars_b=sum(r["chars_b"] for r in rows))
    for k in ("exact_l1", "exact_l2", "exact_l5"):
        out[k + "_share"] = pct(sum(r[k] for r in rows) / len(rows)) if rows else None
    for key in ("cov_a_over_b", "cov_b_over_a", "cov_l5_a_over_b", "cov_l5_b_over_a",
                "cov_l6_a_over_b", "cov_l6_b_over_a", "cov_l6k_a_over_b", "cov_l6k_b_over_a",
                "cov_l6s_a_over_b", "cov_l6s_b_over_a",
                "cov_char_a_over_b", "cov_char_b_over_a", "bigram_a_over_b", "bigram_b_over_a",
                "line_set_cover"):
        va = [r[key] for r in rows if r[key] is not None]
        vt = [r[key] for r in text_rows if r[key] is not None]
        out["median_" + key + "_all"] = round(statistics.median(va), 6) if va else None
        out["median_" + key + "_text"] = round(statistics.median(vt), 6) if vt else None
    for key in ("cov_l6k_b_over_a", "cov_l6_b_over_a", "cov_l6s_b_over_a", "cov_l5_b_over_a", "cov_char_b_over_a"):
        vt = [r[key] for r in text_rows if r[key] is not None]
        if vt:
            vt_sorted = sorted(vt)
            for q, name in ((0.10, "p10"), (0.25, "p25"), (0.50, "p50")):
                idx = min(len(vt_sorted) - 1, int(round(q * (len(vt_sorted) - 1))))
                out[f"{name}_{key}"] = round(vt_sorted[idx], 6)
            for line in (0.99, 0.985, 0.98, 0.95, 0.90):
                out[f"share_ge{str(line).replace('0.', '0')}_{key}"] = pct(sum(v >= line for v in vt) / len(vt))
                if line in (0.99, 0.985, 0.95, 0.90):
                    out[f"share_below_{line}_{key}"] = pct(sum(v < line for v in vt) / len(vt))
    labels = Counter()
    for r in rows:
        for lb in r["labels"]:
            labels[lb] += 1
    out["labels"] = dict(sorted(labels.items()))
    return out


def main():
    only = None
    if len(sys.argv) > 2 and sys.argv[1] == "--only":
        only = sys.argv[2]
    OUT.mkdir(parents=True, exist_ok=True)
    summary = {"generated": "2026-12-24",
               "metric_note": "cov_*_b_over_a=|B∩A|/|B|（ADR-0150 条 4.5 方向）；l5 观测；l6=wave1 lex 代理（ADR-0152 四行同款）；l6s=条 3.1.1 最小实现",
               "copies": {}, "volumes": {}}
    for entry in MANIFEST["copies"]:
        cid, vol = entry["copy_id"], str(entry["volume"])
        if only and cid != only:
            continue
        data, err = page_rows(entry)
        if err:
            summary["copies"][cid] = dict(volume=entry["volume"], role=entry["role"], copy_id=cid, error=err)
            continue
        rows = data["rows"]
        with (OUT / f"{cid}.jsonl").open("w", encoding="utf-8", newline="\n") as f:
            for r in rows:
                f.write(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n")
        s = summarize(rows)
        s.update(volume=entry["volume"], role=entry["role"], copy_id=cid, pdf_pages=entry["pdf_pages"],
                 a_records=len(rows) + len(data["only_a"]), b_records=len(rows) + len(data["only_b"]),
                 only_a=len(data["only_a"]), only_b=len(data["only_b"]),
                 text_layer_probe=entry.get("text_layer_probe"))
        summary["copies"][cid] = s
    for vol in ("3", "4", "5", "7", "8"):
        cop = {cid: c for cid, c in summary["copies"].items()
               if str(c.get("volume")) == vol and "error" not in c}
        a_alt = [(cid, c) for cid, c in cop.items() if c["role"] == "alt" and c["text_pages"] > 0]
        a_alt.sort(key=lambda x: -(x[1]["median_cov_l6_b_over_a_text"] or 0))
        base = [(cid, c) for cid, c in cop.items() if c["role"] == "base"]
        info = {"copies": len(cop), "text_copies": sum(c["text_pages"] > 0 for c in cop.values())}
        if base:
            bid, bc = base[0]
            info["base"] = dict(copy_id=bid, median_l5_b_over_a=bc["median_cov_l5_b_over_a_text"],
                                median_l6_b_over_a=bc["median_cov_l6_b_over_a_text"],
                                median_l6k_b_over_a=bc["median_cov_l6k_b_over_a_text"],
                                median_l6s_b_over_a=bc["median_cov_l6s_b_over_a_text"])
        if a_alt:
            info["main_alt"] = dict(copy_id=a_alt[0][0],
                                    median_l5_b_over_a=a_alt[0][1]["median_cov_l5_b_over_a_text"],
                                    median_l6_b_over_a=a_alt[0][1]["median_cov_l6_b_over_a_text"],
                                    median_l6k_b_over_a=a_alt[0][1]["median_cov_l6k_b_over_a_text"],
                                    median_l6s_b_over_a=a_alt[0][1]["median_cov_l6s_b_over_a_text"])
            if len(a_alt) > 1:
                info["second_alt"] = dict(copy_id=a_alt[1][0],
                                          median_l6_b_over_a=a_alt[1][1]["median_cov_l6_b_over_a_text"])
        vals = [c["median_cov_l6_b_over_a_text"] for _, c in a_alt]
        info["alt_median_range_l6_b_over_a"] = [round(min(vals), 6), round(max(vals), 6)] if vals else None
        summary["volumes"][vol] = info
    json.dump(summary, (OUT / ("summary.json" if not only else f"summary_{only}.json")).open("w", encoding="utf-8"),
              ensure_ascii=False, indent=2)
    print(json.dumps(summary["volumes"], ensure_ascii=False, indent=2))
    print(f"elapsed={time.time() - T0:.1f}s", file=sys.stderr)


if __name__ == "__main__":
    T0 = time.time()
    main()
