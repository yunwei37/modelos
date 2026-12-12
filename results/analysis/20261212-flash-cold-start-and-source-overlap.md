# Flash cold-start boundary and PLE source overlap, 2026-12-12

Reviewed `3c06c0177`, integrated with `fdba73adf`. Original receipts and
logs remain under `/workspaces/modelos/jobs/`. No device or guest was started.

## Cold-start comparison

The job directories are:

- `bench-cold-start-flash-modelos-sample20-1797037606251861778`
  at `a995607bc` (01:00Z).
- `bench-cold-start-flash-modelos-sample20-1797055527878759605`
  at `f5b9b4255` (06:00Z).

The reported outer point durations are 75.89 and 173.56 seconds. The
jobs' own `done.json` start/end intervals are 40.794281 and 141.418722
seconds; those are different boundaries. The first job passes. Its
`cold-start.json` records 24.553129902 seconds from QEMU start to first
visible token and 20.614181639 seconds from guest resume, with output ID
17 and text `2`. The second job records signal-15 termination and no
completed cold sample or first-token measurement.

Both guests admit the same 125-token prompt, request one output token,
and restore zero cached input tokens. Both `cold-0/perf-done.json` files
record four evicted files, 26,692,916 pages and zero resident pages after
eviction. Both boot logs record 143 residency parts, 34 VRAM cache chunks,
2,610 RAM-kept experts, PCIe share 141/256 and 16 staging slots. There is
no recorded placement difference in those fields.

The passing log has 52 GPU fault-placement records and reaches request
output. The failing `cold-0/guest/eval-boot.log` ends at line 68 with
`ROLE_REQUEST_STARTED`; it has no subsequent output, source error, panic,
round profile or GPU fault-placement record. Request-start publication
follows the initial Step's submission. The log supplies neither that
Step's layer/doorbell state nor its prelude COPY completion. Consequently
it cannot identify a specific source wait, prefix-scoring launch or device
wait as the cause of the 173.56-second outer timeout.

A temporary host probe drives the actual 124-row prompt worker through a
cold source request, simulated helper/source completion and the subsequent
CPU-tail COPY fence. The unchanged parent returns Pending twice, then
Ready(Ok), retaining one source request. This verifies that continuation;
it does not execute GPU arithmetic or reproduce the device timeout.
The cold-start regression remains unresolved. Its next observation needs
the existing Step trace, including initial GPU/COPY posts and completions,
plus the retained worker's layer and doorbell/progress state. The obsolete
README statement about `TRACE_FLASH_LAYER` is removed: current source has
no producer for that record.

## Long prompts and sessions

`bench-rq5-flash-modelos-sample20-1797051616518389721` runs `5784b4cad`.
Its raw receipt completes 3/5 requests: 448/24, 27,648/94 and 48,064/119.
The two latter prefills are 97.781880932 and 160.240908774 seconds; the
second restores 1,536 input tokens. The 75,520/110 and 156,224/104 requests
have no first token before their 180-second client deadlines.

The three 06:00Z sessions directories end in `1797055213804855095`,
`1797055316134838418` and `1797055362877758417`, all at `f5b9b4255`.
All retain 15-second windows. Their raw observations retain all 76 planned
turns; completed turns are 0, 0 and 1. The first planned turn is the
113,344/2,379 case. The third window completes the 448/24 case at request
index 28 with 6.185749274 seconds prefill and 0.664293696 seconds decode.
These windows do not record a completed repeat session.

## Remove the PLE submission/drain barrier

`os/model/experts/source.rs:446` admits expert reads only when the Flash
PLE callback returns false. That callback previously remained true until
every PLE read completed, even after all PLE rows had been submitted. It
therefore left spare reader lanes unused by cold experts during the last
PLE batch. Flash's PLE completion publication also waited for the entire
shared reader to become idle, including independent expert reads.

The callback now retains PLE submission priority only while PLE rows remain
unsubmitted. Expert reads can use remaining reader lanes while accepted PLE
reads finish. Each original PLE tag and destination remains retained until
its completion decodes and scatters the equal-row outputs. Successful PLE
publication depends on its own completed rows; source failure still waits
for the shared reader to drain. The source owner, expert slot quiet fence,
CPU batches and GPU layer flags keep their existing paths.

A temporary four-lane reader probe submits three distinct PLE rows. On the
parent, the expert admission callback remains blocked and PLE stays Pending
when its own completions have drained with the shared-reader busy input
set to true. With this change, admission is unblocked and PLE is Ready(Ok)
at those same boundaries.
The failure probe remains Pending while writers are busy and publishes
Engine only after quiet. This establishes the removed serialization; its
device latency effect has not been measured. It does not establish a fix
for the cold-start timeout or completion of all long prompts.

## Validation

On integrated parent `fdba73adf`, all 19 focused host cases and 16 focused
kernel cases have the same names and passing outcomes after this change.
The comparison covers Flash walk, prompt/prelude preparation and the final
one-row prompt window, with RUST_MIN_STACK unset. Both os/models lib/tests
no-run builds, each with and without kernel, architecture release, and actual
none-target role releases with and without trace all pass. No full suite runs.
Rust production stays at 67,466 lines and tests at 41,814: both net changes
are zero. The existing PLE test covers the revised submission and completion
boundaries; no temporary probe remains in the delivered source. Detailed
build logs, probe patches and the item comparison remain in the task report's
evidence directory. Device latency and the cold-start failure still need the
scheduled observation described above.
