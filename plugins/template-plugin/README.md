# Tock 插件模板

这是一个可直接运行的外部命令插件模板，演示：

- 从 stdin 读取 Tock 传来的请求 JSON（任务、项目、设置、插件存储等）；
- 向 stdout 输出 `report` 和 `actions`；
- 使用宿主接口：`toast`（界面提示）、`storage.set`（插件自己的键值存储），以及可选 `dialog`（弹框）。

## 使用

1. 在 Tock 的「插件市场」点「下载模板」，模板会被写到应用数据目录的 `plugins/plugin-template/`；
   也可以直接复制仓库里的 `plugins/template-plugin/` 到 `~/Library/Application Support/Tock/plugins/`（macOS）。
2. 在插件市场点「重新扫描」，列表里会出现 **Plugin Template**。
3. 点击进入详情，安装、填写设置后点「立即运行」，或启用每日定时任务。
4. 按 [API.md](../API.md) 修改 `plugin.json`（id、名称、权限、设置项、触发方式）和 `main.py`，
   点「重新扫描」即可看到修改；重新运行验证。

## 文件

- `plugin.json`：manifest（标识、名称、触发方式、权限、由宿主渲染的设置表单）。
- `main.py`：插件入口；Tock 读取 manifest 的 `runtime.program` / `args` 执行它。
- 详见 [API.md](../API.md)：请求字段、响应格式、宿主动作与权限清单。
