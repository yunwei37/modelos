# Flash RQ5-M1 build exit and first-layer numerical boundary

Investigation starts at `45974c2b3`, which includes `89b4d2f25`.
The 21:00Z build failure and the earlier all-zero output have separate observed
boundaries. No numerical root-cause fix or device recovery is claimed here.

## 21:00Z: Cargo killed before submission

The `597278f35` suite receipt committed as `45974c2b3` records exit 1 in
2.226 seconds. Its raw point log is:

`/workspaces/modelos/evidence/ci-device/48160132328-1-modelos-g485/suite/bench-rq5-flash-modelos-sample20-1796763614535415418.log`

Lines 3–9 enter native Image record production and the canonical Cargo slot;
lines 10–33 report that the architecture compiler build received SIGKILL.
No job directory or guest was created. At the same time,
`coordinator/memguard.log:401` and `:402` record killing Cargo processes because
available local NVMe space was below 120 GB. The kernel log has no OOM record.
This is a pre-submission build interruption, not a 2.2-second model execution.

The current checkout has no runtime references to the old November 6
`/local-nvme/assets/offload-original-worker-r2` guest base. Its generated root,
state/image directory, init archive and kernel were removed; its source,
configuration and remaining state were retained. Local NVMe available space
rose from about 116 GiB to 125 GiB. The same source's architecture release
build then passed. No guard, frozen benchmark setting, current Image, boot base,
job directory, result or original measurement was changed.

## 16:00Z and the existing layer trace

The `53ca88f6e` job recorded by `bd04064a4` is
`bench-rq5-flash-modelos-sample20-1796745613263232728`. Its ordinary build has
no trace feature. The first two requests complete 24 and 94 output tokens,
all ID 0; the three longer requests time out at their original 180-second
client deadline. All five observations and the guest log remain unchanged.

The existing trace-enabled job
`bench-agentx-flash-modelos-sample20-1796743346506002813`, built from
`cee83b45a`, contains the `89b4d2f25` diagnostic. Its runtime source difference
only appends result records. At position 0 with 91 prompt rows, layer 0 reports
`attention_bits=be964e06` (finite) and `ffn_bits=7fffffff` (NaN), followed by
NaN result values and a NaN first head logit. The same first-layer boundary
also appears in the earlier 45-row trace. This precedes the first target
sample; speculative acceptance cannot explain that first nonfinite value.

The failing interval includes GDN projections, gate/convolution/recurrence,
attention output projection, residual write/normalization and the FFN mixer.
The prior four samples per layer do not distinguish these producers. The
existing sampler's zero result is downstream evidence, not a reason to change
sampling or mask nonfinite values.

A host numerical probe reads the original source pack and dequantizes only the
first layer. With token 248045, it obtains a finite attention first value
-0.29356724, near the observed -0.29356402, and finite GDN and FFN intermediates.
This NumPy calculation uses a different reduction order and is not a device
oracle or a full prompt replay. It does not establish the first faulty GPU
operator, the initial device state or the exact introducing commit.

## Next original producer observations

`TRACE_FLASH_STAGE` replaces the broad layer samples with 19 first-layer
samples, documented in `models/src/flash/README.md`. COPYs capture the original
projection results, GDN gate/beta/convolved/recurrence/FP16 results, attention
output, residual/scales/BF16 result, HC inputs/injections and state/history
before GDN. Their original Step fence precedes publication. Native windows and
MTP cannot overwrite those cells. The trace allocation falls from 768 to
76 bytes for this 48-layer model; ordinary builds still allocate zero bytes.
The redundant draft-token trace and unused trace-cell clearing are removed.
No model arithmetic, sampler, alternate execution path or test case is added.
State/history COPY sources follow the original bank argument port while their
trace destination stays fixed. The previously unused COPY argument interface
now handles an endpoint with port zero as fixed, rather than subtracting one
from zero. Extending the existing two-slot replay case reproduces that host
panic before the correction; its source-only COPY then rebinds across both
slots while retaining its fixed destination. Repeated descriptor assertions
already covered when the successor seals are removed in the same test; test
line count is unchanged. This small recorder correction supports the new
observations and is not claimed as the numerical regression's cause.

The next already scheduled trace-enabled failing Flash observation should read
sites 17/18 for the starting state, 2–5 for projections, 6–10 for GDN, 11 for
the output projection, 12–14 for residual/normalization, and 15 for the FFN
mixer. Each finite first element only describes that element. Device output
recovery and long-prompt performance remain unconfirmed until the named
producer problem is identified and corrected.

Evidence, including the original failure excerpts, source/feature identities,
all five observations, host numerical probe and validation logs, is retained at
`/workspaces/.agent-state/coordinator/pod-agents/t-20261208T2120Z-flash-root-fix/evidence/`.

## 22:00Z RQ2: the 19 producer samples were not collected

`9b7929874` records RQ2 on runtime `21a44f2cd`. The three Flash session
jobs, activation job and cold-start job all record `build_options=[]` and
`cargo_features=[]` in that receipt. Their individual `inputs.json` files
also record `build.runtime.cargo_features=[]`; the recorded role build
commands have no trace feature. Every retained guest log has zero
`TRACE_FLASH_STAGE` lines and zero `TRACE_` lines. Source inclusion of the
diagnostic therefore supplies no new first-layer values in this batch.

The original jobs are:

- `bench-agentx-flash-modelos-sessions20-1796767214060638316`
- `bench-agentx-flash-modelos-sessions20-1796767315963421650`
- `bench-agentx-flash-modelos-sessions20-1796767363542572595`
- `bench-activation-modelos-flash-1796767410250449858`
- `bench-cold-start-flash-modelos-sample20-1796767776866576449`

They remain under `/workspaces/modelos/jobs/`. The cold guest log is under
`cold-0/guest/`, rather than the job's top-level `guest/` directory.
The earlier `cee83b45a` layer trace remains the available numerical boundary:
layer-0 attention's first value is finite and the FFN mixer's first value
is NaN. These new RQ2 logs do not distinguish the intervening producers or
identify an introducing commit. No numerical fix or recovered output is
claimed by this follow-up.

### The 294.036-second activation exit is after the initial request

The activation job's `window-0.json` records one completed 448-input,
16-output request: TTFT 2076.554195 ms, TPOT 16.861739133333334 ms and
completion latency 2329.526564 ms. Its `window-0-observed.jsonl` retains
the 16 output IDs, all zero, and the text `!!!!!!!!!!!!!!!!`.

`activation-cost.json` contains sample 0's `before` snapshot only:
Flash is `ready`, instance 2, live 0. It contains no `inactive`,
`deactivate_to_inactive_ns`, `activation_begin_ns`, `ready` or wake traffic.
In `eval/perf.py::activation_cost`, that persisted state places the
interruption between the park POST and completion of the wait for
`retained`. The HTTP POST reply is discarded by that function, so the
existing evidence cannot distinguish refusal from an unfinished transition.
There is no completed park lifecycle record in the guest log.

The follow-up retains that POST reply as `deactivation_response` in the
existing sample, which is already saved on interruption by the function's
`finally` block. It preserves the original command, transition wait and
deadline. A host replay of refused and accepted-but-incomplete transitions
confirms that interruption now preserves the reply with the original
`before` snapshot; it does not establish which reply the old job received
or correct the park transition itself.

The suite records `Point time limit reached`, `censored=true` and
294.036 s; the worker records SIGTERM. `eval/bench/suite.py::run_job`
sends SIGTERM near the existing 300-second point cap. This elapsed value
does not measure one 294-second forward, and the missing park observation
does not establish a connection to the layer-0 NaN.

The next existing failed-Flash observation needs the already available trace
build, with its actual `cargo_features` retained, to read sites 0 through 18.
The existing device-request record was updated accordingly. No additional
device job was started, and the Image, requests, deadlines and benchmark
settings were left as recorded. Extracted source identities, log line
references, original output IDs and activation records are retained at
`/workspaces/.agent-state/coordinator/pod-agents/t-20261208T2221Z-flash-nan-fix/evidence/findings.json`.

## Static history review from cd30193d0 to 2071172d0

The detached investigation checkout was fetched at `2071172d0`; its preceding
commits were `9b7929874` and `21a44f2cd`. The shared checkout was left intact.
The scoped history contains 258 commits touching `models/src/flash/`.
This review does not identify an introducing commit or supply a numerical fix.

The retained output boundary is tied to these original jobs:

| Runtime | Original job | Observation |
| --- | --- | --- |
| `cd30193d0` | `bench-flash-sharegpt-1client-function-1796274895903470137` | Five completed requests with English/code output; first request is 158/128. |
| `df48f2784` | `bench-agentx-flash-modelos-sample20-1796285239932310758` | No retained observed-request file. |
| `805483294` | `bench-agentx-flash-modelos-sample20-1796306949314045836` | First 448/24 request times out without an output token. |
| `997b47eb0` | `bench-agentx-flash-modelos-sample20-1796385612520374521` | First 448/24 request completes with 24 IDs equal to zero. |
| `cee83b45a` | `bench-agentx-flash-modelos-sample20-1796743346506002813` | Existing position-0, 91-row trace has finite layer-0 attention input and NaN FFN input. |

The first and fourth jobs use different request shapes. The intervening
absence of output does not locate the numerical transition. `997b47eb0`
remains an observed runtime, rather than an identified introducing change.
The fifth job includes diagnostic `89b4d2f25`; its layer-0 record is at
`guest/eval-boot.log:124` under that job. All original records are retained.

The exact first-layer dependency interval is attention HC read, QKV/Z/alpha/
beta projections, GDN gates/convolution/L2/recurrence/output normalization,
attention output projection, HC residual write plus FFN RMSNorm, and FFN HC
read. Layer-0 routed/shared Experts and their combine consume the FFN HC
result afterward. A later-layer or later-round failure remains separate from
the already observed layer-0, position-0 value.

The parameter migrations received a source comparison and a host-only byte
comparison. A standalone analysis script translates the launch contracts in
`cd30193d0:models/src/flash/{hc,gdn,linear}.rs` and independently decodes the
current generated recipe. It checks complete parameter bytes, kernel ordinal,
grid, block and shared bytes for rows 1, 32, 33, 45, 64, 65, 91, 127, 128,
129, 158, 448 and 512. HC cases include both normalization flags and presence
or absence of injection. All 65 cases, covering 294 launches, match. The
script executes no GPU arithmetic and is not an execution of the old runtime.
It uses separated symbolic addresses, so it does not establish actual binding,
buffer contents, transfer visibility or absence of aliasing on the device.

Specific reviewed changes and their limits are:

- `55adea34f` changes the scalar argument writer. HC residual-write/RMSNorm
  retains the pointer/scalar order, epsilon, injection stride 8, BF16 output
  mode and `rows * hc` grid from `cd30193d0`.
- `ac25f957c` moves GDN launches into Image recipes. The byte comparison
  retains the 64-row convolution and 128-row recurrence switches, state and
  history operands, L2 epsilon, chunk planes and output-normalization ABI.
  Alpha/beta still occupy adjacent `hv` halves with output stride `2 * hv`.
- `ea1266cff` moves HC reads into recipes. Both the small-row up-plus-mix
  and wide-row fused up/mix launches match the old launch contracts, including
  the FFN read that consumes the preceding normalization.
- `e340ea94a`, `34ebaaa57`, `6c6d47b66`, `fe1833151` and `dbb02a3d2`
  change state/reset storage and publication. Source review preserves the
  intended recurrence/history reset, but the existing trace contains neither
  its starting device values nor the intermediate producer values. The byte
  comparison above does not establish reset contents or COPY completion.
- `50ac5e518` retains native-window layouts. The observed failing 91-row
  interval is in prompt composition; its first-layer samples precede native
  window replay and MTP. The existing prompt recorder computes its prompt
  offsets from the active rows. No specific offset error was established.

These matches do not exclude the named commits as a whole. Their recording,
mapping and publication changes extend beyond the compared launch contracts.
No sampler substitution, nonfinite masking or speculative arithmetic change
was made. The missing observation remains the original producer values at
sites 2 through 18 already described above, especially starting state/history,
GDN output, written residual and normalization. No additional device job,
guest, test case or benchmark-setting change was introduced by this review.

The analysis script, its full comparison, the scoped history and extracted
job records are retained at
`/workspaces/.agent-state/coordinator/pod-agents/t-20261208T2319Z-flash-l0-bisect/evidence/`.

### Local NVMe cache inspection

Before building, `/local-nvme/lane-targets` occupied 376,832 allocated bytes
(about 368 KiB), with only `slot-1` present. The filesystem had
128,394,452,992 available bytes. The guard reads `df -BG` and kills build
processes below its existing 120G threshold in that command's units; its
configuration was unchanged. That available byte count rounds up to 120G,
leaving less than one GiB above the point where the command reports 119G.
There was no GB-scale cache to reclaim in that directory, so this inspection
reclaimed zero GB. Subsequent host checks use the canonical Cargo wrapper and
its existing shared-slot cleanup, without a task-specific target directory.
Models, model disks, assets, timing data and all job outputs were retained.

The `os` host/kernel and `models` host lib/tests compilation checks completed.
At 23:26:23Z the guard recorded killing the `models` kernel-feature build for
disk space, before a compiler result. A subsequent reading was 117G. The
remaining arch/role builds and focused Rust test execution were not completed.
The standalone launch comparison completed as recorded above. This follow-up
changes only this analysis document; production and test sources match its
parent exactly. It delivers findings, without claiming a build-validated fix.
