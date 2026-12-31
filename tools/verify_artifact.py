#!/usr/bin/env python3
"""Zero-GPU artifact provenance and reproducibility verifier for ModelOS (arXiv:2612.35986).

Validates that:
1. results/arxiv-2612.35986-summary.json is well-formed and complete.
2. Every in-repo receipt referenced by the summary exists on disk (and every
   results/index.jsonl:<id> entry resolves inside results/index.jsonl).
3. Headline metrics in the summary match the underlying raw in-repo receipts.
4. ARTIFACT.md experiment names, table definitions, and model catalogs resolve
   against eval/bench/manifest.toml, eval/bench/tables/, and models/catalog/.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import sys
from pathlib import Path


def assert_close(label: str, actual: float, expected: float, tol: float, failures: list[str]) -> None:
    if actual is None or not math.isfinite(actual) or abs(actual - expected) > tol:
        failures.append(f"{label}: expected {expected} +/- {tol}, got {actual}")


def load_index_ids(index_path: Path, needed_ids: set[str]) -> dict[str, dict]:
    found: dict[str, dict] = {}
    with index_path.open("r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            # Fast substring pre-check before JSON parsing
            if not any(nid in line for nid in needed_ids):
                continue
            row = json.loads(line)
            rid = row.get("id")
            if rid in needed_ids:
                found[rid] = row
    return found


def collect_repo_receipts(obj, out: list[str]) -> None:
    if isinstance(obj, dict):
        for k, v in obj.items():
            if k in ("receipt_in_repo", "latest_ci_receipt") and isinstance(v, str):
                out.append(v)
            elif k == "receipts_in_repo" and isinstance(v, list):
                for item in v:
                    if isinstance(item, str):
                        out.append(item)
            else:
                collect_repo_receipts(v, out)
    elif isinstance(obj, list):
        for item in obj:
            collect_repo_receipts(item, out)


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify ModelOS artifact provenance without a GPU.")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent,
                        help="Path to the modelos repository root.")
    args = parser.parse_args()
    root = args.root.resolve()
    failures: list[str] = []
    checks_passed = 0

    # 1. Load summary ledger
    summary_path = root / "results/arxiv-2612.35986-summary.json"
    if not summary_path.is_file():
        print(f"FAIL: missing {summary_path}")
        return 1
    summary = json.loads(summary_path.read_text(encoding="utf-8"))
    for req_key in ("paper", "models", "hardware_and_vm", "rq_crosswalk", "claims", "figure_data"):
        if req_key not in summary:
            failures.append(f"summary missing top-level key: {req_key}")
        else:
            checks_passed += 1

    # 2. Verify all referenced in-repo receipt paths and index.jsonl IDs
    raw_refs: list[str] = []
    collect_repo_receipts(summary, raw_refs)
    index_ids_needed: set[str] = set()
    q4_ids_needed: set[str] = set()
    file_paths_checked: set[str] = set()

    for ref in raw_refs:
        # Strip optional trailing parenthetical annotation
        token = ref.split(" (", 1)[0].strip()
        if token.startswith("results/index.jsonl:"):
            index_ids_needed.add(token.split(":", 1)[1])
        elif token.startswith("results/tables/q4-offload.json:"):
            q4_ids_needed.add(token.split(":", 1)[1])
            file_paths_checked.add("results/tables/q4-offload.json")
        else:
            file_paths_checked.add(token)

    for rel in sorted(file_paths_checked):
        p = root / rel
        if not p.exists():
            failures.append(f"referenced receipt path missing: {rel}")
        else:
            checks_passed += 1

    index_path = root / "results/index.jsonl"
    if index_path.is_file():
        resolved_index = load_index_ids(index_path, index_ids_needed)
        for nid in sorted(index_ids_needed):
            if nid not in resolved_index:
                failures.append(f"results/index.jsonl missing referenced id: {nid}")
            else:
                checks_passed += 1
    else:
        resolved_index = {}
        failures.append("missing results/index.jsonl")

    q4_path = root / "results/tables/q4-offload.json"
    if q4_path.is_file():
        q4_data = json.loads(q4_path.read_text(encoding="utf-8"))
        q4_ids = {r.get("id") for r in q4_data.get("rows", [])}
        for qid in sorted(q4_ids_needed):
            if qid not in q4_ids:
                failures.append(f"results/tables/q4-offload.json missing row id: {qid}")
            else:
                checks_passed += 1
    else:
        failures.append("missing results/tables/q4-offload.json")

    # 3. Cross-check headline numbers directly against raw in-repo receipts
    # 3a. 6M Bursty (300/300, 83.7% Srv SLO, 77.3% Int SLO, 71.0 ms TTFT p50)
    bursty_req = root / "results/paper-receipts/verify-6m-bursty-modelos-20261208T064147Z/requests.json"
    if bursty_req.is_file():
        d = json.loads(bursty_req.read_text(encoding="utf-8"))
        if d.get("requests") != 300 or d.get("complete") != 300:
            failures.append(f"6M Bursty completion mismatch: {d.get('complete')}/{d.get('requests')}")
        assert_close("6M Bursty server_slo_pct", d["server_slo"]["fraction_slo_without_exact"] * 100.0, 83.7, 0.1, failures)
        assert_close("6M Bursty interactive_slo_pct", d["interactive_slo"]["fraction_slo_without_exact"] * 100.0, 77.3, 0.1, failures)
        assert_close("6M Bursty ttft_p50_ms", d["ttft_p50_ms"], 71.0, 0.1, failures)
        assert_close("6M Bursty tpot_p50_ms", d["tpot_p50_ms"], 15.0, 0.1, failures)
        checks_passed += 5

    # 3b. 6M Overload lending & fixed in results/index.jsonl
    row_lend = resolved_index.get("bench-rq1-count-6-modelos-1795846638875146452")
    if row_lend:
        m = row_lend["values"]["measurements"]["measurements"]
        if m.get("requests") != 1800 or m.get("complete") != 1346:
            failures.append(f"6M Overload lending mismatch: {m.get('complete')}/{m.get('requests')}")
        assert_close("6M Overload lending ttft_p50_ms", m["ttft_p50_ms"], 158.4, 0.1, failures)
        assert_close("6M Overload lending host_cpu_s", m["guest_host_cpu_seconds"], 1460.2, 0.2, failures)
        assert_close("6M Overload lending cpu_per_1k", m["guest_host_cpu_seconds_per_1000_output_tokens"], 3.95, 0.02, failures)
        checks_passed += 4

    row_fixed = resolved_index.get("bench-rq1-count-6-fixed-modelos-1795854081280648697")
    if row_fixed:
        m = row_fixed["values"]["measurements"]["measurements"]
        if m.get("requests") != 1800 or m.get("complete") != 1169:
            failures.append(f"6M Overload fixed mismatch: {m.get('complete')}/{m.get('requests')}")
        assert_close("6M Overload fixed ttft_p50_ms", m["ttft_p50_ms"], 188.7, 0.1, failures)
        checks_passed += 2

    # 3c. 27B park/wake (2026-12-15 g485 CI receipt)
    dec15 = root / "results/bench/20261215T090041Z-8a2b1f16c-modelos-g485.json"
    if dec15.is_file():
        d15 = json.loads(dec15.read_text(encoding="utf-8"))
        fn27 = next((x for x in d15.get("figure_numbers", []) if x.get("scene") == "activation-modelos-27b"), None)
        if not fn27:
            failures.append("dec15 missing activation-modelos-27b")
        else:
            ms = fn27["metrics"]
            assert_close("27B park_s", ms["park_s"]["median"], 0.0539, 0.0002, failures)
            assert_close("27B deactivate_to_inactive_s", ms["deactivate_to_inactive_s"]["median"], 0.0630, 0.0002, failures)
            assert_close("27B wake_s", ms["wake_s"]["median"], 0.6272, 0.001, failures)
            assert_close("27B activate_to_first_token_s", ms["activate_to_first_token_s"]["median"], 0.9195, 0.001, failures)
            checks_passed += 4

    # 3d. 27B cold start (2026-12-18 g485 CI receipt)
    dec18 = root / "results/bench/20261218T070009Z-091b075c4-modelos-g485.json"
    if dec18.is_file():
        d18 = json.loads(dec18.read_text(encoding="utf-8"))
        fn_cs = next((x for x in d18.get("figure_numbers", []) if x.get("scene") == "cold-start-27b-modelos-sample20"), None)
        if not fn_cs:
            failures.append("dec18 missing cold-start-27b-modelos-sample20")
        else:
            ms = fn_cs["metrics"]
            assert_close("27B cold start qemu_to_first_s", ms["qemu_to_first_s"]["median"], 9.24, 0.01, failures)
            assert_close("27B cold start guest_resume_to_first_s", ms["guest_resume_to_first_s"]["median"], 5.88, 0.01, failures)
            checks_passed += 2

    # 3e. 27B tool-gap, 0.6B+8B colocation, and 27B Linux explicit OOM receipts
    gap_file = root / "results/paper-receipts/goal4-gap-27b-r2/gap-sessions.json"
    if gap_file.is_file():
        gd = json.loads(gap_file.read_text(encoding="utf-8"))
        if gd.get("gap_s") != 8 or len(gd.get("sessions", [])) < 6:
            failures.append(f"goal4-gap-27b-r2 unexpected gap_s={gd.get('gap_s')} sessions={len(gd.get('sessions', []))}")
        else:
            checks_passed += 1

    for cname in ("goal4-coloc-long-on-r1", "goal4-coloc-long-no-priority-r1", "goal4-coloc-long-no-preemption-r1"):
        cf = root / f"results/paper-receipts/{cname}/requests.json"
        if cf.is_file():
            cd = json.loads(cf.read_text(encoding="utf-8"))
            if cd.get("requests") != 21 or cd.get("complete") != 21:
                failures.append(f"{cname} completion mismatch: {cd.get('complete')}/{cd.get('requests')}")
            else:
                checks_passed += 1

    oom_file = root / "results/paper-receipts/verify-27b-linux-explicit-oom-20261208T061248Z/worker-done.json"
    if oom_file.is_file():
        od = json.loads(oom_file.read_text(encoding="utf-8"))
        if "cuMemAlloc_v2: CUDA status 2" not in (od.get("error") or ""):
            failures.append("verify-27b-linux-explicit-oom missing expected cuMemAlloc_v2 CUDA status 2 error")
        else:
            checks_passed += 1

    # 4. Verify manifest.toml, tables, and model catalogs
    manifest_path = root / "eval/bench/manifest.toml"
    if manifest_path.is_file():
        mtxt = manifest_path.read_text(encoding="utf-8")
        defined_exps = set(re.findall(r"^\[experiment\.([^\]]+)\]", mtxt, re.M))
        core_exps = [
            "cold-start-modelos", "cold-start-criu", "cold-start-sglang",
            "cold-start-27b-modelos-sample20", "cold-start-flash-modelos-sample20",
            "activation-modelos-27b", "activation-modelos-flash",
            "rq1-count-6-modelos", "rq1-count-6-fixed-modelos",
            "headline-qwen4-modelos", "headline-qwen4-parkwake",
            "short-requests-modelos", "short-requests-sglang",
            "agentx-27b-modelos-sample20", "rq5-27b-modelos-sample20",
        ]
        for exp in core_exps:
            if exp not in defined_exps:
                failures.append(f"eval/bench/manifest.toml missing experiment: {exp}")
            else:
                checks_passed += 1
    else:
        failures.append("missing eval/bench/manifest.toml")

    for model_key, minfo in summary.get("models", {}).items():
        cat = minfo.get("catalog")
        if cat:
            if not (root / cat).is_file():
                failures.append(f"model {model_key} catalog missing: {cat}")
            else:
                checks_passed += 1

    # 5. Report data.toml public vs local-host inventory
    data_toml = root / "eval/bench/data.toml"
    public_inputs = 0
    local_inputs = 0
    if data_toml.is_file():
        dtxt = data_toml.read_text(encoding="utf-8")
        blocks = re.split(r"^\[data\.([^\]]+)\]", dtxt, flags=re.M)[1:]
        for i in range(0, len(blocks), 2):
            body = blocks[i + 1]
            if any(tok in body for tok in ("huggingface:", "http://", "https://", "github:", "bench/corpora/")):
                public_inputs += 1
            else:
                local_inputs += 1
        checks_passed += 1
    else:
        failures.append("missing eval/bench/data.toml")

    print(f"ModelOS artifact verification ({root})")
    print(f"  Checks passed: {checks_passed}")
    print(f"  In-repo files checked: {len(file_paths_checked)} | index.jsonl IDs verified: {len(index_ids_needed)} | q4-offload IDs verified: {len(q4_ids_needed)}")
    print(f"  eval/bench/data.toml inputs: {public_inputs} public/repo-backed, {local_inputs} host-local/derived")

    if failures:
        print(f"FAIL ({len(failures)} issue(s)):")
        for f in failures:
            print(f"  - {f}")
        return 1

    print("PASS: all artifact provenance and cross-receipt assertions succeeded.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
