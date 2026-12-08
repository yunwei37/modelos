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
