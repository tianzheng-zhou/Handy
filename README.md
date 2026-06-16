# Handy-Qwen3.5-Omni

**[Handy](https://github.com/cjpais/Handy) 社区扩展版 — 新增通义千问 Qwen3.5-Omni 云端语音识别支持**

> 本项目 fork 自 [cjpais/Handy](https://github.com/cjpais/Handy)，保留了 Handy 的全部离线功能，并在此基础上增加了阿里云百炼平台 Qwen-Omni 云端 ASR 能力。感谢原作者 [CJ Pais](https://github.com/cjpais) 的出色工作。

## 与上游 Handy 的区别

本项目在上游 Handy 的基础上新增了以下功能：

- **云端语音识别** — 通过阿里云百炼 DashScope API 接入 Qwen3.5-Omni Plus / Flash 模型
- **中文简繁体控制** — 选择语言为中文时，可指定输出简体或繁体，避免模型随机切换
- **多区域支持** — 支持北京（中国内地）和新加坡（国际）两个接入区域，API Key 按区域独立保存
- **完全兼容** — 所有 Handy 原有的离线功能（Whisper / Parakeet 本地模型）均保留不变

云端模型与本地模型在同一个模型列表中并列显示，切换模型即可在本地推理和云端 ASR 之间自由切换，无需额外配置。

## 云端 ASR 配置指南

### 1. 获取 DashScope API Key

1. 注册 / 登录 [阿里云百炼控制台](https://bailian.console.aliyun.com/)
2. 在控制台中创建 API Key

### 2. 在应用中配置

1. 打开 Handy 设置 → **模型** 页面
2. 顶部会显示 **「云端 ASR（百炼 DashScope）」** 设置区域
3. 选择接入区域：**北京（中国内地）** 或 **新加坡（国际）**
4. 输入对应区域的 DashScope API Key
5. 在模型列表中选择云端模型：
   - **Qwen3.5-Omni Plus (Cloud)** — 精度更高，速度较慢
   - **Qwen3.5-Omni Flash (Cloud)** — 速度更快，成本更低

配置完成后，正常使用快捷键录音即可。音频会经过 VAD 静音过滤后，编码为 WAV 发送到 DashScope API 进行识别。

### 3. 语言设置

- 选择 **中文（简体）** 或 **中文（繁体）** 可以控制输出字符类型
- 支持翻译功能：开启后会将识别结果翻译为英文输出
- 也支持其他语言的语音识别（与 Whisper 模型支持的语言列表相同）

## 快速开始

### 安装

从本仓库的 [Releases](https://github.com/tianzheng-zhou/Handy-Qwen3.5-Omni/releases) 页面下载适合你平台的安装包。

支持的平台：

- **macOS**（Intel 和 Apple Silicon）
- **Windows**（x64）
- **Linux**（x64）

### 基本使用

1. 安装并启动应用，授予必要的系统权限（麦克风、辅助功能）
2. 在设置中配置快捷键
3. 按下快捷键开始录音，松开后自动转录
4. 转录结果会自动粘贴到当前焦点所在的文本框

## 工作原理

1. **按下** 可配置的全局快捷键开始 / 停止录音（也支持按住说话模式）
2. **说话** 时应用实时录制音频
3. **松开** 后，音频经过 VAD 静音过滤，发送到转录引擎处理
4. **获得** 转录文本，自动粘贴到当前应用

### 转录引擎

| 引擎 | 类型 | 说明 |
|------|------|------|
| Whisper (Small / Medium / Turbo / Large) | 本地 | GPU 加速，支持多语言 |
| Parakeet V3 | 本地 | CPU 优化，自动语言检测 |
| **Qwen3.5-Omni Plus (Cloud)** | 云端 | 阿里云百炼，精度最高 |
| **Qwen3.5-Omni Flash (Cloud)** | 云端 | 阿里云百炼，速度更快 |

## 从源码构建

### 前置要求

- [Rust](https://rustup.rs/)（最新稳定版）
- [Bun](https://bun.sh/) 包管理器

### 构建步骤

```bash
# 安装依赖
bun install

# 下载 VAD 模型
mkdir -p src-tauri/resources/models
curl -o src-tauri/resources/models/silero_vad_v4.onnx https://blob.handy.computer/silero_vad_v4.onnx

# 开发模式运行
bun run tauri dev

# 构建生产版本
bun run tauri build
```

平台特定的构建要求请参考 [BUILD.md](BUILD.md)。

## 调试模式

按下以下快捷键可打开调试面板：

- **macOS**: `Cmd+Shift+D`
- **Windows / Linux**: `Ctrl+Shift+D`

## CLI 参数

支持通过命令行参数控制正在运行的实例：

```bash
handy --toggle-transcription    # 切换录音开/关
handy --toggle-post-process     # 切换录音（带后处理）开/关
handy --cancel                  # 取消当前操作
handy --start-hidden            # 启动时不显示主窗口
handy --no-tray                 # 启动时不显示托盘图标
handy --debug                   # 启用调试模式（详细日志）
```

> **macOS 提示：** 以 app bundle 安装时，需要直接调用二进制文件：
> ```bash
> /Applications/Handy.app/Contents/MacOS/Handy --toggle-transcription
> ```

## 已知问题

### Whisper 模型崩溃

Whisper 模型在某些系统配置下可能崩溃（Windows 和 Linux），并非所有系统都会出现。

### Linux 注意事项

**文本输入工具：**

| 显示服务器 | 推荐工具 | 安装命令 |
|-----------|---------|---------|
| X11 | `xdotool` | `sudo apt install xdotool` |
| Wayland | `wtype` | `sudo apt install wtype` |
| 通用 | `dotool` | `sudo apt install dotool`（需要 `input` 用户组） |

**其他注意事项：**

- 运行时依赖 `libgtk-layer-shell.so.0`，需要安装对应的系统包（Ubuntu/Debian: `libgtk-layer-shell0`，Fedora: `gtk-layer-shell`，Arch: `gtk-layer-shell`）
- 录音浮窗在 Linux 上默认禁用（`Overlay Position: None`），因为某些合成器会将其视为活动窗口导致粘贴失败
- 如果应用启动有问题，可尝试设置环境变量 `WEBKIT_DISABLE_DMABUF_RENDERER=1`
- Wayland 下的全局快捷键需要通过桌面环境配置，使用 CLI 参数作为命令（参见上方 CLI 参数部分）

详细的 Linux 故障排除请参考上游文档：[Handy Troubleshooting](https://github.com/cjpais/Handy#troubleshooting)

## 模型手动安装

如果你的网络环境无法自动下载模型（代理、防火墙等），可以手动下载并安装。

### 模型存放路径

- **macOS**: `~/Library/Application Support/com.pais.handy/models/`
- **Windows**: `C:\Users\{用户名}\AppData\Roaming\com.pais.handy\models\`
- **Linux**: `~/.config/com.pais.handy/models/`

### Whisper 模型

直接将 `.bin` 文件放入 `models` 目录：

- Small (487 MB): `https://blob.handy.computer/ggml-small.bin`
- Medium (492 MB): `https://blob.handy.computer/whisper-medium-q4_1.bin`
- Turbo (1600 MB): `https://blob.handy.computer/ggml-large-v3-turbo.bin`
- Large (1100 MB): `https://blob.handy.computer/ggml-large-v3-q5_0.bin`

### Parakeet 模型

下载 `.tar.gz` 压缩包，解压后将目录放入 `models`：

- V2 (473 MB): `https://blob.handy.computer/parakeet-v2-int8.tar.gz` → 解压为 `parakeet-tdt-0.6b-v2-int8/`
- V3 (478 MB): `https://blob.handy.computer/parakeet-v3-int8.tar.gz` → 解压为 `parakeet-tdt-0.6b-v3-int8/`

> 云端模型（Qwen3.5-Omni）无需下载任何文件，只需配置 API Key 即可使用。

## 系统要求

**Whisper 模型：**
- macOS: M 系列或 Intel Mac
- Windows: Intel / AMD / NVIDIA GPU
- Linux: Intel / AMD / NVIDIA GPU（推荐 Ubuntu 22.04 / 24.04）

**Parakeet V3 模型：**
- 仅需 CPU，最低要求 Intel 第 6 代（Skylake）或同等 AMD 处理器
- 中端硬件约 5 倍实时速度

**Qwen3.5-Omni 云端模型：**
- 无本地硬件要求，需要网络连接和有效的 DashScope API Key

## 技术架构

基于 [Tauri 2.x](https://tauri.app/) 构建：

- **前端**: React + TypeScript + Tailwind CSS
- **后端**: Rust
- **核心库**: `whisper-rs`（Whisper 推理）、`cpal`（音频 I/O）、`vad-rs`（VAD）、`reqwest`（云端 API 调用）

## 致谢

- **[Handy](https://github.com/cjpais/Handy)** — 原始项目，由 [CJ Pais](https://github.com/cjpais) 创建，MIT 协议
- **[通义千问 Qwen-Omni](https://help.aliyun.com/zh/model-studio/qwen-omni)** — 阿里云多模态大模型
- **[Whisper](https://github.com/openai/whisper)** — OpenAI 语音识别模型
- **[whisper.cpp / ggml](https://github.com/ggerganov/whisper.cpp)** — 跨平台 Whisper 推理加速
- **[Silero VAD](https://github.com/snakers4/silero-vad)** — 轻量级语音活动检测
- **[Tauri](https://tauri.app/)** — Rust 桌面应用框架

## 许可证

MIT License — 详见 [LICENSE](LICENSE) 文件。
