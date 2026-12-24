#!/usr/bin/env python3
"""001-K3：把 K2 已产出的 A 轨页级见证本入库，并生成 baseline/witnesses/textlayer/registry.json。

只做归档与登记：不产新数据、不改既有登记字段值。
输入（全部只读）：
  * specs/001-critical-en-base-text/results/001-k1/2026-12-23-textlayer-probe.json（58 本 text_layer）
  * baseline/sources.json（8 底本）、baseline/alt-sources.json（50 对校）
  * _sources/critical/textlayer_a/<copy_id>/pages.jsonl（K2 产出）
  * results/001-k2/registry.json、results/001-k2-wave2/registry.json（工具版钉与产物路径）
  * results/001-k2/parity/summary.json、results/001-k2-wave2/parity/summary.json（标定实测值）
输出：
  * baseline/witnesses/textlayer/<copy_id>/pages.jsonl（字节复制，源文件不动）
  * baseline/witnesses/textlayer/registry.json

幂等：已存在且 SHA-256 与源相同的副本不重写；registry 无时间戳，二次运行为零 diff。
运行（仓库根）：python specs/001-critical-en-base-text/results/001-k3/build_registry.py
"""

import hashlib
import json
import os
import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))

PROBE = "specs/001-critical-en-base-text/results/001-k1/2026-12-23-textlayer-probe.json"
SOURCES = "baseline/sources.json"
ALT = "baseline/alt-sources.json"
SRC_DIR = "_sources/critical/textlayer_a"
DST_DIR = "baseline/witnesses/textlayer"
REG1 = "specs/001-critical-en-base-text/results/001-k2/registry.json"
REG2 = "specs/001-critical-en-base-text/results/001-k2-wave2/registry.json"
SUM1 = "specs/001-critical-en-base-text/results/001-k2/parity/summary.json"
SUM2 = "specs/001-critical-en-base-text/results/001-k2-wave2/parity/summary.json"
REPORTS = {
    1: "specs/001-critical-en-base-text/results/001-k2/2026-12-24-k2-vi-i-ii.md",
    2: "specs/001-critical-en-base-text/results/001-k2-wave2/2026-12-24-k2-iii-iv-v-vii-viii.md",
}

# ADR-0152 条 3.4 附表：13 个数值行（主见证本）。threshold 为该行 L6 门槛，
# 实测值取自两波 parity/summary.json 的同名字段（metric），不重算。
CAL = {
    "vol6_1941_zl-f53c1ccb": ("VI", 0.990, 1, "median_cov_lex_b_over_a_text", "cross 主本"),
    "vol1_1923_bwb-c0abp560": ("I（对校）", 0.985, 1, "median_cov_lex_b_over_a_text", "对校主本"),
    "vol1_1923_umich": ("I（底本）", 0.985, 1, "median_cov_lex_b_over_a_text", "底本"),
    "vol2_1923_zl-8630a075": ("II", 0.985, 1, "median_cov_lex_b_over_a_text", "对校主本"),
    "vol3_1934_osu": ("III（底本）", 0.985, 2, "median_cov_l6_b_over_a_text", "底本"),
    "vol3_1934_zl-804aec2b": ("III（对校主本）", 0.990, 2, "median_cov_l6_b_over_a_text", "对校主本"),
    "vol4_1934_zl-64265af4": ("IV（对校主本）", 0.990, 2, "median_cov_l6_b_over_a_text", "对校主本"),
    "vol5_1941_osu": ("V（底本）", 0.985, 2, "median_cov_l6_b_over_a_text", "底本"),
    "vol5_1941_zl-0e7c0126": ("V（对校主本）", 0.990, 2, "median_cov_l6_b_over_a_text", "对校主本"),
    "vol7_1958_osu": ("VII（底本）", 0.980, 2, "median_cov_l6_b_over_a_text", "底本"),
    "vol7_1958_zl-4839cbdb": ("VII（对校主本）", 0.990, 2, "median_cov_l6_b_over_a_text", "对校主本"),
    "vol8_1958_osu": ("VIII（底本）", 0.980, 2, "median_cov_l6_b_over_a_text", "底本"),
    "vol8_1958_zl-611995c7": ("VIII（对校主本）", 0.990, 2, "median_cov_l6_b_over_a_text", "对校主本"),
}

# 不入册：ADR-0152 条 3.4 附表判 not_used（A 轨词界残差，L6 0.969 < 0.985 门槛）
EXCLUDE = {"vol4_1934_spread": "not_used"}


def load(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as handle:
        return json.load(handle)


def sha256_file(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def page_stats(path):
    pages = 0
    chars = 0
    counts = {"ok": 0, "empty": 0, "garbage": 0}
    bad_json = 0
    cr_pages = 0
    with open(path, "rb") as handle:
        raw = handle.read()
    for line in raw.split(b"\n"):
        if not line.strip():
            continue
        record = json.loads(line.decode("utf-8"))
        pages += 1
        text = record.get("text", "")
        chars += len(text)
        status = record.get("status")
        if status in counts:
            counts[status] += 1
        else:
            bad_json += 1
        if "\r" in text:
            cr_pages += 1
    return pages, chars, counts, bad_json, cr_pages, len(raw)


def main():
    probe = load(PROBE)
    sources = load(SOURCES)
    alt = load(ALT)
    reg1 = {c["copy_id"]: c for c in load(REG1)["copies"]}
    reg2 = {c["copy_id"]: c for c in load(REG2)["copies"]}
    sum1 = load(SUM1)["copies"]
    sum2 = load(SUM2)["copies"]

    # 登记册来源：底本取 witness.sha256，对校取 copies[].sha256
    registered = {}
    for vol in sources["volumes"]:
        witness = vol["witness"]
        copy_id = os.path.basename(witness["file"]).rsplit(".", 1)[0]
        repack = "重包" in vol["verification"].get("notes", "")
        registered[copy_id] = {
            "role": "base",
            "volume": vol["volume"],
            "file": witness["file"],
            "sha256": witness["sha256"],
            "pdf_pages": witness["pdf_pages"],
            "repack": repack,
        }
    for copy in alt["copies"]:
        copy_id = os.path.basename(copy["file"]).rsplit(".", 1)[0]
        registered[copy_id] = {
            "role": "alt",
            "volume": copy["volume"],
            "file": "_sources/" + copy["file"],
            "sha256": copy["sha256"],
            "pdf_pages": copy["pages"],
            "repack": False,
        }

    os.makedirs(os.path.join(ROOT, DST_DIR), exist_ok=True)
    copies = []
    excluded = []
    skipped = []
    # 每卷主见证本（用于非主本副本的 calibration_note）：优先「底本」「cross 主本」，其次「对校主本」
    per_volume_main = {}
    for label_priority in ("底本", "cross 主本", "对校主本"):
        for cid, entry in CAL.items():
            if entry[4] == label_priority:
                per_volume_main.setdefault(registered[cid]["volume"], cid)

    for item in probe["copies"]:
        if item["text_layer"] != "yes":
            continue
        copy_id = item["copy_id"]
        src = os.path.join(ROOT, SRC_DIR, copy_id, "pages.jsonl")
        if copy_id in EXCLUDE:
            k2 = reg1.get(copy_id) or reg2.get(copy_id) or {}
            excluded.append(
                {
                    "copy_id": copy_id,
                    "volume": item["volume"],
                    "role": item["role"],
                    "text_layer": item["text_layer"],
                    "producer": item.get("producer"),
                    "page_label_start": item.get("page_label_start"),
                    "page_label_source": item.get("page_label_source"),
            "page_label_source": item.get("page_label_source"),
                    "source_file": registered[copy_id]["file"],
                    "source_sha256": registered[copy_id]["sha256"],
                    "calibration": EXCLUDE[copy_id],
                    "reason": (
                        "ADR-0152 条 3.4 附表判 `not_used`：本件为对开扫描（393 PDF 页＝786 印页），"
                        "文本层为 ABBYY 逐字形定位，A 轨词界重建把字形拆成 token；L6 由 0.2163 修后升至 0.969，"
                        "仍低于 0.985 门槛，字符覆盖 393/393＝1.0 但覆盖率不足，故不作该卷见证；"
                        "卷 IV 见证取对校主本 vol4_1934_zl-64265af4（0.995294）"
                    ),
                    "source_pages_jsonl": SRC_DIR + "/" + copy_id + "/pages.jsonl",
                    "pages": page_stats(src)[0] if os.path.exists(src) else None,
                    "chars": page_stats(src)[1] if os.path.exists(src) else None,
                    "strip": "ok",
                    "textfree": {
                        "path": "_sources/critical/textfree/" + copy_id + ".pdf",
                        "sha256": k2.get("textfree", {}).get("sha256"),
                        "pdf_pages": k2.get("textfree", {}).get("pdf_pages"),
                        "bytes": k2.get("textfree", {}).get("bytes"),
                        "sha256_source": "001-k2 registry（本轮一次性全量核对相符）",
                    },
                }
            )
            continue
        if not os.path.exists(src) or os.path.getsize(src) == 0:
            skipped.append(
                {
                    "copy_id": copy_id,
                    "volume": item["volume"],
                    "role": item["role"],
                    "reason": "探测表判 yes，但 pages.jsonl 缺失或为空，不伪造空见证",
                }
            )
            continue

        dst_dir = os.path.join(ROOT, DST_DIR, copy_id)
        os.makedirs(dst_dir, exist_ok=True)
        dst = os.path.join(dst_dir, "pages.jsonl")
        src_sha = sha256_file(src)
        if os.path.exists(dst) and sha256_file(dst) == src_sha:
            copied = False
        else:
            shutil.copy2(src, dst)
            copied = True
        if sha256_file(dst) != src_sha:
            raise SystemExit(f"复制后哈希不符：{copy_id}")

        pages, chars, counts, bad_json, cr_pages, nbytes = page_stats(dst)
        if bad_json:
            raise SystemExit(f"{copy_id}: 状态越界 {bad_json} 行")
        if cr_pages:
            raise SystemExit(f"{copy_id}: {cr_pages} 页含 CR")
        if pages != item["pdf_pages"]:
            raise SystemExit(f"{copy_id}: 行数 {pages} ≠ pdf_pages {item['pdf_pages']}")

        reg = registered[copy_id]
        if reg["sha256"] and reg["pdf_pages"] and pages != reg["pdf_pages"]:
            raise SystemExit(f"{copy_id}: 行数 {pages} ≠ 登记 pdf_pages {reg['pdf_pages']}")

        wave = 1 if copy_id in reg1 else 2
        k2 = reg1.get(copy_id) or reg2.get(copy_id) or {}
        textfree_path = "_sources/critical/textfree/" + copy_id + ".pdf"
        textfree_sha = k2.get("textfree", {}).get("sha256")
        # 剥离副本哈希取自 K2 登记（ADR-0150 条 2.2 的「副本哈希」）；本轮另做一次性全量核对，
        # 45/45 与磁盘件相符，核对记录见报告 §8。构建时不重算，以保幂等与耗时。
        evidence = {
            "generated_by": "thorndike witness extract（A 轨，K2）",
            "tool": k2.get("tool"),
            "k2_registry": REG1 if wave == 1 else REG2,
            "report": REPORTS[wave],
            "probe": PROBE,
            "probe_text_layer": item["text_layer"],
            "source_pages_jsonl": SRC_DIR + "/" + copy_id + "/pages.jsonl",
        }

        if copy_id in CAL:
            row, threshold, wave_no, metric, label = CAL[copy_id]
            summary = sum1 if wave_no == 1 else sum2
            median = summary[copy_id][metric]
            basis = {
                "adr": "ADR-0152 条 3.4 附表",
                "row": row,
                "copy_role": label,
                "threshold_l6": threshold,
                "median_l6_proxy": median,
                "margin": round(median - threshold, 6),
                "metric": metric,
                "value_status": "L6 代理（ADR-0152 条 3.6.3）",
                "source": SUM1 if wave_no == 1 else SUM2,
            }
            calibration = "pass"
            note = None
        else:
            calibration = "uncalibrated"
            basis = None
            main = per_volume_main.get(item["volume"])
            if main:
                note = (
                    f"本卷已按 ADR-0152 条 3.4 附表定档（主见证本 {main}）；"
                    "本副本按 ADR-0150 条 4.5 只记覆盖率观测、不作放行判据，故不单列标定"
                )
            else:
                note = "该卷无标定行（ADR-0150 条 4.7：未标定卷不得判绿）"

        entry = {
            "copy_id": copy_id,
            "volume": item["volume"],
            "role": item["role"],
            "source_file": reg["file"],
            "source_sha256": reg["sha256"],
            "text_layer": item["text_layer"],
            "producer": item.get("producer"),
            "page_label_start": item.get("page_label_start"),
            "page_label_source": item.get("page_label_source"),
            "pages": pages,
            "chars": chars,
            "status_counts": counts,
            "nfc_sha256": src_sha,
            "bytes": nbytes,
            "strip": "ok",
            "textfree": {
                "path": textfree_path,
                "sha256": textfree_sha,
                "pdf_pages": k2.get("textfree", {}).get("pdf_pages"),
                "bytes": k2.get("textfree", {}).get("bytes"),
                "sha256_source": "001-k2 registry（本轮一次性全量核对 45/45 相符，见 2026-12-24-witness-registry.md §8）",
            },
            "calibration": calibration,
            "calibration_basis": basis,
            "evidence": evidence,
            "archive_path": DST_DIR + "/" + copy_id + "/pages.jsonl",
        }
        if reg["repack"]:
            entry["source_sha256_note"] = "本底本为本地重包件，sha256 为派生字节而非上游原始下载字节（ADR-0150 条 3.5）"
        if note:
            entry["calibration_note"] = note
        copies.append(entry)

    copies.sort(key=lambda e: (e["volume"], 0 if e["role"] == "base" else 1, e["copy_id"]))

    by_volume = []
    for volume in range(1, 9):
        items = [e for e in copies if e["volume"] == volume]
        by_volume.append(
            {
                "volume": volume,
                "copies": len(items),
                "base": sum(1 for e in items if e["role"] == "base"),
                "alt": sum(1 for e in items if e["role"] == "alt"),
                "pages": sum(e["pages"] for e in items),
                "chars": sum(e["chars"] for e in items),
                "bytes": sum(e["bytes"] for e in items),
                "calibrated": sum(1 for e in items if e["calibration"] == "pass"),
            }
        )

    statuses = {key: sum(e["status_counts"][key] for e in copies) for key in ("ok", "empty", "garbage")}
    counts = {
        "probe_total": probe["counts"]["total"],
        "text_layer_yes": probe["counts"]["yes"],
        "text_layer_no": probe["counts"]["no"],
        "text_layer_garbage": probe["counts"]["garbage"],
        "archived": len(copies),
        "excluded": len(excluded),
        "skipped": len(skipped),
        "pages": sum(e["pages"] for e in copies),
        "chars": sum(e["chars"] for e in copies),
        "bytes": sum(e["bytes"] for e in copies),
        "mib": round(sum(e["bytes"] for e in copies) / 1048576, 2),
        "statuses": statuses,
        "by_volume": by_volume,
    }

    registry = {
        "schema": "thorndike-textlayer-registry/v1",
        "task": "specs/001-critical-en-base-text 001-k3",
        "generated_at": "2026-12-24",
        "generator": (
            "specs/001-critical-en-base-text/results/001-k3/build_registry.py（Python 3；"
            "读数自 K1 探测表与 K2 registry／parity summary，pages.jsonl 字节复制，不重抽）"
        ),
        "witness_root": DST_DIR,
        "text_layer_source": "probe-2026-12-23",
        "field_notes": {
            "source_sha256": "原件 PDF 的 SHA-256，取自 baseline/sources.json 的 witness.sha256 或 baseline/alt-sources.json 的 copies[].sha256；本轮不对 PDF 重算",
            "nfc_sha256": "pages.jsonl 文件本身的 SHA-256（UTF-8、无 BOM、LF），非单页 text 的 nfc_sha256；逐页 text 哈希仍在每行记录的 nfc_sha256 字段内",
            "pages": "pages.jsonl 非空行数＝源 PDF 物理页数",
            "chars": "各页 text 的 Unicode 标量数之和",
            "status_counts": "pages.jsonl 中 status 的 ok／empty／garbage 计数",
            "producer": "PDF 生产器（取自 K1 探测表，用于 ADR-0150 条 4.5 的族差归因）",
            "page_label_start": "承载印页 1 的 PDF 物理页号（0-based，与 PyMuPDF page-label 的 startpage 同义；取自 K1 探测表，null 表示无页标签证据）",
            "page_label_source": "页标签证据来源（K1 探测表的 ocr(n/m) 判据、交叉核对或 none）",
            "strip": "剥离副本状态：ok＝_sources/critical/textfree/ 下有该件（K2 产）；no-op 副本不入本册（无文本层）",
            "textfree": "剥离副本登记（ADR-0150 条 2.2 的「副本哈希」）：path／sha256／pdf_pages／bytes 取自 K2 registry，sha256_source 已注来源",
            "calibration": "pass＝ADR-0152 条 3.4 附表数值行（主见证本，判绿为 L6 代理）；uncalibrated＝只记观测；not_used＝附表判不作见证",
        },
        "counts": counts,
        "copies": copies,
        "excluded": excluded,
        "skipped": skipped,
    }

    out = os.path.join(ROOT, DST_DIR, "registry.json")
    text = json.dumps(registry, ensure_ascii=False, indent=2) + "\n"
    with open(out, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)

    # 自检：磁盘与登记一一对应
    disk_dirs = sorted(
        name
        for name in os.listdir(os.path.join(ROOT, DST_DIR))
        if os.path.isdir(os.path.join(ROOT, DST_DIR, name))
    )
    ids = sorted(e["copy_id"] for e in copies)
    assert disk_dirs == ids, (set(disk_dirs) ^ set(ids))
    total_disk = 0
    for copy_id in ids:
        path = os.path.join(ROOT, DST_DIR, copy_id, "pages.jsonl")
        total_disk += os.path.getsize(path)
        entry = next(e for e in copies if e["copy_id"] == copy_id)
        assert sha256_file(path) == entry["nfc_sha256"], copy_id
        assert page_stats(path)[0] == entry["pages"], copy_id
        extra = sorted(os.listdir(os.path.dirname(path)))
        assert extra == ["pages.jsonl"], (copy_id, extra)
    assert total_disk == counts["bytes"]

    print(f"入册副本数 {len(copies)}；排除 {len(excluded)}；跳过 {len(skipped)}")
    print(f"总页 {counts['pages']}；总字符 {counts['chars']}；总量 {counts['bytes']} B（{counts['mib']} MiB）")
    print("状态计数", statuses)
    print("按卷", [(v["volume"], v["copies"], v["pages"]) for v in by_volume])
    print("registry", out)


if __name__ == "__main__":
    main()
