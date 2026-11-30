# ViceBox v1.2.5

**超轻量级（常驻 0.08 MB）兼容层启动器 · 16GB 低内存自适应 · DLSS / FSR 双通道 · 游戏内 F1 菜单全中文**

- **作者 / Author**：`@Swimmer` [BillBill@Swimmer](https://space.bilibili.com/1270847498?spm_id_from=333.40164.0.0)          [X@Katyusha](https://x.com/Katyusha_TW)
- **开源协议 / License**：GNU General Public License v3.0 (`GPL-3.0`)

---

## 免责声明

本压缩包仅包含开源启动器、GPL-3.0 兼容层二进制与源码，以及 NVIDIA 官方发布的 Streamline 组件（按其自身许可证附带）、AMD FidelityFX 渲染组件。**不包含任何游戏本体文件、`.rpf` 资产或版权素材**。用户需自行准备本地合法游戏目录并在启动器中指定路径。部分由vibe辅助创作。

ViceBox是一个超轻量级兼容层启动器 适用于一款特定的移植游戏6。它包含了经过编译的TaynanGT/Vice-Tay（基于 Marvisak/VIctory、codec-d 等上游贡献者成果） 能够做到一键启动、游戏存档备份、硬件检测、内存压缩等功能。遵从GNU GPL-3.0。

## 核心特性

1. 极致轻量化与经典复古界面：采用纯Rust+原生Win32 API 编写（主程序仅215KB，运行时自身物理内存占用低于3MB），绝不与游戏抢占宝贵内存。
2. 一键启动，无需编译。支持游戏存档备份、四维硬件自动自检与参数推导：启动瞬间自动探测 CPU 线程数、物理内存、系统虚拟内存总提交上限及独立显卡型号/显存（支持 NVIDIA 与 AMD 双阵营），自动匹配最佳显存预算与线程档位。同时，一键备份存档可以防止游玩存档因意外错误丢失。
3. 16GB 游戏本防爆内存插件：针对 16GB 内存笔记本默认易触发 OOM 崩溃的痛点，内置低内存主动回收策略、启动前单次后台工作集清理（EmptyWorkingSet）以及虚拟内存< 48 GB时的拦截向导。
4. 双离线内核 + 完整源码内置：内置无需编译环境即可运行的  Release 与 Diag 双版本内核，并随附完整 Git 源码镜像包（engine\\Vice-Tay-source.bundle）。

## 系统硬件与虚拟内存推荐要求

操作系统：Windows 10（22H2 2022年10月18日） / 11 (x64)

显卡：必须支持 DirectX 12 Ultimate（Shader Model 6.6 + Mesh Shaders，例如 NVIDIA GeForce RTX 20/30/40/50 系或 AMD RX 6000/7000/9000 系    GTX10、900、800 Series及以前的老卡、10th Gen Intel（R）Core（TM）i3系列及更早的CPU 则不支持。

内存与虚拟内存【重要】：8GB–16GB 物理内存用户必须在大容量固态硬盘上将系统虚拟内存（页面文件）总提交上限调至 48 GB 以上（ViceBox具备了硬件评估功能，启动时会自动体检并在不足时标红提示）。

## 这一版（v1.2.5）更新了什么

### 1. 双内核，可切换

| 内核 | 版本 | 特点 |
|---|---|---|
| **旧版（默认）** | VIctory-NVIDIA `v2026.11.28.03` | 更稳、内存占用更低；DLSS 与中文菜单都支持 |
| 新版 | VIctory-NVIDIA `v2026.11.29.01` | 功能更新，但实测内存与帧率表现更差，渲染问题更多 |

在界面上勾选「使用旧版内核 11.28.3」即可切换（下次启动生效）。**默认已经勾选**，因为这个版本实测快 2–3 倍且不会崩。
推荐使用旧内核搭配DLSS
### 2. 接入 DLSS（按显卡自动判断）

- 引擎通过 **NVIDIA Streamline** 调用 DLSS，组件放在 `engine\streamline\`（NVIDIA 官方 GitHub 发布包，含 `nvngx_dlss.dll`、`sl.interposer.dll` 等，附原始许可证）。
- **只对 NVIDIA 显卡开放**：厂商由显卡设备 ID（`VEN_10DE`）判断，不看你改写的 `DeviceDesc`。
- 实测证据：游戏进程里 `sl.interposer.dll` + `nvngx_dlss.dll` + `nvngx_dlssg.dll` 全部加载；窗口标题显示 `8 fps (frame gen 16 fps)`，帧生成倍率稳定 ~2 倍。

### 3. 游戏内 F1 菜单汉化

F1 DLSS设置菜单现已完全汉化。
演示图片<img width="983" height="892" alt="image" src="https://github.com/user-attachments/assets/45046380-f292-4ee2-8fb9-9a3ae4a71b64" /><img width="995" height="886" alt="image" src="https://github.com/user-attachments/assets/3038edfa-b8ca-4e18-86e6-d4d9955169eb" />



### 4. 三个实用工具

| 按钮 | 作用 |
|---|---|
| **一键修复运行库** | 检查 VC++ 2015-2022 x64 与 DirectX 12 组件；缺失时优先运行旁边的 `vc_redist.x64.exe`，否则打开微软官方下载页。不会偷偷下载 |
| **复制诊断信息** | 版本、系统、内存/提交上限、显卡、处理器、评级、预设、三项开关、游戏目录、内核大小、管线账簿大小、运行库状态，一次性进剪贴板 |
| **F1 菜单中文对照** | 打开离线对照表（`F1菜单中文对照.txt`），进不了游戏时也能查每一项的意思 |

### 5. 鼠标与键盘

- `WASD` 移动，`Mouse1` 开火，`Mouse2` 瞄准，`Sensitivity = 0.135`
- 鼠标位移折成"站立手柄"的右摇杆（游戏真正读的轴），不是独立鼠标设备
- 11.29.1 自带原生 1:1 鼠标钩子，勾选「鼠标视角」时会自动关掉它，保证两个内核手感一致

### 6. 内存占用

| 指标 | 实测 |
|---|---|
| 常驻工作集 | **0.08 MB** |
| 私有内存 | **1.99 MB** |
| 启动瞬时峰值 | 14.3 MB（加载系统 DLL 造成） |

做法：启动后与每 10 秒把自身工作集归还系统；空闲的启动器不占页面。


## 实测数据（作者测试机器为 RTX 4090 Laptop 16GB / 16GB 内存 / i9-13950HX）

进入游戏世界后每 5 秒采样，帧率取自游戏窗口自身的报数：

| 内核 | 配置 | 真实 fps（中位 / 范围） | 呈现 fps | 私有提交峰值 | 物理可用最低 |
|---|---|---|---|---|---|
| **11.28.3** | **DLSS** | 8（5–10） | **16**（帧生成 2×） | 20.4 GB | 204 MB |
| 11.28.3 | FSR | 11（5–16） | 11（无帧生成） | 23.4 GB | 136 MB |
| 11.29.1 | DLSS | 4（1–9） | 8 | 28.8 GB | 16 MB |
| 11.29.1 | FSR | 8（0–26） | 8（无帧生成） | 27.8 GB | 6 MB |

仅供参考 大家可以根据自身情况自行搭配

## 使用

1. 解压到任意目录（最好为纯英文的短路径）。
2. 双击 `ViceBox.exe`。
3. 点「浏览…」选游戏根目录。
4. 保持默认（自动预设 + 旧版内核 + DLSS），点「启动游戏」。
5. 游戏里按 **F1** 打开设置菜单（中文）。

**第一次使用建议**：先按「一键修复运行库」确认组件齐全；16GB（及以下）内存的机器按界面上的提示把虚拟内存设为「最小 32768 MB / 最大 49152 MB」。

## 运行截图
<img width="664" height="725" alt="testscreenshot" src="https://github.com/user-attachments/assets/ead8d526-be06-4e57-9819-c8bde5657193" />


## 目录结构

```
ViceBox.exe                  启动器（243 KB）
ViceBox.ini                  你的设置（首次运行后生成）
ViceBox.ini.example          设置说明
F1菜单中文对照.txt           离线对照表
screenshot.png / testscreenshot.png   界面截图

engine\
  victory-release.exe        当前内核 11.29.1
  victory-diag.exe           诊断内核（上游 diag 构建有编译错误，当前等同 release）
  bindings.ini               鼠标键盘绑定
  1128\victory.exe           旧版内核 11.28.3（默认使用）
  streamline\                NVIDIA Streamline + DLSS（按 NVIDIA 许可）
  source\                    两版内核的完整源码 zip

ffx\                         AMD FidelityFX 组件（FSR 用）
saves-backup\                存档备份
src\ + Cargo.toml            启动器源码
```

## 常见问题

**进游戏黑屏或纯色加载？**
正常，首次加载管线要几十秒。载入后按手柄 A / 键盘 Enter。

**加载到一半闪退？**
先看虚拟内存是否 ≥48 GB；16GB 内存机器把预设切到「最低配 · 省内存优先」，或直接勾「使用旧版内核 11.28.3」。

**画面全紫 / 贴图缺失？**
显存不足。确认主机档是 Series S，并检查预设有没有超过本机显存。

**DLSS 选项是灰的 / 提示缺组件？**
只有 NVIDIA 卡能用。确保`engine\streamline\` 里必须有 sl.interposer.dll 与 nvngx_dlss.dll。

**FSR 勾了没变化？**
本作+这版引擎下FSR不生效（引擎把 FSR 挂在 DLSS 之下）N卡请用 DLSS。需等待后续更新支持。

**F1 菜单里有没汉化的词？**
若上游新增了条目，会按英文显示，反馈给作者即可补上。

**鼠标不动？**
确认勾了「鼠标视角」，且 `engine\bindings.ini` 存在；游戏窗口需在前台。


## 开源协议与致谢

本项目遵循 **GNU General Public License v3.0 (`GPL-3.0`)**，完整协议见根目录 `LICENSE`。

- 启动器外壳、16GB 硬件自适应调度层、中文菜单的点阵字库与文案：**`@Swimmer`**（源码在根目录 `src\`）。
- `engine\` 下的内核编译自 **[TaynanGT/Vice-Tay](https://github.com/TaynanGT/Vice-Tay)** 与 **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**（基于 Marvisak/VIctory 等上游成果）。两版内核的完整源码随包放在 `engine\source\`。
- `engine\streamline\` 为 NVIDIA 官方 Streamline SDK 发布包，按 NVIDIA 自身许可证分发（许可证文件随附其中）。
- `ffx\` 为 AMD FidelityFX 组件，按 AMD 自身许可证分发。
- 特别感谢一位神秘绿葱的付出、我的小鲸鱼 以及一直支持我的各位。衷心感谢大家。


*编写于 UTC+8 2026.11.27（v1.0）、2026.11.30（v1.2.5）*
*Copyright (C) 2026 @Swimmer*
