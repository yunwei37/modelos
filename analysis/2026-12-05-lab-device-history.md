# Lab device batch startup failure, 2026-12-05

Run 47484124997, attempt 1, dispatched at 05:30:02 UTC selected RQ4 on
modelos-lab from e750e1c0f. Its retained suite.log reports JSONDecodeError at
suite.py's historical results load, before hourly_jobs or any guest submission.
Evidence: /workspaces/modelos/evidence/ci-device/47484124997-1-modelos-lab/.

The runner checkout has two zero-byte historical files:

- results/bench/20261205T013007Z-aa0c4df45-modelos-lab.json
- results/bench/20261205T020008Z-4b8e60e70-modelos-g485.json

Git contains their complete records (761180 and 450223 bytes respectively),
introduced by 4b8e60e70 and 4dc87bb39. The first record also remains in the
01:30 lab run's suite/suite.json and results/bench output. The retained evidence
does not identify the process that truncated the local files.

Read each historical file independently. If its disk read or JSON parse fails,
read the committed record from the same checkout's HEAD and record the path,
read exception and recovery source in history_read_errors. If Git cannot supply
that record, retain both exceptions and continue scheduling the other records.
Historical files, measurements and evidence are unchanged. This also applies to
the other hourly batches; RQ4 priorities, caps and runner assignment are unchanged.

The build and evidence directories exist. The lab device lock was not held at
inspection; the 05:30 traceback occurs after the wrapper acquires that lock.
The task's CPU affinity was 20-23. No device dispatch or guest was started.

Validation evidence: /workspaces/modelos/evidence/fix-47484124997/.
The original 15 hourly scheduler tests pass. All 24 focused suite tests pass after
the change, including recovered empty and unrecoverable partial history files;
test source line delta is zero. The actual lab empty-file contents were supplied
at the history read seam during an RQ4 dry-run in the detached checkout. It exited
0 in 3.977 seconds, recovered both records from HEAD, resolved w2-27b-vllm-mtp,
and recorded gpu_started=false. The first two harness attempts changed only part
of the repository path configuration and failed before scheduling; their logs are
retained. The corrected harness leaves repository paths intact and writes only to
the detached checkout and evidence directory.

All four os/models default/kernel lib/tests no-run builds and the actual
x86_64-unknown-none kernel role release build pass with CARGO_BUILD_JOBS=2.
Rust production lines remain 68920; the necessary history recovery and receipt
reporting add 14 Python production lines. No device performance result is claimed.
The next existing hourly slot should confirm startup and its ordinary batch;
no extra GPU slot or repeat was requested.
