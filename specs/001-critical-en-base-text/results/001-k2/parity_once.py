#!/usr/bin/env python3
"""001-K2 一次性对拍脚本（A 轨 witness pages.jsonl vs B 轨 Xpdf 4.06 pages.jsonl）。

不落常驻工具；正文同时抄录在报告附录 A。
输入：_sources/critical/textlayer_a/<copy_id>/pages.jsonl（A 轨，thorndike witness extract）
      _sources/critical/textlayer_b/<copy_id>/pages.jsonl（B 轨，Xpdf 4.06，2026-12-23 基线）
输出：results/001-k2/parity/<copy_id>.jsonl（逐页）
      results/001-k2/parity/summary.json（逐本＋逐卷＋主见证本判定）

口径（四个层级，全部同时落账）：
  * 归一化：CRLF→LF；NFC（UAX #15；禁 NFKC/NFKD、禁 casefold）。
  * raw：NFC 文本按空白切 token（大小写敏感）。
      cov_a_over_b = |A∩B|/|A|（任务口径，多重集交集，计数取 min）
      cov_b_over_a = |B∩A|/|B|（ADR-0150 §4.4 的 B→A 方向）
  * l5：NFC＋标点前空格归一＋开括号后空格归一＋整页空白折叠（ADR §4.4）。
      cov_l5_*，与 ADR 附表（MuPDF 代理、L5 口径）同口径。
  * lex（诊断层，非 ADR 口径）：l5 之上再①行末连字符接合②破折号变体归一
    ③破折号／连字符处拆词④词缘标点与脚注符号剥离；用于把“内容缺失”与
    “标点／连字符边界差”分开。cov_lex_*。
  * 空页：A、B 皆空 → 1.0；仅一侧空 → 0.0（单侧内容全缺）。

差异形态标签（可并存，逐页 JSONL 内 labels 字段）：
  punct_space / quote_space / hyphen_eol / footnote_reorder / content_missing
  content_missing 单列：lex 后仍缺的实词（≥3 字母，非词缘标点），附样例。
"""
import json, re, statistics, sys, time, unicodedata
from collections import Counter
from pathlib import Path

ROOT = Path(".")
A_DIR = ROOT / "_sources/critical/textlayer_a"
B_DIR = ROOT / "_sources/critical/textlayer_b"
OUT = ROOT / "specs/001-critical-en-base-text/results/001-k2/parity"
MANIFEST = json.load(open(ROOT / "specs/001-critical-en-base-text/results/001-k2/manifest.json", encoding="utf-8"))

THRESHOLD = {"1": 0.95, "2": 0.95, "6": 0.99}          # ADR-0150 §4.6 卷级
THRESHOLD_MAIN_ALT = {"1": 0.99, "2": 0.95, "6": 0.99}  # 卷 I 对校主本另列 0.99

PUNCT_BEFORE = re.compile(r"\s+([.,;:!?…])")
BRACKET_AFTER = re.compile(r"([(\[{])\s+")
HYPHEN_EOL = re.compile(r"-\s*\n\s*")
DASHES = re.compile(r"[\u2010\u2011\u2012\u2013\u2014\u2015]")
EDGE = ".,;:!?…\"'“”‘’()[]{},-–—*†‡§¶¹²³⁴⁵⁶⁷⁸⁹⁰"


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
    """l5 之上再剥词缘标点（不拆连字符），用于 quote_space 归因。"""
    out = []
    for w in l5(s).split():
        w2 = w.strip(EDGE)
        if w2:
            out.append(w2)
    return " ".join(out)


def lex(s):
    """诊断层：去连字符断词、拆连字符复合词、剥词缘标点与脚注符号。"""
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
    """lex 后 B 相对 A 缺的“实词”计数与样例（≥3 字母数字、非纯数字）。"""
    da = toks(lex(a))
    db = toks(lex(b))
    diff = db - da
    words = [w for w in diff if len(w) >= 3 and any(ch.isalpha() for ch in w) and not w.isdigit()]
    return sum(diff[w] for w in words), words[:12], sum(diff.values())


def classify(a, b, rec):
    labels = []
    if rec["exact_l1"]:
        return labels, {}
    ca, cb = toks(nfc(a)), toks(nfc(b))
    if not ca and not cb:
        return labels, {}
    if not ca or not cb:
        return ["content_missing", "one_side_empty"], {"one_side_empty": True}
    lb = toks(l5(b))
    la = toks(l5(a))
    miss_raw = (cb - ca).total()
    miss_l5 = (lb - la).total()
    miss_q = (toks(quote_trim(b)) - toks(quote_trim(a))).total()
    miss_hy = (toks(HYPHEN_EOL.sub("", l5(b)).replace(" - ", "-")) - toks(HYPHEN_EOL.sub("", l5(a)).replace(" - ", "-"))).total()
    total_b = sum(lb.values()) or 1
    if miss_raw and miss_l5 <= 0.7 * miss_raw:
        labels.append("punct_space")
    if miss_l5 and miss_q <= 0.7 * miss_l5:
        labels.append("quote_space")
    if HYPHEN_EOL.search(nfc(b)) and miss_l5 and miss_hy <= 0.95 * miss_l5:
        labels.append("hyphen_eol")
    if (rec["cov_lex_b_over_a"] or 0) >= 0.999 and (rec["bigram_b_over_a"] or 0) < 0.90 and total_b >= 30:
        labels.append("footnote_reorder")
    n_missing, sample, miss_lex = core_missing(a, b)
    lex_b = rec["cov_lex_b_over_a"] or 1.0
    if lex_b < 0.995:
        if (rec["cov_char_b_over_a"] or 0) >= 0.99:
            labels.append("token_boundary")
        elif n_missing >= max(2, 0.002 * total_b):
            labels.append("content_missing")
            return labels, {"content_missing_tokens": n_missing, "missing_core_sample": sample, "miss_lex_tokens": miss_lex}
    return labels, {}


def ensure_dirs():
    OUT.mkdir(parents=True, exist_ok=True)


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
            for k in ("cov_a_over_b", "cov_b_over_a", "cov_l5_a_over_b", "cov_l5_b_over_a",
                      "cov_lex_a_over_b", "cov_lex_b_over_a", "cov_char_a_over_b", "cov_char_b_over_a",
                      "bigram_a_over_b", "bigram_b_over_a"):
                rec[k] = 1.0
        elif not ca or not cb:
            for k in ("cov_a_over_b", "cov_b_over_a", "cov_l5_a_over_b", "cov_l5_b_over_a",
                      "cov_lex_a_over_b", "cov_lex_b_over_a", "cov_char_a_over_b", "cov_char_b_over_a",
                      "bigram_a_over_b", "bigram_b_over_a"):
                rec[k] = 0.0
        else:
            rec["cov_a_over_b"], rec["cov_b_over_a"] = [r6(x) for x in cover_pair(ca, cb)]
            rec["cov_l5_a_over_b"], rec["cov_l5_b_over_a"] = [r6(x) for x in cover_pair(toks(l5(at)), toks(l5(bt)))]
            rec["cov_lex_a_over_b"], rec["cov_lex_b_over_a"] = [r6(x) for x in cover_pair(toks(lex(at)), toks(lex(bt)))]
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


def summarize(rows, threshold):
    text_rows = [r for r in rows if not r["blank_a"] and not r["blank_b"]]
    out = dict(pages=len(rows), text_pages=len(text_rows),
               both_blank=sum(r["blank_a"] and r["blank_b"] for r in rows),
               a_empty_b_text=sum(r["blank_a"] and not r["blank_b"] for r in rows),
               b_empty_a_text=sum((not r["blank_a"]) and r["blank_b"] for r in rows),
               chars_a=sum(r["chars_a"] for r in rows), chars_b=sum(r["chars_b"] for r in rows))
    for k in ("exact_l1", "exact_l2", "exact_l5"):
        out[k + "_share"] = pct(sum(r[k] for r in rows) / len(rows)) if rows else None
    for key in ("cov_a_over_b", "cov_b_over_a", "cov_l5_a_over_b", "cov_l5_b_over_a",
                "cov_lex_a_over_b", "cov_lex_b_over_a", "cov_char_a_over_b", "cov_char_b_over_a",
                "bigram_a_over_b", "bigram_b_over_a", "line_set_cover"):
        va = [r[key] for r in rows if r[key] is not None]
        vt = [r[key] for r in text_rows if r[key] is not None]
        out["median_" + key + "_all"] = round(statistics.median(va), 6) if va else None
        out["median_" + key + "_text"] = round(statistics.median(vt), 6) if vt else None
    for key in ("cov_b_over_a", "cov_l5_b_over_a", "cov_a_over_b", "cov_l5_a_over_b",
                "cov_lex_b_over_a", "cov_lex_a_over_b", "cov_char_b_over_a", "bigram_b_over_a"):
        va = [r[key] for r in rows if r[key] is not None]
        out["share_ge099_" + key] = pct(sum(v >= 0.99 for v in va) / len(va)) if va else None
        out["share_ge095_" + key] = pct(sum(v >= 0.95 for v in va) / len(va)) if va else None
        out["share_below_" + key] = pct(sum(v < threshold for v in va) / len(va)) if va else None
    labels = Counter()
    for r in rows:
        for lb in r["labels"]:
            labels[lb] += 1
    out["labels"] = dict(sorted(labels.items()))
    out["threshold"] = threshold
    return out


def main():
    only = None
    if len(sys.argv) > 2 and sys.argv[1] == "--only":
        only = sys.argv[2]
    ensure_dirs()
    summary = {"generated": "2026-12-24",
               "metric_note": "cov_a_over_b=|A∩B|/|A|（任务口径）；cov_b_over_a=|B∩A|/|B|（ADR §4.4 方向）；l5／lex 见脚本头注",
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
        s = summarize(rows, THRESHOLD[vol])
        s.update(volume=entry["volume"], role=entry["role"], copy_id=cid, pdf_pages=entry["pdf_pages"],
                 a_records=len(rows) + len(data["only_a"]), b_records=len(rows) + len(data["only_b"]),
                 only_a=len(data["only_a"]), only_b=len(data["only_b"]))
        summary["copies"][cid] = s
    for vol in ("1", "2", "6"):
        cop = {cid: c for cid, c in summary["copies"].items() if str(c.get("volume")) == vol and "error" not in c}
        a_alt = [(cid, c) for cid, c in cop.items() if c["role"] == "alt" and c["text_pages"] > 0]
        a_alt.sort(key=lambda x: -(x[1]["median_cov_l5_b_over_a_text"] or 0))
        base = [(cid, c) for cid, c in cop.items() if c["role"] == "base"]
        info = {"threshold_volume": THRESHOLD[vol], "threshold_main_alt": THRESHOLD_MAIN_ALT[vol], "copies": len(cop)}
        if base:
            bid, bc = base[0]
            info["base"] = dict(copy_id=bid, median_l5_b_over_a=bc["median_cov_l5_b_over_a_text"],
                                median_lex_b_over_a=bc["median_cov_lex_b_over_a_text"],
                                threshold=THRESHOLD[vol],
                                pass_=(bc["median_cov_l5_b_over_a_text"] or 0) >= THRESHOLD[vol],
                                pass_lex=(bc["median_cov_lex_b_over_a_text"] or 0) >= THRESHOLD[vol])
        if a_alt:
            info["main_alt"] = dict(copy_id=a_alt[0][0],
                                    median_l5_b_over_a=a_alt[0][1]["median_cov_l5_b_over_a_text"],
                                    median_lex_b_over_a=a_alt[0][1]["median_cov_lex_b_over_a_text"],
                                    threshold=THRESHOLD_MAIN_ALT[vol],
                                    pass_=(a_alt[0][1]["median_cov_l5_b_over_a_text"] or 0) >= THRESHOLD_MAIN_ALT[vol],
                                    pass_lex=(a_alt[0][1]["median_cov_lex_b_over_a_text"] or 0) >= THRESHOLD_MAIN_ALT[vol])
            if len(a_alt) > 1:
                info["second_alt"] = dict(copy_id=a_alt[1][0],
                                          median_l5_b_over_a=a_alt[1][1]["median_cov_l5_b_over_a_text"],
                                          median_lex_b_over_a=a_alt[1][1]["median_cov_lex_b_over_a_text"],
                                          meets_cross_floor=(a_alt[1][1]["median_cov_l5_b_over_a_text"] or 0) >= 0.70)
        vals = [c["median_cov_l5_b_over_a_text"] for _, c in a_alt]
        info["cross_volume_median_l5_b_over_a"] = round(statistics.median(vals), 6) if vals else None
        summary["volumes"][vol] = info
    json.dump(summary, (OUT / ("summary.json" if not only else f"summary_{only}.json")).open("w", encoding="utf-8"),
              ensure_ascii=False, indent=2)
    print(json.dumps(summary["volumes"], ensure_ascii=False, indent=2))
    print(f"elapsed={time.time() - T0:.1f}s", file=sys.stderr)


if __name__ == "__main__":
    T0 = time.time()
    main()
