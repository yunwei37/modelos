# Flash colocation and source turns, 2026-12-12

Reviewed `e9440bb74`. Original jobs below are under
`/workspaces/modelos/jobs/`; their receipts and logs remain unchanged.
No device or guest was started for this change.

## Recorded conditions

The 03:00Z job `bench-rq1-large-count-2-modelos-sample20-1797044412695826971`
used `0b2e0e927`, before `e644e02ff` and `e9440bb74`. Its
`perf-done.json.request_breakdown` records the Flash 448-input/24-output
case at 81.306142120 seconds prefill and 453.863737446 seconds decode.
Flash completed 1/5 requests; the complete point is 4/10. The guest admits
447 prompt tokens. This is a different request from RQ5's 27,648-input,
94-output case with 19.075266150537633 ms TPOT.

The colocation log records zero active expert VRAM cache chunks and zero
RAM-seeded experts (`share=0x40`). The standalone RQ5 log records 35 VRAM
cache chunks and 2,613 seeded experts. These are different execution paths:
`os/policy-default/src/join.rs` sends a nonresident key without a kept RAM
source to CPU. `walk_step` groups those routes and `Source::begin` obtains
ordinary RAM slots and requests their three weight parts. With no expert
VRAM cache or seeded complement, routed expert execution starts through
this source/CPU path. The RAM seed budget also reserves the maximum cold
miss set; a minimum-size pool leaves no slots for the kept complement.
The same log retains 103 Flash GPU fault placements and one NoSpace
refusal on instance 1, followed by prefix RAM reclamation. Those records
show concurrent memory pressure, not a count of expert disk misses.
Neither a PCIe share of 141/256 nor a staging slot by itself establishes a
kept source. This change preserves those ownership and placement rules.

Two sampled Flash decode Steps have wall/source-read/GPU-Program/CPU-Op
intervals of 32.833958402/0.656910963/32.660301248/285.246422169 seconds
and 49.766507239/2.337598873/49.766893952/349.661332154 seconds.
CPU-Op intervals include worker waits and add across APs; GPU-Program
intervals include flag waits. They do not isolate arithmetic or add to wall
time. Thus cache loss and the resulting source/CPU route are established,
but these samples cannot assign all 453.86 seconds to disk reads, CPU
arithmetic, PLE, GPU arithmetic, or AP scheduling. The current receipt lacks
separate expert and PLE counters. A claim that one of these alone explains
that entire interval would exceed the evidence.

The 01:00Z sessions jobs ending `1797037213080933866`,
`1797037328283371130`, and `1797037384313428087` retain their 15-second
windows and zero completed requests. The third's original prefill interval
is 12.608959762 seconds. The 00:00Z RQ5 job ending
`1797033614548963813` retains 2/5 completions and three long requests
without a first token before their deadlines.

The completed 04:00Z RQ4 job
`bench-agentx-flash-modelos-sample20-1797048012707762264` uses `e9440bb74`
and retains 2/5 completions. Its short request records 7.737250723 seconds
prefill and 0.696985282 seconds decode. The three longer requests have no
first token. Its 27,648-input request's first output follows admission by
107.963s; the missing start record leaves receipt prefill null. These
records retain the original inputs and deadlines and do not establish a
latency benefit from the transfer change.

## Remove an AP source-wait barrier

`Walk::dispatch` previously remained inside an AP callback until every CPU
batch and the source reader's quiet fence completed. Its bounded address
wait only bounded one sleep, not the surrounding callback. Consequently a
pending weight read prevented that AP from returning to the shared ring
service loop and the platform cache/TLB rendezvous loop. Long prompt source
batches and reduced-cache decode both take this path.

The walk now retains its current source batch across pending AP turns.
Captured windows retain their CPU key list in the existing charged Order
scratch; prompts use their existing GPU-prefix/CPU-tail list. A pending turn
returns without regrouping routes, counting usage again, acquiring sources
again, or rewriting tables already read by GPU work. Completed GPU source
COPY is retained while CPU rows continue. CPU-tail COPY still occurs once,
and layer publication still follows CPU completion and actual source/COPY
drainage. A source failure resumes drainage before closing the layer.
Eight-row arithmetic batches, helper claims, source ordering, placement,
route weights and kernels are preserved. No additional queue or allocator
is introduced. The duplicate RAM-tier pointer and its GPU lookup forwarding
method are removed.

The existing `TRACE_STEP` now includes cumulative `pool_ns`, `pool_jobs` and
resident expert count. Adjacent Step records expose the preceding source/CPU
pool interval and routed expert work, alongside the existing Step wall,
source-read and GPU-Program intervals. These counters allow the next
scheduled observation of the original failed cases to distinguish source/
CPU pool work from other layer dependencies without a new trace stream.

## Verification

Validation logs, temporary continuation probes and item-by-item comparisons
are retained in
`/workspaces/.agent-state/coordinator/pod-agents/t-20261212T0419Z-flash-coloc-and-long-prefill/evidence/`.
On the parent, a temporary source-turn probe stays inside the callback until
its helper releases a source failure after one second, then returns Engine.
The correction returns Pending before that release for prompt and captured
decode, publishes one source request, and drains the subsequent failure.
With host CPU completion substituted, two more polls across an outstanding
quiet fence preserve that request and count ten/one expert jobs exactly once;
poisoned prompt route IDs are not regrouped. These are continuation and
ownership observations, not CPU arithmetic or device timing measurements.
The ordinary parent has 102 passing Flash host cases and 23 passing affected
kernel cases. After integration with `7b4bc0eb5`, all 26 affected host cases
and 23 affected kernel cases match the parent by name and outcome. All four
os/models host/kernel lib/tests no-run builds, architecture release, and real
none-target role releases with and without trace pass. Rust production is
67,471 to 67,470 lines; test lines stay at 41,814. The temporary probes do not
remain in the delivered source. Device latency
and completion after this change still require the existing scheduled
failed-case observations; this change does not claim that the 453.86-second
decode or the long-prefill deadlines are resolved.
