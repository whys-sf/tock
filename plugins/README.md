# Tock 插件

这个文件夹存放所有插件模块。每个插件一个子目录：

| 目录 | 类型 | 说明 |
| --- | --- | --- |
| `daily-task-summary/` | 内置（Rust 模块 + `plugin.json`） | 每天 17:30（可改为 05:30 等）调用 AI 撰写今日任务完成总结，弹提示与总结弹框；需要先配置 `设置 › AI`；同样编译内嵌 |
| `echo-daily-report/` | 外部（命令插件示例） | 复制到 `~/Library/Application Support/Tock/plugins/` 后，在插件市场点「重新扫描」即可加载 |
| `template-plugin/` | 可下载的基础模板 | 在插件市场点「下载模板」会写入应用数据目录的 `plugins/plugin-template/` 并重新扫描；演示 `toast` / `dialog` / `storage` 宿主接口 |

## 新增内置插件

1. 在这里新建目录，放入 `plugin.json`（schema 1）和 `mod.rs`；
2. `mod.rs` 提供 `manifest()`（解析同目录 `plugin.json` 并标记 bundled）和插件的运行逻辑；
3. 在 `src/plugins.rs` 里用 `#[path = "../plugins/<目录>/mod.rs"]` 声明模块，加入 `bundled()`，并在 `execute` 中按 `runtime.name` 分发。

## 外部插件

外部插件不需要重新编译 Tock：把包含 `plugin.json` 的文件夹放进应用数据目录的 `plugins/`（macOS 为 `~/Library/Application Support/Tock/plugins/`），manifest 的 `runtime` 使用 `{"type":"command","program":...,"args":[...]}`。宿主通过 stdin 传入工作记录 JSON，程序向 stdout 输出 `{"report":"..."}` 或纯文本即可。完整格式与示例见仓库根目录 `README.md` 的「插件市场 → 外部插件」和 `echo-daily-report/`。
