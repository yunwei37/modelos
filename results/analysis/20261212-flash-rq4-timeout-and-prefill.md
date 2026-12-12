# Flash long prefill and the 23:00Z RQ4 deadline

Reviewed code `9ca42d249` and receipts `d08ea9987` (18:00Z RQ4),
`8b432e2a4` (23:00Z RQ4), `a995607bc` (00:00Z RQ5-M1) and
`0b2e0e927` (01:00Z RQ2). Original jobs, measurements and logs remain.
No device run was started for this change.

## What the two RQ4 jobs actually did

The job directories under `/workspaces/modelos/jobs/` are:

- `bench-agentx-flash-modelos-sample20-1797012013464347482` at 18:00Z;
- `bench-agentx-flash-modelos-sample20-1797030014282767059` at 23:00Z.

Their `window-0-config.json` files name different input corpora and deadlines.
18:00Z uses the suite's five sampled requests and `timeout_ms=180000`.
23:00Z uses `agentx-eval-flash-sessions20.jsonl`, with 76 planned turns
across eight sessions, and `timeout_ms=1200000`. These conditions are
retained as recorded; this change edits neither one.

The 221.8-second 18:00Z job's `perf-done.json` records
`Scene guest exited0 while its replay client was active`.
Its client summary is interrupted by signal 15: one completed 24-token
answer and four unfinished requests. The final prefill position is 18,432
at Step 87. The 1,734.3-second 23:00Z job instead reaches the point's time
limit; its client summary records one complete and six timed-out requests,
with 69 of the 76 planned turns unfinished. Its completed case is
`ax-0-123`: 70,656 dataset input tokens, 1,176 output tokens,
686,641.085244 ms TTFT and 25.757342511489362 ms TPOT.
The server admission is 70,609 tokens. The last retained `TRACE_STEP` is
Step 1124, position 80,896, 512 rows, in subsequent prefill.

The 23:00Z log samples completed prefill Steps at wall intervals
15.341581351, 6.363599466, 5.316300131, 6.373412384 and 7.160107113
seconds before the completed answer; Step 1122 later records 7.149207339
seconds. There is no recorded prefix save/restore in this job. The trace
continues beyond layer-zero PLE, through decode and into later prefill.
The longer deadline, session corpus, continued work and earlier guest exit
explain the different job histories. These records do not isolate a latency
change caused by `8708a6702` or `9ca42d249`. Source, CPU and GPU occupancy
overlap; the GPU Program interval includes worker waits. They cannot be
summed or treated as isolated arithmetic timings.

## RQ5 and sessions20

`bench-rq5-flash-modelos-sample20-1797033614548963813` retains its original
2/5 completion. The 448-input request's guest start-to-first-output interval
is 3.951892947 seconds. The 27,648-input request completes with the recorded
19.075266150537633 ms TPOT; its guest prefill interval is 146.540330528
seconds. The three longer dataset inputs, 48,064 / 75,520 / 156,224 tokens,
retain zero first tokens before their 180-second client deadlines. The first
restores 1,536 prefix tokens. At cancellation boundaries, Steps 280 and 409
complete with wall intervals 2.863364953 and 3.096364949 seconds; each reply
flush is followed by the next request's admission. These two transitions
show completed Steps and request turnover during long prefill. The final
long request has no terminal Step sample.

The 01:00Z jobs ending `1797037213080933866`, `1797037328283371130` and
`1797037384313428087` retain their 15-second windows and interrupted
summaries. The first two start 113,273 and 95,948 server input tokens,
respectively. The third starts the 448-token case: first output follows
12.608959762 seconds after start, and its observation retains eight output
tokens before interruption. It does not record all four clients executing
prompt bodies simultaneously. The short case's decode Step sample records
710.065266 ms wall time; that sample and prefill timing do not identify an
individual CPU, source or GPU arithmetic cause.

## Keep prompt Expert results on the device

A concrete transfer cost is visible in the serving code independently of
those aggregate intervals. Mixed prompt `GroupPlan.routed` previously named
`HostBuffer::Routed`: each GPU down kernel wrote its results to mapped host
RAM, and the following GPU combine read them back. The reference prefill
keeps its `Dm` results on the device and uploads the CPU tail at its join
(`src/prefill/prefill.cpp`, `rows_cpu` COPY before combine).

Prompt recording now binds one charged VRAM result span. GPU groups write
it directly. CPU groups still compute their original contiguous tail in the
existing host span; the original leased COPY channel uploads only that tail.
The layer's completion flag follows that COPY's actual fence. Its existing
pending record distinguishes source preparation from tail upload, so repeated
polls do not regroup, resubmit CPU arithmetic or repeat source acquisition.
A source failure still drains an accepted COPY before the original failure
path closes the layer flags. Empty CPU tails issue no upload. Group ordering,
CPU/GPU assignments, kernels, route weights, PLE ordering and arithmetic stay
as recorded. Captured and composed window execution retain their bindings.

At capacity 512, top-k 10 and width 2,560, the charged result span is
52,428,800 bytes (50 MiB), reused by every prompt layer and chunk. Each layer
removes the GPU-results host write/read round trip; only CPU-tail bytes cross
back to VRAM. This is a transfer and dependency change, not a measured device
speedup. The next scheduled checks of the original failed long-prefill and
sessions cases must establish completion and latency after integration.
The worker uses its accepted Op's row and layer counts; duplicate copies
of those values and an unused mapping-list accessor are removed.

## Verification

On parent `e644e02ff`, all 31 affected host cases and 28 affected kernel
cases have identical names and outcomes after the change. The four os/models
lib/tests no-run builds, architecture release and real
`x86_64-unknown-none` role releases with and without trace pass.
Production Rust decreases by two lines; test lines are unchanged.

A temporary descriptor probe observes all 48 prompt down outputs in the host
mapping on the parent Flash implementation and fails its VRAM assertion.
With the change, all 48 outputs lie in the charged VRAM workspace at prompt
positions 17, 33 and 49, including template reuse and the resident selection.
Another probe starts at the completed CPU-tail boundary and emulates the
COPY channel's coherent release. Repeated pending polls retain its 20,480-byte
operand list, keep the layer completion flag at zero and leave the source
request counter unchanged, even with a poisoned route ID. A source failure
returns only after that COPY completes; an empty tail posts no COPY.
Both probes pass in host and kernel configurations after integration.
These are host binding/completion observations, not physical transfers or
measured device latency. Probe patches and logs stay with the task evidence;
the temporary Rust probe code is removed from the delivered tree.
