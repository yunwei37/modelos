# Flash wake cache lifetime and prefill group parallelism

Reviewed `b5de6ead6`, including the `a3cb88c8a` runtime in the 15:00Z RQ2
receipt. No device or guest was started. Original jobs, inputs, outputs and
benchmark definitions are retained.

## The exit follows the first wake request's client timeout

`results/bench/20261211T150011Z-a3cb88c8a-modelos-g485.json` records
`bench-activation-modelos-flash-1797001425483862264` exiting 1 after
221.903 seconds. Its `window-0-observed.jsonl` is the request BEFORE park:
448 input tokens, 16 output tokens, TTFT 4733.528593 ms and TPOT
31.5267364 ms. `perf-done.json.request_breakdown` places prefill at
4.709602060 s and decode at 0.472952400 s for this request.

Sample zero in `activation-cost.json` then records an accepted park, Retained,
Ready after wake, park 30.298181 ms and wake 93.783255 ms. Those are completed
control transitions, not a completed post-wake generation cycle. The first
post-wake request, in `activation-0-loaded-observed.jsonl`, has HTTP 200 but
zero output tokens and `TimeoutError('timed out')` after 180.120605034 s.
`activation-0-loaded.json` records zero complete and one failed/short request.
`eval/perf.py:950` requires each wake sample's complete count to equal its
case count; this sample supplies 0 versus 1, so the adapter returns failure.
There is no second park/wake cycle in this job; the failure occurs in generation immediately after wake 1.

Under that job, `guest/eval-boot.log:158–160` records the new request,
restoration of 447 prefix tokens, and its first submit at guest time
`0x8223d428e`. No subsequent output, walk error or source error is recorded.
Its ordinary build has no trace feature. Its post-traffic profile has Flash
Ready with live count one, empty instance profiles and null phase counters.
These records identify the failed request and termination boundary, but do
not identify the pending hardware command or separate its CPU/COPY/GPU work.

## A reproducible C7 lifetime defect needs an owner correction

A retained recording contains fixed workspace and live-port addresses in
addition to its declared state, worker and COPY patches. The fast-park owner
retires Acceptance before parking Resources at
`os/engine/image_activation/lifecycle.rs:573–580`.
`os/image/activation/acceptance.rs:328–332` unmaps the accepted argument and
workspace allocations and releases their metadata backing. In contrast,
`os/image/activation/resources/prepare.rs:226–236` constructs fresh binding
slots but reuses the same TemplateSources whenever `sources` is already set.
Its cache is cleared only by full preparation retirement, at lines 124–126
and 278–280; fast park uses `Resources::park_state` instead.

Flash's key at `models/src/flash/runtime.rs:652–659` describes shape, row
count, draft geometry and capture selection. It deliberately contains no
activation counter. `prepare_prompt_program` selects that key before lowering
new buffer bindings. Native materialization in
`os/gpu/program/template.rs:79–115` patches only declared sites, not arbitrary
fixed operands. Thus reusing the owner cache after an operand Mapping changes
can bind commands that still address its retired workspace. The same issue
applies to fixed argument/live-port operands. A final known prompt cell and
the same cell after prefix restoration can select the same one-row shape.

The host probe extends the existing Flash prepared-program case temporarily.
It uses its actual composer, TemplateSources cache, charged slots and bind
implementation, moves the workspace base from `0xb400000000` to
`0xbd00000000`, and prepares the identical 260-row shape again. With the
retained cache, the recorded descriptors contain 225 words equal to the old
base and zero equal to the new base. After discarding the cache entries for
this diagnostic and recording against the new binding, 197 corresponding
operand sites change from the old base to the new base. The remaining 28
old-valued words are unchanged parts of the fixture; the probe does not
classify them as relocated workspace operands. It checks the corresponding
byte offsets of all 197 changed sites, rather than only counting matches.
No GPU operation is submitted. The diagnostic passes and its temporary test
source is removed from the delivered tree.

This establishes a software lifetime defect when bindings move. The retained
15:00Z log does not print the old/new workspace bases or its pending QMD, so
it does not establish that this defect is the command blocking that specific
wake request. In particular its logged PLE input alias has the same VA before
and after wake. Do not infer that every other VA moved from the host probe.
The next existing failed activation observation needs the original request,
actual old/new operand mappings and existing Step/Op/layer trace to select the
pending command. No numerical-state corruption is inferred from the timeout.

The owner correction belongs in preparation/Acceptance retirement: after all
Step readers drain, invalidate the sources whose operands are being retired,
return their additional source storage, and reset the original template arena
before handing out the rebuilt binding. Keep the existing owner, fence and
single recording path. Clearing only the map in Flash would retain consumed
source arenas across wakes; directly calling TemplateSources::retire and
then reusing it would leave its free cursor pointing into retired storage.
No such partial workaround, address-counter key or extra cache is added here.
This task's file ownership excludes `os/`, so the owner correction remains
explicit follow-up at the locations above.

## Sessions20 is still processing its initial long prefill

The three jobs ending in `1797001213833351762`, `1797001319153715961` and
`1797001372480007477` each retain 76 planned turns and a 15-second window.
Their `window-0.json` files say `partial=true, interrupted_signal=15`, zero
terminal requests and zero output tokens. One, two and four requests were
submitted respectively. Their guest logs each record just one request
admitted and started: 113273, 95948 and 113273 server tokens, versus dataset
counts 113344, 96000 and 113344. Subsequent requests include the 448-token
session, but none is recorded as admitted in the third guest log. The short
request therefore supplies no independent prefill measurement in that run.
GPU fault placements continue in each log, with no recorded Flash walk/source
error. The suite elapsed values include setup/build time and are not
1200-second request timeouts. Phase counters are null, so they cannot assign
the unfinished prefill to a particular expert, disk read or GPU launch.

The existing 14:00Z RQ5 job
`bench-rq5-flash-modelos-sample20-1796997615421635534` records two complete
requests, 118 output tokens and TPOT p50 20.40463010752688 ms. That is a
decode measurement after prefill. It does not measure the time to ingest a
96k/113k prompt, and cannot be substituted for those unfinished TTFTs.
No additional replay of the completed RQ5 responses is requested.

## Remove the staging limit from prompt compute parallelism

The Flash prompt group builder now emits one interval per routed GPU expert.
The grouped GU/SwiGLU and down kernels loop through experts with
`g += gridDim.y`, and through each expert's rows in eight-row tiles. Their
source is retained at
`/workspaces/modelos/baselines/strata/src/kernels/cuda/iq_kernels.cu:1967`
and `:2552`. Launching every large prompt with at most 16 expert directions
unnecessarily serializes distinct resident experts in the same block.
The staging ring's copied-blob bound does not bound the number of resident
expert groups in that same table.

Large prompt launches now use the smaller of routed-pair capacity and the
model's expert count. For the 448/512-row shape this changes grid Y from 16
to 512. The original kernels, arithmetic, row intervals, routing, staging
capacity, COPY ownership and CPU share remain the same. One through eight
rows retain their original launch geometry. The single-caller router-key
wrapper and its redundant internal row check are inlined at the vocabulary's
already bounded native-window operation.

A host enumeration checks every possible actual group count for rows
1, 8, 16, 32, 448 and 512: both strides visit exactly the same expert groups
once. At the 512-group bound, the maximum groups visited by a block changes
from 32 to one. These are structural work counts, not measured speedups.
The existing quantizer/FFN case now observes the actual encoded GU and down
descriptors at those prompt sizes as well as the small windows. Original
quantizer and kernel ABI checks remain; repeated fixture decoding boilerplate
is removed within the test-line budget. Device latency improvement and
completion of the original long requests still require the next scheduled
observation.

## Host verification

Against `b5de6ead6`, the original and delivered Flash subsets each pass
102 host and 99 kernel cases, with identical names and outcomes. All four
os/models host/kernel lib/tests no-run builds, architecture release, and real
`x86_64-unknown-none` role release with and without trace pass. The expanded
FFN descriptor case fails on the original 16-direction prompt launch and
passes after the correction. Rust production decreases by three lines and
Rust test code decreases by five lines; no test function is added or removed.

The final test condition uses the existing `MODELOS_ARCH_COMPILER` setting
and an open file descriptor for the encoder built from this checkout. An
earlier invocation occupied all three wrapper slots through test execution;
its own subtree was stopped and the compile slot was released before the
rerun's test body. That rerun recorded 93 passing and nine failing fixture
preparations: nested builds inherited the parent's target path, and the
compiler log records an output directory disappearing during compilation.
Those results and logs remain. The fixed compiler entry removes those nested
builds and both complete subsets above pass without changing test assertions
or fixture data to accommodate the build errors. No extra executable copy,
private target directory or shared build-manager change is introduced.

The source probe, original receipts, address-site comparison, stride work
counts and all validation logs are retained in the task's local evidence
alongside its final report. No device speedup, completed post-wake request or
long-prompt deadline recovery is claimed from host verification.

After integration with `08a228eac`, the required wrapper baseline again
passes 102 host and 99 kernel Flash cases, matching the corrected subsets
case by case. The six affected FFN/router/MTP/preparation cases pass again in
both configurations. All seven integrated builds pass, including both real
role variants. One earlier integrated `core` compilation received SIGKILL;
the memory-guard log identifies that exact compiler PID during an existing
32 GiB device task. Repeating the two role checks under the coordinator's
existing device-check memory mode succeeds, and the temporary mode flag is
restored to its original absent state. No guard rule is changed.
The integrated production count is 67,511 to 67,508 and the test count is
41,830 to 41,825. Source line references in the lifetime investigation above
refer to the explicitly reviewed `b5de6ead6` version. The pending owner
correction and actual post-wake command observation remain separate work.
