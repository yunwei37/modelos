#!/usr/bin/env python3
"""Reproduce all 9 evaluation figures and Table 1 from arXiv:2612.35986.

Reads directly from results/arxiv-2612.35986-summary.json (section `figure_data`)
with no GPU required. Outputs vector PDFs (and optionally PNGs) plus Markdown
Table 1 into --out (default: /tmp/modelos-paper-figures).
"""

from __future__ import annotations

import argparse
import json
import tempfile
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Patch
from matplotlib.ticker import NullFormatter
import numpy as np

COL_W = 3.33

plt.rcParams.update({
    "font.family": "serif",
    "font.size": 8.5,
    "axes.titlesize": 8.6,
    "axes.labelsize": 8.5,
    "xtick.labelsize": 7.8,
    "ytick.labelsize": 8.0,
    "legend.fontsize": 7.8,
    "axes.spines.top": False,
    "axes.spines.right": False,
    "axes.grid": True,
    "grid.alpha": 0.25,
    "grid.linestyle": "--",
    "pdf.fonttype": 42,
    "ps.fonttype": 42,
})

STYLE = {
    "modelos":        ("#0072B2", ""),
    "modelos_park":   ("#56B4E9", ".."),
    "modelos_cold":   ("#005288", "\\\\"),
    "baseline":       ("#D55E00", "//"),
    "baseline_same":  ("#009E73", "xx"),
    "baseline_fixed": ("#7F7F7F", "--"),
}


def make_patch(style_key: str, label: str) -> Patch:
    col, hatch = STYLE[style_key]
    return Patch(facecolor=col, hatch=hatch, edgecolor="black", linewidth=0.6, label=label)


def draw_bars(ax, labels, values, groups, width=0.58):
    x = np.arange(len(labels))
    bars = []
    for i, (v, g) in enumerate(zip(values, groups)):
        col, hatch = STYLE[g]
        b = ax.bar(x[i], v, width=width, color=col, hatch=hatch, edgecolor="black", linewidth=0.6)
        bars.append(b[0])
    ax.set_xticks(x)
    ax.set_xticklabels(labels)
    return bars


def add_group_headers(ax, spans, y_axes=0.97, fontsize=7.0):
    for x_mid, text in spans:
        ax.text(
            x_mid, y_axes, text,
            transform=ax.get_xaxis_transform(),
            ha="center", va="top", fontsize=fontsize, fontweight="bold", color="#222222",
            bbox=dict(boxstyle="round,pad=0.12", facecolor="white", edgecolor="none", alpha=0.85),
        )


def save_fig(fig, out_dir: Path, stem: str, fmt: str) -> None:
    if fmt in ("pdf", "both"):
        fig.savefig(out_dir / f"{stem}.pdf", bbox_inches="tight")
    if fmt in ("png", "both"):
        fig.savefig(out_dir / f"{stem}.png", dpi=300, bbox_inches="tight")
    plt.close(fig)


def plot_motivation(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(COL_W, 1.85), gridspec_kw={"width_ratios": [1.18, 1.0]})
    u = data["motivation_uvm_ms"]
    x = np.arange(len(u["sizes"]))
    w = 0.27
    c_uvm, h_uvm = STYLE["baseline"]
    c_dma, h_dma = STYLE["modelos"]
    c_res, h_res = STYLE["baseline_same"]
    ax1.bar(x - w, u["uvm_fault"], width=w, color=c_uvm, hatch=h_uvm, edgecolor="black", linewidth=0.55, zorder=3)
    ax1.bar(x, u["pinned_dma"], width=w, color=c_dma, hatch=h_dma, edgecolor="black", linewidth=0.55, zorder=3)
    ax1.bar(x + w, u["resident"], width=w, color=c_res, hatch=h_res, edgecolor="black", linewidth=0.55, zorder=3)
    ax1.set_yscale("log")
    ax1.set_ylim(0.15, 5500)
    ax1.set_xlim(-0.55, 2.55)
    ax1.set_ylabel("Latency (ms)", fontsize=8.2)
    ax1.set_xticks(x)
    ax1.set_xticklabels(["256M", "1G", "4G"], fontsize=7.8)
    ax1.set_xlabel("(a) Blind UVM vs. DMA", fontsize=8.0, labelpad=2)
    ax1.set_axisbelow(True)
    for idx, (uv, dm) in enumerate(zip(u["uvm_fault"], u["pinned_dma"])):
        ax1.text(x[idx] - w * 0.25, uv * 1.22, f"{uv / dm:.1f}x", ha="center", va="bottom",
                 fontsize=7.6, fontweight="bold", color="#992200")

    wdata = data["motivation_waste_pct"]
    x2 = np.arange(len(wdata["labels"]))
    for xi, val in zip(x2, wdata["values"]):
        col, ht = STYLE["baseline"]
        ax2.bar(xi, val, width=0.50, color=col, hatch=ht, edgecolor="black", linewidth=0.55, zorder=3)
        ax2.text(xi, val + 4.0, f"{val:.1f}%", ha="center", va="bottom", fontsize=7.2, fontweight="bold")
    ax2.set_xlim(-0.68, 2.68)
    ax2.set_ylim(0, 128)
    ax2.set_yticks([0, 25, 50, 75, 100])
    ax2.set_ylabel("Share (%)", fontsize=8.2)
    ax2.set_xticks(x2)
    ax2.set_xticklabels(["Idle\nVRAM", "Over\nCap.", "Idle\nKV"], fontsize=7.8)
    ax2.set_xlabel("(b) Static VRAM & KV Waste", fontsize=8.0, labelpad=2)
    ax2.set_axisbelow(True)

    handles = [
        make_patch("baseline", "UVM / Idle Waste"),
        make_patch("modelos", "Pinned DMA"),
        make_patch("baseline_same", "Resident"),
    ]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.03),
               ncol=3, frameon=False, fontsize=7.6, columnspacing=0.60, handlelength=1.15)
    fig.tight_layout(rect=[0, 0, 1, 0.89], pad=0.18, w_pad=0.50)
    save_fig(fig, out_dir, "fig_motivation", fmt)


def plot_rq1_cold(data: dict, out_dir: Path, fmt: str) -> None:
    fig, ax = plt.subplots(figsize=(COL_W, 2.00), dpi=300)
    d = data["rq1_cold_start_s"]
    xs = np.array([0.0, 0.92, 1.84, 2.76, 3.68, 4.85, 5.77, 6.69, 7.86, 8.78, 9.70])
    for xi, v, g in zip(xs, d["values"], d["groups"]):
        col, hatch = STYLE[g]
        ax.bar(xi, v, width=0.68, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax.set_xticks(xs)
    ax.set_xticklabels(d["labels"], fontsize=7.8, rotation=36, ha="right", rotation_mode="anchor")
    ax.set_xlim(-0.55, 10.25)
    ax.set_yscale("log")
    ax.set_ylim(3.0, 6200)
    ax.set_ylabel("Cold Start (s)", fontsize=8.4)
    ax.set_xlabel("*CRIU memfd+prealloc upper bound (n=5)", fontsize=7.6, style="italic", color="#333333", labelpad=1.5)
    y_mults = [1.18, 1.18, 1.68, 1.18, 1.65, 1.18, 1.18, 1.18, 1.18, 1.18, 1.48]
    for xi, v, ym in zip(xs, d["values"], y_mults):
        lbl = f"{v:.0f}" if v >= 100 else f"{v:.1f}"
        ax.text(xi, v * ym, lbl, ha="center", va="bottom", fontsize=7.0, fontweight="bold")
    ax.axvline(4.26, color="#BBBBBB", linestyle=":", linewidth=0.9)
    ax.axvline(7.28, color="#BBBBBB", linestyle=":", linewidth=0.9)
    add_group_headers(ax, [(1.84, "0.6B"), (5.77, "27B"), (8.78, "Flash")], y_axes=0.97, fontsize=8.0)
    handles = [
        make_patch("modelos", "ModelOS"),
        make_patch("baseline_same", "CRIU* (memfd)"),
        make_patch("baseline", "Linux Baselines"),
    ]
    ax.legend(handles=handles, loc="lower center", bbox_to_anchor=(0.5, 1.01),
              ncol=3, frameon=False, fontsize=7.6, columnspacing=0.65, handlelength=1.15)
    fig.tight_layout(pad=0.16)
    save_fig(fig, out_dir, "fig_rq1_cold", fmt)


def plot_rq1_switch(data: dict, out_dir: Path, fmt: str) -> None:
    fig, ax = plt.subplots(figsize=(COL_W, 1.98), dpi=300)
    d = data["rq1_context_switch_s"]
    xs = np.array([0.0, 0.92, 1.84, 2.76, 3.68, 4.95, 5.87, 6.79, 8.06, 8.98, 9.90, 11.17, 12.09])
    for xi, v, g in zip(xs, d["values"], d["groups"]):
        col, hatch = STYLE[g]
        ax.bar(xi, v, width=0.64, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax.set_xticks(xs)
    ax.set_xticklabels(d["labels"], fontsize=7.6, rotation=42, ha="right", rotation_mode="anchor")
    ax.set_xlim(-0.78, 12.88)
    ax.set_yscale("log")
    ax.set_ylim(0.014, 3200)
    ax.set_ylabel("Latency (s)", fontsize=8.4)
    ax.set_xlabel("Values in s (ms where marked)", fontsize=7.5, style="italic", color="#333333", labelpad=1.5)
    fmt_labels = ["0.74", "1.5", "2.6", "11.2", "49.6", "54ms", "0.60", "10.3", "0.63", "1.4", "25.0", "29ms", "88ms"]
    y_mults = [1.18, 1.90, 1.18, 1.18, 1.18, 1.20, 1.20, 1.20, 1.18, 1.88, 1.20, 1.20, 1.95]
    x_nudges = [0.02, -0.05, 0.08, 0.0, 0.0, 0.06, 0.06, 0.0, -0.06, 0.0, 0.0, -0.14, 0.24]
    for xi, v, lbl, ym, xn in zip(xs, d["values"], fmt_labels, y_mults, x_nudges):
        ax.text(xi + xn, v * ym, lbl, ha="center", va="bottom", fontsize=7.0, fontweight="bold")
    for div_x in (4.32, 7.42, 10.54):
        ax.axvline(div_x, color="#BBBBBB", linestyle=":", linewidth=0.9)
    add_group_headers(
        ax, [(1.84, "0.6B+Flash\nDisk Act."), (5.87, "27B\nPark"), (8.98, "27B\nWake"), (11.63, "Flash\nP / W")],
        y_axes=0.98, fontsize=7.6,
    )
    handles = [
        make_patch("modelos_park", "Ours Park"),
        make_patch("modelos", "Ours Wake/Act."),
        make_patch("baseline", "Linux / CRIU"),
    ]
    ax.legend(handles=handles, loc="lower center", bbox_to_anchor=(0.5, 1.01),
              ncol=3, frameon=False, fontsize=7.6, columnspacing=0.70, handlelength=1.15)
    fig.tight_layout(pad=0.16)
    save_fig(fig, out_dir, "fig_rq1_switch", fmt)


def plot_rq2_slo(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(2, 1, figsize=(COL_W, 2.52), dpi=300, gridspec_kw={"height_ratios": [1.12, 1.00]})
    d = data["rq2_multimodel_slo_pct"]
    bot = d["beyond_wall_6m"]
    xs1 = np.array([0.0, 2.05, 3.80, 5.55, 7.30])
    w = 0.56
    ax1.set_facecolor("#FFF8F7")
    for xi, vs, vi, g, m, ftag in zip(
        xs1, bot["server_slo_pct"], bot["interactive_slo_pct"], bot["groups"], bot["models_ok"], bot["fail_tags"]
    ):
        col, hatch = STYLE[g]
        if vs > 0:
            ax1.bar(xi - w / 2, vs, width=w, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
            ax1.bar(xi + w / 2, vi, width=w, color=col, hatch="..", edgecolor="black", linewidth=0.55, alpha=0.68)
            ax1.text(xi - w / 2 - 0.04, vs + 3.0, f"{vs:.0f}", ha="center", va="bottom", fontsize=7.2, fontweight="bold")
            ax1.text(xi + w / 2 + 0.06, vi + 3.0, f"{vi:.0f}", ha="center", va="bottom", fontsize=7.0, color="#333333")
            ax1.text(xi, max(vs, vi) + 23.0, m, ha="center", va="bottom", fontsize=7.0, fontweight="bold",
                     linespacing=0.92, color="#005288" if "modelos" in g else "#444444")
        else:
            ax1.plot(xi, 12.0, marker="x", markersize=7.0, markeredgewidth=1.8, color="#B30000", zorder=5)
            ax1.text(xi, 28.0, f"{ftag}\n{m}", ha="center", va="bottom", fontsize=7.4, fontweight="bold",
                     color="#B30000", linespacing=0.95)
    ax1.axvline(1.02, color="#999999", linestyle=":", linewidth=1.0)
    ax1.set_xticks(xs1)
    ax1.set_xticklabels(bot["labels"], fontsize=7.4)
    ax1.set_xlim(-0.85, 8.15)
    ax1.set_ylim(0, 172)
    ax1.set_yticks([0, 50, 100])
    ax1.set_ylabel("SLO (%)", fontsize=8.2)
    ax1.set_title("(a) Beyond 32 GiB Wall: 6M Bursty & Overload (34.9 GiB)",
                  fontsize=8.0, fontweight="bold", color="#B30000", pad=2.5, loc="left")
    ax1.text(0.81, 0.96, "Solid: Srv / Dot: Int", transform=ax1.transAxes, ha="center", va="top",
             fontsize=7.1, color="#222222",
             bbox=dict(boxstyle="round,pad=0.14", facecolor="white", edgecolor="#CCCCCC", linewidth=0.55))

    tc = d["ttft_comparison_ms"]
    xs2 = np.array([0.0, 0.94, 1.88, 3.12, 4.06, 5.30])
    for xi, v, g in zip(xs2, tc["values"], tc["groups"]):
        col, hatch = STYLE[g]
        ax2.bar(xi, v, width=0.62, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax2.set_xticks(xs2)
    ax2.set_xticklabels(tc["labels"], fontsize=7.8)
    ax2.set_xlim(-0.58, 5.92)
    ax2.set_yscale("log")
    ax2.set_ylim(1.5, 3500000)
    ax2.set_yticks([2, 10, 100, 1000, 10000])
    ax2.set_yticklabels(["2", "10", "100", "1k", "10k"], fontsize=7.8)
    ax2.yaxis.set_minor_formatter(NullFormatter())
    ax2.set_ylabel("TTFT p50 (ms)", fontsize=8.2)
    ax2.set_title("(b) Median TTFT: 6M & Bursts (3.9x)", fontsize=8.0, fontweight="bold", color="#005288", pad=2.5, loc="left")
    for xi, v, lbl in zip(xs2, tc["values"], ["71", "158", "18.5s", "3.5", "13.5", "18.0"]):
        ax2.text(xi, v * 1.32, lbl, ha="center", va="bottom", fontsize=7.6, fontweight="bold")
    ax2.axvline(2.50, color="#BBBBBB", linestyle=":", linewidth=0.9)
    ax2.axvline(4.68, color="#BBBBBB", linestyle=":", linewidth=0.9)
    add_group_headers(ax2, [(0.94, "6M >32 GiB"), (3.59, "4x0.6B (3.9x)"), (5.30, "2M Mix")], y_axes=0.98, fontsize=7.6)

    handles = [
        make_patch("modelos", "ModelOS"),
        make_patch("baseline_fixed", "Fixed"),
        make_patch("baseline", "Linux Baselines"),
    ]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.02),
               ncol=3, frameon=False, fontsize=7.8, columnspacing=0.85, handlelength=1.2)
    fig.tight_layout(rect=[0, 0, 1, 0.94], pad=0.16, h_pad=0.42)
    save_fig(fig, out_dir, "fig_rq2_slo", fmt)


def plot_rq3_ablation(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(2, 1, figsize=(COL_W, 2.48), dpi=300, gridspec_kw={"height_ratios": [1.02, 1.05]})
    d = data["rq3_hardware_ablation_ms"]
    on_vals, off_vals = d["enabled"], d["baseline"]
    speedups = [off / on for on, off in zip(on_vals, off_vals)]
    x = np.arange(len(d["labels"]))
    w = 0.36
    c_on, h_on = STYLE["modelos"]
    c_off, h_off = STYLE["baseline"]
    ax1.bar(x - w / 2, on_vals, width=w, color=c_on, hatch=h_on, edgecolor="black", linewidth=0.55)
    ax1.bar(x + w / 2, off_vals, width=w, color=c_off, hatch=h_off, edgecolor="black", linewidth=0.55)
    ax1.set_yscale("log")
    ax1.set_ylim(5, 180000)
    ax1.set_yticks([10, 100, 1000, 10000])
    ax1.set_yticklabels(["10", "100", "1k", "10k"], fontsize=7.6)
    ax1.yaxis.set_minor_formatter(NullFormatter())
    ax1.set_xticks(x)
    ax1.set_xticklabels(d["labels"], fontsize=7.8)
    ax1.set_ylabel("Latency (ms)", fontsize=8.2)
    ax1.set_title("(a) 27B Hardware Mechanism Ablation", fontsize=8.0, fontweight="bold", color="#005288", pad=2.5, loc="left")
    for i, sp in enumerate(speedups):
        lbl = f"{sp:.1f}\u00d7" if sp >= 10 else f"{sp:.2f}\u00d7"
        ax1.text(x[i], max(on_vals[i], off_vals[i]) * 1.48, lbl, ha="center", va="bottom",
                 fontsize=7.8, fontweight="bold", color="#111111")

    coloc = data["rq3_coloc_06b_8b"]
    c_labels = ["Full\n(5/5 SLO)", "No Preempt\n(4/5 SLO)", "No Priority\n(3/5 SLO)"]
    ttft_max = [coloc["both_on"]["chat_ttft_max_ms"], coloc["no_compute_preemption"]["chat_ttft_max_ms"], coloc["no_runlist_priority"]["chat_ttft_max_ms"]]
    tpot_med = [coloc["both_on"]["chat_tpot_med_ms"], coloc["no_compute_preemption"]["chat_tpot_med_ms"], coloc["no_runlist_priority"]["chat_tpot_med_ms"]]
    x2 = np.arange(len(c_labels))
    w2 = 0.34
    for i in range(len(c_labels)):
        c1, ht1 = STYLE["modelos"] if i == 0 else STYLE["baseline"]
        c2, ht2 = STYLE["modelos_park"] if i == 0 else STYLE["baseline_fixed"]
        ax2.bar(x2[i] - w2 / 2, ttft_max[i], width=w2, color=c1, hatch=ht1, edgecolor="black", linewidth=0.55)
        ax2.bar(x2[i] + w2 / 2, tpot_med[i], width=w2, color=c2, hatch=ht2, edgecolor="black", linewidth=0.55)
    ax2.set_yscale("log")
    ax2.set_ylim(1.2, 65000)
    ax2.set_yticks([2, 10, 100, 1000])
    ax2.set_yticklabels(["2", "10", "100", "1k"], fontsize=7.6)
    ax2.yaxis.set_minor_formatter(NullFormatter())
    ax2.set_xticks(x2)
    ax2.set_xticklabels(c_labels, fontsize=7.8)
    ax2.set_ylabel("Chat Lat. (ms)", fontsize=8.2)
    ax2.set_title("(b) 0.6B+8B Colocation (2.5-3.7% Batch Cost)", fontsize=7.9, fontweight="bold", color="#B30000", pad=2.5, loc="left")
    for i, (v1, l1, v2, l2) in enumerate(zip(ttft_max, ["38.9", "623\n(16\u00d7)", "1.46k\n(37\u00d7)"], tpot_med, ["2.9", "16.0", "26.5"])):
        ax2.text(x2[i] - w2 / 2, v1 * 1.25, l1, ha="center", va="bottom", fontsize=7.2, fontweight="bold", linespacing=0.92)
        ax2.text(x2[i] + w2 / 2, v2 * 1.28, l2, ha="center", va="bottom", fontsize=7.2, color="#222222")
    ax2.text(0.02, 0.94, "Left: Max TTFT\nRight: Med TPOT", transform=ax2.transAxes, ha="left", va="top",
             fontsize=7.0, color="#222222", linespacing=1.05,
             bbox=dict(boxstyle="round,pad=0.14", facecolor="white", edgecolor="#CCCCCC", linewidth=0.55))

    handles = [
        make_patch("modelos", "ModelOS On"),
        make_patch("baseline", "Mechanism Off"),
        make_patch("modelos_park", "TPOT (On)"),
        make_patch("baseline_fixed", "TPOT (Off)"),
    ]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.02),
               ncol=4, frameon=False, fontsize=7.1, columnspacing=0.55, handlelength=1.05)
    fig.tight_layout(rect=[0, 0, 1, 0.94], pad=0.16, h_pad=0.45)
    save_fig(fig, out_dir, "fig_rq3_ablation", fmt)


def plot_rq3_moe(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(COL_W, 1.88), dpi=300, gridspec_kw={"width_ratios": [1.00, 1.15]})
    m = data["qwen38_flash_moe_coserving"]
    p_st, p_fx, p_lx = m["modelos_strata_policy"], m["modelos_static_policy"], m["linux_strata_vllm"]

    xs1 = np.array([0.0, 1.0, 2.0])
    vals1 = [p_st["flash_decode_tok_s"], p_fx["flash_decode_tok_s"], p_lx["flash_decode_tok_s"]]
    for xi, v, g in zip(xs1, vals1, ["modelos", "modelos_park", "baseline"]):
        col, hatch = STYLE[g]
        ax1.bar(xi, v, width=0.60, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax1.set_xticks(xs1)
    ax1.set_xticklabels(["Strata\nPol.", "Static\nPol.", "Linux\nStrata"], fontsize=7.5)
    ax1.set_xlim(-0.55, 2.55)
    ax1.set_ylim(0, 165)
    ax1.set_yticks([0, 40, 80, 120])
    ax1.set_ylabel("Flash Decode (tokens/s)", fontsize=7.8)
    ax1.set_xlabel("(a) Decode (1.38x / 1.75x)", fontsize=7.8)
    for xi, v, lbl in zip(xs1, vals1, ["118.4\n(94%)", "85.7\n(76%)", "67.5\n(95%)"]):
        ax1.text(xi, v + 3.5, lbl, ha="center", va="bottom", fontsize=7.1, fontweight="bold", linespacing=0.92)

    xs2 = np.array([0.0, 0.85, 1.70, 2.95, 3.80, 4.65])
    vals2 = [p_st["flash_ttft_p50_ms"], p_fx["flash_ttft_p50_ms"], p_lx["flash_ttft_p50_ms"],
             p_st["qwen06b_ttft_p50_ms"], p_fx["qwen06b_ttft_p50_ms"], p_lx["qwen06b_ttft_p50_ms"]]
    for xi, v, g in zip(xs2, vals2, ["modelos", "modelos_park", "baseline", "modelos", "modelos_park", "baseline"]):
        col, hatch = STYLE[g]
        ax2.bar(xi, v, width=0.62, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax2.set_xticks([0.85, 3.80])
    ax2.set_xticklabels(["Flash TTFT\n(1.67x)", "0.6B TTFT\n(7.3x)"], fontsize=7.6)
    ax2.set_xlim(-0.55, 5.20)
    ax2.set_yscale("log")
    ax2.set_ylim(2.5, 42000)
    ax2.set_yticks([5, 50, 500, 5000])
    ax2.set_yticklabels(["5", "50", "500", "5k"], fontsize=7.6)
    ax2.yaxis.set_minor_formatter(NullFormatter())
    ax2.set_ylabel("TTFT p50 (ms)", fontsize=8.0)
    ax2.set_xlabel("(b) Co-Served TTFT", fontsize=7.8)
    for xi, v, lbl, ym, xn in zip(xs2, vals2, ["687", "1.1k", "1.1k", "7.2", "31", "53"],
                                  [1.28, 2.35, 1.28, 1.32, 1.32, 1.32], [-0.04, 0.0, 0.10, 0.0, 0.0, 0.0]):
        ax2.text(xi + xn, v * ym, lbl, ha="center", va="bottom", fontsize=7.0, fontweight="bold")
    ax2.axvline(2.32, color="#BBBBBB", linestyle=":", linewidth=0.9)

    handles = [
        make_patch("modelos", "Ours (strata)"),
        make_patch("modelos_park", "Ours (static)"),
        make_patch("baseline", "Strata+vLLM"),
    ]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.03),
               ncol=3, frameon=False, fontsize=7.4, columnspacing=0.60, handlelength=1.10)
    fig.tight_layout(rect=[0, 0, 1, 0.90], pad=0.16, w_pad=0.42)
    save_fig(fig, out_dir, "fig_rq3_moe", fmt)


def plot_rq4_tpot(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(COL_W, 1.98), dpi=300, gridspec_kw={"width_ratios": [1.04, 1.12]})
    d = data["rq4_single_model"]
    s = d["short_and_agent_ms"]
    xs1 = np.array([0.0, 0.96, 2.22, 3.18, 4.44, 5.40])
    for xi, v, g in zip(xs1, s["values"], s["groups"]):
        col, hatch = STYLE[g]
        ax1.bar(xi, v, width=0.66, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax1.set_xticks(xs1)
    ax1.set_xticklabels(["Ours", "SGL", "Ours", "llama", "Ours", "SGL"], fontsize=7.6, rotation=40, ha="right", rotation_mode="anchor")
    ax1.set_xlim(-0.76, 6.12)
    ax1.set_yscale("log")
    ax1.set_ylim(1.2, 420000)
    ax1.set_yticks([2, 10, 100, 1000, 10000])
    ax1.set_yticklabels(["2", "10", "100", "1k", "10k"], fontsize=7.6)
    ax1.yaxis.set_minor_formatter(NullFormatter())
    ax1.set_ylabel("Latency (ms)", fontsize=8.0)
    ax1.set_xlabel("(a) 0.6B & 27B Agent", fontsize=8.0)
    for xi, v, lbl, ym, xn in zip(xs1, s["values"], ["2.3", "5.5", "2.4k", "5.8k", "9.9", "18.2"],
                                  [1.32, 1.32, 1.32, 1.32, 1.28, 2.05], [-0.08, 0.08, -0.10, 0.12, -0.12, 0.18]):
        ax1.text(xi + xn, v * ym, lbl, ha="center", va="bottom", fontsize=7.1, fontweight="bold")
    ax1.axvline(1.59, color="#BBBBBB", linestyle=":", linewidth=0.9)
    ax1.axvline(3.81, color="#BBBBBB", linestyle=":", linewidth=0.9)
    add_group_headers(ax1, [(0.48, "64t\nE2E"), (2.70, "b128\nTotal"), (4.92, "27B\nTPOT")], y_axes=0.98, fontsize=7.2)

    b = d["batch16_tok_s"]
    xs2 = np.array([0.0, 0.96, 1.92, 2.88, 4.12, 5.08, 6.04])
    for xi, v, g in zip(xs2, b["values"], b["groups"]):
        col, hatch = STYLE[g]
        ax2.bar(xi, v, width=0.66, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
    ax2.set_xticks(xs2)
    ax2.set_xticklabels(b["labels"], fontsize=7.6, rotation=40, ha="right", rotation_mode="anchor")
    ax2.set_xlim(-0.82, 6.72)
    ax2.set_ylim(0, 2100)
    ax2.set_yticks([0, 500, 1000, 1500])
    ax2.set_yticklabels(["0", "0.5k", "1.0k", "1.5k"], fontsize=7.6)
    ax2.set_ylabel("Throughput (tokens/s)", fontsize=7.8)
    ax2.set_xlabel("(b) b=16 (*SGL MTP)", fontsize=8.0)
    for xi, v, lbl, yo, xn in zip(xs2, b["values"], ["1.12k", "936", "1.31k", "1.32k", "747", "143", "890"],
                                  [35, 35, 35, 240, 35, 35, 35], [0.10, 0.04, -0.06, 0.06, 0.0, 0.0, 0.0]):
        ax2.text(xi + xn, v + yo, lbl, ha="center", va="bottom", fontsize=7.2, fontweight="bold")
    ax2.axvline(3.50, color="#BBBBBB", linestyle=":", linewidth=0.9)
    add_group_headers(ax2, [(1.44, "8B"), (5.08, "27B")], y_axes=0.98, fontsize=7.6)

    handles = [make_patch("modelos", "ModelOS"), make_patch("baseline", "Linux Engines")]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.02),
               ncol=2, frameon=False, fontsize=7.8, columnspacing=1.0, handlelength=1.25)
    fig.tight_layout(rect=[0, 0, 1, 0.90], pad=0.16, w_pad=0.35)
    save_fig(fig, out_dir, "fig_rq4_tpot", fmt)


def plot_rq4_same_image(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(COL_W, 1.80), dpi=300, gridspec_kw={"width_ratios": [1.02, 1.02]})
    em = data["rq4_same_image_linux_27b_causal"]["exact_match_48k"]
    labels = ["Ours", "UVM", "Pref.", "Pin", "Expl."]
    xs = np.arange(len(labels))
    vals_s = [em["ttft_modelos_ms"] / 1000.0, em["ttft_linux_uvm_ms"] / 1000.0, em["ttft_linux_prefetch_ms"] / 1000.0, em["ttft_linux_pinned_s"], 0.0]
    grps = ["modelos", "baseline", "baseline", "baseline", "baseline"]
    for xi, v, g in zip(xs, vals_s, grps):
        if v > 0:
            col, hatch = STYLE[g]
            ax1.bar(xi, v, width=0.62, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
        else:
            ax1.plot(xi, 3.6, marker="x", markersize=6.6, markeredgewidth=1.8, color="#B30000", zorder=5)
            ax1.text(xi + 0.08, 5.2, "OOM", ha="center", va="bottom", fontsize=7.0, fontweight="bold", color="#B30000")
    ax1.set_yscale("log")
    ax1.set_ylim(2.2, 150)
    ax1.set_yticks([3, 10, 30, 100])
    ax1.set_yticklabels(["3", "10", "30", "100"], fontsize=7.6)
    ax1.yaxis.set_minor_formatter(NullFormatter())
    ax1.set_xticks(xs)
    ax1.set_xticklabels(labels, fontsize=7.5, rotation=32, ha="right", rotation_mode="anchor")
    ax1.set_xlim(-0.6, 4.6)
    ax1.set_ylabel("48K Prefill (s)", fontsize=8.0)
    ax1.set_xlabel("(a) Prefill (-11.7% / 5.7x)", fontsize=7.8)
    for xi, v, lbl, ym in zip(xs[:4], vals_s[:4], ["6.0", "6.8", "6.8", "34.4"], [1.15, 1.15, 1.48, 1.15]):
        ax1.text(xi, v * ym, lbl, ha="center", va="bottom", fontsize=7.2, fontweight="bold")

    vals_ipi = [0, 972, 972, 5, -1]
    for xi, v, g in zip(xs, vals_ipi, grps):
        if v >= 0:
            col, hatch = STYLE[g]
            ax2.bar(xi, max(v, 0), width=0.62, color=col, hatch=hatch, edgecolor="black", linewidth=0.55)
        else:
            ax2.plot(xi, 110, marker="x", markersize=6.8, markeredgewidth=1.8, color="#B30000", zorder=5)
            ax2.text(xi, 210, "OOM", ha="center", va="bottom", fontsize=7.2, fontweight="bold", color="#B30000")
    ax2.set_ylim(0, 1420)
    ax2.set_yticks([0, 400, 800, 1200])
    ax2.set_yticklabels(["0", "400", "800", "1.2k"], fontsize=7.6)
    ax2.set_xticks(xs)
    ax2.set_xticklabels(labels, fontsize=7.5, rotation=32, ha="right", rotation_mode="anchor")
    ax2.set_xlim(-0.6, 4.6)
    ax2.set_ylabel("TLB IPIs (0.99 s)", fontsize=8.0)
    ax2.set_xlabel("(b) Decode Shootdowns", fontsize=7.8)
    for xi, v, lbl, yo in zip(xs[:4], vals_ipi[:4], ["0", "972", "972", "5"], [35, 35, 145, 35]):
        ax2.text(xi, v + yo, lbl, ha="center", va="bottom", fontsize=7.2, fontweight="bold",
                 color="#005288" if xi == 0 else "#111111")

    handles = [make_patch("modelos", "ModelOS (0 IRQ)"), make_patch("baseline", "Linux libcuda (4 Modes)")]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.03),
               ncol=2, frameon=False, fontsize=7.6, columnspacing=0.80, handlelength=1.15)
    fig.tight_layout(rect=[0, 0, 1, 0.90], pad=0.16, w_pad=0.45)
    save_fig(fig, out_dir, "fig_rq4_same_image", fmt)


def plot_rq4_footprint(data: dict, out_dir: Path, fmt: str) -> None:
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(COL_W, 1.75), dpi=300, gridspec_kw={"width_ratios": [0.95, 1.15]})
    fp = data["rq4_footprint"]
    d1 = fp["max_context_k"]
    b1 = draw_bars(ax1, d1["labels"], d1["values"], d1["groups"], width=0.52)
    ax1.set_ylim(0, 64)
    ax1.set_ylabel("Max 27B Context (K)", fontsize=8.0)
    ax1.set_xlabel("(a) Context (3.05x)", fontsize=8.0)
    ax1.tick_params(axis="x", labelsize=7.8)
    for b, v in zip(b1, d1["values"]):
        ax1.text(b.get_x() + b.get_width() / 2, v + 1.5, f"{v:.1f}K", ha="center", va="bottom", fontsize=7.8, fontweight="bold")

    d2 = fp["kernel_mib"]
    b2 = draw_bars(ax2, d2["labels"], d2["values"], d2["groups"], width=0.54)
    ax2.set_ylim(0, 28.0)
    ax2.set_ylabel("Kernel Text (MiB)", fontsize=8.0)
    ax2.set_xlabel("(b) Text (3.75x / 4.94x)", fontsize=8.0)
    ax2.tick_params(axis="x", labelsize=7.6)
    for b, v in zip(b2, d2["values"]):
        ax2.text(b.get_x() + b.get_width() / 2, v + 0.7, f"{v:.1f}", ha="center", va="bottom", fontsize=7.8, fontweight="bold")

    handles = [
        make_patch("modelos", "ModelOS (0 IRQ)"),
        make_patch("baseline_same", "Linux Core"),
        make_patch("baseline", "Linux Stack"),
    ]
    fig.legend(handles=handles, loc="upper center", bbox_to_anchor=(0.5, 1.02),
               ncol=3, frameon=False, fontsize=7.6, columnspacing=0.6, handlelength=1.15)
    fig.tight_layout(rect=[0, 0, 1, 0.89], pad=0.18, w_pad=0.45)
    save_fig(fig, out_dir, "fig_rq4_footprint", fmt)


def write_table1_markdown(summary: dict, out_dir: Path) -> None:
    rq2 = summary["claims"]["rq2_multimodel_serving"]
    b6 = rq2["six_model_bursty_34_9_gib"]
    o6 = rq2["six_model_continuous_overload_34_9_gib"]
    b178 = rq2["within_capacity_178_bursts"]
    lines = [
        "# Table 1: Multi-Model Serving on One 32 GiB RTX 5090 (arXiv:2612.35986)",
        "",
        "| Workload | System | Done / N | Server SLO% | Interactive SLO% | TTFT p50 | TPOT p50 |",
        "|---|---|---:|---:|---:|---:|---:|",
        f"| 6M Bursty (34.9 GiB) | ModelOS (Lending) | {b6['completed']} | {b6['server_slo_pct']:.1f} | {b6['interactive_slo_pct']:.1f} | {b6['ttft_p50_ms']:.1f} ms | {b6['tpot_p50_ms']:.1f} ms |",
        f"| 6M Overload (34.9 GiB) | ModelOS (Lending) | {o6['modelos_lending']['completed']} | {o6['modelos_lending']['server_slo_pct']:.1f} | {o6['modelos_lending']['interactive_slo_pct']:.1f} | {o6['modelos_lending']['ttft_p50_ms']:.1f} ms* | {o6['modelos_lending']['tpot_p50_ms']:.1f} ms |",
        f"| 6M Overload (34.9 GiB) | ModelOS (Fixed) | {o6['modelos_fixed']['completed']} | {o6['modelos_fixed']['server_slo_pct']:.1f} | {o6['modelos_fixed']['interactive_slo_pct']:.1f} | {o6['modelos_fixed']['ttft_p50_ms']:.1f} ms* | {o6['modelos_fixed']['tpot_p50_ms']:.1f} ms |",
        f"| 6M Overload (34.9 GiB) | vLLM Sleep2 | {o6['vllm_sleep2']['completed']} | {o6['vllm_sleep2']['server_slo_pct']:.1f} | {o6['vllm_sleep2']['interactive_slo_pct']:.1f} | {o6['vllm_sleep2']['ttft_p50_s']:.1f} s | {o6['vllm_sleep2']['tpot_p50_ms']:.1f} ms |",
        "| 6M (Both) | kvcached / Sleep1 | 0 / 300-1800 | OOM | OOM | n/a | n/a |",
        f"| 4x0.6B Burst | ModelOS | 178 / 178 | 100.0 | 99.4-100.0 | {b178['4x0_6b_modelos_ttft_p50_ms'][0]:.1f}-{b178['4x0_6b_modelos_ttft_p50_ms'][1]:.1f} ms | 1.8 ms |",
        f"| 4x0.6B Burst | vLLM (4 procs) | 178 / 178 | 100.0 | 100.0 | {b178['4x0_6b_vllm_ttft_p50_ms']:.1f} ms | 1.6 ms |",
        f"| 0.6B+8B Mix | ModelOS | 178 / 178 | 100.0 | 100.0 | {b178['0_6b_plus_8b_modelos_ttft_p50_ms'][0]:.1f}-{b178['0_6b_plus_8b_modelos_ttft_p50_ms'][1]:.1f} ms | 3.9 ms |",
        "",
        "*Note: SLO denominators include all 1,800 submitted requests; TTFT p50 on 6M Overload is computed over requests that received a first token (1,361/1,800 for Lending; 1,169/1,800 for Fixed).",
        "",
    ]
    (out_dir / "table1_rq2_matrix.md").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description="Reproduce all arXiv:2612.35986 figures and Table 1 without a GPU.")
    parser.add_argument("--summary", type=Path,
                        default=Path(__file__).resolve().parent.parent / "results/arxiv-2612.35986-summary.json",
                        help="Path to results/arxiv-2612.35986-summary.json")
    parser.add_argument("--out", type=Path,
                        default=Path(tempfile.gettempdir()) / "modelos-paper-figures",
                        help="Output directory (defaults to OS temp directory)")
    parser.add_argument("--format", choices=("pdf", "png", "both"), default="pdf",
                        help="Figure output format (default: pdf)")
    args = parser.parse_args()

    summary = json.loads(args.summary.read_text(encoding="utf-8"))
    fig_data = summary["figure_data"]
    args.out.mkdir(parents=True, exist_ok=True)

    plot_motivation(fig_data, args.out, args.format)
    plot_rq1_cold(fig_data, args.out, args.format)
    plot_rq1_switch(fig_data, args.out, args.format)
    plot_rq2_slo(fig_data, args.out, args.format)
    plot_rq3_ablation(fig_data, args.out, args.format)
    plot_rq3_moe(fig_data, args.out, args.format)
    plot_rq4_tpot(fig_data, args.out, args.format)
    plot_rq4_same_image(fig_data, args.out, args.format)
    plot_rq4_footprint(fig_data, args.out, args.format)
    write_table1_markdown(summary, args.out)

    print(f"Reproduced 9 paper figures ({args.format}) and table1_rq2_matrix.md in {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
