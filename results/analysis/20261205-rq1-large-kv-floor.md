# RQ1 large sparse KV budget floor

Receipt: `results/bench/20261205T110010Z-429db5b6b-modelos-g485.json`,
serving commit `429db5b6b`, recorded by `cce0ef859`.
Job: `/workspaces/modelos/jobs/bench-rq1-large-count-2-modelos-sample20-1796468411907413211`.

The job uses `window-0.json`, `window-0-observed.jsonl` and `window-0.log`,
not `requests.json`. `perf-done.json` retains the phase breakdown.
The observed file records three complete requests and seven 180-second
socket timeouts, all seven without a first token. The complete 27B requests
have TTFT 216.831856 ms and 77909.030049 ms; Flash's complete request has
TTFT 9333.989793 ms. Aggregate TTFT is null, while these per-request timings
remain present. No change to the measurements or timeout setting is needed.

`guest/eval-boot.log` records two initial activations and no park/wake cycle.
It records 156 VRAM-to-RAM KV moves for Instance 1 (1,083,121,664 bytes),
one for Instance 2 (7,753,728 bytes), and 394 `place_refused code=2` lines
for Instance 1 after its last request starts. Code 2 is `memory::Error::NoSpace`.
Those repeated faults cannot reach a compute fence while backing remains
unavailable. Earlier timeouts precede the first refusal; their long prefill
intervals must also be checked on the device after the budget correction.

The VRAM floor in `Retained::write_shares` used `Resources::kv_bytes`, the
physical startup heads, divided by `kv_layout.state.kv_tokens + 1`, the full
logical envelope. With demand paging these are different geometries. The
result undercounts the promised one-Request KV floor. The block placement
policy then selects tail blocks beyond that floor for RAM, despite those
blocks belonging to the same Request's envelope. This explains the incorrect
budget-driven demotion; the recording does not contain a full allocator
snapshot at the refusals.

The fix computes that floor from the complete `StateLayout::kv_bytes` and
its matching token count. Current physical VRAM holdings remain the input
to measured value. Explicit operator shares retain precedence. No placement
path, hardware slot, policy threshold or benchmark setting is added.
The existing footprint test covers sparse and fully backed holdings with
the same envelope, a smaller Request and an explicit share without adding
test lines. Returning its numerator to the startup holdings reproduces the
incorrect floor and fails the sparse case.

Device confirmation must use the existing large count-2 scenario, checking
completion, long prefill timing, KV destinations and NoSpace faults against
this receipt. Host checks establish the corrected budget calculation; they
do not establish the post-change device latency or Flash output correctness.

Validation: the original footprint test passes on `cce0ef859`; the revised
footprint test and all 13 budget tests pass after the fix. The negative
startup-bytes case reports a 26 MiB floor against the required 32 MiB.
Both `os` and `models` compile their libraries and tests with and without
`kernel`; the release architecture builder and the real
`x86_64-unknown-none` role build pass. Production Rust decreases by one line;
test Rust has zero net line growth.
