声明：本压缩包仅包含开源启动器与 GPL-3.0 兼容层二进制及源码（约 25 MB），绝不包含任何游戏本体文件、.rpf 资产或版权素材。用户需自行准备本地合法游戏目录并在启动器中指定路径。部分由vibe辅助创作。

ViceBox是一个超轻量级兼容层启动器 适用于一款特定的移植游戏6。它包含了经过编译的TaynanGT/Vice-Tay（基于 Marvisak/VIctory、codec-d 等上游贡献者成果） 能够做到一键启动、游戏存档备份、硬件检测、内存压缩等功能。遵从GNU GPL-3.0。

核心特性

1. 极致轻量化与经典复古界面：采用纯Rust+原生Win32 API 编写（主程序仅215KB，运行时自身物理内存占用低于3MB），绝不与游戏抢占宝贵内存。
2. 一键启动，无需编译。支持游戏存档备份、四维硬件自动自检与参数推导：启动瞬间自动探测 CPU 线程数、物理内存、系统虚拟内存总提交上限及独立显卡型号/显存（支持 NVIDIA 与 AMD 双阵营），自动匹配最佳显存预算与线程档位。同时，一键备份存档可以防止游玩存档因意外错误丢失。
3. 16GB 游戏本防爆内存插件：针对 16GB 内存笔记本默认易触发 OOM 崩溃的痛点，内置低内存主动回收策略、启动前单次后台工作集清理（EmptyWorkingSet）以及虚拟内存< 48 GB时的拦截向导。
4. 双离线内核 + 完整源码内置：内置无需编译环境即可运行的  Release 与 Diag 双版本内核，并随附完整 Git 源码镜像包（engine\\Vice-Tay-source.bundle）。



系统硬件与虚拟内存推荐要求

操作系统：Windows 10 / 11 (x64)

显卡：必须支持 DirectX 12 Ultimate（Shader Model 6.6 + Mesh Shaders，例如 NVIDIA GeForce RTX 20/30/40/50 系或 AMD RX 6000/7000/9000 系    GTX10、900、800 Series及以前的老卡、10th Gen Intel（R）Core（TM）i3系列及更早的CPU 则不支持。

内存与虚拟内存（重中之重）：8GB–16GB 物理内存用户必须在大容量固态硬盘上将系统虚拟内存（页面文件）总提交上限调至 48 GB 以上（ViceBox具备了硬件评估功能，启动时会自动体检并在不足时标红提示）。

常见问题排查

进游戏黑屏或纯色加载？ —— 正常现象，首次加载管线需等待数十秒。载入后需按下手柄A/键盘Enter进入游戏。

加载或游玩到一半闪退？ —— 检查虚拟内存是否小于 48GB，或手动把预设档切到“最低配·省内存优先”。

画面全紫或贴图缺失？ —— 显存不足，确保主机档选 Series S 且预设未超本机显存。你可以检查你的显卡型号，并检查预设档位。

作者在一台16GB RAM的机器上 均衡档位测试40分钟 能够达到平均14-16fps且不崩溃的游玩。



开源协议与致谢

本项目遵循GNU General Public License v3.0 (GPL-3.0)协议开源发布，完整协议文本见根目录 LICENSE 文件。
动器外壳与 16GB 硬件自适应调度层由 @Swimmer 编写、调优与制作（源码位于根目录 src\\）。
engine\\ 目录下的 victory-release.exe 与 victory-diag.exe 编译自开源兼容层项目 TaynanGT/Vice-Tay（基于 Marvisak/VIctory、codec-d 等上游贡献者成果）。
为严格履行 GPL-3.0 源码随附义务，对应的完整离线 Git 仓库源码已打包为 engine\\Vice-Tay-source.bundle（可使用 git clone engine\\Vice-Tay-source.bundle Vice-Tay-src 完整检出源码），完整上游开发者致谢名单请参阅上游开发者仓库。
以及 一位神秘绿葱的付出。
衷心感谢大家

编写于UTC+8 2026.11.27 20:26
Copyright (C) 2026 @Swimmer

