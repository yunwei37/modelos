# Batch, prefix and expert offload audit

Source reviewed: `2f50cebbc`, 2026-12-17. Scope: row preparation,
prefix restoration and CPU/PCIe expert dispatch, with particular attention to
width 2048, 256 experts, top-k 8 and 40 layers. No concrete correctness bug
was isolated in this review. This is a source audit with host verification,
not a numerical or hardware correctness receipt for that geometry.

## Batch and prefix paths

- `runtime.rs::prepare_program_step` assigns each request a contiguous row
  interval and its retained state bank. Known input histories are computed
  within that request; speculative inputs remain deferred until sealing.
- `runtime/prompt.rs::seal_round` fills deferred tokens and predecessor pairs
  from the corresponding request after the preceding Step commits. The
  leased `NativeBatch` retains candidate metadata while shared input records
  are written at seal. Multi-request rounds do not enable the solo tail skip.
- `runtime/native_state.rs::publish_native_batch` validates device outputs
  before publishing request outputs and state commits. Each commit uses its
  group's input interval, bank and accepted count.
- `runtime.rs::checkpoint_layout`, `checkpoint` and `restore` use the selected
  request's reservation and project checkpoint regions into that bank. An
  early chunk without the required draft window is not saved as a reusable
  prefix. Prefix lookup and copy completion remain prerequisites supplied by
  the existing state machinery.

## Expert offload paths

- `walk.rs::Fills::{begin_dispatch,take}` retains the source batch and row
  view under a single board fence. Atomic claims assign disjoint eight-row
  batches; dispatch waits for CPU completion and source drainage before reuse.
- `runtime/prompt_body.rs::PromptBody::step` retains pending COPY state across
  turns, overlaps source/CPU work with COPY, and copies the CPU output tail
  only after dispatch completes. Prompt grouping uses grouped output rows;
  window grouping preserves original routed-pair destinations.
- `walk/join/probe.rs::probe_rows` accepts only held PCIe sources and defers
  adaptive replacement when the current round routes the outgoing expert.
  Residency replacement is published after the round fence in `land_swaps`.
- The reviewed limits admit 40 layers and a 256-expert dictionary: layer
  storage allows 64 and the source/group scratch allows 512 expert keys.
  These bounds alone do not establish successful execution or numerical parity.

## Fields retained

| Field | Production read and purpose |
| --- | --- |
| `Walk::scratch` | `Walk::compute` borrows private hidden and quantization scratch; `helper` selects each helper's own allocation. |
| `Walk::quantized` | `Walk::compute` supplies shared quantized input storage to CPU expert arithmetic. |
| `Share::x` | CPU input pointer; prompt rounds override the window pointer with the composition input buffer. |
| `Share::ymiss` | CPU output pointer; prompt rounds override the window pointer with the grouped output buffer. |

Those reads are compiled under `(feature = "kernel" && target_os = "none")`
or `feature = "linux-vendor"`. Plain host fixtures compile the alternate
`compute` implementation, which returns an error without reading these fields.
The host dead-field warnings therefore do not justify deleting them. All four
fields and runtime behavior are retained.

## Verification

- `unset RUST_MIN_STACK; ./modelos test unit`: passed, 946 Rust tests passed
  and 64 ignored across 57 target summaries; 102 Python framework tests passed.
  The library suite containing the reviewed runtime passed 121 tests, with
  two ignored. Existing tests cover mixed request rows, bank reuse and prefix
  regions, parallel source claims, grouped CPU batches and outgoing-slot protection.
- `./modelos build --runtime-only --dry-run`: passed.
- `./modelos build --runtime-only`: passed, including the freestanding CPU
  expert binding. The four host dead-field warnings are absent in this build;
  unrelated existing warnings remain. This qualifies only the runtime archive,
  not a linked kernel, boot, device arithmetic or serving execution.
- Rust production lines: 67,867 before and after; Rust test lines: 41,793
  before and after. Only this audit report changes; no new compiler warnings
  or Rust test lines are introduced.
