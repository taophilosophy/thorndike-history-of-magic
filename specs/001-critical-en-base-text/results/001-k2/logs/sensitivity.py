import json, glob, statistics, importlib.util, pathlib

# ---- 按卷统计删文字算子
tot = {'1': 0, '2': 0, '6': 0}
for f in glob.glob('specs/001-critical-en-base-text/results/001-k2/logs/strip_vol*.json'):
    d = json.load(open(f, encoding='utf-8'))['data']
    cid = pathlib.Path(f).name[6:-5]
    vol = cid[3]
    tot[vol] += d.get('text_ops_removed', 0)
print('removed by volume', tot, sum(tot.values()))

# ---- 敏感性：用主脚本同一函数重算 7 本
spec = importlib.util.spec_from_file_location('p', 'specs/001-critical-en-base-text/results/001-k2/parity_once.py')
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
books = ['vol1_1923_umich', 'vol1_1923_bedrosian', 'vol1_1923_princeton', 'vol2_1923_bedrosian',
         'vol6_1941_zl-f53c1ccb', 'vol6_1941_osu-32435027039791', 'vol1_1929_zl-a67d0506']
for cid in books:
    A = {json.loads(l)['scan_page']: json.loads(l)['text'] for l in open(f'_sources/critical/textlayer_a/{cid}/pages.jsonl', encoding='utf-8')}
    B = {json.loads(l)['scan_page']: json.loads(l)['text'] for l in open(f'_sources/critical/textlayer_b/{cid}/pages.jsonl', encoding='utf-8')}
    out = {}
    for name, fn in (('raw', p.nfc), ('l5', p.l5), ('qt', p.quote_trim), ('lex', p.lex)):
        vals = []
        for pg in set(A) & set(B):
            ca, cb = p.toks(fn(A[pg])), p.toks(fn(B[pg]))
            if not cb:
                continue
            vals.append((ca & cb).total() / sum(cb.values()))
        out[name] = round(statistics.median(vals), 4)
    print(cid, out)
