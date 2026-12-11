# Flash native reset copied Tensor payload into running state

Investigation starts at `40905338a`. The shared checkout was left untouched.
No device or guest was started, and benchmark inputs and settings were unchanged.

## The retained producer values identify the reset source

The trace-enabled job
`bench-agentx-flash-modelos-sample20-1796887289770002713` records runtime
`0aa11f044` and `cargo_features=["trace"]` in its `inputs.json`. At position
zero, 45 rows, layer zero, its `guest/eval-boot.log:56820` onward records
finite attention, QKV/Z/alpha/beta projections and gate/beta. Convolved rows
at site 8 are `0x7fffffff`, followed by nonfinite recurrence and output.
The pre-GDN state/history samples at lines 56837–56838 are
`0x0fdb37c5` and `0x67a6e669`, respectively.

The selected Image is
`/local-nvme/model-disks/flash-live8/flash-parts.raw`, 304,487,936 bytes.
Its native State declaration has bank stride 4,119,445,504 bytes and table
stride 3,407,872 bytes. GDN starts at offset zero; one layer spans 3,268,608
bytes and its convolution history starts at offset 3,145,728. These are
owner-relocated offsets. Tensor bank 51 has an unplaced alias of zero and
a payload starting at Image offset zero, spanning 123,822,300 bytes.

The old reset builder compared these two independent offset domains as if
both were resident virtual addresses. It emitted zero COPYs and then
overlaid the intersecting Tensor payload. Reading four bytes from that
payload at offsets zero and 3,145,728 gives exactly the two trace samples.
This establishes the wrong reset producer; equal launch argument bytes
could not reveal this data overwrite. The sampled first nonfinite value is
the convolved/L2 intermediate after corrupted history enters GDN; these
samples do not separate convolution from its subsequent in-place Q/K
normalization, or establish that every earlier tensor element was finite.

`fe1833151` introduced the shared native/resident initialization loop. Its
parent's native state binder emitted zero ranges and page maps directly,
without looking up Tensor payload overlaps. The fix retains that one shared
State binding path and limits payload intersection to resident declarations
(`storage[0] == 0`). Native page maps continue to use their explicit payload;
native running state remains zero. Bank relocation, prelude dependencies
and COPY fences are unchanged.

For this Image, the erroneous GDN and PLE overlays total 118,038,528 bytes.
Removing them removes that much reset payload staging and that much COPY
work per reset bank. These are source-derived byte counts, not measured
device latency or throughput improvements.

The existing configured-state test now includes an unused payload Tensor
with alias zero, matching the native placement contract. It checks that
native payload resets target only the declared metadata/page-map domain.
The old implementation fails that assertion; the correction passes. The
existing context, bank, draft, mapping and reset coverage is retained;
duplicate checkpoint-count assertions are removed, with no new test case.

## Native output publication checks the selected logit

The original sampler returns token zero when no candidate wins, including
an all-NaN head. A token bound check alone accepts that fallback. Native
windows now use the original indexed COPY kernel to gather each sampled
token's actual logit after acceptance and MTP consume their known-token
seeds. Those seed cells are reused; no additional buffer is allocated.
The same Step's completion fence precedes validation of all sampled logits.
NaN or either infinity returns the existing Invalid error before publishing
any CPU output or Commit. Legal token zero and finite logits remain valid;
sampling and model arithmetic are unchanged. The extra work is one small
indexed COPY launch per native target row.

All builds initialize active target IDs to -1, so a missing sampler write
uses the existing token bound check. Opaque captured windows retain their
original token bound validation; the selected-logit check covers the native
serving path. The original broad first-layer diagnostic COPYs and their
76-byte trace allocation are removed now that their reset source is known.
All retained diagnostic logs remain unchanged. Window traces now name the
first sampled logit `sample_logit_bits`, rather than the former first
vocabulary entry `logit0_bits`.

The existing batched-publication case supplies token zero with a late-row
NaN, positive infinity and negative infinity, and checks that the entire
batch's public output and Version remain unchanged on each failure.
Retirement releases writer/round references after the completed Step even
when publication validation fails; it returns the original error afterward.
The existing prepared-window test exercises this with completed hardware
substitutes and NaN readbacks. Returning early previously retained round
references into a binding slot that the caller then returned.

## First park is a rejected control request

The three later original activation jobs
`bench-activation-modelos-flash-1796839410878335454` (`df2186cfe`),
`bench-activation-modelos-flash-1796857414836882184` (`36ec7aec0`), and
`bench-activation-modelos-flash-1796875414906583172` (`728e27a15`)
all retain `accepted=false,instance=2,state=1,live=0,error=2` in sample zero's
`deactivation_response`. No inactive snapshot or wake follows. This supplies
the distinction missing from the earlier 294.036-second observation:
the park request was refused, rather than an accepted Flash detach hanging.

`os/engine/owner/mod.rs::manage` rejects a Ready park if `park_idle` returns
false. `os/engine/objects.rs::park_from` refuses an outstanding Step, KV
placement or placement request even with live count zero. The old receipts
do not retain those three fields at the POST, so they do not select which
one refused the request. `eval/perf.py:220–221` then waits for Retained after
the rejected POST without issuing another park. This is outside this task's
Flash source ownership. No engine/server/tool change or speculative Flash
detach change is made here; the first-park issue remains a follow-up.

## Validation boundary

The baseline Flash host subset passed 102 tests. Build and focused-test
logs, the exact disk/trace offset comparison, the corrected-fixture failure
and successful correction are retained with the task report's local evidence.
After integration with `e9092d471`, all four host/kernel lib/tests compilation
checks, architecture release and native role release with and without trace
passed. Flash subsets passed 102 host and 99 kernel cases; trace runtime
passed 14 and binding passed two in each configuration. The final integrated
runtime subset passed 14 in each configuration. All matched baseline case
names passed, with no newly failing case. Production Rust decreases by 17
lines, from 67,555 to 67,538; test lines remain 41,864.
Device output recovery, guard launch overhead and park/wake completion still
need observation in the next existing failed-Flash scenario. No recovered
device output or performance result is claimed from host validation.


## Receipts after the reset correction (2026-12-11 09:00Z and 10:00Z)

The following original jobs were inspected without starting another device or
changing their inputs. The RQ5 runtime is `ba32a93ea`; the two RQ2 runtimes
are `f4d4aa5e4`, which contains that correction. All three
`inputs.json.build.runtime.cargo_features` arrays are empty. Their guest logs
contain no `TRACE_` or `ROLE_FLASH_OUTPUT` lines, so actual
`sample_logit_bits` values are not present in these receipts. The original
304,487,936-byte Image still matches the recorded path and modification time;
its Graphs header has count zero and producer zero, so it offers no captured
window. Completed native outputs passed the finite selected-logit check under
`ba32a93ea`, although the receipt does not retain those logits themselves.

| Job suffix under `/workspaces/modelos/jobs/` | Observed result |
| --- | --- |
| `bench-rq5-flash-modelos-sample20-1796979613622088465` | 2/5 complete, 118 output tokens; three requests time out before their first token. |
| `bench-agentx-flash-modelos-sessions20-1796983212781895303` | 76 planned turns in eight sessions; the first 113,344-token request was submitted; no terminal request or output token before the 15-second interrupted summary. |
| `bench-cold-start-flash-modelos-sample20-1796983787881759385` | `cold-0/perf-done.json` records SIGTERM; the guest admitted and started a 125-token, one-output request, with no recorded output or completed cold sample. |

The first RQ5 response contains 24 IDs, beginning
`388, 854, 10795, 7, 16, 15, 8, 198`, and Python text beginning
`time.sleep(10)` and `with pytest.raises(TimeoutError)`. Its 448-token input
has TTFT 3,826.255537 ms and TPOT 29.97224852173913 ms. The second response
contains 94 IDs, beginning `3773, 363, 271, 262, 554, 3573`, and Python
`ipaddress` code containing `def compressed(self)` and `class _BaseIPv6Address`.
Its 27,648-token input has TTFT 139,564.90306 ms and TPOT
24.074268623655914 ms. These are the retained outputs; neither is an all-zero
ID or repeated-exclamation response. No additional reproduction of these
completed responses is requested. The unavailable reference streams do not
supply a token-for-token model comparison.

The remaining RQ5 inputs are 48,064, 75,520 and 156,224 tokens. Each client
records HTTP 200, zero output tokens and `TimeoutError('timed out')`, with the
original 180,000 ms timeout. Their observed request spans are 180.182397260,
182.112008231 and 182.145963663 seconds. The job's roughly 780-second total
includes build, activation and the sequential request drain; it is not a
single decode interval. Guest admissions show each request starting at
cached-input length zero. The last request has no subsequent round profile
in the retained log. `ROLE_ROUND_PROFILE.pass_ns` is the absolute guest
clock (`now` in `Instance::finish`), not elapsed prefill time; only `wall_ns`
is that Step's elapsed time. The two late round profiles are therefore not
measurements of a 355- or 537-second Step.

The sessions configuration has `window_s=15` and `timeout_ms=1200000`;
its summary records `partial=true, interrupted_signal=15`. Its roughly
104.5-second job total is not an observed per-request timeout. The same
batch's `flash-sessions-2` and `flash-sessions-4` jobs (suffixes
`1796983317844531937` and `1796983368242414838`) take 49.892 and 49.759
seconds in total. They each retain 76 planned turns, two and four submitted
requests, zero terminal requests and zero output tokens in their 15-second
windows. Each guest logs one admission and no trace or Flash output error;
RSS remains below the recorded budgets. The cold job
records `SystemExit('terminated by signal 15')`; the original suite job
entry records `Point time limit reached` at 173.93 seconds. This identifies
the suite point limit as the termination boundary, without changing that
limit. The guest reaches Ready for Flash, starts the 125-token
request, and has no subsequent completion or walk error. These records do
not distinguish an outstanding PLE read, expert read/compute, COPY, GPU
Program, or a missing completion. They do not identify another reset or
numerical defect. The three guest logs record 141, 49 and zero completed
GPU fault placements, respectively, with no `place_refused`, `NoSpace`,
Flash walk error or source error. These events identify recorded placement
progress, without selecting the unfinished dependency.
The post-traffic profiles still report Flash as Ready with live count one;
`instance_profiles` is empty and the phase counters are null. No per-phase
CPU/GPU/COPY attribution is available from those profiles.

The respective peak process-tree RSS values are 34,556,043,264,
34,830,630,912 and 35,779,166,208 bytes, each below its recorded
38,654,705,664-byte budget. Peak host RSS is also below the recorded
8,589,934,592-byte host budget. No receipt records a watchdog budget
violation; no memguard kill is attributed to these jobs. Raw jobs and their
original exit statuses are retained.

## Remove repeated CPU source scans; expose prefill in the existing trace

The long-prompt path shares `Fills::take` with decode. Once the number of
claimed eight-row batches reached the source count, its scan always wrapped
from the end to entry zero. With multiple batches per expert, each later
claim rescanned the exhausted prefix. A helper now resumes at its last
selected source after the initial one-entry-per-claim range. This keeps
consecutive batches on that source and retains the original board fence,
atomic credits, source-ready compare/exchange, eight-row bounds, disjoint
outputs and disk/reader drainage. A single-batch-per-source decode retains
the original scan starts. No new scheduling state, allocation or policy is
introduced. The unused refusal atomic is removed; the actual failure result,
progress log, helper abort and GPU release flags remain.

A serial all-landed host scan model compares the exact emitted
`(expert, first, count)` multiset for 1,005 constructed workloads. For 256
experts with 32 rows each, the source probes change from 98,944 to 1,279 for
the same 1,024 jobs; with one or eight rows per expert both versions make
256 probes. These are modeled work counts, not captured routing data or
measured device speedups. They do not establish that this scan is the main
cause of any retained timeout. Existing Rust coverage exercises late source
readiness and four concurrent helpers, including multi-batch experts.

The existing `TRACE_STEP` and object trace now include prefill as well as
windows. `TRACE_FLASH_LAYER` names the Step, layer and rows when both its
PLE dependency and GPU route doorbell are ready, once before the source/COPY
work for that layer. A pending COPY retry emits no repeated layer event.
On the next already scheduled failed-Flash observation, enable the
existing trace build and retain the runtime features, Step/position/rows/bank,
Step post/completion records, source faults, first/last outputs and sampled
logit bits. Keep the original Image, requests, timeout and benchmark settings.
The long-prefill timeout and interrupted cold-start request remain open until
their actual unfinished work is identified; this host optimization does not
claim to resolve them.


## Follow-up host validation

Flash subsets pass 102 host and 99 kernel cases, with identical case names
and outcomes to `ab025209a` and no new failures. The host run preceded
integration with `f045dda11`; the kernel run followed it. On the integrated
source, the four os/models host/kernel lib/tests compilation checks,
architecture release and real `x86_64-unknown-none` role release with and
without trace all pass. Final host source-worker and runtime subsets pass
16 and 14 cases, respectively, matching the original baseline individually.
Production Rust decreases by two lines relative to the integrated parent
(67,534 to 67,532); test Rust remains 41,855 lines. The original job data,
all build/test logs and scan-work comparisons are retained. No guest was
started and no new device performance measurement is claimed.
