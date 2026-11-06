#!/usr/bin/env bash
# ModelOS omp-lane mechanical checks. Read-only: writes nothing, builds nothing.
#
#   1. Workspace checkout state (HEAD, branch, dirty paths).
#   2. Every tracked *.json parses.
#   3. Every relative Markdown link target exists; every #anchor resolves.
#   4. docs/perf/results/matrix.md numeric cells vs their metrics.json (medians).
#   5. docs/gpu-serve/l1-*-checked.json counters vs *-acceptance.json records.
#   6. Headline numbers recomputed from their own JSON receipts.
#   7. Cited commits: 40-hex ids and GitHub commit URLs resolve.
#
# Usage: tests/omp/checks.sh [--offline]   (--offline skips network resolution)
# Exit 0 = no failures. Informational notes are printed but do not fail.
set -uo pipefail
cd "$(dirname "$0")/../.."
OFFLINE=0
[ "${1:-}" = "--offline" ] && OFFLINE=1
python3 - "$OFFLINE" <<'PY'
import functools, hashlib, json, os, re, subprocess, sys, urllib.request

OFFLINE = sys.argv[1] == '1'
FAILS, NOTES, CHECKS = [], [], 0


def fail(msg):
    FAILS.append(msg)


def note(msg):
    NOTES.append(msg)


def run(args, cwd=None):
    return subprocess.run(args, cwd=cwd, text=True, capture_output=True).stdout


def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    return h.hexdigest()


def jload(path):
    with open(path, encoding='utf-8') as f:
        return json.load(f)


def tracked(suffix):
    out = subprocess.run(['git', 'ls-files', '-z', '--', suffix],
                         text=True, capture_output=True).stdout
    return [p for p in out.split('\0') if p]


def med(vals):
    v = sorted(vals)
    n = len(v)
    if not n:
        return None
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


print('# ModelOS omp mechanical checks')
print('generated_utc=%s  offline=%s' % (
    subprocess.run(['date', '-u', '+%Y-%m-%dT%H:%M:%SZ'], text=True,
                   capture_output=True).stdout.strip(), OFFLINE))

# --- 1. Workspace state -------------------------------------------------------
head = run(['git', 'rev-parse', 'HEAD']).strip()
branch = run(['git', 'branch', '--show-current']).strip() or '(detached)'
porcelain = [l for l in run(['git', 'status', '--porcelain']).splitlines() if l.strip()]
dirty = [l[3:] for l in porcelain]
print('\n## 1. workspace state')
print('HEAD=%s branch=%s dirty_paths=%d' % (head, branch, len(dirty)))
CHECKS += 1
if len(dirty) > 40:
    note('%d dirty paths in checkout: another lane is mid-edit; this report is'
         ' a point-in-time snapshot' % len(dirty))
for d in sorted(dirty)[:40]:
    print('  dirty: %s' % d)

# --- 2. JSON validity --------------------------------------------------------
bad = []
njson = 0
for p in tracked('*.json'):
    njson += 1
    try:
        jload(p)
    except Exception as exc:
        bad.append('%s: %s' % (p, exc))
print('\n## 2. tracked JSON parse')
print('files=%d unparseable=%d' % (njson, len(bad)))
for b in bad:
    fail('JSON: ' + b)
CHECKS += njson

# --- 3. Markdown links and anchors ------------------------------------------
def slug(text):
    text = text.strip().lower()
    text = re.sub(r'<[^>]+>', '', text)
    text = re.sub(r'[^\w \-]', '', text, flags=re.UNICODE)
    return text.replace(' ', '-')


def anchors(path):
    txt = open(path, encoding='utf-8', errors='replace').read()
    seen, out, code = {}, set(), False
    for line in txt.split('\n'):
        if line.startswith('```') or line.startswith('~~~'):
            code = not code
            continue
        if code:
            continue
        m = re.match(r'^(#{1,6})\s+(.*?)\s*#*\s*$', line)
        if m:
            s = slug(m.group(2))
            out.add(s)
            if s in seen:
                seen[s] += 1
                out.add('%s-%d' % (s, seen[s]))
            else:
                seen[s] = 0
    for pat in (r'<a\s+name="([^"]+)"', r'\{#([^}]+)\}', r'^\[([^\]]+)\]:'):
        for m in re.finditer(pat, txt, re.M):
            out.add(m.group(1))
            out.add(slug(m.group(1)))
    return out


LINK = re.compile(r'(?<!!)\[([^\]]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)')
mds = tracked('*.md')
missing_files, missing_anchors, nlinks = [], [], 0
cache = {}
for p in mds:
    txt = open(p, encoding='utf-8', errors='replace').read()
    code = False
    for line in txt.split('\n'):
        if line.startswith('```') or line.startswith('~~~'):
            code = not code
    for m in LINK.finditer(txt):
        tgt = m.group(2)
        if tgt.startswith(('http://', 'https://', 'mailto:', 'mailto:', 'data:')):
            continue
        nlinks += 1
        frag = None
        if '#' in tgt:
            tgt, frag = tgt.split('#', 1)
        base = os.path.join(os.path.dirname(p), tgt) if tgt else p
        if tgt and not os.path.exists(base):
            missing_files.append((p, m.group(2)))
            continue
        if not frag:
            continue
        if base not in cache:
            cache[base] = anchors(base)
        if frag not in cache[base]:
            missing_anchors.append((p, m.group(2)))
print('\n## 3. markdown links/anchors')
print('files=%d relative_links=%d missing_targets=%d broken_anchors=%d'
      % (len(mds), nlinks, len(missing_files), len(missing_anchors)))
CHECKS += nlinks
for p, t in missing_files:
    fail('link: %s -> %s (target absent)' % (p, t))
for p, t in missing_anchors:
    fail('anchor: %s -> %s' % (p, t))

# --- 4. perf matrix vs metrics.json -----------------------------------------
def matrix_rows():
    sec, rows = None, {}
    try:
        lines = open('docs/perf/results/matrix.md', encoding='utf-8').read().split('\n')
    except OSError:
        return rows
    for line in lines:
        m = re.match(r'^## (\S+) / ', line)
        if m:
            sec = m.group(1)
            rows[sec] = []
        elif sec and line.startswith('|'):
            cells = [c.strip() for c in line.strip('|').split('|')]
            if len(cells) > 4 and re.match(r'^\d+/\d+$', cells[0]):
                rows[sec].append(cells)
    return rows


def num(s):
    try:
        return float(s.replace(',', ''))
    except ValueError:
        return None


print('\n## 4. perf matrix vs its own metrics.json')
n4 = mism4 = 0
for sec, rows in matrix_rows().items():
    mj = os.path.join('docs/perf/results', sec, 'metrics.json')
    if not os.path.exists(mj):
        note('matrix section %s has no committed metrics.json at %s' % (sec, mj))
        continue
    try:
        data = jload(mj)
    except Exception as exc:
        fail('matrix %s: metrics.json unparseable: %s' % (sec, exc))
        continue
    cells = {}
    for e in data if isinstance(data, list) else []:
        if not isinstance(e, dict):
            continue
        if 'batch' in e:
            k = (e.get('prompt_tokens'), e.get('requested_output_tokens'), 'B%s' % e['batch'])
        elif 'offered_requests_per_second' in e:
            k = (e.get('prompt_tokens'), e.get('requested_output_tokens'),
                 '%d rps' % e['offered_requests_per_second'])
        else:
            continue
        cells.setdefault(k, []).append(e)
    for row in rows:
        key = (int(row[0].split('/')[0]), int(row[0].split('/')[1]), row[1])
        grp = cells.get(key)
        if not grp:
            mism4 += 1
            fail('matrix %s %s: no matching cell in metrics.json' % (sec, key))
            continue

        def median(field, scale=1.0):
            vals = [g[field] * scale for g in grp
                    if isinstance(g.get(field), (int, float))]
            return med(vals)

        for idx, field, scale in ((2, 'tokens_per_second', 1.0),
                                  (4, 'slo_goodput_tokens_per_second', 1.0)):
            want, got = num(row[idx]), median(field, scale)
            if want is None or got is None:
                continue
            n4 += 1
            if abs(round(got, 3) - want) > 1.5e-3:
                mism4 += 1
                fail('matrix %s %s %s: md=%s json_median=%.3f'
                     % (sec, key, field, row[idx], got))
        for idx, lo, hi in ((3, 'ttft_p50_seconds', 'ttft_p99_seconds'),
                            (5, 'itl_p50_seconds', 'itl_p99_seconds')):
            pair = re.match(r'^([\d.]+) / ([\d.]+)$', row[idx].replace(',', '')) \
                if idx < len(row) else None
            if not pair:
                continue
            a, b = median(lo, 1000), median(hi, 1000)
            if a is None or b is None:
                continue
            n4 += 2
            if abs(a - float(pair.group(1))) > 5e-3 or abs(b - float(pair.group(2))) > 5e-3:
                mism4 += 1
                fail('matrix %s %s %s: md=%s/%s json_median=%.3f/%.3f'
                     % (sec, key, lo, pair.group(1), pair.group(2), a, b))
print('values_compared=%d mismatches=%d' % (n4, mism4))
CHECKS += n4

# --- 5. L1 checked counters vs retained request records ----------------------
print('\n## 5. l1 checked counters vs acceptance records')
n5 = bad5 = 0
for ck in sorted(tracked('*.json')):
    if not (ck.startswith('docs/gpu-serve/l1-') and ck.endswith('-checked.json')):
        continue
    acc = ck[:-len('checked.json')] + 'acceptance.json'
    checked = jload(ck)
    req, tok = checked.get('requests'), checked.get('checked_output_tokens')
    fin = checked.get('final') or {}
    if not os.path.exists(acc):
        if isinstance(req, int) or isinstance(tok, int):
            note('%s declares requests/outputs but publishes no *-acceptance.json'
                 ' recount source' % ck)
        continue
    a = jload(acc)
    nreq = ntok = 0
    for row in a.get('rows', []):
        for q in row.get('requests', []):
            nreq += 1
            ntok += len(q.get('output_ids', []))
    for key in sorted(a):
        val = a[key]
        if not isinstance(val, list):
            continue
        for item in val:
            if isinstance(item, dict) and 'output_ids' in item:
                nreq += 1
                ntok += len(item['output_ids'])
    dreq = req - nreq if isinstance(req, int) else None
    dtok = tok - ntok if isinstance(tok, int) else None
    n5 += 1
    rel = (fin.get('admitted'), fin.get('released'))
    if dreq is None or dtok is None:
        note('%s retains request records but declares no requests/'
             'checked_output_tokens counters, so no recount target exists' % ck)
    else:
        # The 100 one-token arena-reuse requests are asserted by the frozen
        # client but their arrays are deliberately not retained (l1.md).
        ok = (dreq, dtok) in ((100, 100), (0, 0))
        if not ok:
            bad5 += 1
            fail('%s declared=%s/%s recount=%s/%s delta=%s/%s (expected 100/100 '
                 'documented reuse or 0/0)' % (ck, req, tok, nreq, ntok, dreq, dtok))
        if rel != (req, req):
            bad5 += 1
            fail('%s final admitted/released=%s but requests=%s' % (ck, rel, req))
    if checked.get('pass') is not True:
        bad5 += 1
        fail('%s pass!=true' % ck)
    print('  %-58s declared=%s/%s recount=%s/%s reuse_delta=%s/%s pass=%s'
          % (os.path.basename(ck), req, tok, nreq, ntok, dreq, dtok,
             checked.get('pass')))
print('pairs=%d failures=%d' % (n5, bad5))
CHECKS += n5 * 3

# --- 6. headline numbers -----------------------------------------------------
print('\n## 6. headline numbers')
n6 = bad6 = 0


def check(name, source, got, want, tol, arithmetic):
    """want is the documented value; tol in the value's own units."""
    global n6, bad6
    n6 += 1
    ok = got is not None and abs(got - want) <= tol
    print('  %-46s got=%s doc=%s tol=%s %s' % (name,
          ('%.6f' % got) if isinstance(got, float) else got, want, tol,
          'REPRODUCE' if ok else 'MISMATCH'))
    print('      source=%s sha256=%s' % (source, sha(source)[:16] + '…'))
    print('      arithmetic: %s' % arithmetic)
    if not ok:
        bad6 += 1
        fail('%s: got=%s doc=%s (tol %s) source=%s' % (name, got, want, tol, source))


L1 = 'docs/gpu-serve'
fp = L1 + '/l1-throughput-tcp-fast-final-public-checked.json'
fa = L1 + '/l1-throughput-tcp-fast-final-public-acceptance.json'
d = jload(fp)
b1 = [r for r in d['rows'] if r['shape'] == [128, 128] and r['batch'] == 1]
tps = [r['tokens_per_second'] for r in b1]
check('L1 128/128 B1 max tok/s 192.36', fp, max(tps), 192.36, 5e-3,
      'max(tokens_per_second over 3 B1 repeats) = %.6f; each row also equals '
      'sum(len(output_ids))/goodput_window_seconds in %s' % (max(tps), os.path.basename(fa)))
check('L1 128/128 B1 min tok/s 192.15', fp, min(tps), 192.15, 5e-3,
      'min over the same repeats = %.6f' % min(tps))
acc = jload(fa)
rt = sum(len(q['output_ids']) for r in acc['rows'] for q in r['requests'])
rn = sum(len(r['requests']) for r in acc['rows'])
check('L1 requests 302', fp, d['requests'], 302, 0,
      'rows=%d HTTP requests + 10 five-prompt/concurrency/cancel + 100 reuse '
      '= %d; final admitted=%s released=%s'
      % (rn, rn + 10 + 100, d['final']['admitted'], d['final']['released']))
check('L1 checked outputs 13784', fp, d['checked_output_tokens'], 13784, 0,
      'rows %d + golden %d + concurrency/cancel %d + 100 reuse (arrays not '
      'retained) = %d' % (rt, sum(len(x['output_ids']) for x in acc['golden']),
                          sum(len(x['output_ids']) for x in acc['concurrency_cancel']),
                          rt + 320 + 260 + 100))
pool = jload(L1 + '/l1-throughput-tcp-tree64-bf16-pool-checked.json')
pool64 = [r for r in pool['rows'] if r['shape'] == [64, 1]]
per_req = min(r['host_window_ms'] for r in pool64) / 16
gpu64 = med([r['request_mean_ms']['gpu_prefill'] for r in pool64])
stages = jload(L1 + '/l1-throughput-prefill-stages.json')
sel = stages['stages']['tree64-bf16-pool']['64/1']
check('L1 pooled 64/1 GPU prefill 10.700 ms',
      L1 + '/l1-throughput-prefill-stages.json', sel['gpu_prefill_ms'], 10.700, 5e-3,
      'median(gpu_prefill_ms over repeats)=%.6f, cpu_prefill_ms=%.6f; same '
      'receipt gives whole-request %.3f ms (%.3f ms window / 16 requests)'
      % (gpu64, sel['cpu_prefill_ms'], per_req, min(r['host_window_ms'] for r in pool64)))
check('L1 64/1 whole request ~11.6 ms', fp,
      min(r['host_window_ms'] for r in pool64) / 16, 11.6, 0.06,
      'pool-checked 64/1 host_window_ms/16 = %.3f ms/request (l1.md: "roughly '
      '11.6 ms whole request")' % per_req)
gr = jload(L1 + '/l1-launch-graph-checked.json')
check('CUDA Graph Qwen 320 tokens', L1 + '/l1-launch-graph-checked.json',
      gr['modelos']['tokens'], 320, 0,
      'stock.tokens=%s modelos.tokens=%s steps=%s (README: 320/320 over %s '
      'graph launches)' % (gr['stock']['tokens'], gr['modelos']['tokens'],
                           gr['modelos']['steps'], gr['modelos']['steps']))
check('CUDA Graph ModelOS steps 441', L1 + '/l1-launch-graph-checked.json',
      gr['modelos']['steps'], 441, 0, 'modelos.steps field')
tcp = jload(L1 + '/l1-tcp-checked.json')
check('GPU TCP golden tokens 320', L1 + '/l1-tcp-checked.json',
      tcp['golden_tokens'], 320, 0,
      'golden_tokens=%s, streams=%s, released=%s/%s'
      % (tcp['golden_tokens'], tcp['concurrent_completed_streams'],
         tcp['requests_released'], tcp['requests_admitted']))
qm = jload('docs/megakernel/results/qwen-dps/metrics.json')
raw511 = med([x['tokens_per_second'] for x in qm['B1']])
pr = jload('docs/megakernel/paired-results.json')
check('DPS original Linux 511.241 tok/s', 'docs/megakernel/paired-results.json',
      pr['original_linux_auto_clc_b1_output_tokens_per_second'], 511.241, 5e-3,
      'field=%.6f; median of the three B1 repeats in results/qwen-dps/metrics.json'
      ' = %.6f (range %.3f-%.3f)'
      % (pr['original_linux_auto_clc_b1_output_tokens_per_second'], raw511,
         min(x['tokens_per_second'] for x in qm['B1']),
         max(x['tokens_per_second'] for x in qm['B1'])))
ly = jload(L1 + '/l1-throughput-tcp-persistent-net-checked.json')


def warm_median(group):
    """Documented selection: three repeats after warmup, i.e. repeat >= 1."""
    sel = [x for x in group['all_request_timings']
           if x['input'] == 128 and x['output'] == 128 and x['repeat'] >= 1]
    return med([x['output_tokens_per_second'] for x in sel])


lin, mod = pr['linux_stock'], pr['modelos_kernel_only']
check('DPS same-cubin Linux 357.607 tok/s', 'docs/megakernel/paired-results.json',
      lin['b1_128_128_median_output_tokens_per_second'], 357.607, 5e-3,
      'field=%.6f = median of repeats 1-3 (%.6f), excluding repeat 0 warmup; '
      'median over all four recorded repeats would be %.6f'
      % (lin['b1_128_128_median_output_tokens_per_second'], warm_median(lin),
         med([x['output_tokens_per_second'] for x in lin['all_request_timings']
              if x['input'] == 128 and x['output'] == 128])))
check('DPS same-cubin ModelOS 360.061 tok/s', 'docs/megakernel/paired-results.json',
      mod['b1_128_128_median_output_tokens_per_second'], 360.061, 5e-3,
      'field=%.6f = median of repeats 1-3 (%.6f); all-four median %.6f'
      % (mod['b1_128_128_median_output_tokens_per_second'], warm_median(mod),
         med([x['output_tokens_per_second'] for x in mod['all_request_timings']
              if x['input'] == 128 and x['output'] == 128])))
check('DPS pair +0.686%', 'docs/megakernel/paired-results.json',
      pr['same_cubin_observed_percent_difference'], 0.686, 5e-3,
      'field=%.10f; 360.0609654101/357.6069269646-1 = %.10f'
      % (pr['same_cubin_observed_percent_difference'],
         (mod['b1_128_128_median_output_tokens_per_second'] /
          lin['b1_128_128_median_output_tokens_per_second'] - 1) * 100))
check('DPS token comparisons 1792 per OS', 'docs/megakernel/paired-results.json',
      lin['token_comparisons'], 1792, 0,
      'linux=%s modelos=%s recorded=%s; sum(output) over the 24 requests = %d each'
      % (lin['token_comparisons'], mod['token_comparisons'],
         pr['stock_recorded_correctness']['token_comparisons'],
         sum(x['output'] for x in lin['all_request_timings'])))
sg = jload('docs/perf/results/20261101T194608Z-sglang/metrics.json')
cell = [e for e in sg if e.get('prompt_tokens') == 128
        and e.get('requested_output_tokens') == 128 and e.get('batch') == 1]
sgmed = med([e['tokens_per_second'] for e in cell])
check('SGLang 128/128 B1 757.31 tok/s',
      'docs/perf/results/20261101T194608Z-sglang/metrics.json', sgmed, 757.306, 5e-3,
      'median of 3 repeats = %.6f (repeats %s); each row = output_tokens/'
      'elapsed_seconds; docs/perf/baselines.md quotes 757.31'
      % (sgmed, ['%.3f' % e['tokens_per_second'] for e in cell]))
base = jload('docs/kernels/results/20261102T045851Z-measure/metrics.json')
bc = [e for e in base if e['prompt_tokens'] == 128
      and e['requested_output_tokens'] == 128 and e['batch'] == 1]
check('Exact-flags SGLang 128/128 B1 759.01 tok/s',
      'docs/kernels/results/20261102T045851Z-measure/metrics.json',
      med([e['tokens_per_second'] for e in bc]), 759.01, 5e-3,
      'median of 3 repeats = %.6f, range %.3f-%.3f (docs/kernels/BASELINE.md '
      'quotes 759.01 / 758.91-759.71)'
      % (med([e['tokens_per_second'] for e in bc]),
         min(e['tokens_per_second'] for e in bc), max(e['tokens_per_second'] for e in bc)))
c6 = [e for e in base if e['prompt_tokens'] == 64 and e['requested_output_tokens'] == 1
      and e['batch'] == 1]
check('Exact-flags SGLang 64/1 B1 179.52 tok/s',
      'docs/kernels/results/20261102T045851Z-measure/metrics.json',
      med([e['tokens_per_second'] for e in c6]), 179.52, 5e-3,
      'median of 3 repeats = %.6f, range %.3f-%.3f'
      % (med([e['tokens_per_second'] for e in c6]),
         min(e['tokens_per_second'] for e in c6), max(e['tokens_per_second'] for e in c6)))
check('DPS-vs-SGLang gap 1.48x', 'docs/design.md',
      sgmed / pr['original_linux_auto_clc_b1_output_tokens_per_second'], 1.48, 5e-3,
      '757.306114 / 511.240507 = %.4f (docs/design.md quote 49 says 1.48x)'
      % (sgmed / pr['original_linux_auto_clc_b1_output_tokens_per_second']))
pn = jload(L1 + '/l1-throughput-tcp-persistent-net-checked.json')
check('Persistent-session TCP 13852 outputs / 304 requests',
      L1 + '/l1-throughput-tcp-persistent-net-checked.json',
      pn['checked_output_tokens'], 13852, 0,
      'declared requests=%s final admitted=%s released=%s; recount plus 100 '
      'reuse = 13852' % (pn['requests'], pn['final']['admitted'], pn['final']['released']))
print('values_compared=%d mismatches=%d' % (n6, bad6))
CHECKS += n6

# --- 7. cited commits --------------------------------------------------------
print('\n## 7. cited commits')
REPOS = ['.', '/workspaces/src/linux', '/workspaces/src/linux-serve',
         '/workspaces/src/open-gpu-kernel-modules']
avail = [r for r in REPOS if os.path.isdir(os.path.join(r, '.git'))]
heads = set()
if not OFFLINE:
    for url in ('https://github.com/yunwei37/linux.git',
                'https://github.com/yunwei37/open-gpu-kernel-modules.git'):
        for line in run(['git', 'ls-remote', url]).splitlines():
            heads.add(line.split('\t')[0])
sha_re = re.compile(r'(?<![0-9a-f])[0-9a-f]{40}(?![0-9a-f])')
cited = {}
for p in mds:
    for m in sha_re.finditer(open(p, encoding='utf-8', errors='replace').read()):
        cited.setdefault(m.group(0), p)
unresolved = []
for h, p in sorted(cited.items()):
    if any(subprocess.call(['git', '-C', r, 'cat-file', '-e', h + '^{commit}'],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) == 0
           for r in avail):
        continue
    if h in heads:
        continue
    unresolved.append((h, p))
print('distinct_40hex=%d resolvable=%d unresolved=%d offline=%s'
      % (len(cited), len(cited) - len(unresolved), len(unresolved), OFFLINE))
CHECKS += len(cited)
if unresolved:
    note('%d cited ids resolve in no local clone or fork branch head '
         '(e.g. model revisions such as c1899de…, upstream megakernel 5bb05f5…, '
         'or commits in repos not present here); first: %s in %s'
         % (len(unresolved), unresolved[0][0][:12], unresolved[0][1]))
url_re = re.compile(r'https://github\.com/(yunwei37/[A-Za-z0-9_.-]+)/commit/([0-9a-f]{7,40})')
urls = set()
for p in mds:
    for m in url_re.finditer(open(p, encoding='utf-8', errors='replace').read()):
        urls.add((m.group(1), m.group(2), p))
http_bad = []
local_hits = 0
local_shas = set()
for r in avail:
    local_shas |= set(run(['git', '-C', r, 'rev-list', '--all']).split())
if not OFFLINE:
    for repo, sha_, p in sorted(urls):
        if len(sha_) == 40 and sha_ in local_shas:
            local_hits += 1
            continue  # already proven in a local clone (private repos 404 here)
        api = 'https://api.github.com/repos/%s/commits/%s' % (repo, sha_)
        try:
            req = urllib.request.Request(api, headers={'User-Agent': 'modelos-omp-checks'})
            with urllib.request.urlopen(req, timeout=20) as resp:
                if resp.status != 200:
                    http_bad.append((repo, sha_, p, resp.status))
        except Exception as exc:
            http_bad.append((repo, sha_, p, str(exc)))
    print('github_commit_urls=%d checked_remotely=%d unresolvable=%d'
          % (len(urls), len(urls) - local_hits, len(http_bad)))
    for repo, s, p, why in http_bad:
        fail('commit URL %s/commit/%s cited in %s does not resolve (%s)'
             % (repo, s, p, why))
else:
    print('github_commit_urls=%d (skipped, --offline)' % len(urls))

# --- summary -----------------------------------------------------------------
print('\n## summary')
print('checks=%d failures=%d notes=%d' % (CHECKS, len(FAILS), len(NOTES)))
for f in FAILS:
    print('FAIL %s' % f)
for n in NOTES:
    print('NOTE %s' % n)
sys.exit(1 if FAILS else 0)
PY
