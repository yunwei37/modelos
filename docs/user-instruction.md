# Operator instructions

The operator's own words are the governing source for this project. Agents
quote them here verbatim (spelling and punctuation preserved), newest last,
and never paraphrase an instruction in place of the quote. Design documents
derive from this file; when a design sentence conflicts with a quote, the quote
wins and the design is fixed.

## 2026-10-30 — ChatGPT conversation "统一内存推理优化"

Source: ChatGPT conversation `6ae54f3c-725c-83ea-abde-b6462f1f8943`
(full export in [references/chatgpt-2026-10-30-unified-memory-inference.md](references/chatgpt-2026-10-30-unified-memory-inference.md)).

1. > 说起来，假设我机器只想推理，如果不要整个 os 的抽象，能不能性能改进？尤其对于统一内存
2. > 所以是模型专用的 runtime，启动之后脱离 os 管理？工程最少？
3. > 这样能不能有很大的收益？你想想 workload？不一定 spark，别的平台？
4. > npvelty？
5. > 这里是不是有一些不一致？宣传上面，和实际效果，我们确实是想要 启动之后，整个机器被我们的 runtime 完全接管？就叫 bare metal inference？也不一定只限定 gpu
6. > 做好是不是也可以变成一个很通用的 os 机制？很有影响力的项目？别人可以基于这个定制他们的 os？
7. > novelty 和相关工作的实现方式再看看
8. > 我觉得对于 system 和 osdi 来说，将动态模型依赖、内存生命周期与异构设备调度联合优化。
   > 根据模型执行阶段控制 CPU 核心唤醒、设备功耗状态与内存带宽分配。
   > 在统一内存机器上，以模型对象及其生命周期而不是进程为中心组织资源。 都不是重点，重点是抽象层次不一样？现在的论文 argue 了吗
9. > The operating system should be constructed around the execution semantics of a workload, rather than forcing workloads to execute within a predefined set of OS abstractions. 不是，要模型特花，不是general 的，而且要支持真实 workload ，能上生产环境吧？可以是训推
10. > 工程上最难的部分仍然是 GPU
    > 这里不能回避现实。应该是linux 是 bootloader，之后完全接管？这种场景下，比如 isolation / sched的单位也会变成 inference request 而不是进程
11. > 然后也不需要用户态和内核态区分了理论上是把
12. > 怎么实现最 robost 和容易
13. > 在linux 上面裁剪和写代码？
14. > 也不需要 vllm？是不是可以考虑尽可能用 megakernel，在 load 期间完成？剩下用 rust for linux 写
15. > Linux 彻底退出，虚拟内存和 scheduler 和进程啥的都不用？我说的是在 linux 上面裁剪
16. > 怎样设计 head number 场景？最好？
17. > 竞争工作 bdaseline？
18. > 这些工作是用的什么 baseline

## 2026-10-30/31 — Claude Code session (spark-manage)

19. > 你仔细想想, 完整的我想要做的故事和实现方式是什么? 完整整理一下梳理一下?
20. > 应该是 0.7 b 的吧? 在 5090 上面跑? 也可以在 spark 上面跑?
21. > “Bare-Metal Inference”这个名字不准确：你保留了 Linux 内核代码，评审会揪着这一点不放。这个为啥不准确? 其实没保留多少啊? 我们 linux 的页表啥的要吗? megakernel 后端不要 gpuos, 要别的成熟项目? motivation 实验怎么做? 我们的 workspace 怎么给? 是不是给一个 kvm 加上 5090 直通虚拟机的尝试一下? 是不是开一个 workspace 来把这个写进去? spark 之后也会用到?
22. > spark 能有 kvm 吗?
    > 你这些数字能不能不需要自己测试? 我觉得一些数字查询一下就好? 先去开 repo 和 workspace, 然后让本机 codex 去查询搜索更多信息?
23. > 顺便另一个本机 codex 远程操作 workspace, 去尝试在虚拟机里面裁剪内核? 看看调研一下怎么裁剪和启动?
24. > 我觉得服务核上稳态运行时一条 Linux 指令都不执行实际上不重要, 重要的是我们的服务是跑在 ring 0 并且没有任何传统意义的进程和虚拟内存什么的相关的抽象?
25. > 为啥不能删掉? 应该要继续裁剪吧? 你要继续往下做? 该测试的要继续测试? 应该要把这些都拆掉? 是不是忠实的从替换到新的内核为止就没有任何用户态程序在跑了? 是不是要先把一个最小的 llm serve 场景跑通?
26. > 改内核源码没问题, 不需要原样复用 cuda driver, 加载完 gpu kernel 就我们自己给驱动提交任务, 可以改驱动. 不需要 libcuda. 记住. 我说的指令是不是按照 skills 都会记录到一个文件里面? 用户态相关的代码可以直接删掉, 不需要加 panic
27. > 在 g485 上面测试先
28. > 你要先创建一个能 kvm 直通的 coder workspace template
29. > 去做, 确保继续推进项目, 新的模板要求用 kvm 并且 gpu 和 雷电都能直通
30. > 内核和驱动的改动放私有仓库还是公开 fork 公开
31. > 每两小时督促一次, 让 codex 去干活
32. > 你觉得是都预先编译好方便, 还是说用 linunx boot 之后 kexec 方便? 如果是都预先 record 下来所有 libcuda 的操作, 到时候自己直接加载呢? 会不会更简单?
33. > 就是有点类似 live mig 或者 record / replay / cr 之类的思路
34. > 去做, 两种方案都试试


## 2026-10-31 — trim-lane publication and submission handoff
35. > 去做, 包括先 boot linux 再kexec 的也试试

## Standing directions derived only from the quotes above

- Model-specialized, not a general OS-construction framework (9).
- Real, production-capable workloads; training and inference (9).
- Trim the Linux source; Linux is not a separate bootloader that exits (13, 15).
- No user/kernel split (11); scheduling and isolation unit is the request (10).
- The defining property is that the service runs in ring 0 with no
  traditional process or virtual-memory abstraction, not whether any Linux
  instruction executes on serving cores (24).
- No vLLM; megakernel compiled at load time; the rest in Rust for Linux (14).
- The megakernel backend is a mature existing project, not GPUOS (21).
- Prefer looked-up numbers from the literature over own measurements where
  the literature already answers the question (22).
- Keep trimming: remove the syscall, exec and user address-space code that
  still links into the kernel-only image, and keep testing each step (25).
- From the switch to the ModelOS kernel on, no user-space program runs:
  user-mode code is deleted from the source outright, not fenced with
  panics or tripwires (25, 26).
- Get a minimal LLM serving scenario working end to end first (25).
- Kernel and NVIDIA driver source may be changed freely; the driver is not
  reused unchanged (26).
- No libcuda and no CUDA user space: GPU kernels are compiled and loaded at
  load time, and ModelOS submits work to the (modified) driver itself (26).
- Every operator instruction is recorded verbatim in this file (26).
- GPU tests run on g485 first (27), in a QEMU/KVM guest with the GPU passed
  through, from a Coder Workspace template built for passthrough (28).
- The passthrough Workspace template uses KVM and passes through both the
  GPU and the Thunderbolt controller (29).
- Kernel and driver changes live in public forks: `yunwei37/linux`
  (branch `modelos/v6.18.57`) and `yunwei37/open-gpu-kernel-modules`
  (branch `modelos/615.78.08`) (30).
- Local Codex lanes do the work; a supervisor checks them every 2 hours and
  resumes any that stopped (31).
- GPU bring-up is recorded once on the full NVIDIA stack and replayed by
  ModelOS (record/replay, like live migration or checkpoint/restore); both
  levels are tried: L1 at the RM API (keep RM, drop libcuda) and L2 at the
  GSP message and MMIO level (drop most of RM) (32-34).
- Also try booting Linux with the full NVIDIA stack first and then
  kexec into ModelOS (35).

## 2026-10-31 â€” GPU L1 serve-lane handoff

36. > I stopped your turn on purpose; your nohup reference job in modelos-vfio keeps
   > running, check its log first. New operator direction (quotes 32-34 in
   > `docs/user-instruction.md`, design section 8 "GPU bring-up by record and
   > replay"): record the GPU bring-up once on the full NVIDIA stack and replay it
   > in ModelOS, like live migration or checkpoint/restore; try both levels. You
   > take **L1 (RM API level)**. A forked lane takes L2 (GSP RPC + MMIO level).
   >
   > Your steps, testing and committing each:
   >
   > 1. Finish the reference guest (stock Linux, driver 615.78.08 from source):
   >    the 5090 initializes and `smoke.cubin` runs with a checked result.
   > 2. Recorder in that guest: capture libcuda's ioctls on `/dev/nvidia*` and
   >    `nvidia-uvm` (request code, input and output parameter buffers, order,
   >    return values) and its mmaps, plus the bytes it writes to the pushbuffer,
   >    GPFIFO, USERD and QMD for: context creation, cubin load, one launch of a
   >    persistent kernel, synchronization. eBPF or an LD_PRELOAD shim are both
   >    fine; say which and why.
   > 3. Normalize the trace: handles, GPU virtual addresses, channel IDs and values
   >    RM returns become symbols that later calls reference; drop calls that do
   >    not affect the result and show by test that they are not needed. Keep raw
   >    traces in `/workspaces/traces/l1/`; commit the normalized trace and the
   >    tools under `serve/gpu-l1/` and the report in `docs/gpu-serve/l1.md`.
   > 4. Replay inside the ModelOS kernel-only image in a fresh guest: call the
   >    built-in RM directly (no ioctl layer, no libcuda; reuse the trim lane's
   >    direct RM adapter from `yunwei37/open-gpu-kernel-modules` branch
   >    `modelos/615.78.08`), load the cubin, launch, check the result. Then make
   >    the launched kernel a persistent one that serves a request queue, and move
   >    the Qwen3-0.6B decode step onto it, comparing tokens with the CPU reference.
   >
   > GPU sharing: there is one RTX 5090. Run every guest that uses it under
   > `flock /workspaces/gpu.lock <command>` so you and the L2 lane never use it at
   > the same time, and release it between experiments. Keep guests at or below
   > 32 GiB. If the host reads `0xffff` from the GPU's vendor file after a guest
   > exits, stop GPU work and report it.
   >
   > The helper is `C:/Users/10678/modelos-control/ws.sh`
   > (`WS=yunwei356/modelos-vfio` for this Workspace). Same rules: do the work
   > yourself, no other agents, stage only your paths, `git pull --rebase`, never
   > force-push, record new operator words. End with a Chinese summary.
