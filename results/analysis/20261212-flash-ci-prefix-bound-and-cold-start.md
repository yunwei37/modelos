# Flash prefix-bound descriptor comparison and cold start, 2026-12-12

## Unit failure

On initial base `dacae93f0`, the context-sized/disjoint-token test fails with
RUST_MIN_STACK unset at `runtime/native_banked_commit_tests.rs:207`.
Both recordings contain 27 calls. Exactly one byte differs: offset 40 of
role 40's argument buffer, the low byte of its sixth u64 (`reach`), is 1
at position 0 and 16 at position 33 for three rows. Both grids are [1,1,1].
All other argument bytes, roles, grids, blocks and shared sizes match.

`f5b9b4255` intentionally makes this argument depend on the published
prefix. Position rows contain n_bid = floor((position + 1)/4). The retained
prompt bound is next_power_of_two(max(n_bid) + 1), clipped to the admitted
pooled capacity. The original tensor-core scorer writes blocks below each
query's n_bid; the separate tail scorer writes n_bid itself. Top-k reads
only through that query's n_bid, with the original full-capacity stride.
Thus the bound covers every consumed score. Removing future-prefix CTAs
does not remove a producer for any score consumed by top-k.

The same bound is computed from the current published rows before template
lookup and stored in dimensions[4] of the recorded key. Same-bound replay
therefore has the same reach; crossing a bound selects a different key.
The existing preparation test covers same-bound reuse and transitions.

The corrected comparison asserts the exact reach and grid X for every
role 40 call before normalizing those two fields for the comparison.
It still compares every other descriptor field byte for byte and checks
the exact number of 256-query scorer tiles. It covers 3 and 257 rows at
positions 0, 33, 260, 276, 4096, 4112, 16384, 16400 and the final admitted
chunk. The disjoint tokens, banked commits and storage reuse assertions
remain. Rust production changes by zero lines; Rust tests decrease by two.

## Cold-start audit

The 06:00Z suite records 173.56 seconds and `Point time limit reached` for
`bench-cold-start-flash-modelos-sample20-1797055527878759605`, at
`f5b9b4255`. Its done.json records signal 15 termination, not a completed
cold-token latency. Its worker interval is 141.419 seconds; outer timing
also includes build/setup. The earlier 01:00Z suite point is 75.89 seconds
at `a995607bc`; its receipt records a completed request. These timing
boundaries must stay distinct.

The failed sample's `cold-0/guest/eval-boot.log` ends at line 68 with the
125-token request started after activation. No later Step, layer, source
or COPY completion is retained. It cannot identify the executing layer or
whether the unfinished request was awaiting GPU, CPU, source or COPY.

The review of `9ca42d249..f5b9b4255` covers the VRAM routed-output change,
the retained source/CPU continuation in `5784b4cad`, and prefix scoring.
Pending dispatch retains its source offset, batch size and request until
CPU readers and source writers drain; pending CPU-tail COPY retains the
completed grouping. The prefix scorer has no host wait loop. This review
finds no confirmed stall or template-key omission in those changes.
The failed cold request starts with zero cached input tokens: its first
prompt recording cannot reuse an earlier request's prefix-bound template.
The later PLE/expert overlap correction `9cbd0371f` is already in the parent;
its existing analysis explicitly leaves this cold-start cause unresolved.
No production fix for the 173.56-second point is claimed here.

The existing scheduled cold-start request in `test-requests.md` asks for
initial GPU/COPY posts/completions and Step seq/flag/progress. That is still
the missing evidence. No GPU or guest job was started for this review.

## Integrated verification

After rebasing onto `4c825ad1d`, all seven required builds pass, including
the actual none-target role releases with and without trace. Complete
normal library tests pass 121 cases with two existing ignored cases;
kernel passes 118 with the same two ignored cases. Both have zero failures,
with RUST_MIN_STACK unset. The normal outcomes match the initial complete
run case for case. Rust production remains 67,465 lines; tests decrease
from the integrated parent's 41,813 to 41,811 lines.

Evidence: the task's evidence directory contains `parent-reproduction.log`,
`descriptor-mismatch.json` and `cold-start-receipts.json`. The integrated
seven-build status and complete normal/kernel test logs are under
`evidence/integrated/`; the earlier root-level kernel log is the partial
run stopped when the new OS changes were integrated. Original receipts remain under
`/workspaces/modelos/jobs/`; the outer point is in
`/workspaces/modelos/evidence/ci-device/48939169629-1-modelos-g485/suite/suite.json`.
