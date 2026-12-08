# RQ5-M1 Flash failure on 3d0259f19

The 11:00Z g485 receipt records exit status 1 and 751.701 seconds. This
investigation starts at `6cd13b7e0`, the receipt commit immediately after
`3d0259f19`. No exact introducing commit or numerical root cause has yet been
established; the accompanying change extends the existing diagnostic trace.

## Recorded requests

Source: `/workspaces/modelos/jobs/bench-rq5-flash-modelos-sample20-1796727613177551296/window-0-observed.jsonl`.

| Client input/output tokens | Completed output tokens | TTFT, ms | Result |
| --- | ---: | ---: | --- |
| 448/24 | 24 | 2109.458089 | Completed, every output ID is 0 |
| 27648/94 | 94 | 120140.037780 | Completed, every output ID is 0 |
| 48064/119 | 0 | none | Client timed out after about 180 s |
| 75520/110 | 0 | none | Client timed out after about 180 s |
| 156224/104 | 0 | none | Client timed out after about 180 s |

The guest log starts the third request with 1,536 cached input tokens. It later
records Step `0x12a`, a round wall interval of 2,277,619,672 ns, and flushes the
reply before admitting the next request. The fourth request later records Step
`0x1cb`, a round wall interval of 2,340,042,080 ns, and flushes its reply before
admitting the fifth. These are ongoing prefill/cancellation boundaries, not
proof of a permanently stopped Step. There is no logged panic or
`place_refused` in this receipt. The original deadlines and inputs are unchanged.

## Sampling evidence

The earlier diagnostic commit `11b5b766f` seeds active target cells with -1
and copies the original first head logit after the composed Program. Existing
trace receipts now contain `logit0_bits=0x7fffffff`, an FP32 NaN, at the first
known window, before speculative acceptance can account for its first output.
For example:

`/workspaces/modelos/jobs/bench-agentx-flash-modelos-sample20-1796724795604795396/guest/eval-boot.log:320`

That job reports build commit `90dd4f35b` and retains its source patch and
inputs. Its first known window is at position 91, rows 1, generated drafts 0.
The later window at position 92 also has the NaN first logit and target ID 0.
The upstream sampler ignores NaN candidates and returns 0 when no candidate
wins (`strata/src/kernels/cuda/sampler.cu:219-269`). One NaN logit does not
establish that every logit is NaN or identify the first faulty operation.

The sole current Flash Image's 113 architecture records match the current
producer byte for byte, including its recipe. The physical Image was read
without changing it. Existing host Flash tests at the starting revision pass
102/102. They validate metadata, arguments and ownership, not CUDA arithmetic.
A host-only inspection also evaluated prompt PLE, HC and GDN recipe launch
arguments for 1, 45, 64, 65, 127, 128, 446 and 512 rows; no numerical execution
is implied by that inspection.

## Next diagnostic boundary

Trace builds now snapshot the first FP32 value immediately after the original
HC attention and FFN mixers, the layer combine, and PLE. The same Step fence
precedes `TRACE_FLASH_LAYER` publication, including prompt chunks. MTP fragments
cannot overwrite these samples. The old unused route-weight mirror is replaced
by four cells per layer in trace builds, with zero bytes in ordinary builds.
The unused `FillState` report and its uncalled accessor are removed.

The next existing failing Flash run with trace enabled should locate the first
layer/half reporting a nonfinite value and compare it with `logit0_bits` and
original output IDs. Fields are raw bits, not new pass/fail checks. Cells start
at zero; a zero alone is no completion receipt, and a finite first element does
not prove all elements finite. These observations still require the numerical
root-cause fix and device confirmation. No additional guest or device was
started by this investigation, and no benchmark setting or Image was changed.

Validation: 30 ordinary runtime/walk cases match the starting revision's
same-name results; all 14 trace runtime cases pass. Both crates' ordinary and
kernel lib/tests compilation, the release architecture compiler, and actual
ordinary/trace x86_64-unknown-none role builds pass. Production Rust changes
67,330 to 67,327 lines; test Rust remains 41,876 lines.
