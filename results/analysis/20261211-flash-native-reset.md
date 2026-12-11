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
