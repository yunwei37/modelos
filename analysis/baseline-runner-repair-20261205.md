# Baseline runner repair, 2026-12-05

Read-only review of the nine requested g485 jobs; original receipts, logs and
numbers remain at `/workspaces/modelos/jobs/`. No device/guest was started and no
GPU window, engine argv, sampling, corpus, precision or timeout was changed.

| Original job suffix | Commit | Observation and repair |
| --- | --- | --- |
| activation-27b-vllm-sleep2…1796425212102508042 | 357ab6c34 | FlashInfer `gemm_sm120` fails at `cuda_toolkit.h:41`: CUDA compiler/toolkit headers incompatible. |
| activation-27b-vllm-sleep1…1796425498140524061 | 357ab6c34 | Same compiler/header failure. |
| agentx-27b-vllm-mtp-sessions20…1796436191458040723 | 4b8e60e70 | Same compiler/header failure, before replay. |
| agentx-27b-sglang-mtp-hicache-sessions20…1796436010084182123 | 4b8e60e70 | SGLang JIT invokes `-L<venv>/nvidia/cu13/lib64 -lcudart`; that directory has no linkable `libcudart.so`. |
| cold-start-flash-strata…1796425628874077335 | 357ab6c34 | Timed request and untimed reference each generated ID 1596, native `finish=length`, `generated=1`. The latter fails the text/count/reason adapter check before `cold-start.json` is saved. |
| cold-start-sllm-native…1796425731312466341 | 357ab6c34 | Native HTTP response reports `Instance stopped`, before model loading/replay. |
| activation-sllm-native…1796443211385209250 | 953e4014b | Untimed reference raises `KeyError('choices')`; the native frontend can forward an error-shaped response with HTTP 200. No raw response body was saved, so its exact error is unknown. |
| rq1-count-8-sleep1…1796428811821406372 | 39fe3163f | Guest kernel kills EngineCore PID 637 at 386.619 s while model 1 parks. The 32 GiB guest then remains up until the whole-job deadline. |
| rq5-flash-linux-image…1796421612551684999 | 3d91c9916 | `source-control/data/progress.json` records first request ax-25-2208, 447 actual input tokens (448 recorded), no committed output IDs. No Python exception or guest OOM is recorded before signal 15. |

## Changes

Both 27B launchers now use the existing canonical toolkit
`/workspaces/build/perf/cuda/nvidia/cu13`, already used by the small-model
launchers. Its nvcc is 13.0.88 and its headers match; the venv compiler is
13.4.92. Its `lib64 -> lib` includes the unversioned libcudart linker name.
Original engine flags, model, caches and deployment precision are unchanged.
CPU compilation reproduces the original header error and succeeds with the
canonical toolkit; CPU shared-library linking likewise fails with the original
SGLang path and succeeds with the canonical toolkit. No installed package or
shared toolkit was modified.

The native ServerlessLLM runner publishes HTTP readiness after its actual router
reports `running`. Upstream `SllmController.register` fires `router.start.remote`
without waiting; inference returns `Instance stopped` while that state is false.
This closes that startup race without loading a model before cold measurement
or altering native autoscaling. Real CPU Ray routers start with `running=false`
and finish with `running=true`, without initializing CUDA. Both anonymous and
`models` namespaces work in the CPU probe; namespace changes were unnecessary.
The exact activation response must still be checked in the existing device
window. Error-shaped reference responses now preserve their upstream reason.
Text-only lifecycle references also no longer require absent `output_ids`.

Strata's upstream `openai_collect` emits `message.content=null` when the response
has only reasoning or empty visible content. A CPU call to that actual function
reproduces this shape; the original response was not retained. Since both native
requests generated exactly one token with `finish=length`, nullable content is
the supported adapter explanation, rather than missing native generation.
The reference adapter now represents valid null visible content as empty text;
reason/count and token-ID requirements remain. Existing HTTP tests retain the
ordinary completions case and cover this chat shape with and without IDs.

Startup now reports an actual guest-kernel OOM immediately, retaining the boot
log, rather than spending the remainder of the readiness budget. The original
count-8 deployment remains a memory blocker at 32 GiB: changing its allocation
or workload is outside this repair. No new performance result is claimed.

## Validation and remaining work

Original focused Python suite: 21 passed. Modified focused suite: 21 passed,
including the expanded chat response cases; no added failures. Separate CPU
checks exercise text-only activation and immediate kernel-OOM reporting. All
nine requested scenes pass actual `bench run --dry-run` preparation. Four
os/models ordinary/kernel lib/tests no-run builds, arch release and the real
x86_64-unknown-none kernel role build all pass. Rust production/test delta is
0/0; Python production delta is +14 and Python test delta is -4. The added
production lines are startup readiness and external-response/error handling.

RQ5 remains unresolved at `models/src/linux.rs`'s `serve` owner post/poll loop,
entered from `eval/linux_image.py:worker` after the request-start event. The
saved progress cannot distinguish a pending CUDA graph, CPU helper, COPY or
owner transition. The next already scheduled RQ5 window must inspect that
pending request; no inferred root cause, replacement measurement or reduced
workload is substituted. RQ1's memory blocker and device confirmation of the
launcher/ServerlessLLM/Strata repairs also remain for the existing windows.

Host build logs, CPU probes, resolved-scene dry runs and original job/commit
inventory are retained in
`/workspaces/.agent-state/coordinator/pod-agents/t-0503-vfio-fix-baseline-runners-vllm-sglang-sllm/evidence/`.
