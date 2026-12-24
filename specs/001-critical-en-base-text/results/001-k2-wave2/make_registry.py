#!/usr/bin/env python3
"""001-K2 wave2 登记册生成（一次性）：为 `witness check` 造逐本与全批两份 registry。

约束（thorndike-core/src/witness.rs registry_file_path）：pages 必须直接位于 pages_dir 下，
textfree 必须直接位于 textfree_dir 下；check 会报目录内未登记文件。故对每本建隔离目录
specs/.../001-k2-wave2/stage/<cid>/{textfree,pages}/，内放**硬链接**（零额外占用）指向
canonical 产物（_sources/critical/textfree/<cid>.pdf、_sources/critical/textlayer_a/<cid>/pages.jsonl）。
"""
import hashlib, json, os, shutil
from pathlib import Path

import pymupdf

ROOT = Path(".")
RES = ROOT / "specs/001-critical-en-base-text/results/001-k2-wave2"
STAGE = RES / "stage"
MAN = json.load(open(RES / "manifest.json", encoding="utf-8"))
NOOP = {c["copy_id"] for c in MAN["copies"] if c["text_layer_probe"] == "no"}


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def producer(pdf):
    try:
        with pymupdf.open(pdf) as d:
            return (d.metadata or {}).get("producer") or ""
    except Exception as e:
        return f"open-error: {e}"


def hardlink(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    if dst.exists():
        return
    os.link(src, dst)


def entry_for(c):
    cid = c["copy_id"]
    src = ROOT / c["file"]
    tf = ROOT / "_sources/critical/textfree" / f"{cid}.pdf"
    pages = ROOT / "_sources/critical/textlayer_a" / cid / "pages.jsonl"
    n_pages = sum(1 for _ in open(pages, encoding="utf-8"))
    return dict(
        copy_id=cid, volume=c["volume"], scope="full",
        source=dict(path=c["file"], sha256=c["registered_sha256"], pdf_pages=c["pdf_pages"]),
        textfree=dict(path=None, sha256=sha256(tf), pdf_pages=pymupdf.open(tf).page_count,
                      bytes=tf.stat().st_size),
        pages=dict(path=None, records=n_pages, from_scan_page=1, to_scan_page=n_pages),
        text_layer="yes", producer=producer(src),
        tool="thorndike witness 0.1.0 (release 2dd31c7a) 2026-12-24")


def main():
    text_copies = [c for c in MAN["copies"] if c["copy_id"] not in NOOP]
    entries = {}
    for c in text_copies:
        cid = c["copy_id"]
        e = entry_for(c)
        tf_rel = f"specs/001-critical-en-base-text/results/001-k2-wave2/stage/{cid}/textfree/{cid}.pdf"
        pg_rel = f"specs/001-critical-en-base-text/results/001-k2-wave2/stage/{cid}/pages/{cid}.jsonl"
        e["textfree"]["path"] = tf_rel
        e["pages"]["path"] = pg_rel
        hardlink(ROOT / "_sources/critical/textfree" / f"{cid}.pdf", ROOT / tf_rel)
        hardlink(ROOT / "_sources/critical/textlayer_a" / cid / "pages.jsonl", ROOT / pg_rel)
        entries[cid] = e
        reg = dict(schema="thorndike-textlayer-registry/v1",
                   textfree_dir=f"specs/001-critical-en-base-text/results/001-k2-wave2/stage/{cid}/textfree",
                   pages_dir=f"specs/001-critical-en-base-text/results/001-k2-wave2/stage/{cid}/pages",
                   copies=[e])
        json.dump(reg, open(RES / "registry" / f"{cid}.json", "w", encoding="utf-8"),
                  ensure_ascii=False, indent=2)
        print("registry", cid, e["textfree"]["bytes"], e["pages"]["records"], e["producer"])
    # 全批
    all_dir = STAGE / "_all"
    for cid, e in entries.items():
        hardlink(ROOT / "_sources/critical/textfree" / f"{cid}.pdf", all_dir / "textfree" / f"{cid}.pdf")
        hardlink(ROOT / "_sources/critical/textlayer_a" / cid / "pages.jsonl", all_dir / "pages" / f"{cid}.jsonl")
        e["textfree"]["path"] = f"specs/001-critical-en-base-text/results/001-k2-wave2/stage/_all/textfree/{cid}.pdf"
        e["pages"]["path"] = f"specs/001-critical-en-base-text/results/001-k2-wave2/stage/_all/pages/{cid}.jsonl"
    reg = dict(schema="thorndike-textlayer-registry/v1",
               textfree_dir="specs/001-critical-en-base-text/results/001-k2-wave2/stage/_all/textfree",
               pages_dir="specs/001-critical-en-base-text/results/001-k2-wave2/stage/_all/pages",
               copies=list(entries.values()))
    json.dump(reg, open(RES / "registry.json", "w", encoding="utf-8"), ensure_ascii=False, indent=2)
    print("registry.json copies", len(entries))


if __name__ == "__main__":
    main()
