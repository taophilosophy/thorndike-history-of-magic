#!/usr/bin/env python3
"""001-K2 wave2 批处理（一次性）：extract / strip / reextract。

口径与 2026-24-k2-vi-i-ii.md §12 相同，仅换清单与输出目录。
用法：
  python wave2_batch.py extract   [--workers 3] [--only cid ...]
  python wave2_batch.py strip     [--workers 2]
  python wave2_batch.py reextract [--workers 2]
"""
import json, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor, as_completed

ROOT = "."
RES = "specs/001-critical-en-base-text/results/001-k2-wave2"
B = os.path.join(ROOT, "target/release/thorndike.exe")
MAN = json.load(open(os.path.join(RES, "manifest.json"), encoding="utf-8"))
MODE = sys.argv[1]
WORKERS = int(sys.argv[sys.argv.index("--workers") + 1]) if "--workers" in sys.argv else 3
ONLY = sys.argv[sys.argv.index("--only") + 1:] if "--only" in sys.argv else None


def run(cmd, logpath):
    t0 = time.time()
    p = subprocess.run(cmd, capture_output=True, text=True)
    dt = round(time.time() - t0, 2)
    os.makedirs(os.path.dirname(logpath), exist_ok=True)
    with open(logpath, "w", encoding="utf-8", newline="\n") as f:
        f.write(p.stdout)
    try:
        env = json.loads(p.stdout)
        ok, data = env.get("ok"), env.get("data") or {}
        err = env.get("errors") or env.get("failure")
    except Exception:
        ok, data, err = None, {}, p.stderr[-400:]
    return dict(ok=ok, rc=p.returncode, elapsed=dt, data=data, err=err,
                stderr_head=p.stderr[:400])


def task(entry):
    cid = entry["copy_id"]
    pdf = entry["file"]
    if MODE == "extract":
        out = f"_sources/critical/textlayer_a/{cid}/pages.jsonl"
        cmd = [B, "--json", "--root", ROOT, "witness", "extract", pdf, "--out", out]
        log = f"{RES}/logs/extract/{cid}.json"
    elif MODE == "strip":
        out = f"_sources/critical/textfree/{cid}.pdf"
        cmd = [B, "--json", "--root", ROOT, "witness", "strip", pdf, "--out", out]
        log = f"{RES}/logs/strip/{cid}.json"
    elif MODE == "reextract":
        tf = f"_sources/critical/textfree/{cid}.pdf"
        if not os.path.isfile(tf):
            return cid, dict(skipped="no-textfree")
        out = f"_sources/critical/textlayer_a/_textfree_audit/{cid}.jsonl"
        cmd = [B, "--json", "--root", ROOT, "witness", "extract", tf, "--out", out]
        log = f"{RES}/logs/reextract/{cid}.json"
    else:
        raise SystemExit("mode?")
    if os.path.exists(out) and MODE != "reextract":
        return cid, dict(skipped="existing")
    r = run(cmd, log)
    r["out"] = out
    r["out_bytes"] = os.path.getsize(out) if os.path.exists(out) else 0
    return cid, r


def main():
    plan = MAN["copies"]
    if MODE in ("strip", "reextract"):
        plan = [c for c in plan if c["text_layer_probe"] == "yes"]
    if ONLY:
        plan = [c for c in plan if c["copy_id"] in ONLY]
    t0 = time.time()
    results = {}
    with ThreadPoolExecutor(max_workers=WORKERS) as ex:
        futs = {ex.submit(task, c): c for c in plan}
        for f in as_completed(futs):
            cid, r = f.result()
            results[cid] = r
            print(f"{MODE} {cid:<38} ok={r.get('ok')} {r.get('elapsed')}s "
                  f"pages={(r.get('data') or {}).get('pages')} statuses={(r.get('data') or {}).get('statuses')} "
                  f"err={r.get('err')}", flush=True)
    tot = round(time.time() - t0, 1)
    json.dump(dict(mode=MODE, generated=time.strftime("%Y-%m-%d %H:%M:%S"), wall_s=tot,
                   sum_machine_s=round(sum(v.get("elapsed") or 0 for v in results.values()), 1),
                   results=results),
              open(f"{RES}/logs/{MODE}_summary.json", "w", encoding="utf-8"), ensure_ascii=False, indent=2)
    fails = [c for c, r in results.items() if not r.get("ok") and not r.get("skipped")]
    print(f"WALL {tot}s machine {sum(v.get('elapsed') or 0 for v in results.values()):.1f}s fails={fails}")


if __name__ == "__main__":
    main()
