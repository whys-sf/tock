#!/usr/bin/env python3
import json
import sys

request = json.load(sys.stdin)
date = request["date"]
config = request.get("config", {})
title = config.get("title") or "Daily Report"
tasks = request.get("tasks", [])
done = [task for task in tasks if task.get("completed_on") == date]
open_tasks = [task for task in tasks if not task.get("done")]

lines = [f"{title} · {date}", "", "今日完成:"]
lines += [f"- {task['title']}（{task['project']}）" for task in done] or ["- 无"]
lines += ["", "进行中:"]
lines += [f"- {task['title']}（{task['project']}）" for task in open_tasks[:8]] or ["- 无"]
print(json.dumps({"report": "\n".join(lines)}, ensure_ascii=False))
