# Tock 插件接口清单（schema 1）

本文件面向插件开发者：列出宿主传给插件的数据、插件可以调用的宿主接口（actions）、以及对应权限。

## 1. 插件如何运行

- 内置插件：仓库 `plugins/<id>/` 下的 `plugin.json` + `mod.rs`，编译进 Tock。
- 外部插件：`<应用数据目录>/plugins/<folder>/plugin.json`（macOS：`~/Library/Application Support/Tock/plugins/`），`runtime.type = "command"`。
  Tock 在插件目录中启动 `runtime.program` + `runtime.args`，超时 `runtime.timeout_secs`（默认 60 秒）。

### 请求（stdin JSON）

```json
{
  "schema": 1,
  "date": "2026-12-24",
  "plugin": "my-plugin",
  "config": { "title": "My Daily Report" },
  "permissions": ["tasks.read", "ui.toast"],
  "tasks": [
    {
      "id": 1, "title": "给团队发周报", "notes": "附上本周进展",
      "project": "工作", "priority": "high", "due": "2026-12-24",
      "done": false, "created_at": 1700000000,
      "completed_at": 0, "completed_on": null
    }
  ],
  "projects": [{ "id": 1, "name": "工作", "description": "团队协作与季度目标" }],
  "ai": { "api_url": "https://…/v1", "model": "…", "api_key": "…" },
  "storage": { "runs": "3" }
}
```

- `tasks`、`projects`：只有声明 `tasks.read` 权限才会填入；否则为空数组。
- `ai`：只有声明 `ai.summarize` 权限才提供，否则为 `null`。
- `storage`：只有声明 `storage` 权限才提供该插件之前保存的键值，否则为空对象。
- `config`：在插件详情页填写并保存的设置项（`settings[].key` → 字符串值）。

### 响应（stdout）

```json
{
  "report": "日报正文（可以省略，如果只调用宿主接口）",
  "actions": [
    { "type": "toast", "level": "success", "message": "日报已生成" },
    { "type": "dialog", "title": "日报", "message": "今日完成 3 项", "confirm": "知道了" },
    { "type": "clipboard.write", "text": "要复制的文字" },
    { "type": "open_url", "url": "https://example.com" },
    { "type": "storage.set", "key": "runs", "value": "4" },
    { "type": "storage.delete", "key": "temp" }
  ]
}
```

- `report` 与 `actions` 至少提供一个；也可以直接输出 JSON 字符串或纯文本作为 `report`。
- 退出码非 0 或 stderr 非空时，作为失败原因显示在运行记录里。
- 一次运行最多 50 个 actions；actions 在程序退出后按顺序执行。
- 未在 manifest `permissions` 中声明的动作会被宿主忽略，并在运行状态后追加 `ignored: …`。

## 2. 宿主接口（Actions）清单

| `type` | 参数 | 权限 | 效果 |
| --- | --- | --- | --- |
| `toast` | `level`: `info`（默认）/ `success` / `warning` / `error`；`message`: 文本（必填） | `ui.toast` | 在 Tock 窗口底部显示一条提示条，过一会儿自动消失；多次调用按队列依次显示 |
| `dialog` | `title`: 标题（可选，默认 `Tock`）；`message`: 正文（必填）；`confirm`: 确认按钮文字（可选，默认 `OK`/`确定`） | `ui.dialog` | 弹出模态对话框，显示标题、正文和一个确认按钮（取消/确认都会关闭）；多个弹框按队列依次显示 |
| `clipboard.write` | `text`: 要复制的文本（必填） | `clipboard.write` | 写入系统剪贴板 |
| `open_url` | `url`: 仅支持 `http://`、`https://`、`mailto:` | `system.open_url` | 用系统默认程序打开链接 |
| `storage.set` | `key`、`value`（均为字符串） | `storage` | 保存到该插件自己的存储；下次运行的请求 `storage` 中可读到 |
| `storage.delete` | `key` | `storage` | 删除该插件存储中的键 |

## 3. 权限清单（manifest `permissions`）

| 权限 | 提供的宿主能力 |
| --- | --- |
| `tasks.read` | 请求中提供当前所有任务与项目信息 |
| `ai.summarize` | 请求中的 `ai` 提供当前 Tock 的 AI 服务地址、模型与密钥 |
| `storage` | `storage.set` / `storage.delete` 动作与请求中的 `storage` 键值空间 |
| `ui.toast` | `toast` 动作 |
| `ui.dialog` | `dialog` 动作 |
| `clipboard.write` | `clipboard.write` 动作 |
| `system.open_url` | `open_url` 动作 |

## 4. 插件目录与示例

- `plugins/echo-daily-report/`：最小外部命令插件示例。
- `plugins/template-plugin/`：带 `toast` / `dialog` / `storage` 演示的可运行模板；在插件市场点「下载模板」可下载到应用数据目录的 `plugins/plugin-template/`。
