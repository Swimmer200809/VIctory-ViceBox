# ViceBox v1.0

**超轻量级（< 3 MB 内存占用）Win95 经典复古兼容层启动器 & 16GB 低内存硬件自适应优化工具**

- **作者 / Author**：`@Swimmer`
- **开源协议 / License**：GNU General Public License v3.0 (`GPL-3.0`)

---

## 免责声明

本压缩包仅包含开源启动器与 GPL-3.0 兼容层二进制及源码（约 68 MB，含完整 AMD FidelityFX 渲染组件），**绝不包含任何游戏本体文件、`.rpf` 资产或版权素材**。用户需自行准备本地合法游戏目录并在启动器中指定路径。本项目部分功能由 vibe 辅助创作。

---

## 项目简介

**ViceBox** 是一个超轻量级兼容层启动器，适用于一款特定的移植游戏 VI。它内置了经过编译的 `TaynanGT/Vice-Tay`（基于 `Marvisak/VIctory`、`codec-d` 等上游贡献者成果），能够做到一键启动、游戏存档备份、四维硬件检测与低内存压缩优化，完全遵从 `GNU GPL-3.0` 开源协议。

---

## 核心特性

1. **极致轻量化与经典复古界面**  
   采用纯 Rust + 原生 Win32 API 编写（主程序仅 **215 KB**，运行时自身物理内存占用**低于 3 MB**），绝不与游戏抢占宝贵内存。
2. **一键启动、存档备份与四维硬件自检**  
   无需配置编译环境，启动瞬间自动探测 CPU 线程数、物理内存、系统虚拟内存总提交上限及独立显卡型号/显存（支持 NVIDIA 与 AMD 双阵营），自动匹配最佳显存预算与线程档位；内置一键备份存档功能，防止游玩进度因意外崩溃丢失。
3. **16GB 游戏本防爆内存插件**  
   针对 16GB 内存笔记本默认易触发 OOM 崩溃的痛点，内置低内存主动回收策略、启动前单次后台工作集清理（`EmptyWorkingSet`）以及虚拟内存 `< 48 GB` 时的拦截向导。
4. **双离线内核 + 完整源码内置**  
   内置无需编译环境即可运行的 `Release` （不带性能监视器） 与 `Diag` （携带性能监视器）双版本内核，并随附完整 Git 源码镜像包（`engine\Vice-Tay-source.bundle`）。

## 运行展示
<img width="664" height="555" alt="testscreenshot" src="https://github.com/user-attachments/assets/bef28aef-a6c4-4c80-80f2-ba836462b940" />

---

## 系统硬件与虚拟内存推荐要求

- **操作系统**：Windows 10 / 11 (x64)
- **显卡与处理器**：必须支持 DirectX 12 Ultimate（Shader Model 6.6 + Mesh Shaders，例如 NVIDIA GeForce RTX 20/30/40/50 系或 AMD RX 6000/7000/9000 系）。GTX 10、900、800 Series 及以前的老卡，以及 10th Gen Intel(R) Core(TM) i3 系列及更早的 CPU 均不支持。
- **内存与虚拟内存（重中之重）**：8GB–16GB 物理内存用户**必须**在大容量固态硬盘上将系统虚拟内存（页面文件）总提交上限调至 **48 GB 以上**（ViceBox 具备硬件评估功能，启动时会自动体检并在不足时标红提示）。

---

## 常见问题排查

- **进游戏黑屏或纯色加载？**  
  正常现象，首次加载管线需等待数十秒。载入后需按下手柄 `A` 键或键盘 `Enter` 键进入游戏。
- **加载或游玩到一半闪退？**  
  检查虚拟内存提交上限是否小于 `48 GB`，或手动把预设档切到 **“最低配·省内存优先”**。
- **画面全紫或贴图缺失？**  
  显存不足，确保主机档选 `Series S` 且预设未超本机显存。你可以核对自己的显卡型号，并检查对应的预设档位。

> **实测参考**：作者在一台 16GB RAM 的机器上使用“均衡档位”连续测试 40 分钟，能够达到平均 14–16 FPS 且全程不崩溃的稳定游玩。

---

## 开源协议与致谢

本项目遵循 **GNU General Public License v3.0 (`GPL-3.0`)** 协议开源发布，完整协议文本见根目录 `LICENSE` 文件。

- 启动器外壳与 16GB 硬件自适应调度层由 **`@Swimmer`** 编写、调优与制作（源码位于根目录 `src\`）。
- `engine\` 目录下的 `victory-release.exe` 与 `victory-diag.exe` 编译自开源兼容层项目 **`TaynanGT/Vice-Tay`**（基于 `Marvisak/VIctory`、`codec-d` 等上游贡献者成果）。
- 为严格履行 GPL-3.0 源码随附义务，对应的完整离线 Git 仓库源码已打包为 `engine\Vice-Tay-source.bundle`（可使用 `git clone engine\Vice-Tay-source.bundle Vice-Tay-src` 完整检出源码），完整上游开发者致谢名单请参阅上游开发者仓库。
- 特别感谢一位神秘绿葱的付出，衷心感谢大家的支持。

---

*编写于 UTC+8 2026.11.27 20:26*  
*Copyright (C) 2026 @Swimmer*
