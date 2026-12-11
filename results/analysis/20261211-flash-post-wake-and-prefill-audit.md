# Flash post-wake preparation and long prefill

Reviewed `7b1af45a2`, its 20:00Z receipt, the 15:00Z activation receipt,
18:00Z RQ4 and 19:00Z RQ5-M1. Original jobs, outputs and measurements are
retained. No device or guest was started for this investigation.

## The 64.788-second exit is a preparation failure

The two activation jobs are under `/workspaces/modelos/jobs/`:

- `bench-activation-modelos-flash-1797001425483862264` at 15:00Z;
- `bench-activation-modelos-flash-1797019424739070886` at 20:00Z.

In the latter, `guest/eval-boot.log:159–163` records admission, restoration
of 447 prefix tokens, `ROLE_FLASH_PREPARE site=1 code=0`, and
`ROLE_INSTANCE_FAILED step=batch_submit ... error=0`. It never records the
post-wake request as started. Preparation returns `Invalid` before a GPU
submission; this is before output validation or a state/prefix comparison.
The reply closes with HTTP 200 and zero tokens after 79.709762 ms in
`activation-0-loaded-observed.jsonl`. `activation-cost.json` records zero
complete versus one case, which makes the activation run fail. Park
30.022597 ms and wake 92.107986 ms are completed control transitions.
The 15:00Z counterpart instead waits 180.120605034 seconds without a token.

The retained owner's tensor-bank selection is shifted by one Mapping.
`models/src/activation/implementation.rs:461` clears the weight view on
execution detach. Wake does request rebinding:
`os/engine/image_activation/owner/mod.rs` sets `body.banks.rebind = true`
after rejoining the retained Upload. However, Upload's `cache_mappings`
returns its command Mapping first, followed by the original Body aliases.
The reviewed `os/image/activation/code.rs:348` passes that full list to the
same directory-ordered bank selector used for cold residency. The selector
therefore starts one entry too early and rebinds tensor tags to preceding
Mappings. Cold residency supplies the Body alias list without that command.

Integration with `9d25a1a8c` includes the owner's correction: bank selection
receives `mappings[1..]`, while execution operands retain the complete list.
This fixes the definite bank-order defect at the preparation boundary;
post-wake tokens and completion still require the next scheduled device
observation. The owner correction belongs to that separate commit and is
not counted as this Flash change.

A temporary probe uses the existing actual one-row preparation fixture.
After recording its known one-row shape, it clears the tensor binding:

| Same one-row preparation | Result |
|---|---|
| Retained command cache present | Reaches final device binding |
| Retained command cache cleared | `Invalid`; first draft tensor address is zero |
| Tensor aliases rebound, cache still absent | Fresh recording reaches final device binding |

The fixture deliberately has no compute device, so reaching its final device
binding returns its original `State` result. This is a preparation probe;
no arithmetic or device completion is claimed. It establishes that cache
reuse can hide a cleared tensor binding; it does not itself reproduce the
one-entry bank shift or prove that the actual wake has zero tensor addresses.
Clearing C7 sources in `7ebce6a58` correctly stops reuse of retired fixed
operands and forces fresh resolution of the current tensor view. Restoring
an old command cache would retain the earlier lifetime defect.

The owner now restores the directory-ordered tensor and retained RAM-pool
views before execution. No address guessing, second binding cache or
retained dangling references are added in Flash. The source fix is present
in the integrated tree; actual wake output remains unmeasured here.

## The cold-start delta occurs before prompt execution

The original cold jobs end in `1797001728431468495` and
`1797019592464908900`. Their `perf-done.json` and
`cold-0/guest/eval-boot.log` give:

| Original measurement | 15:00Z | 20:00Z |
|---|---:|---:|
| Whole cold job elapsed | 68.8 s | 96.8 s |
| Process start to first token | 21.805915938 s | 49.628864604 s |
| Guest resume to first token | 18.164021034 s | 45.980863043 s |
| Flash initial activation | 12.384408862 s | 39.932710403 s |
| Started request to first output, guest clock | 2.034397166 s | 2.069686284 s |
| Body disk Move interval | 0.943783995 s | 2.543363003 s |
| Body bytes / loads | 5,462,119,464 / 1,083 | 5,462,119,464 / 1,083 |
| Retained cache chunks / ranked RAM entries | 34 / 2,610 | 34 / 2,610 |

Both requests have 125 server tokens and one output token. Both cold-file
receipts record the same 26,692,916 pages and zero pages resident after
explicit eviction. Almost all of the additional first-token interval is in
initial activation: 27.548301541 seconds. The two short prompt execution
intervals differ by 35.289118 ms. The record does not place that 28-second
increase in the grouped Expert launches or layer-zero PLE overlap.
Activation's summed COPY occupancy also rises, from 21.300177025 to
67.938014416 seconds; parallel intervals are not additive wall time.
The receipts do not isolate disk service, cache seeding and transfer
contention within that activation interval.

The activation benchmark's pre-park request separately records prefill
4.709602060 → 8.629660410 seconds and decode 0.472952400 → 0.841421681
seconds. These are the original 448-input request's phases, not wake times.
Its Flash initial activation is also longer: 19.090566573 → 36.822015228
seconds. The single reported decode Step has source occupancy
23.187634 → 40.453954 ms and GPU Program occupancy
51.172896 → 65.565696 ms. Those Program intervals include waits for CPU
work and copies; they do not isolate GPU arithmetic.

`91e94706a` preserves the one-to-eight-row grouped launch geometry. Its
larger prefill grid can therefore not directly explain a changed decode
launch grid. `8708a6702` changes the CPU PLE/Expert publication order and
keeps the final PLE fence; it does not change decode arithmetic descriptors.
At `os/model/experts/source.rs:446`, Expert reads are issued only after the
PLE callback reports no pending rows. The overlap does not itself post
Expert reads alongside unfinished PLE reads on those source lanes. Warm CPU
work can overlap PLE; its shared-resource cost is not separately timed here.
The 19:00Z receipt already includes both commits and records the original
448-input request at 4.497434877-second prefill. No isolated arithmetic or
PLE-stage timings exist for the 20:00Z pre-park request. These records do
not select either commit as the cause of its additional 3.920058350 seconds;
no speculative launch or dependency change is made from that aggregate.

## RQ4 has an early guest exit and an unsafe diagnostic writer

The sole 18:00Z RQ4 job is
`bench-agentx-flash-modelos-sample20-1797012013464347482`.
Its `perf-done.json` reports `Scene guest exited0 while its replay client
was active`. `window-0.json` is interrupted by signal 15, with one terminal
request and four unfinished planned requests. This is not a record of all
four unfinished requests reaching their request deadlines.

The raw trace reaches Step 87, position 18,432, 512 rows, layer 36. It has
no recorded Flash walk/source failure. The 27,510,315-byte serial file ends
with binary bytes and 24,892 zero bytes. These facts alone do not identify
the guest's exit instruction or prove a particular memory overwrite.

A concrete concurrency defect exists in the traced path. `Walk::run` runs
on an AP, but its per-layer `trace::positions` appends to the original
single-owner ring in `os/log.rs:175–296`. Its error note also flushes that
same ring and serial port from the AP. The serving owner concurrently
records Step/source events and drains/compacts the ring. The ring explicitly
has one writer; HEAD/TAIL loads and stores do not reserve a multiwriter
range. An append can race a drain/reset or compaction, so offsets and byte
ranges no longer obey that contract. The malformed terminal bytes are
consistent with this defect, but are not an instruction-level crash proof.

The correction removes the AP per-layer append. The AP still publishes its
existing atomic progress, abort and completion flags. Its failure diagnostic
is emitted when the serving owner collects the original CPU completion.
Owner-side Step, Object, request, window and Commit traces remain. There is
no additional lock, ring, allocation or progress protocol. This repairs the
Flash-side ownership violation; recovery of the original RQ4 job remains a
device observation for the next scheduled failed-scene check.

## The other long requests are still doing prefill

The original 19:00Z RQ5 job is
`bench-rq5-flash-modelos-sample20-1797015614885007341`. Its three long
requests have dataset lengths 48,064, 75,520 and 156,224, server lengths
48,031, 75,476 and 156,140, and zero first tokens before their original
180-second client timeouts. The first restores 1,536 prefix cells; the
others restore none. No Flash preparation, walk or source error is recorded.
At the two cancellation boundaries, Steps 276 and 399 complete with
3.324346580- and 3.607101806-second wall intervals. Their source occupancy
is 4.405143202 and 4.418408047 seconds across lanes; CPU Op occupancy is
43.294464992 and 46.600647003 seconds across workers. These overlap the GPU
Program waits and cannot be added or assigned wholly to arithmetic.
There is continued work and successful cancellation/reply turnover, not an
identified permanent Step stall. No extra replay of the two completed
requests was run.

The 20:00Z sessions jobs ending in `1797019213316614465`,
`1797019321307195325` and `1797019373335976587` all retain their original
15-second windows. The first admits 113,273 server tokens; the second
admits 95,948. The third admits the 448-token turn first and records its
22-token completion, then starts the 95,948-token request near the end of
the window. The other queued turns have no recorded admission in that log.
These receipts do not measure simultaneous execution of four Flash prompt
bodies. They retain the unfinished long turns and their original conditions.

Long-prefill speed and RQ5 5/5 completion remain pending. The existing
aggregate occupancy cannot select a safe new CPU/GPU split, staging change
or launch bound. Detailed source/compute/PLE timing on the next existing
failed scene, and activation-owner timing for the cold delta, are the
remaining localization work. Requests, deadlines, Images and benchmark
settings have not been changed.

## Verification

The actual Walk ring probe fails on the original AP append and passes after
the correction, with tracing enabled. The tensor/cache probe above passes
its three explicit preparation outcomes. Both temporary probes and their
original logs are retained with the task evidence; delivered test source is
unchanged. All seven standard builds pass, including the real none-target
role with and without trace. On integration with `447d9de46`, all 102 host
and 99 kernel Flash cases match `7b1af45a2` by name and outcome.
The correction reduces production by two lines and changes no test lines.
Subsequent integration checks and the remaining device request are recorded
in the task report. No completed wake, long-request deadline recovery or
device latency gain is claimed from these host checks.

After integrating `a5c85ca1f` and `9d25a1a8c`, all seven builds pass
again. The affected owner/Walk/runtime subset passes 22 host and
19 kernel cases, each matching the original baseline by name and outcome.
