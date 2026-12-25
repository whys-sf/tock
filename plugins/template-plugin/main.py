#!/usr/bin/env python3
"""Tock plugin template.

Tock starts this program in the plugin folder, writes one JSON request to stdin and reads
one JSON response from stdout. See ../API.md for every field and available host action.
"""

import json
import sys


def main() -> None:
    request = json.load(sys.stdin)
    date = request["date"]
    config = request.get("config", {})
    tasks = request.get("tasks", [])
    storage = request.get("storage", {})

    title = config.get("title") or "My Daily Report"
    completed = [task for task in tasks if task.get("completed_on") == date]
    open_tasks = [task for task in tasks if not task.get("done")]
    runs = int(storage.get("runs", "0")) + 1

    lines = [f"{title} · {date}", "", "已完成："]
    lines += [f"- {task['title']}（{task.get('project', '')}）" for task in completed] or ["- 无"]
    lines += ["", "进行中："]
    lines += [f"- {task['title']}（{task.get('project', '')}）" for task in open_tasks[:8]] or ["- 无"]
    report = "\n".join(lines)

    # Host interface calls, executed by Tock after this program returns. Each one needs the
    # matching permission in plugin.json; undeclared calls are ignored by the host.
    actions = [
        {"type": "toast", "level": "success", "message": f"{title}：今日完成 {len(completed)} 项"},
        {"type": "storage.set", "key": "runs", "value": str(runs)},
    ]
    if config.get("notify_dialog") == "yes":
        actions.append(
            {"type": "dialog", "title": title, "message": report, "confirm": "知道了"}
        )
    # More examples (add the permission to plugin.json first):
    # actions.append({"type": "clipboard.write", "text": report})
    # actions.append({"type": "open_url", "url": "https://example.com"})

    print(json.dumps({"report": report, "actions": actions}, ensure_ascii=False))


if __name__ == "__main__":
    main()
