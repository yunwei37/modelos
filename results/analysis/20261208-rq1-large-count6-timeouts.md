# RQ1-large count-6 timeout investigation, 2026-12-08

The checkout used for this investigation was `90dd4f35b`, following
`f8f992e35` and `72ef76e63` on origin/main. The 09:00Z g485 receipt is
`results/bench/20261208T090010Z-f8f992e35-modelos-g485.json`; its source is
`/workspaces/modelos/jobs/bench-rq1-large-count-6-modelos-sample20-1796720412370027346`.
It records exitcode 1 after 1223.302 seconds, with 1 of 30 requests complete.
The client records 29 timeouts. The guest log contains 104 successful fault
placements, zero `place_refused` records and zero `NoSpace` records.

The guest admitted 12 requests: five each on Instances 3 and 4 and one each
on Instances 2 and 6. It logged three Request starts, on Instances 6, 4 and 2;
only Instance 6 produced a completed 24-token response. Each of Instances 6
and 4 placed 52 faulted extents. Initial activation parked Instances 1, 2 and 3;
Instances 5 and 6 also parked later. The final management snapshot has
Instances 1 and 6 restoring, Instance 5 retained, Instances 3 and 4 ready
with no live requests, and Instance 2 ready with one live request.

Earlier count-6 large receipts also contain request timeouts:

| Job suffix | Commit | Complete / requests | Condition |
| --- | --- | --- | --- |
| 1796576411088460246 | 14ba34088 | 3 / 30 | performance adapter exited with failure |
| 1796648416920282869 | c6a6d78b6 | 4 / 22 | process terminated by signal 15 |
| 1796720412370027346 | f8f992e35 | 1 / 30 | performance adapter exited with failure |

These are the counts and conditions in each receipt. The available logs do
not establish that `72ef76e63` introduced the timeout, nor that NoSpace caused
the 09:00Z failure. The small-model count-6 NoSpace investigation and this
27B-plus-five-Flash experiment use different scenes and request cohorts.

## Confirmed reclamation omission

`KvTail::retained` returned true unconditionally for tails without an exact
regular row width. This includes Flash's irregular state layout and padded
regular layouts whose row width cannot be inferred. Consequently, even after
the last Request and saved/borrowed prefix released their original KV span,
`Resources::reclaim_unused` kept every fault-placed tail block until park.

The retention decision now distinguishes fixed heads from the tail first.
Heads remain backed. Irregular tail blocks remain while any original span
is live and become reclaimable once none remains. Exact regular planes
retain their existing per-row overlap rule. The existing owner still drains
Step and prefix-copy users and frees backing only after the MMU unmap fence.
No new allocation path, geometry inference or memory policy is introduced.

The existing demand test now covers Request release with a prefix still
holding the span, its final release, removal of the tail Object and continued
head mappings. Against the original production implementation its new empty
span assertion fails; with the fix all five demand tests pass. Test source
lines decrease by one and production Rust lines are unchanged.

## Remaining device diagnosis

This fix closes the demonstrated empty-span reclamation omission. It does not
yet establish why the 09:00Z run stopped emitting output after three starts.
The original log has no failing allocation or model-reset record identifying
that cause. The next already scheduled g485 count-6 large scene should retain
its existing Image, requests, timeout and SLO configuration and record the
Request/Step completion, admission and wake states around Instances 2 and 4.
Relevant continuations are `os/engine/objects.rs` (`poll_step`),
`models/src/flash/runtime.rs` (`poll`) and `os/engine/step.rs` (`poll_batch`), and the retained wake selection
in `os/engine/image_activation/lifecycle.rs`.

No GPU, guest or benchmark was started during this investigation. All original
receipts, outputs and logs are retained; no benchmark setting or paper changed.
