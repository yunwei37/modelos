# Flash streamed expert work, 2026-12-11

Reviewed parent `8f494c094`, including `bdea4618c`, against the retained
09:00Z and 10:00Z device records. No GPU or guest job was started here.

## Recorded requests

- `f4d4aa5e4`, `results/bench/20261211T090010Z-ba32a93ea-modelos-g485.json`:
  `bench-rq5-flash-modelos-sample20-1796979613622088465/window-0-observed.jsonl`
  records timeouts without a first token for 48064/119, 75520/110 and
  156224/104 requests. The first two request timeouts took 180.182 and
  182.112 seconds respectively. Its `guest/eval-boot.log` records multiple
  512-token chunks before the long requests end; this is progress evidence,
  not proof of a particular pending dependency at the deadline.
- `ab025209a`, `results/bench/20261211T100010Z-f4d4aa5e4-modelos-g485.json`:
  `bench-cold-start-flash-modelos-sample20-1796983787881759385/cold-0/guest/eval-boot.log:68`
  ends after the 125-token request starts. The point elapsed 173.93 seconds.
- The same receipt retains sessions jobs ending in `1796983212781895303`,
  `1796983317844531937` and `1796983368242414838`, with zero completed
  requests in their 15-second windows. Their elapsed times range from
  49.8 to 104.5 seconds.

- The subsequently landed `3347fee36` receipt,
  `results/bench/20261211T120012Z-8f494c094-modelos-g485.json`, records
  `rq1-large-count-4-modelos-sample20` at `8f494c094`: 20 requests,
  zero complete, elapsed 1219.519 seconds. Flash instance 2's 448/24
  request produced one token at TTFT 16286.221818 ms before timing out;
  its later four long requests produced none. The job's 181-line
  `guest/eval-boot.log` contains no `TRACE_FLASH_LAYER` records and the
  receipt has `cargo_features=[]`. The job suffix is `1796990414412940179`.

Job paths above are under `/workspaces/modelos/jobs/`. Their original logs,
requests, numbers and receipt associations remain unchanged.

## Removed work

1. `Fills::take` previously used the number of claimed eight-row batches as
   the source search origin until that number reached the source count.
   With one landed multi-batch source and the rest still reading, it searched
   the pending suffix again for each batch. A turn now visits each source once
   and drains its available batches, preserving the board fence, exclusive
   ready-word claims, helper sharing and completion credits. Later turns still
   revisit sources whose parts have since landed.
2. Prompt GPU groups previously split every expert interval into eight-row
   groups. The original `native_gu_swiglu_kernel` and
   `native_down_multi_kernel` already loop over eight-row tiles inside each
   expert interval. One full interval now supplies each routed GPU expert.
   A 17-row, ten-expert host case uses ten groups instead of thirty, with the
   same source and output row order. Zero-row Scan sources retain their source
   preparation but emit no arithmetic group.
3. Resident and fetched decode rows were cleared on the CPU before the GPU
   down kernel overwrote all their hidden-width output cells. Those clears and
   the resident planner's writable output view are removed. Tail-skipped CPU
   rows retain their required zeroing. Other CPU rows are written by the
   original CPU expert backend.

The retained source comparison is
`/workspaces/modelos/baselines/strata/src/kernels/cuda/iq_kernels.cu`
(`native_gu_swiglu_kernel`, `native_down_multi_kernel`): both loop from
`grp_start[g]` to `grp_start[g + 1]` in `GRP_NC` tiles, independently of
`gridDim.y`'s expert-group stride.

A deterministic single-worker count with 512 source entries, only the last
source landed, and 512 rows on that source gives 31,264 readiness loads for
the parent search and 575 for the changed turn. This is a count of the
specified algorithm's work, not a device latency or throughput measurement.
The cases are retained in the task's `validation/streamed-scan-work.json`.

## Validation and remaining observation

Existing Flash tests exercise partially landed multi-batch sources, four
concurrent helpers, disjoint complete row coverage, stale board fences,
zero-row source credits, resident/fetched table order and the full 17-row GPU
interval. Test functions were retained; duplicate cardinality assertions and
obsolete output-clear fixtures were replaced within the existing line budget.
Rust production changes: -7 lines. Rust test changes: 0 lines.

Build results and the parent/changed per-test comparison are retained under
`/workspaces/.agent-state/coordinator/pod-agents/t-20261211T1219Z-flash-prefill-timeout/validation/`.

The retained cold-start log has no per-layer trace after request start. This
review does not establish its pending ticket, or demonstrate that the 125-token
request, sessions windows or long-prompt deadlines complete after these edits.
The next already scheduled failed-Flash observation should retain the existing
`TRACE_STEP`, `TRACE_FLASH_LAYER`, Step post/done records, output IDs/logits and
original timing conditions. No benchmark setting or deadline was changed.
