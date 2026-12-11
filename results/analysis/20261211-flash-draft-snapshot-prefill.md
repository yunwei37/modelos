# Flash long-prefill snapshot reads, 2026-12-11

Review starts at `7140575f2`. No device or guest was started, and no input,
deadline, corpus, paper or benchmark definition was changed.

## Receipts and completed output

All job paths below are under `/workspaces/modelos/jobs/`.

| Receipt / runtime | Original job suffix | Result |
| --- | --- | --- |
| 14:00Z `7140575f2` / `c0c366732` (includes `11ab73626`), no trace | `bench-rq5-flash-modelos-sample20-1796997615421635534` | 2/5 complete, 118 output tokens; the other three time out before first output. |
| 09:00Z `f4d4aa5e4` / `ba32a93ea`, no trace | `bench-rq5-flash-modelos-sample20-1796979613622088465` | 2/5 complete, 118 output tokens; the same three long inputs time out before first output. |
| 13:00Z `c0c366732` / `11ab73626`, trace | `bench-agentx-flash-modelos-sample20-1796994013710485241` | 76 planned turns, 0 complete, 0 output tokens, eight recorded client timeouts; the point ends at 1,734.4 seconds. |

The two completed 14:00Z responses are coherent Python continuations: the
448/24 response contains `time.sleep(10)` and a timeout assertion; the
27,648/94 response contains IP-address properties and method definitions.
Their original text and IDs remain in `window-0-observed.jsonl`. No reference
stream is supplied for a token-for-token comparison. RQ4 supplies no output
text to assess.

The 448-token request changes from TTFT 3826.255537 to 4170.085531 ms,
and TPOT 29.97224852173913 to 28.583635 ms. The 27,648-token request changes
from TTFT 139564.90306 to 147406.529855 ms and TPOT
24.074268623655914 to 20.40463010752688 ms. Thus the retained decode
measurement improves while the prefill deadline remains unresolved; these
receipts do not isolate all intervening changes to `11ab73626` alone.

The Dec 8 `05dca2143` receipt contains runtime `90dd4f35b`. Its completed
Flash entries are separately selected W2 and ShareGPT probes, including
`bench-agentx-flash-modelos-sample20-1796724051098156997` (one 46/252
ShareGPT request) and `...-1796724847760852108` (`rq4-flash-sharegpt-c4`).
Their recorded selections and inputs differ from the fresh 76-turn session
workload. No additional reproduction of those completed probes was requested.

## Missing draft producer in the snapshot

The fresh trace is more specific than a request-level deadline:
`guest/eval-boot.log:62041` admits a server-tokenized 172,160-token request;
line 62043 starts Step 1, position 0, 512 rows. Lines 80952–80953 record
Commit 0 -> 512 and the completed round. Lines 80954–80955 show the next
mapping operation completing, and line 80956 posts Step 2/device 0/op 0.
There is no completion for it and no second `TRACE_STEP serial` record.

The corresponding source path is the SAVE after prefill Commit:
`os/engine/objects.rs::poll_prefix_publications` calls
`os/memory/tier/prefix.rs::start_save`; `advance` maps the snapshot payload
and posts its listed Move on the existing device. This locates the pending
operation outside the layer walk; it is not a pending CPU expert batch in the
first 512-token computation. The trace does not retain the copy channel's
hardware fault packet, so it does not separately identify its pending operand.

There is a concrete producer/range mismatch in the Flash declarations supplied
to that Move. The retained Image
`/local-nvme/model-disks/flash-live8/flash-parts.raw` is 304,487,936 bytes.
Its Live extension sets `window_cells=32768`. `prepare_program_step` supplies
E-9 with `first_needed = prompt_count - (window_cells + 64)`, saturating at zero.
For this admitted request it is 139,328. `mtp::Batches::plan` therefore emits
no draft rows in the first chunk. `Shape::checkpoint_regions` nevertheless
used to include draft logical pages 0..128 at Commit 512: 540,672 bytes of
key, value and scale data with no E-9 producer. The private draft pool uses
first-touch backing; the main chunk does not write those draft pages. Reset
explicitly excludes positional roles 5 through 9, so reset is no producer for
those pages either. The
shared SAVE copier does not back missing SAVE source pages before its Move.
A reusable main prefix alone is insufficient for this recurrent/draft root.

The same mismatch exists for the fresh RQ5 long requests. For the 48,031
server-tokenized request the first draft row is 15,199, while its initial
restored prefix is 1,536 tokens. The 75,476 and 156,140 server-tokenized
requests start draft production at 42,644 and 123,308 respectively. The
27,632 server-tokenized completed request starts at zero. Dataset token
counts above remain the original load-generator counts.

## Correction and scope of the result

Flash now declines SAVE of an intermediate long-prompt state whose draft
window has not yet been produced. Normal prefill continues, and the complete
prompt can still publish its root. Short-prompt intermediate roots and
full-context drafting keep their original behavior. Snapshot planning carries
the existing Live window into the state geometry and copies only the final
window plus the same 64-cell margin of draft KV, rounded outward to pages.
All main KV, GDN, PLE, index state and page tables remain in the root. SAVE and
RESTORE use that one region walk, including after bank reuse. No new flag,
allocator, policy, source path or compatibility wrapper is introduced.
The former snapshot-bank forwarding helper and repeated admission walk are
removed. Rust production and test line totals do not increase.

The existing retained-request case now checks that a skipped early draft
prefix has no SAVE layout and that the completed prompt does. The existing
frozen-root case exercises a permuted page map, full main-prefix copies,
windowed draft copies and restoration into two private writers. Existing test
functions and public-interface checks are retained within the same line budget.

This removes a demonstrated unproduced-source COPY and repeated intermediate
snapshots for these long prompts. It is not a measured device speedup or proof
that every original deadline now completes. The 14:00Z non-trace log has no
per-layer or per-COPY timings; CPU expert work and main-prefix snapshot cost
remain part of prefill. The next existing failed-Flash observation must confirm
that the RQ4 post-Commit Move no longer blocks and retain long-request progress,
completed counts and original outputs under the same settings.

## Host validation

On `7140575f2`, the unchanged and changed Flash subsets each pass 102 host
and 99 kernel tests; case names and outcomes match individually. After rebase
to `6a0dead2f`, all four os/models host/kernel lib/tests no-run builds,
architecture release, and real `x86_64-unknown-none` role release with and
without trace pass. Final runtime/state subsets pass 24 host and 24 kernel
cases, matching the parent case-by-case. The released-request SAVE lookup
keeps its original `None` result. Production Rust remains 67,515 lines and
test Rust remains 41,854 lines: both net changes are zero.

Build logs, complete per-case comparisons, original receipt extracts, byte-range
calculations and validation conditions are retained under
`/workspaces/.agent-state/coordinator/pod-agents/t-20261211T1418Z-flash-rq4-rq5-prefill/validation/`.
The original logs and numbers are retained. Device deadline completion remains
the next scheduled failed-scenario observation; no device result is claimed here.
