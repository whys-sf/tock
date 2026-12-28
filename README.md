<div align="center">
  <img src="assets/icon-256.png" width="84" alt="Tock">
  <h1>Tock</h1>
  <p>按项目整理的本地优先待办应用，用 Rust 和 CPUI 打造，纯 CPU 渲染。</p>
  <p>
    <a href="#功能">功能</a> ·
    <a href="#快捷键">快捷键</a> ·
    <a href="#快速开始">快速开始</a> ·
    <a href="#打包-macos-应用">打包</a> ·
    <a href="#代码结构">代码结构</a>
  </p>
  <p>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.89%2B-orange.svg" alt="Rust 1.89+"></a>
    <a href="https://github.com/DEEIX-AI/cpui"><img src="https://img.shields.io/badge/UI-CPUI%200.4-2ea44f.svg" alt="CPUI 0.4"></a>
    <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-blue.svg" alt="macOS, Windows, Linux">
  </p>
</div>

Tock 是一个桌面待办应用：所有任务按项目分组，每个项目有自己的待办和进度，互不打扰。它基于 [CPUI](https://github.com/DEEIX-AI/cpui) 构建原生窗口，不依赖 GPU，也没有浏览器内核，数据全部保存在本机的一个 JSON 文件里。

<p>
  <img src="docs/screenshot-light.png" width="49%" alt="任务列表（浅色）">
  <img src="docs/screenshot-dark.png" width="49%" alt="任务列表（深色）">
</p>

<p>
  <img src="docs/screenshot-style-board.png" width="49%" alt="看板">
  <img src="docs/screenshot-style-bento.png" width="49%" alt="浮岛布局">
</p>

<p>
  <img src="docs/screenshot-projects.png" width="32%" alt="所有项目">
  <img src="docs/screenshot-theme-kyoto.png" width="32%" alt="主题 · 京都夜雨">
  <img src="docs/screenshot-settings.png" width="32%" alt="外观设置">
</p>

## 功能

- **按项目分类**：每个项目有名称、颜色和可选简介；「所有项目」总览用卡片展示进度，支持新建、重命名、删除项目，删除后可撤销。
- **任务**：快速添加、连续录入，任务详情支持标题、备注、项目、截止日期、优先级与完成状态；右键菜单可完成、改优先级、移到项目或删除。任务详情里可以随时提交**跟进记录**，按日期和时间倒序保存在任务中，列表与看板卡片显示跟进条数，搜索也会匹配跟进内容。
- **多种视图**：全部待办、今天（含逾期）、即将到来、已完成、所有项目，以及任意项目视图。
- **看板**：待办 / 进行中 / 已完成三列卡片墙，支持开始 / 暂停 / 完成、项目筛选与列内添加，可搭配右侧统计栏。
- **外观与主题**：6 个一键风格预设、多种材质皮肤、浮岛布局、动态壁纸与 6 套内置主题包（京都夜雨 / 深海微光 / 晴日温室 / 极光雪原 / 落日余烬 / 樱雪），也支持导入自定义主题。
- **设置窗口**：`⌘,` 打开独立设置窗口，包含通用 / 外观 / 宠物 / AI / 数据 / 快捷键 / 关于，支持跨分类搜索设置项。
- **桌宠**：可选的桌面宠物窗口，10 只随包精选动画宠物，支持拖拽移动、点击快速记录待办、上传自己的宠物 ZIP，以及每天 09:00 的到期提醒。
- **插件市场**：安装、配置、启用、停用与卸载插件；内置「每日任务总结」插件，也支持外部插件目录与命令插件。
- **本地优先**：数据保存在本机 JSON 文件中，改动后立即原子写入，不联网、不登录；损坏的文件会另存为 `*.corrupt.json`。
- **托盘常驻**：关闭窗口默认最小化到系统托盘，可从托盘重新打开或退出；也支持 `⌘Q` 完全退出。
- **键盘友好**：常用操作都有快捷键，并支持命令面板。

## 快捷键

| 操作 | 快捷键 |
| --- | --- |
| 快速添加任务 | `⌘N` |
| 打开完整的新建面板 | `⇧⌘N` |
| 搜索任务 | `⌘F` |
| 切换视图：全部 / 今天 / 即将到来 / 已完成 / 所有项目 | `⌘1` / `⌘2` / `⌘3` / `⌘4` / `⌘5` |
| 撤销上一次移除 | `⌘Z` |
| 打开设置 | `⌘,` |

（Windows 与 Linux 上以 `Ctrl` 代替 `⌘`。）

## 下载安装

从 [Releases](https://github.com/whys-sf/tock/releases) 下载对应平台的安装包：

| 平台 | 文件 | 使用方式 |
| --- | --- | --- |
| macOS（Apple Silicon / Intel） | `Tock-*-macOS-universal.dmg` 或 `.zip` | 打开 dmg，把 Tock 拖进「应用程序」 |
| Windows（x64） | `Tock-*-Windows-x64.zip` | 解压后运行 `Tock.exe` |
| Linux（x64） | `tock_*_amd64.deb` 或 `Tock-*-Linux-x64.tar.gz` | `sudo dpkg -i tock_*.deb`，或解压后运行 `tock` |

## 快速开始

需要 Rust 1.89 或更新版本。

```bash
cargo run --release
```

首次运行会在应用数据目录创建 `tock.json`，并写入几条示例任务：

| 系统 | 位置 |
| --- | --- |
| macOS | `~/Library/Application Support/Tock/tock.json` |
| Windows | `%APPDATA%\Tock\tock.json` |
| Linux | `$XDG_DATA_HOME/tock/tock.json`，否则 `~/.local/share/tock/tock.json` |

设置环境变量 `TOCK_DATA_DIR` 可以把数据放到指定目录：

```bash
TOCK_DATA_DIR=/tmp/tock-demo cargo run --release
```

## 设置与 AI

- 设置窗口在 macOS 上隐藏系统标题栏，使用原生圆角、阴影和左上角红绿灯；左侧分类栏，右侧分组卡片，改动立即生效并写回 `tock.json`。
- AI 页支持电信 AI 网关、DeepSeek、OpenAI、Ollama 本地与自定义 OpenAI 兼容服务，可填写服务地址、API 密钥和模型，并直接「测试连接」。
- API 密钥只保存在本机的 `tock.json` 中，不会进入源码或仓库。
- AI 能力用于插件（如每日任务总结）和主题生成。

## 插件市场

侧栏「插件市场」提供插件列表与详情页，每个插件可安装、配置、启用 / 停用、卸载并立即运行；「运行记录」按时间倒序保存最近 30 次手动或定时执行的结果。

内置插件「每日任务总结」每天 17:30 汇总当天完成的任务并提示。外部插件把文件夹放入应用数据目录的 `plugins/` 后点「重新扫描」即可加载；格式见 [`plugins/README.md`](plugins/README.md) 与 [`plugins/API.md`](plugins/API.md)。

## 打包 macOS 应用

```bash
./scripts/package-macos.sh
```

脚本会构建 arm64 + x86_64 通用二进制，组装成 `Tock.app`，做 ad-hoc 签名，并输出到 `dist/`：

| 文件 | 说明 |
| --- | --- |
| `dist/Tock.app` | 应用本体，可直接拖进「应用程序」 |
| `dist/Tock-0.3.35-macOS-universal.zip` | 压缩包，解压即得 `Tock.app` |
| `dist/Tock-0.3.35-macOS-universal.dmg` | 磁盘映像，内含 `Tock.app` 与「应用程序」快捷方式 |

需要 Xcode 命令行工具，以及两个 Rust 目标：

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

应用只做了 ad-hoc 签名，经浏览器下载到其他电脑后首次打开可能需要右键选择「打开」，或执行 `xattr -dr com.apple.quarantine /Applications/Tock.app`。系统要求 macOS 13 及以上。

## 代码结构

```
src/
  main.rs       入口：读取数据，以 CPUI 后台模式启动
  app.rs        应用状态与界面：列表、看板、设置窗口、桌宠、对话框、提示条
  model.rs      数据模型：任务、项目、视图、搜索、删除恢复与 JSON 读写
  settings.rs   偏好设置与旧配置迁移
  style.rs      视觉风格令牌与预设（材质、布局、背景、强调色）
  theme.rs      Winc 主题与主题包配色、对比度校正
  theme_pack.rs 主题包数据、外部主题扫描与自定义壁纸
  wallpaper.rs  动态壁纸 CPU 渲染（6 个场景）
  pet.rs        桌宠布局与提醒判定
  pet_sheet.rs  雪碧图宠物解码、动作映射与 ZIP 导入
  ai.rs         OpenAI 兼容客户端
  plugins.rs    插件市场与运行时、调度与运行记录
  tray.rs       系统托盘
  i18n.rs       中英文文案
  art.rs        自绘内容：复选框、缩略图、空状态插画
  mac_window.rs macOS 窗口细节
assets/         应用图标与 10 只随包宠物雪碧图
themes/         6 套内置主题包
plugins/        内置插件、示例插件与插件模板
scripts/        图标生成与 macOS 打包脚本
tests/          界面交互测试、AI 连通性检查与预览图生成
```

数据流很简单：`Tock::ui` 每帧根据 `Store` 描述整个界面，控件的返回值和 `ui.action(Command::…)` 直接驱动状态变化，每次改动调用 `persist` 写盘。没有虚拟 DOM，也没有额外的状态同步层。

## 测试

```bash
cargo test
cargo clippy --all-targets
cargo fmt --check
```

界面测试使用 CPUI 自带的 `cpui-test`：不打开窗口，按角色与名称找到控件，像用户一样点击、输入和按快捷键，再检查状态与界面。预览图生成与真实 AI 连通性检查是忽略测试，按需运行。

## 与 Winc 的关系

- **相同的技术底座**：Rust、CPUI 的 Immediate Mode 界面与 CPU 渲染器（`cpui 0.4.3`）。
- **相同的取舍**：数据模型与界面分离，按值传递状态、在调用处直接处理交互；界面只重绘发生变化的部分；保持单二进制、轻量、启动即用。
- **独立的业务代码**：Tock 没有复用 [Winc](https://github.com/DEEIX-AI/Winc) 的编辑器代码，只借鉴了它的结构与工程气质；应用围绕待办场景从零编写。

## 目前不包含

- 重复任务、系统通知、子任务、附件；
- 拖拽排序、项目的截止日期或归档；
- 云同步、多设备或多人协作；
- 基于 AI 的任务改写；
- 多窗口。

## 致谢

- [CPUI](https://github.com/DEEIX-AI/cpui)：原生 CPU 渲染 UI 框架
- [Winc](https://github.com/DEEIX-AI/Winc)：工程结构与设计参考
- [chatgptpet.com](https://www.chatgptpet.com/#/library)：随包精选宠物素材