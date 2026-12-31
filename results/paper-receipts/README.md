# Paper Raw Receipts (`arXiv:2612.35986`)

This directory archives lightweight, verbatim JSON measurement receipts from the
`lab` evaluation runs cited in [arXiv:2612.35986](https://arxiv.org/abs/2612.35986)
whose rows were recorded outside the append-only `results/index.jsonl` table:

| Receipt directory | Paper claim | Key files |
|---|---|---|
| `verify-6m-bursty-modelos-20261208T064147Z/` | RQ2 6M Bursty (300/300 complete, 83.7% Server SLO, 77.3% Interactive SLO, 71.0 ms TTFT p50) | `requests.json`, `memory.json`, `submission.json` |
| `goal4-gap-27b-r2/` | RQ1 27B multi-turn `SWE-smith` 8 s tool-gap park/wake (68.5 ms park, 27.34 GiB VRAM freed, 7,709 preserved prefix tokens) | `gap-sessions.json`, `requests.json`, `memory.json`, `submission.json` |
| `goal4-coloc-long-{on,no-priority,no-preemption}-r1/` | RQ3 0.6B interactive chat + 16-request 8B `SWE-smith` colocation (runlist priority and compute preemption ablations) | `requests.json`, `memory.json`, `instance-classes.json`, `submission.json` |
| `verify-27b-linux-explicit-oom-20261208T061248Z/` | RQ4 Same-Image 27B Linux explicit `cuMemAlloc` OOM (33.04 GiB virtual layout vs 31.45 GiB VRAM, `CUDA status 2`) | `worker-done.json`, `memory.json`, `submission.json` |
| `verify-27b-linux-explicit-50k-20261208T064050Z/` | RQ4 Same-Image 27B Linux fixed 50K explicit cap (29.55 GiB device-only reservation) | `worker-done.json`, `memory.json`, `submission.json` |

Run `python3 tools/verify_artifact.py` from the repository root to cross-check
these raw receipts against `results/arxiv-2612.35986-summary.json`.
