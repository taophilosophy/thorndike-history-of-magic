#!/usr/bin/env python3
"""001-K2 wave2 一次性结构审计（原件＋剥离副本四项审计）。承 2026-12-24-k2-vi-i-ii.md 附录 B。

对每本（原件＋剥离副本）核对：
  1) 页数守恒；2) 页框逐页 MediaBox／CropBox／rect；3) /Annots（含 FileAttachment）与 /AcroForm；
  4) 嵌入文件（embfile_names + /Names/EmbeddedFiles）；5) /ActualText（页面流＋全部 Form XObject）。
残余文字以 `witness extract` 对剥离副本整卷复抽为准（logs/reextract），本脚本不重抽。
"""
import json, sys, time
from pathlib import Path

import pymupdf

ROOT = Path(".")
RES = ROOT / "specs/001-critical-en-base-text/results/001-k2-wave2"
OUT = RES / "audit"
MANIFEST = json.load(open(RES / "manifest.json", encoding="utf-8"))
TF_DIR = ROOT / "_sources/critical/textfree"
NOOP = {c["copy_id"] for c in MANIFEST["copies"] if c["text_layer_probe"] == "no"}


def boxes(doc):
    return [(tuple(round(v, 3) for v in p.mediabox), tuple(round(v, 3) for v in p.cropbox),
             tuple(round(v, 3) for v in p.rect)) for p in doc]


def annots(doc):
    n = attach = 0
    kinds = {}
    for page in doc:
        for a in page.annots() or []:
            n += 1
            t = a.type[1] if isinstance(a.type, (list, tuple)) else str(a.type)
            kinds[t] = kinds.get(t, 0) + 1
            if t == "FileAttachment":
                attach += 1
    return n, attach, kinds


def actualtext(doc):
    pages_hit = []
    for page in doc:
        hit = False
        for xref in page.get_contents():
            try:
                if b"/ActualText" in doc.xref_stream(xref):
                    hit = True
                    break
            except Exception:
                continue
        if hit:
            pages_hit.append(page.number + 1)
    forms_hit = []
    for xref in range(1, doc.xref_length()):
        try:
            obj = doc.xref_object(xref, compressed=False)
        except Exception:
            continue
        if "/Subtype /Form" in obj or "/Subtype/Form" in obj:
            try:
                if b"/ActualText" in doc.xref_stream(xref):
                    forms_hit.append(xref)
            except Exception:
                continue
    return pages_hit, forms_hit


def embed_names(doc):
    try:
        names = list(doc.embfile_names())
    except Exception:
        names = []
    try:
        cat = doc.pdf_catalog()
        obj = doc.xref_object(cat, compressed=False)
        has_names = "/Names" in obj and "/EmbeddedFiles" in obj
    except Exception:
        has_names = False
    return names, has_names


def audit_one(entry):
    cid = entry["copy_id"]
    res = dict(copy_id=cid, volume=entry["volume"], role=entry["role"], source=entry["file"],
               pdf_pages_registered=entry["pdf_pages"], text_layer_probe=entry.get("text_layer_probe"))
    src = ROOT / entry["file"]
    if not src.is_file():
        res["error"] = "source-missing"
        return res
    try:
        a = pymupdf.open(src)
    except Exception as e:
        res["error"] = f"source-open: {e}"
        return res
    res["producer"] = (a.metadata or {}).get("producer")
    res["pages_source"] = a.page_count
    res["annots_source"], res["fileattach_source"], res["annots_kinds_source"] = annots(a)
    res["embedded_source"], res["names_embedded_source"] = embed_names(a)
    try:
        cat = a.pdf_catalog()
        res["acroform_source"] = b"/AcroForm" in a.xref_object(cat, compressed=False)
    except Exception:
        res["acroform_source"] = None
    at_p, at_f = actualtext(a)
    res["actualtext_source_pages"] = at_p
    res["actualtext_source_forms"] = at_f
    if cid in NOOP:
        res["strip"] = "no-op"
        res["textfree"] = None
        res["box_audit"] = "not_applicable (原件即渲染源，ADR-0150 条 3.6)"
        a.close()
        return res
    tf = TF_DIR / f"{cid}.pdf"
    if not tf.is_file():
        res["error"] = "textfree-missing"
        a.close()
        return res
    try:
        b = pymupdf.open(tf)
    except Exception as e:
        res["error"] = f"textfree-open: {e}"
        a.close()
        return res
    res["strip"] = "ok"
    res["textfree"] = str(tf.relative_to(ROOT))
    res["textfree_bytes"] = tf.stat().st_size
    res["pages_textfree"] = b.page_count
    res["pages_equal"] = a.page_count == b.page_count
    if res["pages_equal"]:
        ba, bb = boxes(a), boxes(b)
        diffs = [(i + 1, x, y) for i, (x, y) in enumerate(zip(ba, bb)) if x != y]
        res["box_pages_compared"] = len(ba)
        res["box_diff_pages"] = len(diffs)
        res["box_first_diff"] = diffs[0] if diffs else None
    res["annots_textfree"], res["fileattach_textfree"], res["annots_kinds_textfree"] = annots(b)
    res["embedded_textfree"], res["names_embedded_textfree"] = embed_names(b)
    try:
        cat2 = b.pdf_catalog()
        res["acroform_textfree"] = b"/AcroForm" in b.xref_object(cat2, compressed=False)
    except Exception:
        res["acroform_textfree"] = None
    atp2, atf2 = actualtext(b)
    res["actualtext_textfree_pages"] = atp2
    res["actualtext_textfree_forms"] = atf2
    a.close()
    b.close()
    return res


def main():
    only = sys.argv[2] if len(sys.argv) > 2 and sys.argv[1] == "--only" else None
    OUT.mkdir(parents=True, exist_ok=True)
    results = []
    for entry in MANIFEST["copies"]:
        if only and entry["copy_id"] != only:
            continue
        r = audit_one(entry)
        results.append(r)
        with (OUT / f"{entry['copy_id']}.json").open("w", encoding="utf-8") as f:
            json.dump(r, f, ensure_ascii=False, indent=2)
        print(entry["copy_id"], "ok" if "error" not in r else r["error"], file=sys.stderr)
    json.dump(dict(generated="2026-12-24", copies=results), (OUT / "summary.json").open("w", encoding="utf-8"),
              ensure_ascii=False, indent=2)
    print(f"elapsed={time.time() - T0:.1f}s", file=sys.stderr)


if __name__ == "__main__":
    T0 = time.time()
    main()
