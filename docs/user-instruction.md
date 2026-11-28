# Operator instructions

The operator's own words are the governing source for this project. Only
Claude edits this file (quote 37): it records the operator's words verbatim
(spelling and punctuation preserved), newest last, and never paraphrases an
instruction in place of the quote. Design documents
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
36. > 我们的设计文档有写好了吗? 设计的目标啥的? 测试方案也写了测试了吗? 都去看看, 没做多开几个并行做, 也要整理一下对应的 repo
37. > 我的原话和设计文档只允许你来改.
38. > 你需要每两小时监控
39. > 接下来每小时监控一次对吧?
40. > 你来判断, 记录, 这种事情应该是你来读取信息并且判断, 然后持续推进.
41. > 我要性能最好, 并且有显著优势, 隔离我觉得不需要考虑隔离目前. 重点是性能优化, 让 codex 去调研, 你来做最终判断.
42. > 要对于社区是一个易用的开源项目, 也是能发 OSDI 论文的.
43. > 按照 OSDI 论文方式去推进, 并且同时派出去 lane 检查软件工程实现情况, 整理 repo, 汇报不符合设计的内容, 要修.
44. > 设计文档和我的原话的部分只允许你来定点修改对吧, 不是重写? 这句话也要记录下来
45. > cuda graph 和常见的性能优化方案都能正常跑吗? 要想办法启动. 以及, 是不是常驻的 persistant kernel + cuda graph 更好?
46. > 我觉得是不是也要考虑包括 memory copy 的开销, 启动和调度的开销, 包括 tcp 协议栈的开销等等? 要达到 1.3×, 必须让 GPU 真正干的活少 18.8%, 也就是融合（fusion）+ 更快的 kernel, 光改启动方式不够 这个情况是不是等于性能有时来源于 gpu kernel 优化而不是 os 优化? 我们是不是要构造一下好的场景再试试? 比如 64 输入 1 输出之类的?
47. > 包括你也可以考虑 cpu offload 的场景? 你想想?
48. > 这说明当前 kernel 还是功能验证版, 性能账要先把 kernel 本身做快 我觉得应该先用一个 mega kernel 的 framework? 成熟的 mega kernel?
49. > mega 线找到了一个全对的 megakernel：Qwen DPS（DPS_ARCH=120a），320/320 token 全对，128/128 B1 是 511 tok/s（SGLang 757，约为它的 67%）。或者你也可以自己试着在这个基础上优化一下
50. > prefill only workload 目前多快? 性能有对比吗?
51. > 另外是不是 qwen 3.8 27b nvfp4 也可以试试? qwen3 0.6b nvfp4 是不是也可以试试?
52. > 低精度的 qwen 3.8 flash next 结合磁盘 offload 怎样? 32g 内存 + 32g gpu 里面跑起来? 你看看, codex 搜索一下, 肯定可以, 有现成的引擎的
53. > MoE 感知的 offload（Flash-Next 总量 360B，NVFP4 约 135 GB，专家放 NVMe、注意力和 KV 放 GPU，27B 级别的活跃集是能塞进 32G 的）。不对吧? 应该是 ngram 放在磁盘, 专家放在内存和 gpu 里面? 或者 3-2 bit 量化也行?
54. > 你看看 sglang 是怎么做的? kernel 怎么写的? 是不是尽可能把他们的代码复制一下拿出来复用?
55. > 去做啊, 自己决定, 不要问我, 记住
56. > 我们要比 sglang 快 2 倍以上
57. > 不要整天核对, 重点是优化和符合 OSDI 的抽象层次? 优化是不是应该选一个足够好的基线? 不是手写? 你也看看有没有空转浪费 token
58. > 优先跑通现有的生产代码. 减少核对和 test, 减少无意义的通信. 你给一个现在的优先级表格
59. > 我们的 os 优势是不是重点想一想, linux 因为不方便修改内核不太好做的? 我们的 baseline 是什么?
60. > 我们没用 cuda graph? 这些各种各样的优化都要有吧
61. > 怎么样能让原本普通的 os 上面跑的 kernel 最 seamless 的迁移过来, 而不是自己手写全部呢? 你得思考
62. > 继续记住检查, serve 接上 TCP 也得去作
63. > 我们现在到底是用什么 kernel serve 什么模型? 怎么又是 modelos 又是 mega 调优版? 是不是指选一个?
64. > 还有大的 moe 是不是也得做? 显存内存磁盘三级 offload 的那种
65. > 基线是 Linux 用户态最好的引擎 strate 可以跑吗
66. > 而 ModelOS 没有用户态? 你不也可以用 cpu 吗
67. > 可以用 workspace 里面的 codex 干活
68. > 磁盘能不能清理一下?
69. > 我们是不是也要把 tcp 啥的都考虑进去?
70. > offload 的呢?
71. > 我们是不是操作系统的许多优化也在网络/文件系统上面? 小模型算是一个, offload 算是一个 usecase, 能不能有多个模型并存的 usecase? 和别的 os 比起来呢?
72. > 新开本地的 codex 干活
73. > 应该要更快? expert 不应该 offload 到磁盘吧?
74. > 没问题, 就这样. 你这个要进一步优化操作系统.
75. > 你也得看看, 是不是有一些driver或者 libcuda 的问题, 我们是不是很多内存/硬盘带宽或者 latency 没有运用上, 都去看看.
76. > 别的有价值的数据? 你看看所有的? 接下来高优先级的, 能直接对论文有影响的是啥?
77. > 多模型切换 干嘛不投入?
78. > 有没有一个 codex 专门去调研, 别人有没有类似的工作或者能 motivation 我们的数字? 不仅仅是论文, issue, 项目啥的都可以看, 论文里面的评估细节也可以看
79. > 除了上述场景还有啥场景比较有用? 你想想?
80. > OSDI 的 novelty 是新的操作系统设计和抽象是吗? 其他都是附带的? 新的操作系统设计和抽象你查过了吗
81. > 我们也确实要有显著的性能收益或新洞见? 你想想? 肯定是有的. 还有啥继续优化的在做? 各个场景现在咋样了
82. > “OS necessity remains unproven” 这个怎么 prove? 要继续思考吧
83. > 我们核心大的 insight 是不是就在于很多传统操作系统和软件堆栈的的抽象是不必要的, 会带来负面影响, 与其一个爹一个不如直接拆掉找新的抽象?
84. > 是不是要改我们的 OS 设计? 你对比的话包含 tcp 堆栈和软件堆栈啥的吗? 是不是要证明不改操作系统, 只是在上面加抽象很难做? 你要这样思考?
85. > GPUReplay 已经把它用到了 GPU 栈上。这个和 OS 完全不一样吧
86. > 所以整个栈可以只运行一次，当编译器用，部署时不再需要它。这个不重要吧? 我觉得根本不是我们的重点? 我们现在为啥慢? 还有多少空间应该可以做到没做到? 是不是现在因为数字改叙事太早? 你的优化方向对吗?
87. > 我的原话和我的思考也要记录下来
88. > 而 CPU、TCP、软件栈加起来只有 1–6%。你确定? 没有啥 sglang 调度开销之类的? 对比的 baseline 是什么?  我们到底优化啥算是贡献? 仔细思考?
89. > gpu driver /libcuda 这一侧的开销呢?
90. > 我们对比的就是要完整请求对吧? 我们自己的 rust server 为啥要在 linux 底下跑来做对比? 不是专门给 modelos 设计的吗
91. > 短请求快 5× 单独不算 主要是 Python 换 Rust，除非能讲出设计上的原因???? 仔细想想? Offload 还谈不上 ModelOS 现在比 Linux 低 98% 这个为啥这么慢? 是不是你没搞好
92. > 我们实验环境 setup 和 baseline 是不是你先确定一下, 不要随便改来改去? 无意义的比较的 baseline 不要花时间? 去分析, 去把论文整理好, 然后再做?
93. > 都设计和做好之后, 完整的实验 setup 你要和我重新完整说, 所有都说. 说之前你要自己思考有没有不合适的, 改的对劲了再说
94. > 现在设计实现了啥? 代码库能不能按照开源项目和良好的工程习惯清理一下? 文档也要整理? 试验记录也要整理? 去做, 做好了在和我汇报. 自己去按计划继续做
95. > 我们现在的 os 和 serve framewprk 是怎么设计的? 仔细想想? 按照设计有啥可能会比较好?
96. > 今天的系统其实是"Linux 去掉用户态，加捕获重放，加一个 Rust 对象核心"。设计文档写的新 OS 设计大部分还没建成，所以之前测出的平手还没有检验到这个设计本身。调度器、softirq、TCP、slab、RM 和 GSP 都还在。 这些干嘛不去去掉? 应该要去掉吧? 我们的 OS 设计是什么样的? 文件和内存页面和进程的抽象是不是还留着? 其中多少归 Rust、多少归 OS 还没分开这个也不需要分开吧? 重写了也算是我们的 system,
97. > 今天的系统其实是"Linux 去掉用户态，加捕获重放，加一个 Rust 对象核心"。设计文档写的新 OS 设计大部分还没建成，所以之前测出的平手还没有检验到这个设计本身。调度器、softirq、TCP、slab、RM 和 GSP 都还在。 这些干嘛不去去掉? 应该要去掉吧? 我们的 OS 设计是什么样的? 文件和内存页面和进程的抽象是不是还留着? 其中多少归 Rust、多少归 OS 还没分开这个也不需要分开吧? 重写了也算是我们的 system 贡献?
98. > * OS 对热解码的影响： 页大小、pitch、压缩、QMD 位、时钟都试过，没有收益。
    > * Resident 模型切换： 和 Linux 打平。
    > * RAM 激活： 对 vLLM L1（45/23 ms）最好也就打平。我觉得重点是说我们的系统设计能不能先做到, 然后再去找场景? 而且这也不是一个单纯的 GPU OS, 而是 CPU 以及别的也参与推理?
99. > 我们设计的操作系统到底是啥样的? 优先推进, 先确保符合设计? 你看看?
100. > 我的原话要优先记录下来, 每一句原话都必须完整详细的回答我
101. > 模型要做什么，运行前就知道，是一张固定的步骤图 这句话不对. 不是不可变的. insight 是说模型怎么运行(训练/推理)的抽象单位和进程和页面是不一样的? 不是不可变, 是可以根据负载改, 但不是进程形态 你先把设计和去掉的部分都去做好
102. > 调度器和内存管理这些代码本身很小，问题不在大小，而在结构：每个包都走 softirq，每次等待都走调度器。RM 才是最大的外部依赖。它开机占约 2.76 秒（0.26–3.02 s），之后恢复时还要经它分配内存，但每个 token 都不经过它。啥意思?
103. > 继续保证定时监控
104. > 现在设计的部分实现的咋样了
105. > 必须确保合并成一个, 禁止多个继续开发, 优先停下所有的, 做合并
106. > 测试的代码和框架也需要合并, 确保良好的工程习惯
107. > 看看情况, 讲解这个 OS 的完整设计, 是我们 osdi想要的形态吗
108. > * Linux： 只负责把机器启动起来，然后就地裁掉。这个好像也不需要启动的时候用 linux 吧? 我们不是说直接启动 modelos 吗?
109. > GPU 程序随负载变，实际只是在捕获过的形状里选： 生成新程序做不到。审稿人会觉得这和"随负载改"有张力，需要明说边界。我觉得不要太在意捕获, 捕获的方式是帮我理解行为, 但实际上我们要做的事情最好是能自己知道如何控制底层的? 这样别人要写新的程序也行.
110. > 合并能不能几个并行加速
111. > ?
112. > 代码也要分析. 看看情况
113. > 派一些出去 review, 看到觉得合理的要修就立刻修
114. > 需要有一个 agent 每天去审核对应的性能, 碰到问题直接修
115. > osdi 是不是实验场景 setup 需要看起来更真实的数据回放? 这个你也去拍一个准备一下. 不一定只是比, 也要思考优化
116. > ??
117. > 接下来推进的计划是?
118. > 需要有至少一个 lane 在 workspace 里面跑, 持续推进. 剩下的本地跑
119. > 不需要写目标日期, 就继续往下做
120. > 一个个做, 做好自己测试, 给里面的 codex 开一个 goal 让它持续推进
121. > 做了多少了? 别的能不能进行? goal 应该是顺着清单一次性都做完吧?
122. > 能不能继续加速并行? 干嘛在等? 或者让一个直接做, 不要等?
123. > 别的还没实现的设计能不能继续做?
124. > model os 在哪里干活?
125. > 这个 workspace 模板是啥? 要不要单独变成一种模板?
126. > modelos-vfio 在 g485 上跑，但它 768 GB 的卷放在 um760 上，读写都要跨网络。而 um760 是只有 12 核、13.5 GB 内存的 K3s 服务端???
127. > 去换到本地. 去做
128. > 别的功能? 完整的故事? 我们的 OS 设计? 为啥在 kvm 里面测试需要重启 g485
129. > 我觉得不需要真网卡, 就在 kvm 里面继续做
130. > 弄懂启动过程本身，而不只是重放	排在 M6 之后 你让一个 codex 按顺序先把这些功能都实现, 然后继续考虑优化
    (Written after pasting the coordinator's two tables of design parts and unfinished features, 2026-11-06.)
131. > 给它设计一个 goal. 确保只有一个代码库
132. > 开发的功能咋样了
133. > 能并行的就让本地的 codex 去并行
134. > 用本地的 codex, 不是 workspace 里面的, 除了一个 lane 在 workspace 里面跑

     (Said in reply to the coordinator's note that the Workspace Codex account had hit a usage limit at 17:34 UTC on 2026-11-06.)
135. > 看看情况?
136. > 别的 usecase 都做了吗

     (Asked after quoting the coordinator's report that the full native Step is about 23 times slower than the control and that `perfaudit` was started early on it.)
137. > 两种路径应该都要支持

     (Said after quoting the coordinator's report that the captured path matched the control and beat stock SGLang by about 5% at B64, while the native Step was about 23 times slower and `perfaudit` was fixing it.)
138. > 先把我们设计要求的一些东西做完, 然后场景都做完
139. > 最多 3 个 lane 现在, 都在本地跑吧
140. > SHA 校验? 我们不需要任何和 sha 相关的东西吧? 禁止 agent 做这个

     (Asked after the coordinator reported that the OOM kills came from a SHA check reading the whole 100 GiB model pack into host memory.)
141. > 都要确保做一步 commit push 一步
142. > 不需要推送前检查
143. > 为啥三条线? 只允许一个 workspace, 禁止多个 worktree
144. > 你现在在做啥? 你觉得对论文来说高优先级的是啥
145. > 为啥??? 为啥不成立? 算进 tcp 的吗?

     (Asked about the coordinator's sentence "早期短请求快 5 倍的结果在冻结配置下已经不成立。第 41 条要的是显著优势，5% 撑不起论文", which the operator quoted before these words.)
146. > 这些都要去做, 现在就去

     (Said about the coordinator's list of paper priorities, which the operator pasted above these words: (1) a headline result with a significant advantage, first the many-model scene with mostly idle models against vLLM sleep levels 1 and 2, an SGLang fresh process and CRIU restore; (2) the native Step within 10% of the captured path; (3) the comparison showing that adding these abstractions on top of an unchanged OS is hard (quote 84); (4) complete requests under load and short requests (Q1: open loop, SLO goodput, replayed traces); (5) offload (Q4), training beside serving (C1), and items 6, 9 and 11. The pasted list also repeated the coordinator's claim that the early 5x short-request result no longer holds, which quote 145 questioned.)
147. > 在本地跑 codex 是吧?
148. > 不是同一时段交替测试也没问题啊, 不需要重新测试.

     (Said about the coordinator's line "但这两组不是同一时段交替测的，按计划规则还不能算正式结果", which the operator quoted before these words; it was about the short-request comparison.)
149. > 进度? 计划?
150. > SmolLM2-135M???? 干嘛不是 qwen 3.8 flash? 能不能不要找莫名其妙的模型
151. > qwen 3.8 27b 也可以
152. > qwen 3.6 35b a3b
153. > 本地等这波跑完最多 3 个 lane
154. > 解释一下?

     (Asked about the coordinator's hourly line on the Flash graph timeout, the cached QMD experiment and the head-gradient export.)
155. > 全部的内容都和我讲解. 另外, 如果只是我教你讲解的不需要记录,
156. > Relax for baselines

     (The operator's answer, by button, to the coordinator's question "Keep exact gates for ModelOS only and relax them for baselines?". It followed the operator's questions "原版 SGLang 为啥B1/B16 没有?" and "failed the exact gate 是什么? 我们需要这个吗?".)
157. > 都不需要这么严格, 原版怎样我们也怎样, 都不要太严格. 禁止增加不必要的额外的 gate/check/阻止, 严格禁止

     (Said after pasting the coordinator's explanation that ModelOS needs exact gates and baselines do not.)
158. > 记住
159. > 短请求对比 sglang, flash 对比啥? llama.cpp 和 strate?
160. > 你要去全部看看是不是有存在混乱的地方, 包括是不是多个 worktree 和多个构建. 去清理

     (Said after quoting the coordinator's status line about /workspaces running out of space.)
161. > 每次每小时推进都得解释完整的故事和当前的整个 research 的进展情况, 碰到的问题
162. > 代码能不能考虑一下如何设计一个比较好的工程形态? 包括项目也需要比较好的工程? 如何让添加模型bian容易, 性能优化也容易做? 词表上限 这种是不是莫名其妙的检查和 adhoc 的 check 是不是都要去检查一下删掉, 并且明令禁止出现一些软件工程的糟糕行为
163. > 我觉得现在重点是 usecase 和功能和性能, 不需要过多的扫描参数来做不同配置. 记住. 优先做收益最高的我们需要的 usecase 和性能
164. > perfaudit： 最佳参数 SGLang 开环 → ModelOS 的开环、SLO、trace → 2048/128 → 继续压原生；统一计时路径 这个应该去改进现有的性能, 或者跑还没跑过的 usecase, 不要扫描参数1, 每一个case 有 5-10 个数字就够了

     (The text up to "统一计时路径" quotes the coordinator's plan for the `perfaudit` lane.)
165. > 不要做这个事情, 跑了就跑了, 我意思是接下来不需继续跑

     (About the coordinator's line "I'm rewriting perfaudit's task to match and cutting sample counts to 5–10 numbers per case.")
166. > 现在跑了的数据不能压缩
167. > 这个应该去改进现有的性能, 或者跑还没跑过的 usecase, 不要扫描参数1, 每一个新的 case 有 5-10 个数字就够了
168. > 最快速度推进功能和 usecase, 以及已有的性能糟糕的要做优化.
169. > 得去分析算法并且看看能不能用上更好的算法, 包括 pagefault 等机制其实也都可以用上啊

     (About the coordinator's line "解码约 1.3 tok/s(由完成时间减首 token 算出),差 Strata 两百多倍。")
170. > 你这个设计肯定不对, 我们肯定是要有分层并且允许不同的调度 policy? strate 怎么设计的? 我们能怎样设计?

     (About the coordinator's Flash rows: Experts in RAM 537.4 s first token, 1069.3 s complete, 0.24 tok/s, correct text; Experts on GPU 169.2 s, 267.2 s, 1.3 tok/s, output only "!", void.)
171. > 你思考一下, 怎样设计最好最通用? 先有一个通用框架在考虑别的是不是最好? 性能也要最好的? 不要过于 adhoc, 每个模型的适配代码也应该尽可能少?
172. > 性能肯定要比 strate 好, 看看怎么做
173. > 按照你说的这样做.

     (Quoting the coordinator's five-part framework, per-model adaptation, order and ways to beat Strata, now in `docs/design.md`, "Memory tiers and scheduling policies: one framework".)

     > 有一些比如 pagefault 之类的或者别的硬件机制可以利用上的话可以考虑用上
174. > 不是, 你要直接去先实现对应的算法, 再考虑怎么做
     > 不是在现在的基础上缓慢提升.

     (About the coordinator's line that Flash at 2.54 s per token was waiting on queued batch-copy and 19.56 GiB validation.)
175. > 几百倍肯定是架构问题, 架构问题你自己想想, 是不是应该改架构而不是细节优化?
176. > 场景只有这些? 冷启动优化啥的也没?

     (About the coordinator's list of scenes and baselines in the hourly report.)
177. > 你自己启动一个 subagent 去调研一下, inference framework auto agent optimization github, 有没有啥适合 agent 写代码 optimize 的 inference framework, vllm/sglang 的 framework 抽象分别是什么样的, strate 抽象是什么样的? 我们要做好一个性能最优的设计应该怎么设计? 仔细思考, 然后改进设计? 也要和我仔细说一下设计?
178. > 这些也需要让你的 sub agent 每 6 小时审核一次, 每次审核 agent 应该从固定的提示词和一些 high level 的, 和当前项目进展无关的角度出发, 看看有没有一些类似的绕弯路的事情, 让它自己去探索和发现

     (About the coordinator's line that plan section 4 had long stated Flash fed prompts one token at a time, with no chunked prefill, MTP or batching across requests, while lanes kept tuning the old path.)
179. > 建这张表

     (Answering the coordinator's question whether to build one table of the best number each capability has ever reached, compared with its current value every hour.)
180. > 不需要每次更改重新跑所有回归实验
181. > 你现在自己接手处理这几个事情, 确保只有一个系统, 我要的几个性能都更好, 代码也足够清晰
182. > 我们还没做 strate 的算法? 要超越 strate 的性能应该怎么做? 太过于弱小的 baseline 是不是没有做的必要? 我们是不是设计的时候就得考虑好架构?
183. > perfaudit: 128 请求开环(上表)、空闲首 token; 这是啥? 怎么还在搞这个?
184. > 别的功能是不是优先做? 不重要的不高
185. > GPU 故障恢复(功能 6) 这个先不用吧? 冷启动加速和别的 usecase 是不是先安排? 多租户隔离要不要也考虑?
186. > 按模型的内存预算,设计里的显存预算本来就要做,这样一个模型不会挤占另一个的资源,论文里写到这一步就够。要做

     (Quoting the coordinator's answer on tenant isolation, and accepting it.)
187. > 不是, 曲线不必要吧? 重要的是性能?

     (About the 8-step training loss curve compared with PyTorch.)
188. > 故事怎样符合 osdi 又能听起来足够有趣和吸引人? 能 osdi best paper? 记住这句话, 这是标准
189. > 我觉得这是 insight, 核心的 story 还得是我们的关于拆掉抽象这个是吧?

     (About the coordinator's proposal that a model tells the OS its future accesses.)
190. > 我们是不是明确和你说过故事不允许任何 ai 未经我同意改动? 现在的故事有被改吗
191. > 需要明确记录这个规则, 训练范围这个没关系, 具体的系统设计细节没关系,
192. > 这个真的对吗, 还是我们需要调整措辞? 应该是不需要用户态, 是内核态, 可以根据计算图定义, 因此内核可以感知? 现在是不是太绝对了

     (About the coordinator's proposed insight that a model tells the OS its future.)
193. > 你仔细想想, 可以吗? 然后完整写一个, 也更新进去
194. > 权重这种数据是不可信的, 但模型坏了不会影响内核, 因为这是数据, 只会影响输出质量对吧?
195. > 去更新

     (Consent to place the rewritten story in the design and the paper outline.)
196. > 继续
197. > 你可以有一个自己的 claude subagent 配额
198. > 你可以加一个 subagent claude

     (Given while the three Codex lanes were stopped by their account usage limit until 2026-11-15.)
199. > 可以加一个 workspace 里面的 omp lane
200. > 集群 codex 没了可以先用 omp, 你也有一个 omp 的名额?
201. > 我们有没有先忠实的实现 strate 的算法?
202. > 之后 claude 一个 lane omp 一个 lane, 在 workspace 里面跑
203. > 就按这个, qwen 小模型先不用做了
204. > 以后记住不要自己写. 任何情况不要自己写.
205. > 都是现在就删掉. 为啥删掉的后果： 这些模块就加载不了??? 为啥???
206. > 为啥要等我决定???
207. > 我顺便问一句, 内核版本只有一个吧? 也只有一个 worktree? 删掉所有别的内核版本. 任何时候只允许一个镜像和一个底座. 所有原始数据不允许删掉, 不允许建立任何新的 worktree. 明确记录.
208. > 一个 workspace 里面只能一个我顺便问一句, 内核版本只有一个吧? 也只有一个 worktree? 删掉所有别的内核版本. 任何时候只允许一个镜像和一个底座. 所有原始数据不允许删掉, 不允许建立任何新的 worktree. 明确记录. 这个规则要记录在好几个地方, 最高优先级. 包括本地的 server manager, 也要记录, 所有实验的 workspace 里面明确都是这样
209. > 必须去做. (said of the remaining old Image assets that code and tests still name: move those references to the one image and base, then delete the assets)
210. > 清理这个你自己来, omp 负责 review, 清理好继续干活
211. > 你自己也看看, 是不是可以接入别的模型, 包括 qwen 3.8 27b, 包括 qwen 3.6 35b 之类的, 可以 fp8.
212. > 等做完清理之后.
213. > 27b? (asked after Qwen3.6-35B-A3B FP8 was downloaded first)
214. > 是不是 cpu 也可以用上来计算? 如何配置优化方案和 policy, 有没有做策略和机制分离?
215. > 用 omp??? 不要 claude subagent (said after the coordinator stopped the omp lane until glm-5.3 returns and used a Claude subagent for the new-model estimate)
216. > 用 omp??? 不要 claude subagent 对吧
217. > 6 小时审核 可以是 claude. 开发让 omp 做
218. > 每一个 workspace 一个 omp 在里面跑, 持续推进. local large
219. > 通知一下, audit 的提示词不允许改变吧? 只是不要启动 usbagent
220. > 这个能不能通知大家都放进 workspace 里面执行? 你看看? (said in the eBPFOS session about the six-hourly audits, relayed to every project)
221. > 仔细讲解, 我们现在什么场景更快? 为啥快? 理论上还有啥场景能快?
222. > 冷启动之前测试过数据 (said after the coordinator wrote that the cold start comparison with a fresh SGLang process was not yet in one table)
223. > 变成一个英文的消息 (also "翻译成英文"; said of the operator's own Chinese summary: ModelOS in one paragraph, the five results, deployment as a GPU passed through to a KVM guest, "相当于 bare metal 的推理/训练引擎", short requests, activation and switching, VRAM, and serverless-style many-model hosting)
224. > 你觉得这个故事咋样, novelty 角度? (asked of the English summary of quote 223)
225. > (quoting the coordinator's proposal) A. 合成一个只有 OS 能做到的大结果：多模型 GPU 主机（serverless 式）。 把第一、二、五项合成一个场景：用真实流量轨迹（例如 Azure 的推理轨迹），在同样的 SLO 下比较每块 GPU 能托管多少个模型。 我们手里有 37 ms 唤醒、0.28 s 激活、3.4 s 启动、一份统一的显存预算、按图放置；对手是 vLLM sleep、CRIU，以及 ServerlessLLM 式的快速加载。 用户态引擎要同时拿到这几样很难，因为要统一管整机、管启动、跨模型统一预算。如果能做出"同 SLO 下每块 GPU 托管的模型数多 N 倍"，这就是标题级结果。**这个去做.** 补齐"为什么是 OS"的对照： 短请求对 TensorRT-LLM 的 C++ 服务； 冷启动对"预物化加快照"； 第一项的 Linux 一侧在 36 GiB 和 40 GiB 客户机里各跑一次，看 Linux 要多少内存才能追平我们在 32 GiB 下的结果。 这几项都已排在 omp lane 的队列里。 把多模型主机做成真实轨迹上的一个实验，就是上面的 A。 Flash 单模型至少追平 Strata，避免审稿人用"连单模型都比 Strata 慢"来否定整个系统。**任何单模型都必须接近或者超过 strate / vllm / sglang 的水平, 我说我们目前测试的这几个 qwen 的模型.**
226. > 文件系统, process, userspace 都拆掉了?
227. > 看看 codex 有没有 reset 了. (said after the eleventh audit reported the drop in output since development moved to omp)
228. > 账号是啥 (asked of the two Codex logins, local and Workspace)
229. > 我们三个 codex 账号吧? 集群里面有两个
230. > (quoting the coordinator's four steps: back up yusen356 into backups/, replace the shared file by an atomic rename with mode 0600, send a one-sentence test and read only the email and plan, record a configuration decision in spark-manage) 对. 你看看等他恢复了, 通知三个实验, 每一个 workspace 里面都可以加一个 codex lane 一直干, 用 gpt 6.1 sol
231. > (quoting the coordinator: the /workspaces replica on g485 holds 809 GB against 610 GB used, with two removed but unpurged snapshots of 272 GB and 245 GB; a purge needs temporary space, so it waits) 把必须想办法清理
232. > 现在对论文来说收益最大的是什么? benchmark framework 能不能也去整理一下, 不要一堆零散脚本, 这样复现也方便? 按照 artifact review 和高质量开源项目的标准来做
233. > (quoting the coordinator's report that "the headline needs you to decide again" and "until you decide, no further headline experiments run") 什么叫做不再做任何标题实验???????? 明确记录, 不要我定? 我们之前是不是说故事冻结? 这也不是标题实验啊? 只是这是比较好的实验而已? 这也不是标题实验啊? 只是这是比较可行的的实验方向而已?
234. > 下一步做啥实验可能收益最高? 全部分析? 完整讨论? 还有啥性能不太行的
235. > 我们的代码架构如何做到轻松更换 policy, 比如说在哪里计算, 数据怎么搬? 图是我们的抽象吗? 是最好的抽象吗? 现在代码整理好,可以一键复现了吗? 是不是先跑重要的数据, 用标准的跑法跑,而不是随便参数扫描浪费时间? 为啥不是严格按照 strate 的来?
236. > (quoting the coordinator's result 3 rate sweep: 32 to 224 req/s, three 20 s traces per rate, the worst of three; at 192 req/s mixed 1.0 and 128/128 0.993; the three-way rerun takes about 3 h) 这种是标准的 OSDI benchmark 吗?不是的话我觉得不要做. 现在先把正常的优化做掉, 不要做太多不必要的实验.
237. > (quoting the coordinator's hourly report: "omp 在指令之后仍然发起了实验") omp 在指令之后仍然发起了实验 下次这样新开 session
238. > 不对, 要不要还是给 omp 发消息? 你看看怎么给 omp 发消息, 发消息的方案记录在 server manager
239. > 不要直接停掉他
240. > 能不能再派一个长期的 codex lane? 也就是两个 codex 一个 omp?
241. > 你觉得需要这么多人手和分工吗
242. > 干嘛定乱七八糟的规则? 干嘛需要这么大的镜像?
243. > (said in the eBPFOS session on 2026-11-13 and relayed to ModelOS by that session; the six rules it wrote are spark-manage `784fa638`, `services/coder/workspace-secret-bindings/workspace-rules.md`, "Batch, then confirm once") 是不是过于慢了? 应该都弄好再? / 还有没类似的问题 / 这些记住 / woekspace 里面是不是也要记录, 这里面的看得到? 通知其他两个实验, 类似的也是一样
244. > (said in the kprog session on 2026-11-13 around 02:45 UTC, for every experiment's coordinator, and relayed by that session; written in spark-manage `dad61aae`, workspace-rules.md) 可以两个 codex lane. 尽可能不需要向你申请和协调, 你要给他们准备好 todo. 通知所有的实验管理者和写在 server manager, 不应该是申请协调, 而是你作为 advisor, 去 steer 和管理他们, 给他们设置目标和 todo? 这是不是更好? 多个的话让他们自己想办法协商
245. > (said in the kprog session on 2026-11-12, relayed with 244) 以后记住, 如果omp 两三次没有按照你说的, 你有权停掉他
246. > (answering the coordinator: yunwei356 runs out around 16:00 UTC, yusen356 is free after 06:39 UTC, switching needs the operator's word) 到时候自动换账号.
247. > (after the coordinator's report on the fifteenth audit: the CPU share reversed against Strata, a 270 ms compute floor, no ModelOS 8B number) 高优的让 codex 来
248. > (said in the eBPFOS session around 05:40 UTC on 2026-11-13 about the automatic account switcher, relayed by that session) 明确记录, 以后都是手工换, 不要这样. 我允许你手工换再换.
249. > 是不是 flash 这个要多去分析一下代码和架构差异?
250. > (quoting the coordinator's hourly report) 建议 755G 扩到 1000G，g485 根盘还剩 460G。
251. > 能不能派一些比较大的任务
252. > 确保至少一天的任务, 你去看看, 让它自由开发并且和 codex 讨论
253. > 3个 research 都是这样的
254. > (said in the kprog session around 23:05 UTC on 2026-11-13, after a suspended kprog duty left lanes dead; recorded in spark-manage `docs/configuration-decisions/2026-11-13-kprog-lane-keeper.md`) 检查所有的实验, 必须都要有这样的东西
255. > flash 这个你要加上磁盘 offload 和前缀缓存, 按照标准的办法测试 agent 轨迹吧? 而不是只是 sharegpt?
256. > flash 这个你要加上磁盘 offload 和前缀缓存, 按照标准的办法测试 agent 轨迹吧? 而不是只是 sharegpt? 你看看怎么测试 agent轨迹?
257. > 云端 codex 换成本地的 codex
258. > 可增加一个 codex lane
259. > 你现在最高收益的是啥? 是不是在绕圈这几天?
260. > 我们的设计合理吗? 现在的设计实现是什么样的, 一致吗
261. > 我们是不是把这个架构做好更好? 不然优化太慢了. 这周看起来没进展
262. > 这个架构合理吗? sglang/strate 什么架构? 能不能支持复杂的模型和复杂的 policy? 我们的 policy 和传统 os 的 policy 比起来哪个复杂哪个简单? 这是不是 argument? 有没有一些机制我们能用上但是传统 os 用不上? 包括 pagefault 等?
263. > 停下所有的 lane
264. > 我们的 policy 和传统 OS 上面的 llm server 的 policy
265. > (quoting the coordinator: "传统 OS 有控制权，但不了解负载的语义，所以它的 policy 是盲的。/ 用户态引擎了解语义，但拿不到控制权：管不了物理内存、拷贝引擎和 GPU 页表，提交 kernel 还要经过驱动。/ ModelOS 两者都有，所以 policy 既能更丰富，也能更精确。") 这个也要写 design 和论文 story 进去. (quoting the coordinator's mechanism table: GPU 可重放页错误, GPU 访问计数器, 设备信号量, runlist 优先级、计算抢占 / 延迟敏感的模型优先于批处理, GPU 大页 / 权重的 TLB 未命中更少, 整块显存映射到 BAR，NVMe 点对点直传 / 不经过驱动栈, CPU 在内存地址上等待（UMWAIT/MWAIT）/ 替代中断和忙等) 这些都要支持. 这样, 你去吧这些架构都落地, 我们说的这些也都用上, 所有 lane 转去落地, 确保只有一个 代码. 按照良好的开源项目的形态去做. 速度先不测试. 旧的不合理的删掉, 确保完整符合设计先. 我们是 rust 写的吗? 多少行了?
266. > 你觉得这个工业上用起来容易吗?
267. > (pasting the coordinator's answer to quote 264 on our policies against LLM servers on Linux) 写进论文, 几乎是原话的写进去, 包括 story.md. 也要附带我的问题
268. > 运行时核心是 Rust 尽可能 rust.
269. > 如果是 linux 的原始代码比如说 driver 带过来的可以不改是吧? 但是不必要的抽象可拆掉
270. > (said in the kprog session around 09:30 UTC on 2026-11-14, about kprog's perf, verified and formal lanes, relayed by that session) perf、verified、formal 需要3 个吗 / 不要互相等等 / 看看其他的几个 research 有没有类似的问题
271. > (said in the kprog session around 09:45 UTC on 2026-11-14, relayed by that session) 明确记录, 以后建议每个 lane 负责一部分代码. 所有 research 都生效
272. > (said in the kprog session around 10:10 UTC on 2026-11-14, relayed by that session) 我觉得要不要合并一下? 另外代码库的组织结构要不要整理?
273. > 我们现在离投稿还差啥? 实验和系统? 最高价值的是?
274. > 我们是不是重点也需要考虑各种不同的 policy, 别的很难实现的 policy?
275. > 先把设计实现做好.
276. > 做好之后, 我们只需要 10 个以内的 kill 数字, 但是誓言要规范. (voice input; read as "killer 数字" and "实验要规范")
277. > 我之前和你说的都遵守了吗
278. > 你觉得这个工业上用起来容易吗? (same words as 266)
279. > 解释? (after the coordinator answered 277 and 278 in English)
280. > (quoting the coordinator: "要独占机器。 一台机器和一块 GPU 只给它用：VFIO 直通，跑在 ring 0，旁边不能再放别的服务。") 不是可以虚拟机?
281. > 代码文件夹组织和低耦合也要做
282. > 代码文件夹组织和低耦合也要做, 减少无意义的代码混乱或者模块重复, 确保设计良好合理
283. > (said in the eBPFOS session on 2026-11-14 about yunwei37/academic-writing-skills, relayed by that session) 作为参考但是不需要强制执行 / 你也可以看看这个 skills 是不是有价值, 可以不需要严格遵守, 你看看先修掉不符合我们说的规则的, 也让其他两个 审核一下, 改改, 然后也通知大家把它丢进 workspace 里. 我说的一写本地或者 workspace 里面反复强调的规则也需要合并到 skills 里面去
284. > (said in the kprog session on 2026-11-14, relayed by that session) 我没说的不能收紧, 可以放宽 / 还有没有过于严格的自我限制? 去看看, 所有实验也得看看
285. > 代码和功能咋样了? 要不要清理? review 了设计混乱程度和 match 吗
286. > 我们是不是有定时跑的任务? 也要审查软件架构和代码质量? 开始优化之前必须确保架构正确, 代码干净, 清理掉不用的
287. > (said in the kprog session on 2026-11-14 about an agent relaxing his rules, relayed by that session; applies to every Workspace) 这些是我的原话. 这些不能还款 (voice input; read as "这些不能放宽")
288. > (same session and day, relayed) 不新建 worktree 结果一出来就提交, 有更改就提交 git, 但不能改论文 不许 revert 提交 都是我的原话. 我没说的不能收紧, 可以放宽 这个你自己斟酌一下, 可以按照我的意思来, 但是有可能你检查不完全导致出错, 自己判断, 要不还是不要放宽, 除非 blovk 了. 这些是要记录在 workspace 里面, 全部适用的
289. > (same session and day, relayed) 确保没有做错, 并且每一个原话都记录下来
290. > (same session, about 20:58 UTC on 2026-11-14, relayed) 不新建 worktree, 不能 clone, 不能有多个编译产物
291. > 大模型的话会不会也有改进的情况?
292. > (quoting the coordinator: "07:25 以后的 293 个提交里，83 个改了 `model.c`、`engine.c`、`native-owner.c` 或 `prefill.c`；运行时的 C 从 2.27 万行涨到 2.46 万行。处理：这几个循环周围不再加新的 C 绑定和 C 测试夹具，新绑定写在 Rust 一侧，C 里只留调用；把主循环迁进 `os/engine` 定为 B 的第一件事，从 prompt 那一段开始。") 你去直接停下来所有的. 把 c 直接删除到 tmp 里面. 要求他们直接开始写新的, 不需要确保编译过. 把 c 直接删除到 tmp 里面, 仅仅作为参考. 从项目里面移动出去
293. > 所有不符合设计的, 要拆掉的东西也立刻删掉, 不需要注意是不是编译过
294. > (quoting the coordinator: "不符合设计、本来就要拆的，立刻删掉") 符合设计、本来就要拆的，立刻删掉 你来删除了吗 / 你来删除
295. > 页表 是什么
296. > 干嘛需要页表?
297. > (said in the kprog session around 00:05 UTC on 2026-11-15, for every project's coordinator, relayed by that session) 禁止问我
298. > (same session, right after) 所有都不能问我
299. > (quoting the coordinator: "以前说的那个快照（删掉约能腾 110G）就保持不删") 删掉
300. > (said in the kprog session around 00:06 UTC on 2026-11-15, for everyone, relayed by that session) 你原话里要你同意的东西（benchmark 设置、论文、故事、设计）保持原样是吧? 确认一下. / 强调一下, 通知其他人
301. > 每个 workspace 一个 omp 一个 codex?
302. > (said around 00:45 UTC on 2026-11-15, relayed by the kprog session for the eBPFOS coordinator) 是切换到集群里面 workspace 里面跑的 codex 吧
303. > (same, relayed; the same words as 301, which the other two projects applied as one omp lane and one cluster Codex lane per Workspace) 每个 workspace 一个 omp 一个 codex?
304. > (relayed by the kprog session on 2026-11-15) 旧的会误导的不要关闭, 要拆掉丢掉. 你看看有啥不符合设计的都要删掉. 免得误导.
305. > (relayed by the kprog session on 2026-11-15) 不需要编译通过, 先清理不干净的东西
306. > (about the old documents the coordinator was deleting) 文档移动到 docs/tmp
307. > 对于什么场景有用现在? 对于大的模型on b300 呢
308. > (quoting the coordinator's answer to 307: "一块 288 GB 的卡上放很多中等模型，靠统一的显存预算、快速停放和激活。这正是论文主结果'一块 GPU 能放几个模型'的场景，在大显存上能放的模型更多。/ 长上下文和 agent 负载下，KV 才是瓶颈。KV 在显存、主机内存、NVMe 之间分层搬移，OS 管放置和拷贝引擎，作用比在小卡上更大。/ 几百 GB 权重的冷启动和激活：加载时间占比更高，OS 直接按布局放内存，再加上 NVMe 到 GPU 的直传，好处随模型变大而变大。") 几个场景也得记录一下.
309. > (about 06:00 UTC on 2026-11-15, after the coordinator's session restarted) ?
310. > 代吗文档都需要按照高价值开源项目整理 (voice input; read as "代码文档")
311. > ???? (2026-11-15 13:50 UTC; the last hourly report was at 08:50 UTC. The coordinator's laptop ran out of battery: unclean restart at 09:33 UTC, critical-battery sleep at 11:42 UTC, awake again at 13:49 UTC, so no hourly check ran in between)
312. > 我们所有的定时任务都在线吗, 包括本地的 claude 监督?
313. > 通知3个实验去查查自己的定时非法 (voice input; read as "定时任务": the three experiments, ModelOS, kprog and eBPFOS, each check their own scheduled tasks)
314. > 对照我的原话, 看看我的设计, 讲解现在的设计
315. > 也通知所有人, 每 6h 巡检也必须检查有没有和我的原话不符合的. (about 14:35 UTC, said in the kprog session and relayed by its coordinator)
316. > 和设计一致吗 (about 22:50 UTC, after the hourly report of the first exact native 0.6B request on the GPU)
317. > syscall 一律返回“不支持??? 为啥有 syscall? (about 23:20 UTC, about the 21 UTC audit finding that os/platform/support.rs answers syscall with ENOSYS)
318. > (quoting two lines of the coordinator's 23:20 report: "第 25 条是问句，被写成了规定；现在改为引用第 58 条“优先跑通现有的生产代码”" and "“不许建分支、不许 stash”挂在第 207、208、290 条下面，但这几条原话都没提到；现在改标为“我为共用工作树定的规则”") ?
319. > c不许分支、不许 stash 我说的 (about 23:30 UTC; the leading c is a typo. It corrects the coordinator's 23:20 report, which had relabelled this rule as the coordinator's own. His earlier words, said in the kprog session on 2026-11-09: "以后禁止切换branch 和开不同的 tree")
320. > 以后必须查证之后再改. (about 23:40 UTC, after quote 319)
321. > c不许分支、不许 stash, 不许 revert 我说的 (about 00:00 UTC on 2026-11-16, after the 23:55 hourly report of the revert `df8e6cfc`; the leading c is a typo)
322. > cpu 什么模型啊 (about 01:55 UTC on 2026-11-16, after the hourly report on the cpu lane)
323. > 是不是一个 codex 一个 omp (about 02:00 UTC on 2026-11-16; the third time, after 301 and 303, while ModelOS ran one omp and two Codex lanes, `codex` and `cpu`)
324. > cold start? (about 13:55 UTC on 2026-11-16, after the 13:50 hourly report)
325. > (quoting the coordinator's answer to 324) "0.6B 约 47 秒，8B 约 59 秒，比论文里旧 C 系统的 7 秒慢了约 7 倍" >>> 为啥? (quoting) "模型盘现在放在 /workspaces（Longhorn 卷），主机直接读约 683 MB/s；旧 C 系统那次用的是本地 NVMe 上的计时盘" 这个肯定不对啊.  我们所有模型都必须是本地 nvme? ofload 也是 nvme offload 包括前缀缓存? (quoting) "QEMU 启动时间里，包含预先分配 32 GiB 虚拟机内存（4 个线程）" ???? 我们现在还有线程的概念吗
326. > 所有我们之前讨论的数字都是啥? (about 14:10 UTC, right after 325)
327. > (quoting the coordinator's answer to 325) "它与 /workspaces 的 Longhorn 卷位于同一块物理盘，两条路径实测速度相近（683 与 625 MB/s）" ????? 肯定不对. 你仔细看看 带宽应该是 pcie5 x 4 的速度? 我们应该能打满? 你看看理论上来说加载只需要多少时间? 我们应该能基本上接近理论上线. 包括 kvcahe prefix cache 也是 (about 14:26 UTC on 2026-11-16; "理论上线" read as "理论上限")
328. > 我们现在的速度哪里差? (about 14:59 UTC on 2026-11-16, after the 14:46 hourly report)
329. > 所有 lane 停掉, 该删的你去删掉, 然后重新派 (about 23:25 UTC on 2026-11-16, after the 22:56 verification of the 21 UTC audit)
330. > 我们和之前测试出来的数据比较? (about 23:28 UTC on 2026-11-16, while the coordinator carried out 329)
331. > 代码符合设计吗 (right after 330)
332. > 能不能更多看 27b nvfp4 和 flash? 小模型不太重要吧? 我们的设计师什么? 符合设计吗 (about 23:42 UTC on 2026-11-16, after the 23:40 hourly report; "设计师" read as "设计是")
333. > 能不能你来? 为啥做了这么久这些东西还是没搞好? / 停下别的 lane. (about 23:49 UTC on 2026-11-16, after the answer to 332)
334. > 你看看这几天的进展是什么 (about 23:50 UTC on 2026-11-16, while the coordinator carried out 333)
335. > 你来继续确保功能完整符合设计 (about 00:09 UTC on 2026-11-17, set as the session goal)
336. > 你让 codex / omp 也看看在里面能不能干啥. 给他们持续性几天的大任务, 免得你用完了停下来了. 让 omp 统筹 codex 或者自己做. 恢复omp集群定时任务 (about 10:30 UTC on 2026-11-17, sent twice while the coordinator worked on several Requests in one Flash window; the second message added the last sentence)
337. > 你来指挥 codex 干活? 另外现在最高优先级的是什么? (about 06:45 UTC on 2026-11-18, while the coordinator found that every Qwen3 Image was refused at the directory phase since cfc32f20)
338. > 解释一下这5 天完整的进展, 你干嘛 (about 06:55 UTC on 2026-11-18, while the coordinator checked the SYSMEMBAR boots r142 to r144)
339. > 代码多少? (about 07:10 UTC on 2026-11-18, while the coordinator added an ids check to the Flash walk)
340. > 你这三天在干啥 (about 14:15 UTC on 2026-11-18, while the coordinator checked Flash decode throughput after G8)
341. > 你让 omp 继续优化? 你来监督 (about 14:25 UTC on 2026-11-18, while the coordinator waited on the omp lane's uncommitted body.rs to boot co29)
342. > 你让 omp 继续优化? 你来每半小时监督 (about 14:26 UTC on 2026-11-18, right after quote 341, sent again with the half hour added)
343. > 停掉 性能, 确保功能和代码合理 (about 14:35 UTC on 2026-11-18, after the coordinator's list of the 12 UTC review's verified findings, which the operator pasted above these words)
344. > 我们论文里面的 usecase 和数字是什么 (about 14:55 UTC on 2026-11-18)
345. > 怎样标准的测试方案? 功能弄好, 数字都得有, 再继续考虑优化. (about 15:00 UTC on 2026-11-18, after the coordinator listed the paper's seven use cases and their numbers)
346. > 可以 recover 代码, 从 git 里面 (about 01:25 UTC on 2026-11-19, sent twice, the first time ending at "可以 recover 代码"; after quoting the coordinator's report that `ca28cb4a` and `6acae745` deleted Flash's composition path against quote 137, and that it would return from Git history only when wired as Flash's second producer)
347. > 解释一下完整的故事和之前的最好的数据? 不需要区分版本 (about 09:23 UTC on 2026-11-19, after the coordinator's supervision report on the first matching native 27B token)
348. > 你在干嘛????? 功能呢? 有用 codex 干吗 (about 15:48 UTC on 2026-11-19, after the coordinator's 15:43 supervision report)
349. > 输出对照这个能不能不要在继续搞了??? 我们主要的精力应该花在哪里? 是不是每隔  8小时需要思考一下我们的方向和 todo 和精力??? (about 02:31 UTC on 2026-11-20, after the coordinator's 02:14 report of the Flash-against-Strata output comparison and Codex's 27B divergence work)
350. > 我之前重点和你一直要求的东西咋样了 (about 02:32 UTC on 2026-11-20, right after quote 349)
351. > CORE 等待中? 禁止有 lane 在等待. (about 08:50 UTC on 2026-11-20, said in the eBPFOS session on a report listing a lane as waiting; given for every workflow by quote 352)
352. > 明确记住,所有的工作流都禁止有 lane 等等 (right after quote 351, same session)
353. > 如果在等的就关掉 lane是不是 (about 09:10 UTC on 2026-11-20, same session; the coordinator there answered yes)
354. > 现在完整的故事和进展和数字? (about 09:28 UTC on 2026-11-20)
355. > 我们现在主要跑啥模式? 是不是 flash 和 27b 都是 nvfp4 (about 09:29 UTC on 2026-11-20; sent twice, the first cut off after "27b")
356. > 哪些不应该继续测试了? 那些事关键场景? 和硬件上限比起来? (about 09:31 UTC on 2026-11-20)
357. > speculative decode 之类的一些做法都用上了吗 (about 09:34 UTC on 2026-11-20)
358. > 重点是 flash 和 27b (about 09:35 UTC on 2026-11-20, while quote 357 was being answered)
359. > 激活：理论下限在几十毫秒，现在 0.6B 从 RAM 激活要 0.6 s，8B 从磁盘激活 3.4 s，离上限还远。多模型场景的胜负就看这里，所以号 1 的冷激活修好后，这是第一个优化对象。这个也要让 codex 继续做. Flash 离对手最远。 它的硬件下限我已经让 omp 按 Image 里的 expert 分布（多少在 RAM、多少在 VRAM）、每层 512 选 10、48 层来计算，写到第 6 行旁边。这件事不依赖正在跑的作业，omp 可以边等 boot 边做。这个也是 (about 09:36 UTC on 2026-11-20; the operator quoted the coordinator's answer to 356 and added "这个也要让 codex 继续做" and "这个也是")
360. > 这个你去通知 model os, 不需要你做 (about 10:40 UTC on 2026-11-20, said in another session while forwarding that session's overhead-ladder plan for Antonio's end-to-end example; the plan is that session's text, kept in `docs/osdi/overhead-ladder.md`)
361. > 叫这些家伙开新的会话 (about 09:05 UTC on 2026-11-21, said in the kprog session about lanes whose sessions hold images while the gateway's `local-large` reads text only; ModelOS's omp lane had moved to a fresh session at 08:45, its old session kept)
362. > 所有的 codex, 包括本地的都不能用了? 不行的话你自己来做, omp 辅助 (about 09:15 UTC on 2026-11-21, said in the eBPFOS session while both cluster Codex logins were at their limit)
363. > 通知大家都用本地的 codex (right after quote 362, same session, for every experiment; ModelOS's Codex lane already runs on the local Windows Codex and stays there until the cluster login returns at 18:17 UTC)
364. > 我们现在的进展? (about 15:22 UTC on 2026-11-21)
365. > 我们现在的进展? 说说完整的故事和数据 (right after quote 364)
366. > 按 quote 343/345：先把功能做对，再把十个数字测齐，最后才谈优化??? 那么你在干嘛????? 你来做??? 现在啥情况??? 你这几天分别都是在干嘛? 浪费时间? (about 15:20 UTC on 2026-11-21; the first sentence quotes the coordinator's report; taken as: the coordinator does the work itself, as with quote 333)
367. > 是生产场景吗? 还是自己做的垃圾 bench? 0.6B 4.16 s 是硬件上介吗? (about 15:21 UTC on 2026-11-21, on the coordinator's number table)
368. > 是不是有些问题是每6小时的审计带来的? 审计的 prompt 是什么? 你觉得审计是变好还是变坏? (about 15:30 UTC on 2026-11-21)
369. > 我们是不是可以恢复到能 work 的时候? 我们到底功能还差啥? 为啥性能很慢? 看代码不知道吗 (right after quote 368)
370. > 停掉所有测试, 你来做, codex 只负责一些和你无关的部分, 去确保设计完全符合我说的, 做好之前不要测量. 每小时定时任务都需要汇报完整的当前设计以及和设计的差异. 不要在功能正确上面花太多时间? (about 15:40 UTC on 2026-11-21)
371. > 确保 kernel 是成熟的 kernel 吧? 除了 kernel 以外的推理引擎很复杂吗??? 你是不是代码太混乱, 需要整理? (right after quote 370)
372. > 不需要 omp 干活. 也不需要多个 lane? 是不是一个 workspace 里面 codex 一直做就好? (about 15:45 UTC on 2026-11-21)
373. > 暂停停掉所有 6小时的审计, 对所有工作都是, 去提醒其他 lane (about 15:33 UTC on 2026-11-21, said in the kprog session for all work; relayed by its coordinator)
374. > 1. 激活不是一个 Step。 ... 6. Flash 选路径靠编译期常量。 prefill 还是 window 由 `PREFILL_PROMPTS` 决定；设计要求 owner 按 Step 的形状在运行时选。为啥会出现这样??? 为啥这些会出现这么久都没做好? 你跑去干啥了? (about 15:48 UTC on 2026-11-21; the six numbered items quote the coordinator's list of design gaps, the last three sentences are the operator's)
375. > 接下来不要 lane. 你自己做. 不要 codex (about 15:51 UTC on 2026-11-21)
376. > 要确保几个要顶着硬件上限来做. (about 16:27 UTC on 2026-11-21, while the coordinator was moving Flash's VRAM bank copies into the activation; taken with quotes 356 and 358: the key scenes, Flash and the 27B, are designed and built against their hardware ceilings)
377. > native 和 Graph 合成一条激活路径（激活变成一个 Step）； 小的重复合并（时钟、puts、MAX_CACHE_CHUNKS）； policy 全部走表（prompt_batch、lru、10 个 knob、Policy::Strata、GPU_SHARE）； 走 prefill 还是 window，由 owner 每个 Step 选； park 走 Move 加 Commit，tier 合到一处； 磁盘读路径合一； 诊断代码归位； 理顺依赖方向； 恢复页错误和访问计数器，并接进运行时； training.rs、cpu_layer.rs 接上. 去确保都做掉. 直接按照这个你自己做. (about 17:49 UTC on 2026-11-21, set as the session goal; the ten items are the coordinator's step list of `docs/design-status.md` part 10, and "去确保都做掉" makes each of them work to do now, including the ones that part had held for the verification run)
378. > 你先立刻解释一下我们完整的设计, 并且记录下来, 然后再开始做; 要是根据我的原话定义的设计. (about 21:55 UTC on 2026-11-21, while the coordinator was about to move Resources and Acceptance into the activation Step; the coordinator answered with the design defined by these quotes, recorded as part 0 of `docs/design-status.md`, before resuming)
379. > Stop hook? (about 02:35 UTC on 2026-11-22, after the coordinator answered the Stop hook's feedback on quote 377)
380. > 讲解一下完整的故事? (about 02:40 UTC on 2026-11-22)
381. > 性能测试了多少? 离能发表还差多少? 接下来的最大的收益是什么? (about 02:50 UTC on 2026-11-22)
382. > 确保所有数字都有, 重点是 flash 和 27b? 性能应该是比最好的框架更好, 要在最好的框架的算法和 ppolicy 基础上改? (about 03:15 UTC on 2026-11-22, after pasting the coordinator's ten-number table from its 03:10 report: number 1 and 9 never run, 0.6B 8,284 against vLLM 28,044 tok/s, 27B B1 14.3 against vLLM MTP 7.44 ms, Flash first token 8.36 s against Strata 186 ms)
383. > 0.6B 和 8B 不需要继续做了. 每一个模型只需要做一种配置和形状, 要跑真实的 agent 流量, 不允许只做普通的input 测试. (about 03:16 UTC on 2026-11-22, interrupting the coordinator's answer to quote 382)
384. > 我们现在功能和代码混乱程度? (about 03:20 UTC on 2026-11-22)
385. > 为啥一直正确性问题? 推理引擎很复杂吗? 没有吧? (about 03:27 UTC on 2026-11-22)
386. > 确保代码和功能都按照标准的最好的开源项目整理好, 所有数字都测试到, 不需要整天 debug 正确性; strate 之类的算法必须基本上一直. (about 03:50 UTC on 2026-11-22, set as the session goal)
387. > 确保算法一致之前不允许做性能调优 (about 03:55 UTC on 2026-11-22)
388. > 确保代码和功能都按照标准的最好的开源项目整理好, 所有数字都测试到, 不需要整天 debug 正确性; strate 之类的算法必须基本上一直. 这些都需要有号	数字	收据
>
> 1	每卡模型数	没跑过
> 2	0.6B 冷启动	4.16 s
> 3	0.6B 激活	唤醒中位 624 ms（vLLM sleep 1.57 s）
> 4	0.6B 128 客户端	8,284 tok/s（vLLM 28,044）
> 5	27B	B1 70.1 tok/s，每 token 14.3 ms（vLLM MTP 7.44 ms）；B16 首 token 0.51 到 0.56 s，747 tok/s
> 6	Flash 首 token	只能走 window，8.36 s（Strata 186 ms）
> 7	两个模型同卡	都 ready，10/10 完成，但 0.6B 的文本是退化的（11-20 就已存在）
> 8	prefix	RAM 层可用
> 9	只有 OS 能做的 policy 增益	没跑过
> 10	模型加载前空闲显存	31.44 GiB 确保所有数字都有, 重点是 flash 和 27b? 性能应该是比最好的框架更好, 要在最好的框架的算法和 ppolicy 基础上改?
>
> (about 06:10 UTC on 2026-11-22, set as the session goal)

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
- Get the existing production code running first (58; quote 25 asked whether a minimal serving scenario should run first).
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
- The design document states goals, requirements and status; a written test
  plan is actually run; the repository is kept organized; missing work is
  done by additional parallel lanes (36).
- Only Claude edits this file and the design documents, and only by
  targeted edits: a quote is never reworded or deleted once recorded, and
  a design change edits the affected sentences with its evidence and
  reversal condition, never a wholesale rewrite (37, 44).
- Claude itself monitors the project every hour (38, 39; hourly replaced
  the initial 2-hour interval).
- Design-level questions are Claude's to decide from the evidence, record in the
  design, and act on; they are not put to the operator (40).
- The goal is best-in-class performance with a significant advantage over
  existing systems; isolation is not a current requirement (41).
- Performance is the focus: Codex lanes research it and propose; Claude makes
  the final technical decision and acts on it (41).
- The artifact must be an easy-to-use open-source project and must also be
  publishable as an OSDI paper (42).
- Work proceeds in OSDI-paper form (claims, contributions, evidence,
  reproducible artifacts); engineering audits check the implementation against
  the design, the repository stays organized, and deviations are reported and
  fixed (43).
- CUDA Graph and the common GPU performance techniques must run under
  ModelOS, not only hand-written kernels; compare persistent kernel,
  CUDA Graph and their combination by measurement (45).
- The performance account must include memory copies, launch and scheduling
  overhead and the TCP stack, not only GPU kernel time (46).
- Separate the part of a win that comes from better kernel code from the part
  that comes from OS-level structure; report both (46).
- Look for workloads shaped so that OS-level structure can matter, for example
  a large prompt with very few output tokens (46).
- Consider CPU-offload workloads (weights or work placed in host memory and
  moved or computed by the CPU) as a scene where OS-level structure can decide
  performance (47).
- The current kernel is a functional prototype; performance work starts by
  making the kernel itself fast, preferring a mature megakernel framework over
  hand-written kernels (48).
- Qwen DPS is the qualified reference engine; optimize on top of it (quote 49),
  rather than starting from hand-written kernels.
- Report prefill-only throughput (for example 512/1) and its comparison, not
  only decode-heavy shapes (50).
- Test NVFP4, including the existing Qwen3.8 27B NVFP4 checkpoint, as a
  precision candidate where the backend supports it (51).
- Evaluate a low-precision Qwen3.8-Flash-Next with disk offload inside 32 GB host RAM + 32 GB GPU, using an existing engine (52).
- In the offload scene, the disk tier holds the rarely used weights (for example N-gram embeddings or the cold part of the vocabulary table), while experts stay in RAM and VRAM; 2-3 bit quantization is also acceptable (53).
- Extract what SGLang actually executes and reuse those kernels unmodified as far as possible instead of writing our own, keeping license notices and attribution (54). The operator asked this as a question; the engine list Claude first wrote here (vLLM's kernels, FlashInfer, Triton GEMMs) was not in the quote.
- Claude decides and acts on project direction without asking; the operator is told what was decided, not consulted (55). This supersedes asking about scope, priority, capacity, or which lane does what.
- The performance target is at least 2x SGLang on the same hardware and workload (56). Claude reads this as throughput at each matched shape.
- Work goes to optimization and to OSDI-level abstractions, not to repeated verification; optimization starts from a good existing baseline rather than hand-written kernels; idle or low-value lanes stop (57). The reference-engine part of (49) is superseded by this.
- Getting the existing production code running comes first; reduce verification, tests and communication that carries no decision or result (58).
- The OS advantage should centre on what Linux cannot conveniently do because it would need kernel changes (59).
- Every optimization the production stack uses, including CUDA Graph, must exist in the ModelOS service (60).
- Kernels running on an ordinary OS should migrate as seamlessly as possible, not by hand-writing everything (61).
- Keep the hourly checks going, and the serving path must get onto TCP (62). There is one selected serving configuration, not several (63).
- A large MoE with VRAM, RAM and disk tiers must also be done (64).
- The large-MoE baseline is the best Linux user-space engine; Strata is the candidate (65).
- Having no user mode does not remove the CPU: ModelOS can compute on it in ring 0 (66).
- Lanes can run on the Workspace's own Codex instead of this laptop (67).
- Comparisons with SGLang count TCP and the other host costs on both sides (69).
- The offload scene follows the same boundary as the serving scene, TCP included (69-70).
- Several models sharing one GPU is a third scene, alongside the small model and offload, and ModelOS is compared with other OSes (71).
- The multi-model scene starts now on a new local Codex lane, without waiting for serve (72).
- In the offload scene routed experts stay in VRAM and RAM, and disk serves cold n-gram rows (53, 73).
- ModelOS being slower than Linux on launch is to be fixed by further optimizing the OS (74).
- Audit driver and libcuda settings and unused memory and disk bandwidth and latency (75).
- Multi-model switching stays in the work; the stop was premature (77).
- Check whether ModelOS's OS design and abstractions are actually new (80).
- The claim to show: adding abstractions on top of an unchanged OS is hard; GPUReplay is a mechanism, not an OS (84, 85).
- Optimize before narrating: find why decode is slow and how much headroom remains; do not change the story because of early numbers (86).
- No lane waits: a lane with real work keeps working while its job, build or the other lane is pending; a lane whose only next step is to wait is turned off and started again when that is ready; no work is invented to avoid waiting (351 to 353).

## The operator's thinking on the paper, in their terms

These are the operator's own lines of thought from quotes 53 to 87, not the coordinator's conclusions. Questions stay questions; the quote numbers hold the exact words.

- A serving advantage is what the end-to-end path shows, TCP and the software stack included, and offload follows the same rule (69, 70, 84).
- In offload, routed experts belong in memory and VRAM, not on disk; n-gram tables can go to disk, and 3-bit or 2-bit quantization is acceptable (53, 73). It should be faster (73).
- OS work should centre on what Linux cannot conveniently do without kernel changes (59). Many OS optimizations live in network and storage, and scenes beyond the small model and offload should be sought, such as several models coexisting, compared against other OSes (71).
- Multi-model switching was not to be dropped (77).
- Their question: is OSDI's novelty a new OS design and new abstractions, with the rest in support, and have those been checked (80)? Significant gains or new insight are needed, and they believe these exist (81).
- "OS necessity" needs an answer and more thought (82). Their framing is to show that adding abstractions on top of an unchanged OS is hard, and they ask whether the OS design itself should change (84).
- Their candidate core insight: many traditional OS and software-stack abstractions are unnecessary and harmful, so rather than stacking one on another, tear them down and find new abstractions (83).
- GPUReplay is not the same thing as an OS (85).
- Running the stack once as a compiler is not the focus. Ask why it is slow now, how much achievable headroom remains, whether changing the story because of numbers is premature, and whether the optimization direction is right (86).
- Driver and libcuda problems, and unused memory and disk bandwidth and latency, are to be examined (75), and the OS further optimized (74).
- Question from the operator: what baseline is being compared, what counts as a contribution, and what do the SGLang scheduler and the driver and libcuda side really cost (88, 89).
- Comparisons are of complete requests. The operator questions running the Rust server on Linux as the comparison, since it was designed for ModelOS (90).
- Settle the experimental setup and baselines first and stop changing them; no time on meaningless baselines; analyze and organize the paper, then do the work (92).
- Tell the operator the complete experimental setup once it is designed and self-reviewed (93). Clean the code, documents and experiment records to open-source standard, continue by the plan, and report when done (94).
- Question from the operator: how the OS and serve framework are designed now, and what the design should make better, thought through carefully (95).
- The scheduler, softirq, TCP, slab, RM and GSP that remain should be removed; they ask whether file, memory-page and process abstractions still remain (96).
- There is no need to separate what belongs to Rust from what belongs to the OS: a rewrite also counts as our system (96).
- A rewrite counts as our system contribution (97).
- First make the system design real, then look for scenes. This is not only a GPU OS: the CPU and other devices also take part in inference (98).
- What the designed OS is must be stated, and pushing it forward comes first, making sure the system conforms to the design (99).
- Record the operator words first, and answer every sentence completely and in detail (100).
- The statement that a model is a fixed step graph known before it runs is wrong, and nothing here is immutable. The insight is that the units of abstraction for how a model runs, in training or inference, differ from processes and pages. They can change with load, but not in process form. Finish the design and the removal first (101).
- There must be one merged system. Separate lines of development are forbidden. Stop everything first, then merge (105).
- Test code and test frameworks are merged too, with good engineering practice (106).
- ModelOS boots directly; Linux is not needed to start the machine (108).
- Capture is for understanding behaviour, not the thing to centre on. The aim is to know how to control the hardware ourselves, so that others can write new programs too (109).
- Analyse the code too, not only measurements (112).
- Send reviewers out; fix what they find that is reasonable, at once (113).
- One agent audits performance every day and fixes what it finds directly (114).
- Experiments should replay realistic workload data; send one agent to prepare it, and use it to think about optimization, not only to compare (115).
- At least one lane runs in the Workspace and keeps pushing forward continuously; the rest run locally (118).
- No target dates in the plan; keep going (119).
- Work one item at a time and test it well yourself; give the Codex in the Workspace a goal so it keeps pushing on its own (120).
- The goal should carry the whole list through to the end in one go; other work proceeds where it can (121).
- Speed up with more parallel work; do not sit waiting on results (122).
- Design items not yet implemented proceed in parallel too (123).
- Move the Workspace volume onto g485 local storage (126, 127).
- No real NIC or bare-metal runs; all work and evaluation continue in KVM guests (129).
- One Codex implements every listed unfinished feature in order, then moves on to optimization (130).
- Give that Codex a designed goal, and make sure there is only one codebase (131).
- Items of the feature list that can run in parallel go to local Codex lanes, still in the one codebase (133).
- Parallel lanes run on the local Codex, not the Workspace Codex; only one lane runs in the Workspace (134, after 118).
- The captured programs and the native Step are both supported run-time paths in the one image (137).
- Finish what the design requires first, then all the scenes (138).
- At most three lanes for now, all on the local Codex; none in the Workspace (139, replacing 118 and the Workspace exception of 134).
- No SHA work of any kind: no hashing, checking or recording of SHA digests of inputs, outputs, builds or documents. Git commit IDs remain only as Git's own names for commits (140).
- Every step is committed and pushed on its own, at once; no lane holds local commits or ends a turn with unpushed work (141).
- No checks before a push: push each step at once, run the tests after the push, and fix failures with the next commit (142).
- One Workspace and one working tree, `/workspaces/repository`; no other worktrees or clones. Every lane works and commits there (143).
- All paper priorities run now, beside the remaining design items: the many-model scene, the native Step within 10%, the on-top comparison, Q1 under load and short requests, offload, training beside serving, and items 6, 9 and 11 (146, which lifts the scenes-after-design order of 138).
- Results from different sessions on the frozen setup count; systems need not be interleaved, and existing measurements are not rerun just for that (148).
- No odd models. The many-model scene uses Qwen3-0.6B and Qwen3.8-Flash-Next; SmolLM2-135M and stand-ins such as a Base variant are dropped (150).
- Qwen3.8-27B is also an allowed model (151).
- Qwen3.6-35B-A3B is also an allowed model (152).
- Locally, let the current wave finish; at most three lanes run (153, after 139).
- A message that only asks the coordinator to explain is not recorded here; directions are (155, which narrows quote 100).
- Exact gates stay for ModelOS. Baselines need complete requests with the right token counts; a mismatch against the reference is reported as a rate and never voids a timing run (156).
- No exact gates for anyone: ModelOS is checked the way stock engines are, requests complete with the right number of tokens, and token or text mismatches are reported as a rate, never a failure. No unnecessary gate, check or block may be added, strictly (157, 158; replaces the ModelOS half of 156).
- Qwen3.8-Flash-Next is compared with both Strata and llama.cpp (159).
- Look over everything for clutter, including extra worktrees, repository copies and duplicate builds, and clean it up (160).
- Every hourly report explains the complete story, the progress of the whole research and the problems met (161, replacing the one-line and ten-line limits of the hourly check).
- Design a good engineering form for the code and the project, so that adding a model and optimizing performance are easy; find and delete ad hoc checks such as the vocabulary limit; explicitly forbid bad software engineering practice (162).
- The focus is use cases, features and performance. No broad parameter sweeps or extra configurations; do the highest-payoff use cases and performance first (163).
- `perfaudit` improves existing performance or runs use cases not yet run; no parameter sweeps; 5 to 10 numbers per case are enough (164).
- Results already measured stay complete: never shrunk, downsampled, merged or deleted. The 5 to 10 numbers apply to each new case only; what has run is not rerun or extended (165 to 167, correcting 164).
- Push features and use cases at the fastest pace, and optimize what already exists and performs badly (168).
- Slow model paths get their algorithm analyzed and a better one used where it exists; OS mechanisms such as page faults are available for this (169).
- Model objects have memory tiers and the system allows different scheduling and placement policies over them (170).
- Placement and scheduling are one general framework first, with the best performance and as little per-model adapter code as possible (171).
- On Flash, ModelOS must perform better than Strata (172).
- The tier and policy framework in `docs/design.md` is accepted; page faults and other hardware mechanisms are used where they pay (173).
- A gap of hundreds of times is an architecture problem: implement the right algorithm directly and change the architecture, in place of incremental tuning on the current base (174, 175).
- Reports list every scene in the plan, and cold start is measured and optimized (176).
- The design is improved from a survey of inference frameworks and their abstractions, including what suits optimization by coding agents, and is explained to the operator in detail (177).
- A fresh sub agent audits for detours every 6 hours, from one fixed prompt with high-level angles independent of the project's current state, and explores on its own (178).
- One table records the best number each capability has ever reached against its current value, reviewed hourly, report-only (179; his words are "建这张表", and "reviewed hourly, report-only" are the coordinator's, from a proposal not on record).
- A change runs only what it needs: the build and the one measurement or test it affects, with no full regression per change (180).
- The coordinator personally takes over: one system, the required performance better, and clear code (181).
- Architecture is settled at design time against the strongest baseline; weak baselines and weak intermediate versions get no new runs (182).
- No more measuring campaigns while optimization is outstanding; perfaudit stops open loop and idle runs (183).
- Features come first; less important work ranks lower (184).
- GPU fault recovery is deferred; cold start speedup and the remaining use cases come first (185).
- Each model gets its own memory budget, so one model cannot take another's resources; the paper stops at that level of isolation (186).
- Training needs no loss curve; what counts is its performance (187).
- The standard for the work is a story that fits OSDI, sounds interesting and attractive, and can reach an OSDI best paper (188).
- The core story is tearing down the abstractions; that a model announces its future is the insight behind it (189).
- **Rule: no AI changes the paper's story without the operator's consent** (190, 191). The story is the thesis, framing, narrative and headline claims. Training scope and specific system design details are outside this rule.
- On the insight: no user mode is needed; the model runs in kernel mode, defined by its compute graph, so the kernel can perceive it. The earlier wording was too absolute (192; wording awaits the operator's consent, 190).
- The story in `docs/design.md` section 3.2 was written and placed with the operator's consent (193). Weights are untrusted data: a bad model costs output quality and stays out of the kernel (194).
- The operator confirmed placing the rewritten story in the design and the paper outline (195).
- The coordinator may run one Claude subagent of its own beside the three local lanes (197).
- The coordinator may run two Claude subagents of its own (198, raising 197).
- One omp lane may run inside the Workspace beside the local lanes and the coordinator subagents (199).
- While the Codex lanes are out of quota, omp in the Workspace takes their work first; the coordinator has its omp lane (199, 200).
- Flash: implement Strata's algorithms faithfully first (Expert placement and swaps, long prefill, window sizing), then improve on them (201, with 174).
- From 2026-11-11: one Claude lane and one omp lane, both running inside the Workspace, in place of the coordinator's local subagents (202).
- Result 3, concurrent throughput, is written as the coordinator proposed: ties vLLM at every SLO rate, leads above saturation, first token about half of vLLM's, lower host CPU. Work on the Qwen small model (Qwen3-0.6B) is paused (203).
- No kernel is written by us, under any circumstances, stand-ins included: kernels come from existing binaries (Strata, ggml, cuBLAS, SGLang), with calling conventions learnt from capture (204, with design lines 20 and 115). Said about the hand-written WMMA GEMM of the Flash prompt path.
- All five self-written device files go now, the two link stubs included (205): the WMMA GEMM, image_helpers.cu, qkv_fusion.cu, fault.ptx and prefill-trap.ptx.
- How a result is written follows its measurement, and the coordinator decides it without asking (206, said of the result 3 wording). Lanes decide their own engineering questions and keep working; they stop only when their brief is done or for credits, accounts, storage, privilege or a reboot.
- One kernel version, one worktree, one image and one base at any time: every other kernel version is deleted, and no new worktree may be created. Raw data is never deleted (207).
- Highest priority, every experiment Workspace (208): one kernel version, one worktree, one image and one base per Workspace at any time; other kernel versions are deleted; raw data is never deleted; no new worktree is ever created. Recorded in this repository's agent instructions, in spark-manage (the local server manager) and in every experiment Workspace.
- The old Image assets that code and tests still name are consolidated: references move to the one image and the one base, then the assets are deleted; raw data stays (209, with 207 and 208).
- The old-asset cleanup of quote 209 is done by the coordinator itself; the omp lane reviews it, and every lane continues its work once it is clean (210).
- After the cleanup of quotes 207 to 210, the coordinator checks which further models ModelOS can take on, such as Qwen3.8 27B and Qwen3.6 35B, FP8 allowed (211, 212).
- Qwen3.8-27B FP8 is downloaded and studied beside Qwen3.6-35B-A3B FP8 (213, with 211).
- CPU compute is a resource the system uses where it pays, and optimization schemes and policies are configured apart from mechanisms (214).
- The second Workspace lane runs on omp now, and no Claude subagent takes lane work (215).
- Development is done by omp: each Workspace runs one omp lane on fleet/local-large that keeps pushing, and no Claude subagent or Claude lane develops (216 to 218).
- The six-hourly audit may be Claude, run as a fresh Claude Code process with the fixed prompt byte for byte; it starts no subagent (217, 219).
- The six-hourly audit runs inside the Workspace, with the fixed prompt unchanged (220).
- The many-model GPU host on real traces is an experiment worth doing, a feasible direction inside the frozen story; it is not a headline and not a story change. The "why an OS" controls (TensorRT-LLM C++ on short requests, pre-materialization plus snapshot for cold start, Linux at 36 and 40 GiB for result 1) are done too (225, 233).
- The story stays frozen. Experiment directions and their design are the coordinator's to decide and record; work never stops to wait for the operator (233, with 206).
- Important data first, measured the standard way (one configuration per engine, the standard protocol), before any parameter sweep (235, with 163).
- Where to compute and how data moves are policy decisions that can be swapped without changing mechanism code (235, with 214).
- Where ModelOS runs a production engine's work, it follows that engine strictly (Strata for Flash) before it departs from it (235).
- Experiments are standard OSDI benchmarks or they are not run. The normal optimizations come first; experiments wait for a final pass, and only what an optimization needs to verify itself runs now (236).
- When a lane starts work that a coordinator order stopped, the coordinator sends a message into the running lane by the scheme recorded in spark-manage, and never stops the lane directly (237, 238, 239).
- The shared Codex login is switched by hand only, never by an automatic watcher; the operator has allowed the coordinator to switch it by hand when the live account runs out (248).
- The runtime core is written in Rust wherever possible (268). Code carried from Linux, such as drivers, may stay as it is, in C; abstractions it brings that the design does not need are removed (269).
- Each lane is responsible for its own part of the code, so its work seldom needs another lane's part and lanes do not wait for each other. This holds for all three research projects (270, 271).
- The benchmark settings, the paper, the story and the design's thesis and claims stay exactly as they are; only the operator changes them, or says to. Agents neither change them nor ask about them; facts that bear on them are reported as facts (297, 298, 300). Specific system-design details are decided by the coordinator from the evidence and written into `docs/design.md` by targeted edits (191, 37).
- Nothing is ever put to the operator as a question, and no report waits for his consent (297, 298).
- Each Workspace runs one omp lane and one Codex lane, the Codex lane on the cluster login inside the Workspace (301, 303, 323; these supersede 244's "可以两个 codex lane").
- Old things that could mislead are torn out and thrown away, never just switched off; whatever departs from the design is deleted, without waiting for the tree to compile (304, 305). What his words reserve for his consent (story, paper, design) stays as it is; every other choice is made by the lanes and the coordinator, and reports say what was decided.
- Code and documents are organized the way a high-value open-source project organizes them (265, 310).
- No branches, no stashes and no reverts; all three are his words (319, 321, 288; and 2026-11-09 in the kprog session: "以后禁止切换branch 和开不同的 tree"). A breaking commit is fixed by a new forward commit.
- Every model disk, the offload source and the prefix cache's disk tier are on the local NVMe, and loads and cache transfers run near the disk's PCIe 5.0 x4 line (stated in 327: "我们应该能基本上接近理论上线. 包括 kvcahe prefix cache 也是"; asked as a question in 325).
- Nothing is changed on a finding until it is checked against the evidence. A claim about what he said or did not say is checked against every project's record of his words and the session transcripts first (320).
- Every six-hour audit checks the project against these words and reports each departure, with counts for four kinds: words attributed to him that he did not say, a question of his turned into a rule, a rule stricter or looser than his words, work against his words (315). The audit prompt gains this one section; the rest of it stays fixed (219).
- The design is implemented well first (275). After that, the paper needs at most ten key numbers, and the experiments behind them follow the standard (276).
- The code's folder organization and low coupling between modules are part of the landing; meaningless clutter and duplicated modules are removed, and the design stays sound (281, 282).
- A rule written from the operator's words says what was said and nothing stricter (284). The operator's own words are never relaxed (287). A rule the operator did not state is relaxed only when it blocks work, with the reason written down (288).
- The C moves out of the project into a tmp directory, kept only as a reference; lanes write the new code directly, without first making it compile (292).
- Everything that departs from the design and is due to be torn down is deleted at once, without regard to whether the tree still compiles (293).
- No new worktree, no clone, no second build output of the same thing (290). Results are committed as soon as they exist and every change is committed; papers are never changed by agents, and commits are never reverted (288).
- Before optimization starts, the architecture is correct, the code is clean and unused code is removed; a scheduled review checks the software architecture and code quality (286).
- Every experiment has a lane keeper: a duty that restarts a lane whose loop is gone and that has no STOP file (254).
- Every lane holds at least a day of work as large tasks; lanes develop freely and discuss with the Codex lanes. This holds for all three research projects (251 to 253).
- The coordinator is the lanes' advisor: it sets each lane's goal and todo in `docs/todo.md`; lanes do not apply to it, and they settle shared resources among themselves (244). A lane is messaged first; one that ignores the coordinator two or three times may be stopped (245, with 239).
- Every single Qwen model under test (Qwen3-0.6B, Qwen3-8B, Qwen3.8-Flash-Next) runs near or above the strongest of Strata, vLLM and SGLang on its own (225).
- The cluster Codex login switches to yunwei356; once it works, every experiment Workspace may add one Codex lane on gpt-6.1-sol that keeps working, beside its omp lane (230).
- The benchmark framework is one entry point with every paper experiment as a committed configuration and a regenerated table, to the standard of artifact review and a high-quality open-source project, so that reproduction is direct (232).
- One omp lane leads the Workspace's lanes with tasks that last days: it steers the Codex lane or does the work itself, so the work goes on when the coordinator stops, and the cluster keeper runs both loops (336).
389. > 当前设计与差距 九个部分里，本小时只有三处有新进展。 ... Policy 表 * 设计原句："Policies produce tables … they run on no token path"。 * 差距：PcieAuto 和自适应层的选择逻辑写在模型代码里，没有走策略钩子写表。为啥还没有进展? (about 08:40 UTC on 2026-11-22; everything before the last sentence pastes the coordinator's hourly report: the Request/Step/Op, Program and Policy table gaps)
390. > 我和你说的优先级是什么 (right after quote 389)
391. > 我们的所有 todo 全部整理干净了吗? 为啥会把数字排到前面? 定时任务是不是误导? 还是啥回事? (about 08:50 UTC on 2026-11-22, after the coordinator answered quote 390)
392. > 不是说先做完啥在做啥吗 (right after quote 391)
393. > 我们的完整的要求的系统设计是什么? 要的优化是什么? 完整复述? 不允许做什么? 接下来的 todo 完整列表是什么? (about 08:55 UTC on 2026-11-22, right after quote 392)
394. > 定时提示要求"不跑测量"，但你后来的第 383、386、388 条要求所有数字都测到，所以测量照常进行。???? 标记一下???? (about 09:00 UTC on 2026-11-22; the first sentence quotes the coordinator's hourly reports since 06:10, the reading the operator marks as wrong)
395. > todo 和乱七八糟的整理干净, 重写成能阅读的? (about 09:05 UTC on 2026-11-22)
396. > 你看看还有没有重复的冲突的, 需要整理清楚? 我的原话作为原始记录保存, 但是当下的唯一证据要清晰? (right after quote 395)
397. > todo 整理干净先去, 变成 200 行的易于阅读的. 原话记录别的地方. 接下来的完整 todo（按顺序） ... 去做. (about 09:15 UTC on 2026-11-22; between the first sentences and "去做" the operator pasted back the coordinator's 19-item list: step 1 the design's gaps in design-status parts 1 to 8, step 2 the algorithms in docs/algorithms.md, step 3 one verification run and then numbers 1 to 10 with receipts, step 4 optimization; it is docs/todo.md since this quote)
398. > 旧的 todo 移动别的地方. (about 09:20 UTC on 2026-11-22, while the coordinator was rewriting docs/todo.md; the old notes went to docs/history/todo-to-2026-11-22.md)
399. > 我们是不是得是通用的框架? 可以很方便运行时扩展? (before 10:39 UTC on 2026-11-22, while the coordinator was starting a Flash-specific composer for todo item 4)
400. > 你能不能搜索一些有没有现成的别的 rust 写的引擎的一部分代码能 port 进来? 或者直接作为包引入? 尤其是纯粹计算的. 这些有些没必要自己写吧 (about 11:00 UTC on 2026-11-22)
401. > wasmi：WebAssembly 解释器，不依赖 std，每次调用可以用 fuel 限量。第 4a 项"运行时加载 policy"就用它，policy 是运行时加载的模块，不再自造格式。不要引入. 你可以直接用 rust 的 dyn link 的机制? 你去看看? (about 11:30 UTC on 2026-11-22; the first three sentences quote the coordinator's answer to quote 400)
402. > 不要wasm (about 11:31 UTC on 2026-11-22, right after quote 401)
403. > 计算的 library 可以用, 解析的可以用, 避免自己写. (about 11:32 UTC on 2026-11-22)
404. > 你能不能去写好 todo, 让 omp 或者 codex 在 workspace 里面继续实现, 也需要 lane 把它拉起来? 这样电脑关机还是可以产出. todo 要整理好. (about 11:33 UTC on 2026-11-22)
405. > 解释一下这十几个小时的进展. 要不要你来接手 (about 04:50 UTC on 2026-11-23, after the lanes had run from 11:42 UTC on 11-22)
406. > 开发由你接手, 不要 lane 了 (about 05:00 UTC on 2026-11-23, after the coordinator's answer to quote 405)
407. > 你在干嘛? 方向正确吗? 是不是浪费时间了? 能支持动态加载卸载或者快速启动吗1 (about 05:55 UTC on 2026-11-23, while the coordinator was rebuilding the Linux capture kernel for item 9's Strata capture at the baseline's 8192 context)
408. > 干嘛还在录制? 另外能不能也去让 codex 负责一些开发? 是部署不应该过多的重复录制? (about 06:40 UTC on 2026-11-23, while item 9's Strata capture at the baseline configuration ran)
409. > 但 64 个 token 里有 63 个和 Strata 不同，第 0 个就错? 这个会有随机性吗? 还是完全不应该有随机? (about 11:47 UTC on 2026-11-23, quoting the coordinator's summary of Flash's r5 GPU check)
410. > 不要追求参考逐 token 一致. 禁止继续追求 (about 11:48 UTC on 2026-11-23, while both lanes compared Flash with Strata and the 27B's MTP output with ordinary decode token by token)
411. > 不要追求参考逐 token 一致. 禁止继续追求. 你是不是这里浪费了大量时间? (about 11:48 UTC on 2026-11-23, quote 410 sent again with its last sentence)
412. > 128 个 token 输入完全不符合正常的benchmark 方式, 也不需要继续测试了. 我们现在功能还差多少 (about 11:49 UTC on 2026-11-23, on the 27B's MTP check of one 125-token prompt and 128 outputs)
413. > 删掉这个hook? (about 15:32 UTC on 2026-11-23, about the session Stop hook that kept restating quote 388 and blocking the end of every turn; with it, the operator asked to cancel the 8-hourly direction-review cron)
414. > fash 和 27b 性能? (about 18:38 UTC on 2026-11-23, right after the operator cleared the session goal of quote 388 with /goal clear)
415. > 数字为啥还没有?? 说说看? 功能呢? (about 18:38 UTC on 2026-11-23, right after quote 414)
416. > 谁在干活? 优先级是? 进度还差? (about 03:26 UTC on 2026-11-24)
417. > 让 Flash 不靠捕获在 GPU 上跑通一次 这个倒不急. 别的还有啥? 我的意思是论文需要什么? (about 03:29 UTC on 2026-11-24, quoting the coordinator's first priority)
418. > 如何体现出这个项目的核心 novelty 和优势? (about 03:29 UTC on 2026-11-24, right after quote 417)
419. > q27 是什么 (about 03:37 UTC on 2026-11-24, after the coordinator's hourly report naming the lanes codex and q27)
420. > 必须真实跑. 27b 也必须完整的长上下文 + draft MTP 之类的小模型 speculative. 性能测试怎么跑真实 agent 轨迹? 搜索一下通用的经典论文测量方案? (about 03:37 UTC on 2026-11-24; the operator pasted the coordinator's table of what the paper needs, rows "全局作用范围" to "底线", above these sentences)
421. > 你可以给 codex 一部分任务, 剩下一部分任务你自己直接做??? 确保都做完 (about 03:37 UTC on 2026-11-24, right after the previous quote)
422. > 干嘛问我? 以后你这种自己下载啊 (about 07:16 UTC on 2026-11-24, on the coordinator asking whether to download the TraceLab dataset)
423. > 业界怎么测真实 agent 轨迹 你要看 osdi/sosp 论文是怎么 eval 的? 我们的 RQ 和 eval plane 和他们的差距? (about 07:17 UTC on 2026-11-24, quoting the coordinator's heading on how the field measures real agent traces)
424. > 你自己计划一下所有必须要的实验和系统设计, 和我解释 (about 07:23 UTC on 2026-11-24, after the coordinator's comparison with OSDI and SOSP evaluations)
425. > 把这个实验写进去. 先确保符合设计, 能跑出所有数据, 然后在考虑优化; 现在先不做优化, 确保符合设计跑出所有数据, (about 07:29 UTC on 2026-11-24, on the coordinator's five evaluation questions in docs/osdi/experiments.md)
426. > 能做就直接去做, 不要在这里等. 代码也可以驱邪 (about 07:35 UTC on 2026-11-24; the operator pasted the coordinator's table of open parts above it; "驱邪" read as "去写", go and write the code)
427. > https://github.com/open-agent-infra/RSInfer 设计上面这个有没有能参考和借鉴的? (about 07:37 UTC on 2026-11-24)
428. > 我只是问你? 我们的之前的 eval 方案不是冻结了吗 (about 07:53 UTC on 2026-11-24, after the coordinator wrote AgentX, RSInfer and its admission idea into docs/osdi/experiments.md and eval-gaps.md in answer to quote 427)
429. > 我们的之前的 eval 方案冻结, 明确记住, 禁止修改. (about 07:53 UTC on 2026-11-24, right after quote 428; the plan is docs/osdi/experiments.md and plan.md section 5 as approved by quote 425)
430. > 我们的数据和他的评测方案比起来到底需不需要改进? 回答我 (about 07:54 UTC on 2026-11-24, on RSInfer's evaluation)
431. > 就用 AgentX（真实 Claude Code 轨迹). 用它替换 SWE-smith (about 07:57 UTC on 2026-11-24; the operator's decision on the frozen plan's W1, after quote 430)
432. > 解释一下完整的进展? 为啥你没在干活? 还差多少? (about 19:05 UTC on 2026-11-24, after the coordinator's 18:32 hourly report)
433. > 享场景还没有出过连贯文本。两处阻塞：Flash 输出全是"!"（codex 查），27B 的状态扩容被拒（q27 查）。 为啥还在等 codex, 你自己不做? (about 19:07 UTC on 2026-11-24; the operator quoted the report's line on the two blockers of the shared scene)
434. > 我们最重点是什么 caSE? 主要还差啥数据完全没有? 你没有让 claude 去干活? (about 19:09 UTC on 2026-11-24)
435. > 还有啥不影响的可以并行一起做? 越快越好? 你想想? (about 19:09 UTC on 2026-11-24, right after quote 434)
436. > 还有没有啥能并行更多的去做? 包括用你的 claude? 这一个小时可以用一些你的 claude subaghent 来处理, 不需要在意 token (about 23:13 UTC on 2026-11-24, while the coordinator's native KV share job was starting)
437. > 到5点重置之前 (about 23:15 UTC on 2026-11-24, right after quote 436; 17:00 Pacific is 01:00 UTC on 2026-11-25, when the weekly usage window resets)
438. > 现在的 idea 和数据的完整的是什么, 详细说 (about 23:36 UTC on 2026-11-24, during the coordinator's hourly report)
439. > 详细说, 没有任何项目背景也要能听懂 (about 23:40 UTC on 2026-11-24, right after quote 438, before the coordinator's answer)
440. > 按照 OSDI 论文的组织形态来写 (about 23:42 UTC on 2026-11-24, right after quote 439; the form of the coordinator's answer to quote 438)
441. > eval 这边简单说一下, 现在的完整的情况 (about 23:55 UTC on 2026-11-24, after the coordinator relayed the eval data audit)
442. > 和什么系统比较? vllm / sglang (about 23:53 UTC on 2026-11-24, while the ModelOS pod was evicted by g485 DiskPressure; recorded once it was back at 00:01 UTC on 11-25)
443. > lithos 等等? (about 23:54 UTC on 2026-11-24, right after quote 442)
444. > lithos 等等是不是也要加进去对比? 包括 (about 23:58 UTC on 2026-11-24, right after quote 443)
445. > * LithOS（SOSP'25，CMU 和 Meta）：没有找到公开代码，跑不了。它是装在 Linux 和 CUDA 下面的一层 GPU 调度，做 TPC 级调度、把 kernel 切小、按需分配硬件，解决多租户分 GPU 的问题。它离我们最近，但只能放在相关工作和设计对比里：我们是整个系统替换掉，它是在驱动旁边加一层。RQ3 已经借用了它的评测形式。
>   * Aegaeon（SOSP'25，阿里）：同样没有公开代码。它按 token 粒度在模型之间切换，一张卡跑最多 7 个模型。RQ1"90% 达成率下的模型数"这个容量定义就是借它的，同样只能做论文里的对比。
>   * XSched（OSDI'25，上海交大）：代码开源（github.com/XpuOS/xsched），在 Linux 上给 GPU 做可抢占调度，不用改应用。它正好对应 RQ3 的"延迟敏感模型和批处理模型同卡、优先级与抢占"这一项，比 MPS 和时间片强得多，是能真跑的对手。这些都确实要测试
  (about 00:17 UTC on 2026-11-25; the operator quoted the coordinator's three bullets on LithOS, Aegaeon and XSched and added the last sentence, the operator's word under quote 429 to add these baselines to the frozen plan)
446. > 另外, 是不是你需要考虑 motivation 的实验 (about 00:21 UTC on 2026-11-25, right after quote 445)
447. > motivation 写进 experiments.md 要写. (about 00:22 UTC on 2026-11-25; the operator's word under quote 429 to add the motivation experiments M1 to M4 the coordinator listed in answer to quote 446)
448. > 代码开发的直接派你的 claude subagent 做, 尽可能 20min 把这些做掉.
>   并行几个
  (about 00:40 UTC on 2026-11-25; above it the operator pasted the four rows of the coordinator's 00:35 design-gap table: 6 VRAM budget, 8 hardware mechanisms, 4c Flash native, 27B full context)
449. > 我们现在磁盘和网络和页怎么访问的? 也要回答我 (about 00:43 UTC on 2026-11-25, right after quote 448)
450. > 通知一下, 接下来三个实验非必要不需要 claude 的 suabgent 了. (about 01:19 UTC on 2026-11-25; after it the coordinator stopped the just-started fault-wiring subagent and let the nearly finished VRAM-share subagent end)
451. > 现在在做啥? (about 04:21 UTC on 2026-11-25, while the coordinator was reading R14c's end)
452. > 现在谁在做啥?
>   (the operator pasted the coordinator's 05:35 design-gap table: 6 VRAM budget, 8 hardware mechanisms, 4c Flash native, 27B with Flash on one GPU)
>   这些能不能你也去做?
  (about 06:20 UTC on 2026-11-25)
453. > 都清掉
  (about 10:05 UTC on 2026-11-25; above it the operator quoted the coordinator's three lines on g485's disk: the ModelOS volume's 675 GB removed snapshot that needs about 350 GB of temporary space to purge, the 30 GB of copies already removed, and /home/yunwei37/qwen-pp-runtime.Y7zMb9, 228 GB from 2026-09-15)
454. > 然后你自己想办法推进; 要测试出数据, 并且确保架构都符合, 不要停下来 (about 10:06 UTC on 2026-11-25, right after quote 453; the home cluster was unreachable from about 10:04 to 10:55 UTC)
455. > 现在好了, 你去继续做 (about 10:58 UTC on 2026-11-25, once the home cluster was back)
456. > 那个 675 GB 的快照没动 为啥? (about 11:08 UTC on 2026-11-25, on the coordinator's report that the removed snapshot was left)
457. > 1. 单独跑 Flash 的 Commit 跟踪（r13-boundary-r4）：R13 的输入，200 个输出，已经开始构建。它会打出每个窗口提交的递归状态位置，用来找第 167 个 token 处的状态回滚错误。
>   2. R14f（27B 和 Flash 同卡）：Flash 跑完后自动起，验证 27B 唤醒时能一次分足状态、出连贯文本。用新名字是因为 r14e 在断网前起过，留下了半截目录。你有没有啥并行的开发任务可以做的
  (about 11:10 UTC on 2026-11-25; the operator quoted the coordinator's two queued GPU runs and asked the last sentence)
458. > 都确保做掉, 并且测试出数据. 要确保我们完全符合设计, 代码质量比较好, 可以很方便的支持优化, 但不需实际出优化数据; 要想办法吧 eval 里面能跑的实验都跑完. 去做
  (about 11:15 UTC on 2026-11-25; above it the operator quoted the coordinator's four parallel items: KV backing over several physical extents mapped into one contiguous GPU VA range, the demand-fault wiring on it (default off), the native weight Upload reading the VRAM share, and the motivation M4 microbenchmark script)
459. > 你来, 不要等 (about 11:17 UTC on 2026-11-25, right after quote 458; e2880dc5c named it but recorded only 458)
460. > 干嘛不是你在工作?
>   (the operator pasted rows 6 and 8 of the coordinator's 14:32 table: KV backing still one contiguous extent, the native weight Upload not reading the share; faults not wired, free_copy unread, preemption not on the GPU)
>   不能并行做吗
  (about 14:35 UTC on 2026-11-25)
461. > 有没有设计不太好的地方导致一直 bug (about 14:37 UTC on 2026-11-25)
462. > 全部都是你来做, 除了codex 正在做的 (about 14:38 UTC on 2026-11-25)
463. > 你和 codex 都可以, 尽可能快的并行做掉
  (about 15:00 UTC on 2026-11-25; above it the operator quoted the coordinator's answer to quote 461: four design causes (physical memory ownership with no single ledger, one thing done by two paths, one object assumed one contiguous extent, cross-Instance interaction seen only on the GPU) and four fixes (a physical-memory ledger with overlap checks, KV backing over several extents, a host multi-Instance test with a simulated GPU, diagnostics in the production code). Both cluster Codex logins were at their limit, so the coordinator ran the fixes as parallel Claude subagents)
464. > 旧的不合理的代码优先在测试之前合并起来 (about 15:02 UTC on 2026-11-25, right after quote 463)
465. > 所有3个实验都不允许 claude 的 lane, 需要的话你自己前台做
  (said in the eBPFOS session at about 03:25 UTC on 2026-11-26 and relayed to the ModelOS coordinator by that session; recorded there as eBPFOS docs/user-instruction.md 146a591cf9. No Claude lane and no Claude subagent doing lane work; the coordinator does such work itself in its own foreground session)
466. > 你自己做? 干嘛claude subagent?
  (about 04:05 UTC on 2026-11-26, after the coordinator had started a Claude subagent for KV extents across VRAM and RAM; the coordinator stopped it and does that work itself)
467. > 你在干嘛
  (about 18:53 UTC on 2026-11-27, while the coordinator traced a parked Instance's RAM eviction stuck behind a cancelled prefix save waiting for the shared copy engine, with the drain fix and an eviction-stage receipt in their host runs and the rq1y sweep running)
468. > 功能都符合吗? 性能有回归吗? 我们的 killer case 是啥? killer case 要不要高优? 广度优先做不是深度优先?
  (about 18:59 UTC on 2026-11-27, after the eviction-stage receipt landed (5582d3b9e), while the coordinator worked down the RQ1 count-6/8/12 eviction stall one receipt at a time)
469. > 要做的实验做咋样了, 数据呢? 每个模型是手写代码，没有通用 composer（item 4）这个不是复用现有的库? 硬件机制（7）用了啥
  (about 03:17 UTC on 2026-11-28; the operator quoted two gap lines of the coordinator's hourly report, item 4 and the hardware mechanisms of item 7, while the AgentX 27B floor run held the GPU)
470. > 所有实验都必须 27b 和 flash offload 都有, 也要有长上下文
  (about 03:35 UTC on 2026-11-28, after the coordinator's 03:32 hourly report; a decision on the evaluation plan)
471. > 但每个模型的架构图和 kernel 词表还是手写的 Rust，比如 Flash 的 models/src/flash/arch.rs 2055 行、vocabulary.rs 2522 行。搜索搜索有么有现成的库
  (about 03:37 UTC on 2026-11-28; the first sentence quotes the coordinator's answer to quote 469)
472. > 模型结构相关的多搜索一些 (about 03:44 UTC on 2026-11-28, right after quote 471)
473. > 占 GPU 8 个多小时的 AgentX 27B 复测是不是不要跑全集? 可以抽样啊, 每个性能测试实验不能超过 20min
  (about 05:43 UTC on 2026-11-28; the first words quote the coordinator's 05:32 hourly report, after it stopped the AgentX 27B floor rerun at 05:25)
474. > 现在性能和对手比较怎样? (about 05:47 UTC on 2026-11-28, right after quote 473)
475. > 从 QEMU 启动到第一个 token）：ModelOS 8.81 s 不是可以压到 1s 以内? ModelOS 在 RQ1 负载下唤醒的中位数是 1.51 s 这个也可以 0.1ms?
  (about 05:58 UTC on 2026-11-28; the operator quoted two lines of the coordinator's answer to quote 474)
476. > 你还是用我的机器上的 codex 和 omp 继续做 (about 06:00 UTC on 2026-11-28, right after quote 475)
477. > boot 要在 workspace 跑
  (about 06:08 UTC on 2026-11-28, after the coordinator started the omp lane `boot` (boot and wake floors) on the operator's Windows machine)
478. > QEMU 改成按需分配内存? 你看看? 唤醒 100ms?
  (about 06:10 UTC on 2026-11-28; about the coordinator's answer to quote 475: 3.99 s of the 8.81 s cold start is QEMU preallocating 32 GiB of guest RAM, and a wake's floor is the bytes it moves over PCIe)
479. > 不要留在显存 (about 06:10 UTC on 2026-11-28, right after quote 478, about keeping a parked model's weights in VRAM to make a wake fast)
480. > 你还是让 codex 去干活, 立刻马上用 yusen356 的号, 可以并发 3-4 个 lane
  (about 14:51 UTC on 2026-11-28, after the coordinator's 14:32 hourly report)
481. > 忽略这个吧...
  (right after quote 480, before anything was switched or started: quote 480 is withdrawn)
482. > 干嘛排队? 修复的话直接新启动新的临时 codex 去干活, 以后记住
  (about 15:31 UTC on 2026-11-28, about the coordinator queueing its keep-weights fix behind the running GPU scene)
483. > 输出最多 128 token，不估算整段会话? 5 个太少了吧?
  (about 15:55 UTC on 2026-11-28, about the AgentX 27B sample: five independent requests, seeded, output at most 128 tokens)
