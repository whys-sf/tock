//! Built-in plugin: AI daily task summary.
//!
//! Runs at the configured time (default 17:30), collects today's work record with the shared
//! tasks digest and asks the configured AI service for a rich, natural-language summary. The
//! summary is shown as a toast, an optional modal dialog, the plugin's last result and in the
//! global run history.

use std::collections::BTreeMap;

use cpui::Date;

use crate::model::Store;
use crate::settings::Lang;

use super::{PluginAction, PluginManifest, PluginRunOutcome, ToastLevel, tr, work_digest};

pub const RUNTIME: &str = "daily_task_summary";

/// The bundled manifest, read from this folder's `plugin.json`.
pub fn manifest() -> PluginManifest {
    let mut manifest: PluginManifest =
        serde_json::from_str(include_str!("plugin.json")).expect("valid bundled plugin.json");
    manifest.bundled = true;
    manifest.dir = None;
    manifest
}

/// The system and user prompts for the AI summary, or `None` when there is no work record.
pub(super) fn summary_prompt(store: &Store, today: Date, lang: Lang) -> Option<(String, String)> {
    let digest = work_digest(store, today, lang);
    if digest.is_empty() {
        return None;
    }
    let zh = lang == Lang::Zh;
    let system = if zh {
        "你是一名细心的工作助理。请根据用户提供的 Tock 待办与完成记录，写一份自然、有重点的中文「今日任务总结」。要求：1）先概括今天的整体完成情况与节奏；2）点出主要成果与进展（结合项目、优先级、备注），不要机械逐条罗列；3）简要说明仍在推进的重点和明日可着手的建议；4）只基于给出的记录，不编造未出现的工作；5）使用纯文本，不要 Markdown 代码块，控制在 3 到 5 段以内。"
    } else {
        "You are a thoughtful work assistant. Using only the Tock task and completion record below, write a natural, insightful daily task summary. Start with today's overall progress, highlight the key outcomes and momentum (using project, priority and notes context) instead of mechanically listing every item, then mention what is still in progress and one or two practical suggestions for tomorrow. Do not invent work that is not in the record. Plain text, no Markdown fences, three to five short paragraphs."
    };
    let prompt = format!(
        "{}\n\n{}\n\n{}",
        if zh {
            format!("日期：{today}。请写今天的任务完成总结。")
        } else {
            format!("Date: {today}. Write today's task completion summary.")
        },
        if zh {
            "任务记录："
        } else {
            "Work record:"
        },
        digest
    );
    Some((system.to_string(), prompt))
}

/// Runs the plugin: build the prompt from Tock's work record, ask the configured AI model for
/// a rich text summary and queue a toast and an optional dialog with the result.
pub(super) fn run(
    settings: &BTreeMap<String, String>,
    store: &Store,
    today: Date,
    lang: Lang,
) -> PluginRunOutcome {
    let Some((system, prompt)) = summary_prompt(store, today, lang) else {
        return PluginRunOutcome {
            ok: false,
            status: tr(
                lang,
                "Tock 中没有可总结的待办或已完成记录",
                "No tasks or completed work record in Tock to summarize",
            ),
            report: String::new(),
            actions: Vec::new(),
        };
    };
    let ai = &store.settings.ai;
    if ai.api_url.trim().is_empty() || ai.model.trim().is_empty() {
        return PluginRunOutcome {
            ok: false,
            status: tr(
                lang,
                "请先在 设置 › AI 填写服务地址和模型",
                "Set the service URL and model in Settings › AI first",
            ),
            report: String::new(),
            actions: Vec::new(),
        };
    }
    let report = match crate::ai::complete(&ai.api_url, &ai.api_key, &ai.model, &system, &prompt) {
        Ok(report) => report,
        Err(error) => {
            return PluginRunOutcome {
                ok: false,
                status: tr(lang, "AI 生成总结失败：", "AI summary generation failed: ") + &error,
                report: String::new(),
                actions: Vec::new(),
            };
        }
    };
    let mut actions = vec![PluginAction::Toast {
        level: ToastLevel::Success,
        message: tr(lang, "今日任务总结已生成", "Daily task summary ready"),
    }];
    if settings.get("show_dialog").map(String::as_str) != Some("no") {
        actions.push(PluginAction::Dialog {
            title: tr(lang, "今日任务总结", "Daily Task Summary"),
            message: report.clone(),
            confirm: None,
        });
    }
    PluginRunOutcome {
        ok: true,
        status: tr(
            lang,
            "已由 AI 生成今日任务总结",
            "AI daily task summary ready",
        ),
        report,
        actions,
    }
}
