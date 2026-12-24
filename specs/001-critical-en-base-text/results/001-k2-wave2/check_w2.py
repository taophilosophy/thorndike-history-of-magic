#!/usr/bin/env python3
"""001-K2 wave2 登记册校验（一次性）：逐本 `check --textfree --original` ＋ 全批 `check`。

逐本登记册见 registry/<cid>.json（stage 目录内为硬链接）；全批见 registry.json。
用法：python check_w2.py per-copy [--workers 2] / python check_w2.py all
"""
import json, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor, as_completed

ROOT = "."
RES = "specs/001-critical-en-base-text/results/001-k2-wave2"
B = "target/release/thorndike.exe"
MAN = json.load(open(f"{RES}/manifest.json", encoding="utf-8"))
TEXT = [c for c in MAN["copies"] if c["text_layer_probe"] == "yes"]
MODE = sys.argv[1]
WORKERS = int(sys.argv[sys.argv.index("--workers") + 1]) if "--workers" in sys.argv else 2


def run(args, log):
    t0 = time.time()
    p = subprocess.run([B] + args, capture_output=True, text=True)
    dt = round(time.time() - t0, 2)
    os.makedirs(os.path.dirname(log), exist_ok=True)
    open(log, "w", encoding="utf-8").write(p.stdout)
    try:
        env = json.loads(p.stdout)
    except Exception:
        env = {"ok": None, "stderr": p.stderr[-400:]}
    return dict(rc=p.returncode, elapsed=dt, env=env, stderr=p.stderr[:400])


def one(c):
    cid = c["copy_id"]
    r = run(["--json", "--root", ROOT, "witness", "check", f"{RES}/registry/{cid}.json",
             "--textfree", f"{RES}/stage/{cid}/textfree/{cid}.pdf",
             "--original", c["file"]], f"{RES}/logs/check/{cid}.json")
    d = (r["env"].get("data") or {})
    a = d.get("textfree_audit") or {}
    r["audit"] = {k: a.get(k) for k in ("path", "registered", "audited", "boxes_match",
                                        "box_check", "annot", "embedded", "actualtext",
                                        "residual") if k in a}
    r["errors"] = r["env"].get("errors")
    return cid, r


def main():
    t0 = time.time()
    if MODE == "per-copy":
        out = {}
        with ThreadPoolExecutor(max_workers=WORKERS) as ex:
            futs = {ex.submit(one, c): c for c in TEXT}
            for f in as_completed(futs):
                cid, r = f.result()
                out[cid] = r
                d = r["env"].get("data") or {}
                print(f"check {cid:<34} rc={r['rc']} {r['elapsed']}s copies={d.get('copies')} "
                      f"pages={d.get('pages')} errs={len(r['errors'] or [])}", flush=True)
        json.dump(dict(generated="2026-12-24", wall_s=round(time.time() - t0, 1),
                       sum_machine_s=round(sum(v["elapsed"] for v in out.values()), 1),
                       copies=out), open(f"{RES}/logs/check_summary.json", "w", encoding="utf-8"),
                  ensure_ascii=False, indent=2)
        print(f"WALL {time.time() - t0:.1f}s")
    elif MODE == "all":
        r = run(["--json", "--root", ROOT, "witness", "check", f"{RES}/registry.json"],
                f"{RES}/logs/check_all.json")
        print(json.dumps(r["env"], ensure_ascii=False, indent=2)[:3000])
        print("rc", r["rc"], "elapsed", r["elapsed"])


if __name__ == "__main__":
    main()
