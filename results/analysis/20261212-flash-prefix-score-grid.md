# Flash prompt progress and prefix scoring, 2026-12-12

The reviewed source is `5784b4cad`. Original receipts and raw logs remain
under `/workspaces/modelos/jobs/`. No device or guest run is started here.

## The 04:00Z RQ4 failure (754-second outer point)

`bench-agentx-flash-modelos-sample20-1797048012707762264` runs `e9440bb74`.
It contains five independent serial requests, not session turns. In
`window-0-observed.jsonl`, the complete request history is:

| Index / case | Dataset input / requested output | Actual output | Request elapsed seconds | Result |
| --- | --- | --- | --- | --- |
| 0 / ax-25-2208 | 448 / 24 | 24 | 8.458678 | complete |
| 1 / ax-11-897 | 27,648 / 94 | 94 | 109.932259 | complete |
| 2 / ax-11-1084 | 48,064 / 119 | 0 | 180.186106 | socket timeout before first token |
| 3 / ax-1-3195 | 75,520 / 110 | 0 | 182.277002 | socket timeout before first token |
| 4 / ax-38-2229 | 156,224 / 104 | 0 | 180.391969 | socket timeout before first token |

All five receive HTTP 200; the three errors are `TimeoutError('timed out')`.
The client drains at 661.246013 seconds relative to its first due request.
The outer receipt reports `RuntimeError: performance adapter failed`.
The first failed request is exactly index 2, not a failed decode token.
The two completed answers are coherent Python continuations: a sleep and
an expected timeout assertion, then IP-address property definitions.
Their 118 original output IDs and text match the two completed 00:00Z RQ5
answers. Neither receipt supplies an expected reference stream.

The RQ4 guest log admits 447 and 27,632 server-tokenized inputs at lines
49,616 and 70,848. Request index 2 restores 1,536 prefix tokens at line
338,909. Its retained submission at line 627,827 is session 4/request 1,
Step 270, position 31,744, 512 rows. Later records reach Step 326,
position 46,080, 512 rows (line 772,213). The final retained inference
record is Step 501, position 44,032, 512 rows at line 1,204,674; the
preceding Commit publishes 43,520 to 44,032. Step service records
continue to the end of the log. Ring-drop notices at lines 457,332,
619,892, 624,634 and 1,656,459 omit admission and boundary events.
Consequently the log does not identify the exact final executing request,
layer, or all completed Steps at teardown. Those missing identities cannot
be inferred from worker service-ticket numbers. No source-error or panic
is retained. The exact observed failure boundary is the client deadline;
the retained Steps show prefill progress beyond layer zero.

At Steps 204 and 268, wall/source-read/GPU-Program/CPU-Op intervals are
3.015658/2.281332/3.009033/37.753837 and
3.676030/2.705721/3.676458/42.329259 seconds. CPU intervals add across
workers and include waits; GPU intervals include worker-flag waits.
These figures establish overlapping source and execution cost, not an
isolated arithmetic profile.

## RQ5 and sessions

`bench-rq5-flash-modelos-sample20-1797033614548963813` uses `8b432e2a4`:
the same two requests complete, and the same three longer inputs time out.
The 27,648-token TTFT is 146,622.904721 ms versus RQ4's
108,053.862915 ms. The short RQ4 receipt retains 7.737250723 seconds
prefill and 0.696985282 seconds decode; the RQ5 short prefill is
3.951892947 seconds. These are different source revisions and timings.

The 01:00Z sessions jobs ending `1797037213080933866`,
`1797037328283371130` and `1797037384313428087` use `a995607bc`.
Each retains a 15-second observation and all 76 planned turns across eight
sessions. Completed turns and completed sessions are both zero. They
dispatch one, two and four client requests, respectively; each guest log
retains only one request-start event. The third retains eight
output tokens for its 448-token case and 12.608959762 seconds of guest
prefill. No later session turn is observed, so these windows do not measure
a repeat-turn cache-hit rate. The current source retains main KV, recurrent
state and PLE history through its ordinary checkpoint/restore path; the
1,536-token restore above is an actual reuse event.

The same RQ4 log records 35 VRAM cache chunks, 2,613 RAM-kept experts,
a PCIe share of 141/256, and 16 staging slots. The current prompt path
routes resident and kept Probe sources to GPU groups, streams the CPU tail
through the original RAM source owner, and shares original eight-row CPU
batches across the walk and up to 15 helpers. Source batches retain both
CPU readers and accepted disk writers through the quiet fence. PLE uses the
same reader before layer 1 consumes its rows. `5784b4cad` already yields
pending source callbacks between worker turns. This review keeps those
assignments and kernel batch widths. One remaining serialization is
`os/model/experts/source.rs:446`: expert read submission runs only when
the PLE callback returns false. `Filler::serve_ple` currently returns true
through its last pending PLE read. Cold layer-zero expert reads therefore
follow that PLE drain, while already-landed CPU and kept GPU work can
overlap it. The receipts do not separate the time spent at this boundary;
this patch does not change reader priority or claim to remove that cost.

## Bound the prompt scorer

The prompt `qsa` lowering launches its tensor-core block scorer with
`reach = index.pooled_rows`, the full admitted context capacity, for every
256-query tile. The original scorer first loads the query tile, then reads
its largest `n_bid` and exits future blocks. Thus unused grid blocks still
load queries and synchronize, at every QSA layer and prompt chunk.
The reference prefill instead bounds its launch by the tile's final
query's `n_bid + 1` (`src/prefill/prefill.cpp`, C-1).

The correction uses the current published position rows' largest block
index plus one, rounded upward to a power of two and clipped to the
admitted pooled capacity. That bound also belongs to the prompt template
key: positions in one bound reuse a Program; a larger bound selects another.
This retains a logarithmic number of prefix shapes instead of one command
source for every chunk. All valid pooled blocks remain covered, including
the tail. Score-buffer stride, query tiles, tail scorer, top-k, selected IDs,
attention, state appends, source assignment and arithmetic stay unchanged.
No new placement fraction, batch limit, or queue is introduced.

This removes known future-prefix launch work; it does not establish that
the original 180-second deadlines or 15-second windows now complete.
Source/CPU cost remains material in the retained long-prefill samples.

## Descriptor evidence

A temporary probe reads the actual retained prompt descriptors in the
existing fixture. Its admitted index pool is 2,050 blocks. On `5784b4cad`,
all 24 tensor-core scorer launches at position 17, 260 rows, have grid X
17; the probe's prefix-bound assertion fails. With this change, grid X is
1 at positions 17/33/49, 2 at 260/276, and 16 at 4096/4112. Each pair of
query tiles retains grid Y 16/1 across all 12 QSA layers. The installed
source remains 6,041,728 descriptor bytes. Same-bound replay retains the
same installed source; crossing a bound selects another. The kernel-feature
probe covers all seven positions and passes. These observations qualify
launch coverage and reuse; they do not execute the device arithmetic or
measure device latency. The temporary probe code is removed from delivery.

The existing prompt test now covers later positions and two prefix-bound
transitions, with no extra test function or net test line. Native QSA's
repeated state-range resolution is consolidated into the same four original
bank spans. Production Rust decreases by four lines, tests by zero.

## Integrated verification

On parent `2d62d27c7`, all six focused host cases and all six focused
kernel cases have identical names and passing outcomes after the change.
No `RUST_MIN_STACK` override is used. All four os/models normal/kernel
lib/tests no-run builds, architecture release, and actual
`x86_64-unknown-none` role releases with and without trace pass.

Evidence is retained in
`/workspaces/.agent-state/coordinator/pod-agents/t-20261212T0500Z-flash-agentx-and-sessions/evidence/`:
`receipts.json`, `parent-scorer-probe-v3.log`,
`changed-scorer-probe.log`, `changed-kernel-scorer-probe.log`,
`focused-comparison.json`, `validation-status.json` and the seven build logs.
The original failed long-prefill and sessions cases still need their next
scheduled device observation for completion, output and latency after
integration. No new device round or replay of completed cases is requested.
