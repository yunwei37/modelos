# Flash prefill PLE dependency and retained addresses

Reviewed `51c6dd2d0`, including the 18:00Z RQ4 receipt at
`/workspaces/modelos/evidence/ci-device/48842423416-1-modelos-g485/results/bench/20261211T180011Z-51c6dd2d0-modelos-g485.json`.
No GPU or guest job was started for this change. Requests, deadlines, Images
and benchmark definitions remain those of the original receipts.

## The remaining prefill work

The RQ4 receipt records `complete=false`. Its original AgentX job
`bench-agentx-flash-modelos-sample20-1797012013464347482` completes the
448-input-token request (447 at server admission) with TTFT 9291.632801 ms
and prefill 9265.221565 ms.
This job uses the receipt's existing trace build; its timing condition is
recorded separately from the earlier ordinary RQ2 build. Four later observed requests have 27648, 48064, 75520 and 156224 dataset input
tokens and zero output tokens in their retained rows. These rows are recorded
with their original completion fields; they are not additional completed
prefill measurements.

The trace shows continued work beyond the first 512 tokens: its last retained
prefill submit is Step 87, position 18432, 512 rows; its last Flash layer is
36 in that Step. No Flash walk/source error is recorded. The trace does not
include per-layer CPU/PLE/GPU wall-time partitions. It supports an ongoing
long prefill, rather than assigning the full delay to one pending command.
The short 46-input-token job ending `1797013017338585330` still records
3645.632130 ms of prefill. The earlier 4.709602060 s prefill before park in
RQ2 remains associated with its original code and conditions.

## Release layer 0 at its actual PLE boundary

PLE is first consumed between layer 0's final write and layer 1's attention.
Previously `Walk::walk_round` returned Pending on PLE before processing any
layer-0 routes or Experts. That serialized work which does not read PLE.
The worker now processes layer 0 while the original owner serves PLE, and
waits before publishing layer 0's final flag. The original per-layer GPU
sequence, route/input COPY, group-ready flag, CPU dispatch and completion
ownership stay in place. CPU source reads still use the shared reader's
existing PLE priority; this change does not add a second reader or queue.

The existing completed-layer counter retains progress while that publication
waits. A later poll resumes the PLE fence without repeating grouping, staged
COPY or CPU dispatch. Zero-layer device plans still wait for PLE before their
CPU completion releases the GPU. An accepted staging COPY still drains before
source failure is returned.

The owner derives PLE completion directly from its existing input cursor,
pending read slots and source failure, after the reader is quiet. This removes
the separate `ple_ready` record and its repeated stores. The round number
and one quiet completion remain, with the original Release/Acquire publication.

A temporary host probe uses the actual Flash frame, Walk, group tables and
worker flags. With PLE held pending and layer 0's route doorbell raised, the
old control flow reports `(walked, groups-ready, final) = (0, 0, 0)` and fails
the assertion. The corrected flow reports `(1, 1, 0)`. Repeated pending polls
and the subsequent PLE release preserve that completed layer without reading
a deliberately changed route ID. The probe also checks zero-layer device
plans and source-failure drainage. Its code is removed from the delivered
tree; the patch and both logs remain with the task evidence. These are
ordering observations, not a measured device latency improvement.

## Flash state across wake and prefix restore

The runtime's Composition, native frames, mapping references, resident source
view and PromptBody are bound from each activation's current allocations.
`NativeExecutionFrame::bind_window_ports` rebuilds live ports, worker flag
bindings, readbacks and captured-template selections. `Walk::bind` rebuilds
its workspace pointers, resident view and quantized-input/ready-row pointers;
helper walks copy that freshly bound view. The tier's kept GPU addresses are
owned by the existing RAM source tier and supplied again through activation.
There is no `models/src/flash/cpu_experts.rs`; CPU arithmetic is called through
`Walk::compute` into the shared CPU implementation.

At detach, `FlashContext::retire` clears the runtime, execution, resident view,
preparation, state banks, registrations, native live/state pointers, tensor
mapping references and pool mappings. The next binding sets these again.
Native input shape metadata and PLE aliases are initialized/bound against the
new argument frame. No additional Flash-owned address cache requiring an
independent wake invalidation was identified in these paths.

Prefix restore publishes the reservation Version only after its completed
Step. Tokens and predecessors are restaged for each round; draft/lookup rows
belong to the newly constructed request slot. State checkpoint layout is
computed from the current reservation and preserves the existing draft-window
snapshot bound. This audit adds no prefix invalidation or new cache key.
The retained Program source cache in the OS preparation owner is the
separate lifetime issue documented in
`20261211-flash-wake-cache-and-prefill.md`. Integration includes `7ebce6a58`:
Acceptance retires those bound command sources before its operand mappings,
and the source owner's arena cursor is cleared before a fresh handoff. No
partial Flash invalidation is introduced here. A completed post-wake request
still requires the original scheduled device observation.

## Verification

Against `51c6dd2d0`, all 102 host and 99 kernel Flash cases have identical
names and outcomes, with no added failures. All four os/models lib/tests
no-run builds, architecture release, and real none-target role releases with
and without trace pass. Rust production decreases from 67508 to 67500 lines;
test lines remain 41825. No test function is added or removed.
Validation logs, the diagnostic patch, the original RQ4 progress selection and
line counts are retained under
`/workspaces/.agent-state/coordinator/pod-agents/t-20261211T1818Z-flash-prefill-and-sessions/evidence/`.
Original failed long-prefill, sessions20 and post-wake observations still need
the next scheduled device round to establish completion and latency after
integration; no such improvement is claimed from the host checks.

After integration with `7ebce6a58`, all seven builds pass again. The affected
18 host and 15 kernel worker/prompt cases match their original named outcomes.
The integrated Rust production count is 67503 to 67495; test lines remain
41825. The delivered Flash source is unchanged by both rebases.
