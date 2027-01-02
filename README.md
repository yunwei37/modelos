<h1 align="center">ModelOS</h1>

<p align="center">
  <b>A bare-metal operating system for LLM inference and training.</b><br>
  Boot it on a GPU machine and it comes up serving models.
</p>

<p align="center">
  <b>English</b> | <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://arxiv.org/abs/2612.35986"><b>Paper (arXiv:2612.35986)</b></a> ·
  <a href="https://eunomia.dev/blog/2026/12/30/modelos/">Technical Blog</a> ·
  <a href="ARTIFACT.md">Artifact Guide</a> ·
  <a href="#citation">Citation</a>
</p>

---

ModelOS is an operating system built for models, written in Rust. It has no
processes, no user space and no file system. The machine runs one kernel, and
what that kernel manages are models: their weights, KV caches, experts and GPU
programs. It drives the GPU itself from ring 0, takes its GPU kernels
unchanged from production binaries (cuBLAS, Strata, SGLang), and answers
HTTP/SSE requests with tokenization, batching and GPU launch all on one core.

Give it a GPU, on bare metal or in a KVM guest with the GPU passed through,
and boot it. It is designed for OS-level RSI (recursive self-improvement).
An agent (a program that changes the system on its own) can change three
things on the running system: parameters, policies, and the OS itself as a new
whole OS image. Each change can be undone.

<p align="center">
  <img src="docs/architecture.svg" alt="RSI loop of four stages joined in a circle. Faster OS, so models run faster: a Control Interface has three entries that act on 16 pluggable OS Units: New OS Image loads a replacement OS without a reboot, OS Plug-Ins replace a policy so each app can have its own custom policy, and a Unified Tuning API sets parameters for both the OS and registered apps. GPU Boot replays a recording of the NVIDIA driver's boot steps and firmware without Linux or CUDA. Faster Models, so the agent thinks faster: requests go through a polled NIC and one owner core to the GPU command queues, and models, meaning weights, KV cache and programs, sit in GPU VRAM when active, in RAM when idle, or on NVMe SSD when saved. Faster Agent, so OS trials start sooner: user clients send requests, and an AI agent reads the result, finds the cause and proposes the next change to the OS or the apps. Faster OS Debugging, so the OS improves sooner: a change controller records the undo, applies the change on the running OS, evaluates it on real traffic, then keeps it if better or undoes it if worse or failed, and it tunes the architecture, policies and parameters of the OS and the apps together. The first two stages run in ring 0 with no file system; the last two run outside ModelOS." width="100%">
</p>

## Highlights

Measured on one NVIDIA RTX 5090 (32 GiB) via KVM VFIO passthrough, aligned with
[arXiv:2612.35986](https://arxiv.org/abs/2612.35986) and indexed in
[`results/arxiv-2612.35986-summary.json`](results/arxiv-2612.35986-summary.json).

- **Sub-second park and wake (12.5× faster round trip than vLLM Sleep Level 1).**
  With 19.6 GiB of Qwen3.8-27B (NVFP4, `qwen3_5` architecture) mirrored in host
  RAM, ModelOS parks in **53.9–63.0 ms** via GPU page-table teardown and wakes
  in **627 ms** to ready (**0.92 s** to first token), for a **0.98 s** round
  trip against **12.27 s** on same-tier vLLM Sleep Level 1. Without host-RAM
  mirroring, ModelOS resumes 27B from cold NVMe in **5.81 s** (**4.30×** faster
  than Sleep Level 2's 24.96 s). The 512-expert Qwen3.8-Flash-Next MoE parks in
  **29.4 ms** and wakes in **88.1 ms**.
- **Direct ring-0 cold start (up to 73.4× faster than cold vLLM, 3.92× faster
  than llama.cpp, 3.19–4.08× faster than CRIU).** From VM launch to first token
  under empty page caches, Qwen3-0.6B starts in **7.00 s** (**3.33 s** from
  kernel resume; vs 22.36 s `memfd` CRIU, 28.54 s disk CRIU, 58.67 s SGLang,
  72.87 s ServerlessLLM), Qwen3.8-27B in **9.24 s** (**5.88 s** resume; vs
  36.24 s llama.cpp and 678.5 s cold vLLM), and 83.6 GB Qwen3.8-Flash-Next in
  **20.24 s** (**16.51 s** resume; **1.57×** faster than Strata and **2.51×**
  faster than llama.cpp).
- **Oversubscribed multi-model serving beyond 32 GiB VRAM.** Serving six models
  totaling 34.9 GiB (four 0.6B, Qwen3-8B, Qwen3Guard-8B), ModelOS completes
  **300/300** bursty requests at **83.7%** server SLO (**71.0 ms** median TTFT,
  all six models at 70–90% SLO). Under continuous overload (1,800 requests),
  global VRAM lending achieves **66.9%** server SLO and **61.3%** interactive
  SLO (**1,346/1,800** completed, vs **1,169** with fixed equal shares and
  **23.9% / 13.7%** on vLLM Sleep Level 2, whose median TTFT hits 18.5 s;
  kvcached and Sleep Level 1 OOM).
- **Steady-state single-model and MoE efficiency.** Short 64-token Qwen3-0.6B
  requests finish in **2.28 ms** (**2.4×** faster than SGLang's 5.48 ms; 1.9×
  at 512 and 1.5× at 1,024 tokens); 128 concurrent Qwen3-0.6B requests finish a
  round in **2.39 s** (**2.4×** faster than llama.cpp's 5.79 s); Qwen3.8-27B
  streams its first token in **56 ms** on a 128-token prompt (vs 80 ms vLLM,
  87 ms SGLang) and sustains **9.88 ms** decode TPOT on 20K agent traces
  (**1.85×** faster than SGLang MTP). Colocated with 0.6B, Qwen3.8-Flash-Next
  decodes at **118.4 tok/s** (**1.75×** faster than Linux Strata + vLLM's
  67.5 tok/s; **133.7 tok/s** standalone on ShareGPT).
- **Same-Image Linux attribution and 3.05× longer single-GPU context.**
  Reclaiming CUDA context and allocator overhead exposes **31.44 of 32 GiB**
  VRAM after boot (vs ≤28.85 GiB in vLLM), letting Qwen3.8-27B serve a
  **48,064-token** request (**3.05×** SGLang's 15,760-token preallocated limit).
  On Linux, explicit `cuMemAlloc` of the identical 27B Model Image (33.04 GiB
  virtual layout) hits OOM; ModelOS commits **21.66 GiB** lazily via 2 MiB
  replayable page faults, cutting 48K prefill latency by **11.7%** vs Linux UVM
  (6.00 vs 6.80 s) with **0 interrupts and 0 TLB shootdowns** (vs 43,215 IRQs
  and 972 decode TLB IPIs in 0.99 s on Linux).

<details>
<summary>Receipts (structured ledger in <code>results/arxiv-2612.35986-summary.json</code>, <code>results/index.jsonl</code>, and <code>results/bench/</code>)</summary>

- Full claim-to-receipt provenance map for [arXiv:2612.35986](https://arxiv.org/abs/2612.35986)
  (including both in-repo receipts and cluster job IDs):
  [`results/arxiv-2612.35986-summary.json`](results/arxiv-2612.35986-summary.json)
  and [`ARTIFACT.md`](ARTIFACT.md).
- 27B & Flash park/wake and cold start:
  `results/bench/20261215T090041Z-8a2b1f16c-modelos-g485.json` (`activation-modelos-27b`),
  `results/bench/20261218T070009Z-091b075c4-modelos-g485.json` (`cold-start-27b-modelos-sample20`, `activation-modelos-flash`),
  `bench-cold-start-modelos-1794492219203349097`,
  `bench-cold-start-criu-1794495212022526566`,
  `bench-cold-start-sglang-1794495766669804514`,
  `bench-cold-start-27b-llamacpp-sample20-1795902999743515111`,
  `bench-cold-start-flash-llamacpp-sample20-1795904296590405891`.
- Many-model serving: `verify-6m-bursty-modelos-20261208T064147Z` (6M bursty),
  `bench-rq1-count-6-modelos-1795846638875146452` (6M overload lending),
  `bench-rq1-count-6-fixed-modelos-1795854081280648697` (6M fixed shares),
  `bench-headline-qwen4-modelos-1794612143034452850`, `bench-headline-qwen4-parkwake-1794615686394645174`.
- Single-model & MoE steady state: `perfaudit-20261106-closed-main-64-1-1`,
  `bench-short-requests-sglang-1794509894231398105`,
  `bench-qwen3-06b-b128-modelos-1795808782742868044`,
  `bench-qwen3-06b-b128-llamacpp-1795902646967087407`,
  `bench-qwen3-8b-modelos-1795809854682218617`,
  `bench-qwen3-8b-llamacpp-1795905518335081020`,
  `bench-qwen38-27b-nvfp4-modelos-1795310631820095057`,
  `bench-qwen38-27b-nvfp4-vllm-client-r1`,
  `bench-qwen38-27b-nvfp4-sglang-client-r1`,
  `results/tables/q4-offload.json` (`coordinator-b-20261110-result1-modelos-strata`,
  `coordinator-b-20261110-result1-linux-strata-vllm`).
- Context, VRAM footprint & same-Image Linux attribution:
  `bench-agentx-27b-modelos-sample20-1795929554159638903`,
  `bench-agentx-27b-sglang-mtp-sample20-1795873796692119683`,
  `bench-flash-sharegpt-1client-1795323243055384228`,
  `bench-agent-swesmith-27b-modelos-1795335304935766882`,
  `bench-qwen3-8b-vllm-1794505586996242640`,
  `verify-27b-linux-explicit-oom-20261208T061248Z`,
  `goal3-27b-linux-trace-1796689486`.
- Note on 27B checkpoint naming: all repository catalogs, scenes, and receipts
  use `RadixArk/Qwen3.8-27B-NVFP4` (`models/catalog/qwen3.8-27b-nvfp4.toml`,
  `architecture = "qwen3_5"`), which [arXiv:2612.35986](https://arxiv.org/abs/2612.35986)
  refers to by its `qwen3_5` architecture family name (`Qwen3.5-27B`).

</details>

## How it works

ModelOS replaces one general-purpose OS abstraction at a time with one built
for models:

- **Pages and page faults → object groups.** Weights, KV, experts, recurrent
  state and GPU programs are Objects in one ledger per tier, placed by the
  compute graph across VRAM, RAM and disk. A long context grows its KV in
  place; several models larger than VRAM share one card.
- **Processes → Images and Instances.** A model ships as an Image whose
  objects have precomputed layouts. Activating it DMAs them into place and
  attaches the recorded programs; parking it keeps its state for the next
  wake.
- **The scheduler → Steps.** A Step is one fenced round of GPU work over a
  model's ready requests, with the request rows as data. Cores take roles that
  can change between Steps.
- **Sockets → TCP and HTTP in the owner loop.** The NIC, TCP, HTTP parsing,
  tokenization, Step scheduling and the GPU launch run on one core in ring 0.
- **Files and the page cache → model objects placed directly.** Weights move
  from disk to RAM to VRAM by DMA, so the memory a Linux stack spends on a
  CUDA context, a caching allocator and a page-cache copy of the weights goes
  to the model.
- **Kernel modules → Units.** Each OS module is a Unit that declares its
  dependencies and what can change at run time; an application can register
  as a Unit too; see
  [Design goals](#design-goals).
- **Per-subsystem knobs → one tuning API.** One HTTP interface lists and
  changes parameters across modules, including parameters that policies
  register; see [Design goals](#design-goals).
- **In-place edits → reversible changes.** The change controller writes
  the undo steps before each change and rolls the change back if it fails or
  performs poorly; see [Design goals](#design-goals).
- **Reinstalling the OS → replacing the image while it runs.** The same
  change controller can swap in a new whole OS image and undo it; see
  [Design goals](#design-goals).

```text
  HTTP/SSE ─▶ polled NIC ─▶ TCP ─▶ HTTP ─▶ tokenizer ─▶ Request ─┐
                                                                  ▼
             GPU programs ◀── Step (one round, rows as data) ◀── owner core
                  │
   weights · KV · experts · programs = Objects in VRAM ⇄ RAM ⇄ disk
```

One OS-wide budget spans every model on the machine: each model holds an
equal floor of VRAM and RAM, the rest is lent by demand, idle models park to
RAM, and wakes follow the deadlines of the requests waiting for them.

## Design goals

Here are three of the design goals of ModelOS.

### 1. Make everything pluggable, in the style of DSH

**Goal.** Every part of the OS is a plugin, in the style of
[DSH (DeepSeek Harness)](https://github.com/deepseek-ai/deepseek-harness),
which makes each part of an application a plugin that can be reloaded at
run time.

**Why.** In an ordinary kernel, an agent cannot easily tell what it may
change. With plugins, one change lands in one Unit (a self-contained OS
module).

**Today.** The 16 OS modules are Units that declare dependencies and what
can change at run time, listed over HTTP. Parameters and the code of the
scheduling and Instance (one running model) policies change at run time.
Any other change, including a new design of memory management, the disk
reader, networking or the GPU driver, reaches the running machine as a new
whole OS image, which the change controller installs and can undo.

### 2. Make side effects fully reversible

**Goal.** When an optimization experiment performs poorly or fails, the
system can roll its state back with nothing lost.

**Why.** An agent runs many experiments, and many of them make things worse
or fail. It can only keep trying on a serving machine if every experiment
can be undone.

**Today.** The change controller, a program outside the kernel, writes the
undo steps first, applies the change, measures it on real traffic, and keeps
it or undoes it in reverse order. After a crash it undoes the change on
restart. In host tests, 116 trials each restored all 58 values. Parameters
and policy code are restored. For a new OS image the undo is a checkpoint of
the machine, or, where QEMU cannot save a device (for example a passed-through
GPU), a restart into the installed image. Tokens already sent, finished DMA
transfers, and evicted cache entries cannot be taken back.

### 3. One tuning interface for all modules

**Goal.** All modules share one interface for their parameters. The
parameters and policies of external models can also register with the OS.
Everyone calls the same API and declares the range of each parameter. This
makes it easy for an agent to tune parameters jointly across kernel modules,
and across the kernel and user applications.

**Why.** On Linux, disk, network, and scheduler settings each have their own
interface (sysctl, sysfs, ethtool). Settings also affect each other: faster
disk reads add network load. Tuning one setting alone hides this.

**Why external parameters register.** A scheduling policy, or a placement
policy that decides whether a model's data sits in VRAM, RAM, or on disk, is
compiled outside the kernel, yet its constants affect the same PCIe, VRAM,
and network. Unregistered, an agent cannot see them and must recompile the
policy for every value it tries. Registered, they share the kernel's table,
limit checks, and undo. Registering is optional.

**Today.** One HTTP interface lists all 58 parameters; if one value in a
request is invalid, the whole request is rejected. Disk, network,
Instance, scheduler and memory parameters, `policy.<name>` parameters and
`owner.<name>` parameters can all be changed through it.

**How to tune jointly.**

1. Read the whole table with a GET.
2. Send values for several modules in one POST.
3. Measure on real traffic.
4. Keep the change or undo it.

```sh
curl --data 'disk.read_lanes=2&net.ingress=8&owner.pacing_divisor=4&policy.pcie=64' "$MODELOS_URL/modelos/control/tuning/7"
```

`policy.pcie` exists when the sample policy `os/policy-sample` is loaded.

**Across the kernel and user applications.** An application registers
itself as a Unit in the change controller with a Python plugin (`--plugin`)
and declares its own parameters and policies. One trial then changes the OS
and the application together and undoes both if the result is bad. The two
sides are applied in order.

## Changing a running system

The commands below try a new configuration on a live ModelOS server and return
to the old one unless the result is clearly better. Run them from the
repository root against an active Instance (a running model) that is receiving
traffic.

```sh
export MODELOS_URL=http://127.0.0.1:8000  # address of the running server
export BOOT_ID=boot-1  # any name you choose; use a new one after every boot
curl "$MODELOS_URL/modelos/control/tuning/7"
curl --data 'disk.read_lanes=2&net.ingress=8&owner.pacing_divisor=4' "$MODELOS_URL/modelos/control/tuning"
python3 -m eval.evolve run --url "$MODELOS_URL" --instance 7 --journal "$HOME/modelos-trial-$BOOT_ID.json" --session "$BOOT_ID" --seconds 30 --cycles 4
python3 -m eval.evolve rollback-all --url "$MODELOS_URL" --instance 7 --journal "$HOME/modelos-trial-$BOOT_ID.json" --session "$BOOT_ID"
```

- **The two `curl` lines:** the first lists every setting of Instance 7 with
  its current value and range; the second changes three settings in one
  request. This direct change is not in the journal, so `rollback-all` does not
  undo it; to undo it, send the old values again.
- **`run`:** four rounds, each measuring traffic for 30 seconds, making a
  change, measuring for another 30 seconds, and keeping or undoing the change.
- **`rollback-all`:** undoes every change that `run` kept, using the journal
  file of undo records.

The instance number (7 above) comes from `/modelos/control/stats`, and the
session is any name you choose, renewed after every boot. Some effects cannot
be undone: tokens already sent, DMA transfers already finished, and cache
entries already evicted.

Details are in the [server API](os/server/README.md#joint-runtime-tuning) and
the [eval guide](eval/README.md#reversible-unit-trials).

### Trying a whole OS image

Start the server with `MODELOS_WARM=1`; `$evidence` is the evidence directory
that `tools/serve.py` prints at start. Passing the server's private device with
`--device` adds the Unit `image` with the action `replace`. The device is part
of the journal's identity, so pass it from the first controller command after a
boot on.

```sh
./modelos build --warm
echo "[[[\"image\", \"replace\", {\"candidate\": \"$(git rev-parse HEAD)\"}]]]" > plan.json
python3 -m eval.evolve run --url "$MODELOS_URL" --instance 7 --journal "$HOME/modelos-trial-$BOOT_ID.json" --session "$BOOT_ID" --device "$evidence/guest/warm.bin" --image-timeout 300 --plan plan.json --settle 30
python3 -m eval.evolve rollback --url "$MODELOS_URL" --instance 7 --journal "$HOME/modelos-trial-$BOOT_ID.json" --session "$BOOT_ID" --device "$evidence/guest/warm.bin" --image-timeout 300   # or commit
```

- **`build --warm`:** builds the new image.
- **`echo … > plan.json`:** writes a plan that replaces the image with the
  current commit.
- **`run`:** records the undo, publishes the image, measures live traffic on
  it, and keeps it or undoes it.
- **`rollback` or `commit`:** undoes the new image or keeps it.

If the new image crashes, or the controller itself dies, `recover` with the
same arguments finishes the undo without an answer from the guest. An image
change is a trial of its own and is not combined with other changes. Loaded
policies, live parameter values and open connections do not move to the new
image; tune it in later trials. Details are in the
[eval guide](eval/README.md#trying-a-whole-os-image) and the
[platform guide](os/platform/README.md#undoing-an-update).

## Models

| Model | Weights | Catalog | Status |
|---|---|---|---|
| Qwen3-0.6B, Qwen3-8B | BF16 | `qwen3-0.6b.toml`, `qwen3-8b.toml` | Served over HTTP/SSE; measured in the highlights above |
| Qwen3Guard-Gen 0.6B, 8B | BF16 fine-tunes | `qwen3guard-gen-*.toml` | Served alongside the Qwen3 models (many-model result above) |
| Qwen3.8-27B (`qwen3_5` family; `Qwen3.5-27B` in paper) | NVFP4 (`RadixArk/Qwen3.8-27B-NVFP4`), MTP draft, hybrid Gated DeltaNet | `qwen3.8-27b-nvfp4.toml` | Served; measured in the highlights above |
| Qwen3.8-Flash-Next | IQ3_S mixture of experts, experts in RAM | `flash.toml` | Served; its composed path is still in development |
| Qwen4-35B-A3B (no MTP) | IQ4_XS GGUF, two shards | `flash.toml` architecture | Assembled with `tools/qwen4_image.py` (four concurrent slots by default, `--batch 4`). Verified live on an RTX 5090 (32 GB) with all experts VRAM-resident (64/64 cache chunks, 10.30 GiB free VRAM): serves OpenAI JSON and SSE chat completions and passes all 12 checks of `tools/smoke_serve.py` alongside Qwen3-0.6B. The MTP draft is out of scope for v1 |

Catalogs are under `models/catalog/`. Qwen4-35B-A3B is assembled differently
from the others; see [Qwen4-35B-A3B Image](#qwen4-35b-a3b-image).

## Quick start

Use Python 3.11+, prepared weights/Programs and a boot receipt from the pinned
build. Initial toolchain, firmware, VFIO/KVM and boot preparation are described
in [getting started](docs/getting-started.md) and [environment](docs/environment.md).
`./modelos build` produces the boot receipt; packing below assembles the model
Image at the location referenced by its ordered `model_disks`. Keep one Image
per model when updating an existing deployment.

1. Pack prepared model inputs (use `pack --dry-run` to inspect the command):

   ```sh
   python3 tools/pack_image.py pack --weights WEIGHTS_DIR --programs PROGRAMS_DIR \
     --numerical NUMERICAL.json --catalog models/catalog/qwen3-0.6b.toml --output IMAGE_DIR
   ```

2. Serve the prepared boot receipt in the foreground:

   ```sh
   python3 tools/serve.py --port 8000 --watchdog
   ```

   Without `--image` it reads `build-done.json` from the configured build
   directory (`build` in `paths.toml`); the receipt selects the boot disk, model
   disks and memory. The command waits
   for readiness before exposing HTTP. `--dry-run` prints its plan; Ctrl-C or
   SIGTERM tears down serving and keeps logs in the reported evidence directory.
   If the VM exits before readiness, the error includes its return code, boot
   log path and last 4 KiB of boot output.

3. Probe readiness, select a registered model, and send a request:

   ```sh
   export MODELOS_URL=http://127.0.0.1:8000
   curl -fsS "$MODELOS_URL/healthz"
   curl -fsS "$MODELOS_URL/readyz"
   curl -fsS "$MODELOS_URL/v1/models"
   export MODEL=Qwen3-0.6B  # replace with an id from /v1/models
   curl -fsS "$MODELOS_URL/v1/models/$MODEL"
   curl -fsSN "$MODELOS_URL/v1/chat/completions" -H 'Content-Type: application/json' \
     -d "{\"model\":\"$MODEL\",\"messages\":[{\"role\":\"user\",\"content\":\"Hello\"}],\"max_completion_tokens\":16,\"temperature\":0,\"stream\":true}"
   curl -fsS "$MODELOS_URL/metrics"
   ```

4. Check the running endpoint with a single standard-library command:

   ```sh
   python3 tools/smoke_serve.py "$MODELOS_URL" --model "$MODEL"
   ```

   This checks health, readiness, discovery, metrics, JSON and SSE answers,
   stop handling, concurrent requests and recovery after a client disconnect.
   It prints a JSON report and exits nonzero on failure. No benchmark fixtures
   are required; see [smoke verification](tools/README.md#serving-smoke-verification)
   for timeouts and answer checks.

5. Optionally supervise the endpoint. `--watchdog` on `tools/serve.py` starts
   this for you; standalone, it probes `/healthz` and `/readyz`, retains
   evidence after consecutive failures and runs only a recovery command you
   give it:

   ```sh
   python3 tools/watchdog.py "$MODELOS_URL" --interval 5 --failures 3 \
     --restart-command "RESTART_COMMAND ARGS"
   ```

   Use `--dry-run` to probe and record evidence without running recovery.

For a long-lived deployment (hardware contract, systemd unit, Prometheus), see
[production serving](docs/getting-started.md#production-serving).

Completions return JSON by default; `stream: true` returns SSE ending in
`[DONE]`. Chat supports Qwen ChatML text messages with thinking disabled.
The engine uses greedy decoding (`temperature: 0`, `top_p: 1`); tool calls,
structured output and other sampling values return 400. Unknown models return
404, exhausted admission capacity 429, and unavailable models 503. `/readyz`
returns 503 until a registered Instance is Ready. See the
[server API](os/server/README.md) for supported parameters and the retained
`/generate` API, and [operating tools](tools/README.md) for packing and watchdog
receipts. Local library checks use `./modelos test unit`.

The same Image on stock Linux/CUDA: `eval/linux_image.py` serves a ModelOS model
Image on ordinary Linux with the vendor CUDA driver, using the production Rust
model and composer through the shared library of the `linux-image` example
(`tools/linux_image.rs`, built via `models/Cargo.toml`). The benchmark suite runs
it as the RQ5 stock-Linux control (`eval/bench/suite.py`): a guest worker,
`linux_image.py worker INPUTS OUTPUT`, that reads the Image from `/dev/vda`.
It needs no GSP-RM client or bare-metal guest, only a Linux machine with a
CUDA GPU and the Image on a block device. Limits: requests are served one at a
time (`bounds.max_batch = 1` in `models/src/linux.rs`), and it is a control
path for comparison, not the ModelOS serving path.

### Qwen4-35B-A3B Image

Flash-family GGUF models are not packed with `pack_image.py`. Assemble the
no-MTP Qwen4-35B-A3B parts disk and its serve receipt from an ext4 pack disk
holding the two GGUF shards and a tokenizer directory:

```sh
python3 tools/qwen4_image.py --pack SOURCE_PACK.raw --tokenizer TOKENIZER_DIR \
  --gguf gguf/Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf \
  --gguf gguf/Qwen4-35B-A3B-UD-IQ4_XS-00002-of-00002.gguf \
  --boot-disk BOOT.raw --output NEW_DIR
python3 tools/serve.py --image NEW_DIR/image.json --profile offload --port 8000 --watchdog
```

`--gguf` paths are inside the pack disk, in shard order, and `NEW_DIR` must
not exist. `--batch` sets the concurrent slots (default 4, range `1..=8`). The
step materializes the BF16 dense weights, compiles the sm_120 decode, prefill, QSA and router kernels (`tools/qwen4_kernels.py`) and
the GGUF catalogue (`tools/gguf_catalog.py`) itself; see
[operating tools](tools/README.md) for each. Serve and smoke-test it exactly
as in the steps above.

## Status

- **Inference** serves complete HTTP/SSE requests for every model above, one
  at a time or side by side on one GPU.
- **Training** has its objects in place: trainable adapters, their Adam
  moments and Step-lived gradients share the Step and device interface of
  serving ([`os/engine/training.rs`](os/engine/training.rs)); the forward and
  backward Steps are in development.
- **Paper snapshot vs `main`:** [arXiv:2612.35986](https://arxiv.org/abs/2612.35986)
  evaluates the 67,328-LOC / 4.27 MiB `.text` paper snapshot (verified up to
  2026-12-19). Subsequent `main` commits add `Qwen4-35B-A3B`
  (`tools/qwen4_image.py`), OpenAI-compatible serving/watchdog tooling, and the
  online RSI control plane (`eval.evolve`, whole-image replacement; kernel
  `.text` ~4.57 MiB in continuous CI `results/bench/20261224T080011Z-118c08a24-modelos-g485.json`).
- **Machines:** the numbers above run ModelOS as the operating system of a KVM
  guest that owns the RTX 5090 through VFIO; the image also carries a UEFI
  boot path for physical machines.
- **Runtime changes.** One API for disk, network, Instance, scheduler
  and memory parameters; Units, including applications registered with
  `--plugin`, and reversible trials of parameters and policies; and replacing
  the whole OS image while it runs through the same change controller, with
  rollback to the old image. Image
  replacement is also allowed on a guest with a passed-through GPU; if a
  replacement fails there, the machine restarts into the installed image,
  because QEMU cannot save the GPU's state. Image replacement is tested in KVM
  guests without a GPU.
- **Against llama.cpp on Qwen3-8B:** 1.19× its throughput at 16 concurrent
  requests (1,118 against 936 tokens a second); at one request llama.cpp is
  1.13× faster (98.5 against 87.0 tokens a second) and streams its first token
  sooner.
- **Next:** the latency of a single request, Flash's composed path, and more
  models through one graph composer.

## Repository

- `os/` the runtime: engine, server, platform, image, memory, devices
- `models/` model adapters (`src/`) beside the Image builders and catalogs
- `kernel/`, `kernels/` source pins, configs and GPU program capture
- `eval/`, `bench/` the guest harness, baselines and benchmark scenes
- `tests/`, `tools/` integration tests, build and receipt tools
- `docs/` design, engineering, guides and reports; `results/` measurements

Start with the [design](docs/design.md), then [engineering](docs/engineering.md).
Contributions are welcome through issues and pull requests; see
[CONTRIBUTING](CONTRIBUTING.md).

## Citation

If you use ModelOS in your research or engineering work, please cite our [paper](https://arxiv.org/abs/2612.35986):

```bibtex
@article{zheng2026modelos,
  title={ModelOS: Elevating Large Models to First-Class OS Abstractions},
  author={Zheng, Yusheng and Hu, Yanpeng and Yu, Tong and Chu, Kexin and Zhang, Wei and Quinn, Andi},
  journal={arXiv preprint arXiv:2612.35986},
  year={2026},
  url={https://arxiv.org/abs/2612.35986}
}
```

## License

MIT ([LICENSE](LICENSE)), with the GPL and third-party exceptions in [NOTICE](NOTICE).
