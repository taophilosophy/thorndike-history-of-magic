#!/usr/bin/env python3
"""001-K3：补登两份登记册的 `text_layer` 字段（值取 K1 探测表，2026-12-23）。

规则：
  * `baseline/sources.json`：8 个 `volumes[*].verification` 各加 `text_layer`；只加字段，不改既有字段值、不重排键序（追加在对象末尾）。
  * `baseline/alt-sources.json`：50 个 `copies[*]` 已有 `text_layer`；与探测一致则不动，不一致以探测表为准并加 `text_layer_source: "probe-2026-12-23"`。
  * 保留原文件缩进（2 空格）、UTF-8 无 BOM、行尾风格（sources.json 为 LF；alt-sources.json 为 CRLF）。
幂等：二次运行零 diff。
运行（仓库根）：python specs/001-critical-en-base-text/results/001-k3/add_text_layer.py
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
PROBE = "specs/001-critical-en-base-text/results/001-k1/2026-12-23-textlayer-probe.json"
SOURCES = "baseline/sources.json"
ALT = "baseline/alt-sources.json"
SOURCE_TAG = "probe-2026-12-23"


def read(rel):
    with open(os.path.join(ROOT, rel), "rb") as handle:
        raw = handle.read()
    return raw, json.loads(raw.decode("utf-8"))


def render(doc, newline):
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    if newline == "\r\n":
        text = text.replace("\n", "\r\n")
    return text.encode("utf-8")


def main():
    probe = json.load(open(os.path.join(ROOT, PROBE), encoding="utf-8"))
    probe_map = {item["copy_id"]: item["text_layer"] for item in probe["copies"]}

    # --- sources.json：8 底本 ---
    raw, doc = read(SOURCES)
    newline = "\r\n" if b"\r\n" in raw else "\n"
    # 先证明「不改任何字段」时能逐字节重建原文件，否则不写（避免带入无关格式改动）
    if render(doc, newline) != raw:
        raise SystemExit("sources.json 缩进／行尾无法逐字节重建，停止写入以免改格式")
    added = []
    changed = []
    for vol in doc["volumes"]:
        copy_id = os.path.basename(vol["witness"]["file"]).rsplit(".", 1)[0]
        value = probe_map.get(copy_id)
        if value is None:
            raise SystemExit(f"探测表缺 {copy_id}")
        verification = vol["verification"]
        if "text_layer" in verification:
            if verification["text_layer"] != value:
                changed.append((copy_id, verification["text_layer"], value))
            continue
        verification["text_layer"] = value
        added.append((vol["volume"], copy_id, value))
    out = render(doc, newline)
    if out != raw:
        if changed:
            raise SystemExit(f"sources.json 已存在且不一致，需人工裁定：{changed}")
        with open(os.path.join(ROOT, SOURCES), "wb") as handle:
            handle.write(out)
    print(f"sources.json 新增 text_layer {len(added)} 条：{added}")
    print(f"sources.json 既有值冲突 {len(changed)} 条")

    # --- alt-sources.json：50 对校 ---
    raw_alt, alt = read(ALT)
    alt_newline = "\r\n" if b"\r\n" in raw_alt else "\n"
    alt_bootstrap = render(alt, alt_newline) == raw_alt
    mismatch = []
    missing = []
    for copy in alt["copies"]:
        copy_id = os.path.basename(copy["file"]).rsplit(".", 1)[0]
        value = probe_map.get(copy_id)
        if value is None:
            raise SystemExit(f"探测表缺 {copy_id}")
        if "text_layer" not in copy:
            copy["text_layer"] = value
            copy["text_layer_source"] = SOURCE_TAG
            missing.append(copy_id)
        elif copy["text_layer"] != value:
            mismatch.append((copy_id, copy["text_layer"], value))
            copy["text_layer"] = value
            copy["text_layer_source"] = SOURCE_TAG
    if missing or mismatch:
        if not alt_bootstrap:
            raise SystemExit("alt-sources.json 缩进／行尾无法逐字节重建，停止写入以免改格式")
        out_alt = render(alt, alt_newline)
        with open(os.path.join(ROOT, ALT), "wb") as handle:
            handle.write(out_alt)
    print(f"alt-sources.json 新增 text_layer {len(missing)} 条；以探测表改值 {len(mismatch)} 条")
    print("alt-sources.json 与探测表逐本一致的条数", sum(1 for c in alt["copies"] if c.get("text_layer") == probe_map[os.path.basename(c["file"]).rsplit(".", 1)[0]]))


if __name__ == "__main__":
    main()
