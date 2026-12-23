import json, statistics, glob, os
from collections import Counter
s = json.load(open('specs/001-critical-en-base-text/results/001-k2/parity/summary.json', encoding='utf-8'))
h = json.load(open('specs/001-critical-en-base-text/results/001-k2/logs/hashes.json', encoding='utf-8'))
probe = {c['copy_id']: c for c in json.load(open('specs/001-critical-en-base-text/results/001-k1/2026-12-23-textlayer-probe.json', encoding='utf-8'))['copies']}
TH = {'1': {'base': 0.95, 'alt': 0.99}, '2': {'base': 0.95, 'alt': 0.95}, '6': {'base': 0.99, 'alt': 0.99}}
rows = []
for cid, c in s['copies'].items():
    pages = [json.loads(l) for l in open(f'specs/001-critical-en-base-text/results/001-k2/parity/{cid}.jsonl', encoding='utf-8')]
    thr = TH[str(c['volume'])][c['role']]
    vals = [p['cov_l5_b_over_a'] for p in pages if p['cov_l5_b_over_a'] is not None]
    v2 = [p['cov_a_over_b'] for p in pages if p['cov_a_over_b'] is not None]
    tf = (h.get(cid, {}).get('textfree') or {}).get('bytes', 0)
    st = Counter(json.loads(l).get('status') for l in open(f"_sources/critical/textlayer_a/{cid}/pages.jsonl", encoding='utf-8'))
    rows.append(dict(
        cid=cid, vol=c['volume'], role=c['role'], producer=probe[cid]['producer'], pages=c['pages'],
        text_pages=c['text_pages'], ok=st.get('ok', 0), empty=st.get('empty', 0), garbage=st.get('garbage', 0),
        chars_a=c['chars_a'], chars_b=c['chars_b'], tf_bytes=tf,
        med_l5=c['median_cov_l5_b_over_a_text'], med_l5_all=c['median_cov_l5_b_over_a_all'],
        med_lex=c['median_cov_lex_b_over_a_text'], med_task_a=c['median_cov_a_over_b_text'],
        med_task_b=c['median_cov_b_over_a_text'], med_char=c['median_cov_char_b_over_a_text'],
        thr=thr, below=round(100 * sum(v < thr for v in vals) / len(vals), 2) if vals else None,
        below_task=round(100 * sum(v < thr for v in v2) / len(v2), 2) if v2 else None,
        ge99=c['share_ge099_cov_l5_b_over_a'], ge95=c['share_ge095_cov_l5_b_over_a'],
        lt90=round(100 * sum(v < 0.90 for v in vals) / len(vals), 2) if vals else None,
        p10=round(statistics.quantiles(vals, n=10, method='inclusive')[0], 4) if vals else None,
        exact_l1=c['exact_l1_share'], exact_l2=c['exact_l2_share'], labels=c['labels'],
        a_empty_b_text=c['a_empty_b_text'], b_empty_a_text=c['b_empty_a_text'],
        only_a=c['only_a'], only_b=c['only_b']))
json.dump(rows, open('specs/001-critical-en-base-text/results/001-k2/logs/per_copy.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('written', len(rows))
tot = dict(pages=0, ok=0, empty=0, chars_a=0, chars_b=0, tf=0)
for r in rows:
    for k in ('pages', 'ok', 'empty', 'chars_a', 'chars_b'): tot[k] += r[k] or 0
    tot['tf'] += r['tf_bytes']
    print(f"{r['cid']:42s} {r['producer'][:24]:24s} p{r['pages']:5d} ok{r['ok']:5d} e{r['empty']:4d} A{r['chars_a'] or 0:8d} tf{r['tf_bytes'] // 2**20:6d} L5{r['med_l5']} lex{r['med_lex']} below{r['below']} lt90 {r['lt90']}")
print(tot)
