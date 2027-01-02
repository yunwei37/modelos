# ARTIFACT: ModelOS benchmarks

Every number in [arXiv:2612.35986](https://arxiv.org/abs/2612.35986),
`docs/design.md`, and `docs/osdi/plan.md` traces to this repository's benchmark
framework and provenance records. This file is the artifact-review entry point:
hardware, setup, the paper-to-repository claim crosswalk, runtimes, expected
results with tolerances, and the one command for each table.

- **Structured paper provenance ledger:** [`results/arxiv-2612.35986-summary.json`](results/arxiv-2612.35986-summary.json)
  (maps every paper figure and table in RQ1–RQ4 to its exact model checkpoint,
  receipt ID, in-repo file path, and continuous-CI verification record through
  2026-12-24).
- **27B model identity:** all repository catalogs (`models/catalog/qwen3.8-27b-nvfp4.toml`),
  scenes, and receipts use `RadixArk/Qwen3.8-27B-NVFP4` (`architecture = "qwen3_5"`,
  hybrid Gated DeltaNet + full attention + MTP), which `arXiv:2612.35986` v1
  refers to by its `qwen3_5` family name (`Qwen3.5-27B`).

## Quick artifact verification (no GPU required, ~1 min)

Evaluators without an RTX 5090 VFIO host can verify repository integrity,
cross-check raw in-repo receipts against `arXiv:2612.35986`, and regenerate all
9 evaluation figures plus Table 1 directly from the repository:

```sh
./modelos test unit                                               # Rust unit tests (host CPU only)
python3 tools/verify_artifact.py                                  # Verify manifest, tables, and raw receipts
python3 tools/reproduce_paper_figures.py --out /tmp/modelos-figs  # Regenerate Figs. 1-11 (PDF) + Table 1
./modelos bench run cold-start-modelos --dry-run                  # Validate scene resolution without booting a VM
```

## The one entry point

```
./modelos bench list [--claim C]          every experiment and the claim it backs
./modelos bench fetch [--strict]          check every large input in bench/data.toml, with its source
./modelos bench run <experiment> [--wait] one experiment: build if needed, run, write a results line
./modelos bench run <experiment> --dry-run  freeze and check the scene, then stop: no guest, no GPU lock (0.03 s)
./modelos bench run --claim <claim> --dry-run every experiment behind one table, checked without booting
./modelos bench index                     append a results row for every finished job that has none
./modelos bench run --claim <claim>       every experiment behind one paper table, in order
./modelos bench run --all                 the whole standard pass (each engine in its one configuration)
./modelos bench report <table>            regenerate a paper table from results/index.jsonl
```

`--dry-run` does everything a run does before a guest boots -- the manifest entry, the scene and its substitutions,
the model and closed-reference checks, the frozen copy under `eval/bench/scenes` -- and stops. It takes about 0.03 s per
scene and needs no GPU lock, so a lane can check a scene on the seconds a check costs. `bench index` recovers rows
for jobs that finished but whose line is absent (the index is a working-tree file, so a checkout or a rebase can
lose one; the job directory, which is raw data, still holds the measurement).

`bench run --claim` is the standard pass: no parameter changes, each engine in
the one configuration its scene names. Every experiment runs this way; no
config lives outside `eval/bench/`.

Canonical scene definitions (`eval/bench/experiments/`), small corpora
(`eval/bench/corpora/`), the large-input catalog (`eval/bench/data.toml`),
experiment tolerances (`eval/bench/manifest.toml`), and table templates
(`eval/bench/tables/`) all live in Git. At execution time, `bench run` (and
`bench run --dry-run`) substitutes host paths from `paths.toml` and writes a
resolved per-run snapshot under `eval/bench/scenes/<experiment>.json`
(intentionally gitignored in `.gitignore` as local run evidence).

## Hardware and VM configuration

Two matched Intel Core Ultra 9 285K + RTX 5090 hosts produced the evaluations:

| | Primary serving / CI host (`g485`) | Secondary ablation / bring-up host (`lab`) |
|---|---|---|
| GPU | NVIDIA GeForce RTX 5090 (32 GiB VRAM, Resizable BAR, PCIe Gen5 x16, KVM VFIO passthrough) | Same |
| CPU | Intel Core Ultra 9 285K (24 cores: 8 P-cores, 16 E-cores) | Same |
| Host RAM | 64 GiB DDR5-6000 | 128 GiB DDR5 |
| NVMe | Crucial T710 2 TB PCIe Gen5 x4 (`CT2000T710SSD8`) | Local NVMe |
| Host OS / kernel | Ubuntu 26.04 LTS, Linux `7.3.0-rc3` | Ubuntu 26.04 LTS, Linux `7.3.0-rc3` |
| Hypervisor | QEMU 10.x (KVM + VFIO) | QEMU 10.x (KVM + VFIO) |
| Stock Linux baseline guest | Linux `6.12.113`, NVIDIA `615.78.08` (CUDA 13.0) | Linux `6.12.113`, NVIDIA `615.78.08` (CUDA 13.0) |

Guests are launched through one launcher (`eval/guest.py`), one raw timing disk
(`format=raw,cache=none,aio=io_uring`), and one compiled load generator
(`eval/loadgen`):

- `eval/guest.py` defines 32 GiB guests with pinned vCPUs: `small` gets 8 vCPUs
  on P-cores 0–7, `offload` gets 20 vCPUs on CPUs 0–19, and CPUs 20–23 hold QEMU
  I/O threads and the load generator.
- The 600 s 6M polling CPU accounting in `arXiv:2612.35986` (`1,460.2` host
  CPU-s) and selected early/lab runs used a 4-core VM allocation; every
  comparison runs ModelOS and its Linux baselines in the same VM configuration.
- Frozen baselines: vLLM 0.30.0 (with `kvcached 0.1.6`) and vLLM 0.32.0,
  SGLang 0.5.23, Strata 0.1.45.3, TensorRT-LLM 1.2.1, `llama.cpp` v1.0.0,
  CRIU 4.2.1, and ServerlessLLM.

### Reproducing on an external host

1. Edit `paths.toml` (or set `MODELOS_*` path overrides) to point `workspace`,
   `build`, `local_timing`, and `firmware` at your local NVMe directories.
2. Fetch the public HuggingFace checkpoints listed in `eval/bench/data.toml`
   (`Qwen/Qwen3-0.6B`, `Qwen/Qwen3-8B`, `Qwen/Qwen3Guard-Gen-0.6B/8B`,
   `RadixArk/Qwen3.8-27B-NVFP4`, `ISTA-DASLab/Qwen3.8-Flash-Next-GSQ-RCO-GGUF`),
   then run `./modelos bench fetch --strict`. Note that
   `eval/bench/corpora/agent-trace-2k-swesmith.jsonl` uses public
   `SWE-bench/SWE-smith` traces (SemiAnalysis AgentX requires upstream access).
3. Note on `eval/bench/data.toml` provenance: 57 of 66 entries reference public
   HuggingFace/GitHub sources or in-repo corpora, while 9 entries refer to
   host-local baseline environments or capture artifacts (`venv_sglang`,
   `venv_trtllm`, `vllm8b_capture_hook`, `cuda13_vllm`, `qwen3-8b-reference`,
   `functions2021`, `azure_conv`, `corpus_rq3_xsched_pair`, `sllm_rq1_store`).
   Full bare-metal/VFIO GPU reproduction also requires a board-specific GPU
   boot tape and captured CUDA operator package prepared via `docs/getting-started.md`
   and `docs/environment.md`.
4. Run `./modelos bench run <experiment> --dry-run` first to verify resolved
   paths before booting a VFIO guest.

## Paper (arXiv:2612.35986) to repository RQ crosswalk

The repository benchmark suite organizes scenes into `RQ1`–`RQ5`, while
[arXiv:2612.35986](https://arxiv.org/abs/2612.35986) presents them as four
research questions (`RQ1`–`RQ4`):

| Paper section (`arXiv:2612.35986`) | Repo suite & scenes (`eval/bench/`) | Primary provenance records |
|---|---|---|
| **RQ1: Cold start & park/wake** (Figs. 4–5, tool-gap study) | Repo **RQ2** (`cold-start-modelos`, `cold-start-27b-modelos-sample20`, `cold-start-flash-modelos-sample20`, `activation-modelos-27b`, `activation-modelos-flash`, `headline-qwen4-parkwake`) + tool-gap `SWE-smith` study | `results/bench/20261215T090041Z-8a2b1f16c-modelos-g485.json`, `results/bench/20261218T070009Z-091b075c4-modelos-g485.json`, `results/index.jsonl`, `results/arxiv-2612.35986-summary.json` |
| **RQ2: Global multi-model serving** (Fig. 6, Table 1: 6M bursty/overload & 178-req bursts) | Repo **RQ1** (`rq1-count-6-modelos`, `rq1-count-6-fixed-modelos`, 6M bursty, `headline-qwen4-modelos`, `headline-qwen2-mixed-modelos`) | `results/index.jsonl` (`bench-rq1-count-6-*`, `bench-headline-qwen*`), `results/paper-receipts/verify-6m-bursty-modelos-20261208T064147Z/`, `results/arxiv-2612.35986-summary.json` |
| **RQ3: GPU mechanisms, colocation & Step Policies** (Figs. 7–8) | Repo **RQ3** (2 MiB pages, replayable faults, async copy overlap, access counters, 0.6B+8B colocation priority/preemption, ELF Step Policy microbench, Flash `static` vs `strata`) | `results/tables/q4-offload.json`, `results/paper-receipts/goal4-coloc-long-*/`, `results/arxiv-2612.35986-summary.json` (`goal2-policy-microbench-*`) |
| **RQ4: Steady-state efficiency, same-Image Linux attribution & footprint** (Figs. 8–11) | Repo **RQ4** (`short-requests-*`, `qwen3-06b-b128-*`, `qwen3-8b-*`, `qwen38-27b-nvfp4-*`, `agentx-27b-*`, `flash-qwen-strata`) + Repo **RQ5** (`eval/linux_image.py`, `rq5-27b-*`) | `results/index.jsonl`, `results/tables/q4-offload.json`, `results/paper-receipts/verify-27b-linux-explicit-*/`, `results/arxiv-2612.35986-summary.json` (`goal3-27b-linux-trace-*`) |

## Layout

| Path | Contents |
|---|---|
| `eval/bench/experiments/<claim>/<scene>.json` | one scene per number behind a claim |
| `eval/bench/corpora/` | small corpora, in Git |
| `eval/bench/data.toml` | every large input (models, packs, traces, environments), once, with source, revision and size |
| `eval/bench/manifest.toml` | experiments to claim, kind, results-line case, runtime, tolerance |
| `eval/bench/tables/<table>.toml` | paper table to the results lines that fill it |
| `eval/bench/scenes/` | the frozen scene each run used (written by `bench run`) |
| `results/arxiv-2612.35986-summary.json` | structured paper-artifact provenance ledger (RQ1–RQ4 metrics, model checkpoints, receipts, figure data) |
| `results/paper-receipts/` | verbatim JSON receipts from `lab` paper runs (6M bursty, 27B tool-gap, 0.6B+8B colocation, 27B Linux OOM) |
| `results/index.jsonl` | append-only lane results lines (`2026-11-05`–`2026-12-08`) |
| `results/bench/` | hourly continuous-CI benchmark receipts (`2026-12-04`–`2026-12-24`) |
| `tools/verify_artifact.py` | zero-GPU provenance and cross-receipt verifier |
| `tools/reproduce_paper_figures.py` | zero-GPU generator for all 9 paper figures and Table 1 |

A scene names data by `bench/data.toml` key (`{data:qwen3-0_6b_hf}`), never by
absolute path.

## Internal `bench run --claim` matrix

The table below lists the repository's internal `./modelos bench run --claim`
groups and `./modelos bench report` commands behind the paper crosswalk above.

| Claim | Experiments (one command: `bench run --claim <claim>`) | Table |
|---|---|---|
| Single-model floor (plan line 58) | `qwen3-8b-vllm`, `qwen3-8b-sglang`, `flash-sharegpt-1client`, `flash-sharegpt-4clients`, `strata-sharegpt-1client`, `strata-sharegpt-4clients`, `q1-192-modelos`, `q1-192-vllm` | `docs/osdi/single-model-floor.md` |
| Result 1: two models on one GPU | `flash-qwen-strata`, `flash-qwen-lru`, `result1-linux` | plan result 1 |
| Result 3: concurrency at SLO rates | `q1-rates-modelos` (plus the q1 baseline rows) | plan result 3 |
| Cold start | `cold-start-modelos`, `cold-start-criu`, `cold-start-sglang` | plan line 64 |
| Activation and idle cost | `activation-modelos-qwen`, `activation-vllm-sleep1`, `activation-strata-fresh` | plan lines 40, 79 |
| Faster lifecycle | `vllm-sleep1`, `vllm-sleep2`, `sglang-level1` | plan line 64 |
| Why an OS: short requests | `trtllm-short`, `short-requests-modelos`, `short-requests-sglang` | `bench report why-an-os` |
| Many-model host | `qwen4-vllm-sleep1` (vLLM control) and `headline-qwen4-modelos` (ModelOS, 178/178 complete) | `bench report headline-real` |
| Many-model host, per model | `headline-qwen4-modelos` -- one row per logical model: requests, complete, fraction, due->first p50/p99, due->end p99 | `bench report many-model-slo` |
| Many-model host, retained park/wake | `headline-qwen4-parkwake` -- park->retained, retained->ready, object-tier deltas per sample, guest-clock phase intervals | `bench report headline-real`; receipts in `parking.json` |
| Diagnostic: Flash placement controls | `flash-place-*` | engineering only |
| Diagnostic: Flash prefill controls | `flash-prefill-*` | engineering only |
| Diagnostic: production schedule capture, serving correctness | `qwen3-8b-vllm-capture`, `flash-qwen-idle`, `qwen-multi-image-smoke`, … | engineering only |

Historical simulation rows remain indexed in `eval/bench/tables/headline.toml`
as a costing reference only; every claim in `arXiv:2612.35986` is backed by
real GPU runs.

## Tables and their one command

| Table | Command |
|---|---|
| Single-model floor | `./modelos bench report single-model-floor` |
| Result 1: two models on one GPU | `./modelos bench report result1` |
| Result 3: concurrency at SLO rates | `./modelos bench report result3` |
| Cold start | `./modelos bench report cold-start` |
| Activation and idle cost | `./modelos bench report why-an-os-activation` |
| Why an OS: short requests | `./modelos bench report why-an-os` |
| Many-model host (simulation, corrected) | `./modelos bench report headline` |
| Many-model host (real run) | `./modelos bench report headline-real` |

## Badges (ACM artifact review)

- **Available**: everything needed is in this repository plus the inputs listed
  in `eval/bench/data.toml`; canonical scene definitions, corpora, and table
  templates all live in Git (only per-run resolved `eval/bench/scenes/` copies
  are gitignored).
- **Functional**: `./modelos bench run <experiment> --wait` runs end to end on
  the hardware above; `./modelos bench report headline` regenerates the table.
- **Replicated**: a re-run must land inside each experiment's tolerance in
  `eval/bench/manifest.toml`; counts of models that fit must match exactly.

## Rules from now on

1. Every job runs through `./modelos bench run` (one experiment, `--claim` for a table, or `--all` for the standard pass).
2. Every results line names its `bench/` scene.
3. No new loose script: run logic becomes a `bench` subcommand or moves to
   `experiments/archive/`.
4. Nothing is deleted during migration; old configs move, they do not vanish.
