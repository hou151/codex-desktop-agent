# Codex Desktop

> 独立桌面版 Codex 客户端。当前版本以 Codex 为核心，后续会继续接入
> Claude Code，并保持 Codex 与 Claude Code 的配置、会话和运行目录相互独立。

Codex Desktop 使用 Rust 和 `egui/eframe` 构建，支持 API Key 和 ChatGPT
账号授权。它不是 VS Code 插件，也不会与 VS Code Codex 的工作目录混用。

## 下载

公开下载地址：

- 最新版本：<https://github.com/hou151/codex-desktop-agent/releases/latest>

当前 `v0.1.0` 提供 3 个安装包：

```text
codex-desktop_0.1.0_ubuntu22.04_amd64.deb
codex-desktop_0.1.0_ubuntu24.04_amd64.deb
codex-desktop_0.1.0_windows10-11_x64_setup.exe
```

源码放在仓库里，安装包放在 GitHub Releases，方便直接下载。

## 功能状态

| 功能 | 状态 |
| --- | --- |
| Codex 桌面聊天 | 可用 |
| API Key 授权 | 可用 |
| ChatGPT 账号授权 | 可用 |
| 企业微信机器人桥接 | 可用 |
| Ubuntu 安装包 | 可用 |
| Windows 10/11 安装包 | 可用 |
| Claude Code | 规划中 |

## 界面预览

### 登录界面

可选择 API Key 登录或 ChatGPT 账号登录。API Key 模式支持填写自定义接口地址。

<p align="center">
  <img src="assets/screenshots/login.png" alt="Codex Desktop 登录界面" width="900">
</p>

### 主界面

进入后可以选择模型、推理强度、访问权限，并在底部输入框中与 Codex 对话。

<p align="center">
  <img src="assets/screenshots/main.png" alt="Codex Desktop 主界面" width="900">
</p>

## 目录结构

```text
codex-desktop-agent/
├── README.md
├── Cargo.toml
├── Cargo.lock
├── src/
├── scripts/
├── packaging/
└── assets/
    └── screenshots/
```

- `src/`：桌面端和企业微信桥接源码。
- `scripts/`：Ubuntu 和 Windows 本机构建脚本。
- `packaging/`：图标、默认 Skills、Windows 安装器配置等发布资源。
- `assets/screenshots/`：README 截图。
- `dist/`：本地构建时的安装包输出目录，不提交到 git，发布时上传到 Release。

## Ubuntu 本机编译

适用于 Ubuntu 22.04 或 Ubuntu 24.04。

### 1. 安装依赖

```bash
sudo apt update
sudo apt install -y \
  binutils \
  build-essential \
  ca-certificates \
  cmake \
  curl \
  desktop-file-utils \
  dpkg-dev \
  fonts-noto-cjk \
  git \
  pkg-config \
  xz-utils
```

安装 Rust：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

安装完成后关闭并重新打开终端，然后执行：

```bash
rustup default stable
```

### 2. 生成 Ubuntu 安装包

```bash
./scripts/build-deb.sh
```

脚本会输出：

```text
dist/codex-desktop_0.1.0_amd64.deb
```

发布时按当前系统版本重命名：

```bash
mv dist/codex-desktop_0.1.0_amd64.deb \
  dist/codex-desktop_0.1.0_ubuntu24.04_amd64.deb
```

如果是在 Ubuntu 22.04 本机编译，则改成：

```bash
mv dist/codex-desktop_0.1.0_amd64.deb \
  dist/codex-desktop_0.1.0_ubuntu22.04_amd64.deb
```

## Windows 本机编译

适用于 Windows 10/11 x64。

### 1. 安装依赖

需要安装：

- Rust 和 `rustup`
- Node.js 22 或更新版本
- NSIS
- Git for Windows

PowerShell 中执行：

```powershell
rustup target add x86_64-pc-windows-msvc
winget install OpenJS.NodeJS.LTS
winget install NSIS.NSIS
```

### 2. 生成 Windows 安装包

```powershell
.\scripts\build-windows-installer.ps1
```

脚本会输出：

```text
dist/codex-desktop_0.1.0_windows-x64_setup.exe
dist/codex-desktop_0.1.0_windows-x64.zip
```

发布时可重命名为：

```text
dist/codex-desktop_0.1.0_windows10-11_x64_setup.exe
dist/codex-desktop_0.1.0_windows10-11_x64.zip
```

## 安装

从 Release 下载对应平台的安装包后：

Ubuntu 24.04：

```bash
sudo apt install ./codex-desktop_0.1.0_ubuntu24.04_amd64.deb
```

Ubuntu 22.04：

```bash
sudo apt install ./codex-desktop_0.1.0_ubuntu22.04_amd64.deb
```

Windows 10/11：

```text
codex-desktop_0.1.0_windows10-11_x64_setup.exe
```

## 发布前检查

```bash
cargo fmt --check
cargo check --bins
cargo test
```

检查安装包：

```bash
ls -lh dist/
dpkg-deb -I dist/codex-desktop_0.1.0_ubuntu24.04_amd64.deb
```

## 发布方式

- GitHub 仓库保存源码、文档和截图。
- GitHub Release 保存可直接下载安装的二进制安装包。
- 用户也可以克隆源码后，按上面的 Ubuntu 或 Windows 步骤自行重新构建。
