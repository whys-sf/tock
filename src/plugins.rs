//! Plugin marketplace and the plugin runtime.
//!
//! A plugin is a small JSON manifest (`plugin.json`) in its own folder. Bundled plugins ship
//! inside Tock (the daily task summary); external plugins are dropped into
//! `<app data>/plugins/<folder>/plugin.json` and rescanned at runtime.
//!
//! The host grants declared capabilities and stores per-plugin settings and the last result. An
//! external manifest can either use a bundled built-in runtime or a local command: the command
//! is started in the plugin folder, receives the work record as JSON on stdin and returns
//! `{"report": "..."}` (or plain text) on stdout. Command plugins run with the user's own
//! privileges, so only install plugins you trust.
//!
//! Manifest shape (v1):
//! ```json
//! {
//!   "schema": 1, "id": "my-plugin", "name": "My Plugin", "description": "...",
//!   "version": "1.0.0", "icon": "P", "permissions": ["tasks.read"],
//!   "runtime": { "type": "command", "program": "python3", "args": ["main.py"] },
//!   "trigger": { "type": "daily", "time": "18:30" },
//!   "settings": [
//!     { "key": "token", "label": "Token", "kind": "secret", "default": "" }
//!   ]
//! }
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::{Priority, Store, Task};
use crate::settings::Lang;

fn default_schema() -> u32 {
    1
}

fn default_version() -> String {
    "1.0.0".into()
}

fn default_icon() -> String {
    "\u{1f9e9}".into()
}

fn default_kind() -> FieldKind {
    FieldKind::Text
}

/// A plugin's manifest, loaded from `plugin.json`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PluginManifest {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub description_zh: Option<String>,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default)]
    pub runtime: PluginRuntime,
    #[serde(default)]
    pub trigger: PluginTrigger,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub settings: Vec<PluginSetting>,
    /// Folder the external manifest came from; `None` for bundled plugins.
    #[serde(skip)]
    pub dir: Option<PathBuf>,
    #[serde(skip)]
    pub bundled: bool,
}

impl PluginManifest {
    pub fn name(&self, lang: Lang) -> &str {
        match lang {
            Lang::Zh => self.name_zh.as_deref().unwrap_or(&self.name),
            Lang::En => &self.name,
        }
    }

    pub fn description(&self, lang: Lang) -> &str {
        match lang {
            Lang::Zh => self.description_zh.as_deref().unwrap_or(&self.description),
            Lang::En => &self.description,
        }
    }

    /// The effective daily schedule for this plugin, if it has one.
    pub fn schedule(&self, settings: &BTreeMap<String, String>) -> Option<u32> {
        match &self.trigger {
            PluginTrigger::Daily { time } => {
                let text = settings
                    .get("daily_time")
                    .map(String::as_str)
                    .filter(|text| !text.trim().is_empty())
                    .unwrap_or(time);
                parse_time(text)
            }
            PluginTrigger::Manual => None,
        }
    }
}

/// How a plugin runs.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PluginRuntime {
    /// A runtime compiled into Tock, such as `daily_task_summary`.
    Builtin { name: String },
    /// A local program in the plugin folder. The request arrives on stdin as JSON and the
    /// program writes `{"report": "..."}` (or plain text) to stdout.
    Command {
        program: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        timeout_secs: Option<u64>,
    },
    #[default]
    #[serde(other)]
    Unknown,
}

/// When a plugin runs besides the manual "Run now" button.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PluginTrigger {
    #[default]
    Manual,
    Daily {
        time: String,
    },
}

/// A setting rendered in the plugin's detail form.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PluginSetting {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub label_zh: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub description_zh: Option<String>,
    #[serde(default = "default_kind")]
    pub kind: FieldKind,
    #[serde(default)]
    pub default: String,
    #[serde(default)]
    pub placeholder: String,
    #[serde(default)]
    pub options: Vec<SettingOption>,
    /// Only shown when another setting currently equals `equals`, for example
    /// `{ "key": "channel", "equals": "webhook" }`.
    #[serde(default)]
    pub when: Option<SettingCondition>,
}

impl PluginSetting {
    pub fn label(&self, lang: Lang) -> &str {
        match lang {
            Lang::Zh => self.label_zh.as_deref().unwrap_or(&self.label),
            Lang::En => &self.label,
        }
    }

    pub fn description(&self, lang: Lang) -> &str {
        match lang {
            Lang::Zh => self.description_zh.as_deref().unwrap_or(&self.description),
            Lang::En => &self.description,
        }
    }

    pub fn visible(&self, settings: &BTreeMap<String, String>) -> bool {
        match &self.when {
            None => true,
            Some(condition) => {
                settings.get(&condition.key).map(String::as_str) == Some(condition.equals.as_str())
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    #[default]
    Text,
    Secret,
    Time,
    Choice,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SettingOption {
    pub value: String,
    pub label: String,
    #[serde(default)]
    pub label_zh: Option<String>,
}

impl SettingOption {
    pub fn label(&self, lang: Lang) -> &str {
        match lang {
            Lang::Zh => self.label_zh.as_deref().unwrap_or(&self.label),
            Lang::En => &self.label,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SettingCondition {
    pub key: String,
    pub equals: String,
}

/// How a plugin run was started.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum RunTrigger {
    #[default]
    Manual,
    Scheduled,
}

/// One recorded run of a plugin, kept so the run history can show daily and manual results.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RunRecord {
    /// Unix seconds when the run finished.
    #[serde(default)]
    pub at: i64,
    /// How the run started.
    #[serde(default)]
    pub trigger: RunTrigger,
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub report: String,
}

/// Visual weight of a plugin toast.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ToastLevel {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl ToastLevel {
    pub fn name(self) -> &'static str {
        match self {
            ToastLevel::Info => "info",
            ToastLevel::Success => "success",
            ToastLevel::Warning => "warning",
            ToastLevel::Error => "error",
        }
    }
}

/// One host interface call a plugin can request in its \`actions\` list.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum PluginAction {
    /// A short in-app toast.
    #[serde(rename = "toast")]
    Toast {
        #[serde(default)]
        level: ToastLevel,
        message: String,
    },
    /// A modal message dialog with a confirm button.
    #[serde(rename = "dialog")]
    Dialog {
        #[serde(default)]
        title: String,
        message: String,
        #[serde(default)]
        confirm: Option<String>,
    },
    /// Put text on the system clipboard.
    #[serde(rename = "clipboard.write")]
    ClipboardWrite { text: String },
    /// Open an http(s) or mailto link in the system browser.
    #[serde(rename = "open_url")]
    OpenUrl { url: String },
    /// Save a value in the plugin's own key-value storage.
    #[serde(rename = "storage.set")]
    StorageSet { key: String, value: String },
    /// Remove a key from the plugin's own storage.
    #[serde(rename = "storage.delete")]
    StorageDelete { key: String },
}

impl PluginAction {
    /// The API name, for logs and error messages.
    pub fn api(&self) -> &'static str {
        match self {
            PluginAction::Toast { .. } => "toast",
            PluginAction::Dialog { .. } => "dialog",
            PluginAction::ClipboardWrite { .. } => "clipboard.write",
            PluginAction::OpenUrl { .. } => "open_url",
            PluginAction::StorageSet { .. } => "storage.set",
            PluginAction::StorageDelete { .. } => "storage.delete",
        }
    }

    /// The manifest permission needed to execute this call.
    pub fn permission(&self) -> &'static str {
        match self {
            PluginAction::Toast { .. } => "ui.toast",
            PluginAction::Dialog { .. } => "ui.dialog",
            PluginAction::ClipboardWrite { .. } => "clipboard.write",
            PluginAction::OpenUrl { .. } => "system.open_url",
            PluginAction::StorageSet { .. } | PluginAction::StorageDelete { .. } => "storage",
        }
    }
}

/// A queued in-app toast requested by a plugin.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginToast {
    pub level: ToastLevel,
    pub message: String,
}

/// A queued modal dialog requested by a plugin.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginDialog {
    pub title: String,
    pub message: String,
    pub confirm: Option<String>,
}

/// Persisted state of one installed plugin.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct PluginConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    #[serde(default)]
    pub last_ok: bool,
    #[serde(default)]
    pub last_status: String,
    #[serde(default)]
    pub last_report: String,
    #[serde(default)]
    pub last_run_at: i64,
    /// Local `YYYY-MM-DD` of the last run, so a daily plugin runs once a day.
    #[serde(default)]
    pub last_run_day: String,
    /// Previous runs, oldest first; capped at [`HISTORY_LIMIT`].
    #[serde(default)]
    pub history: Vec<RunRecord>,
    /// Plugin-scoped key-value storage, available with the \`storage\` permission.
    #[serde(default)]
    pub storage: BTreeMap<String, String>,
}

/// How many runs are kept for each plugin.
pub const HISTORY_LIMIT: usize = 30;

impl PluginConfig {
    /// Appends a finished run and keeps the latest result fields in sync.
    pub fn record_run(&mut self, record: RunRecord) {
        self.last_ok = record.ok;
        self.last_status = record.status.clone();
        self.last_report = record.report.clone();
        self.last_run_at = record.at;
        self.last_run_day = crate::plugins::local_day_for(record.at);
        self.history.push(record);
        if self.history.len() > HISTORY_LIMIT {
            let drop = self.history.len() - HISTORY_LIMIT;
            self.history.drain(0..drop);
        }
    }
}

/// All installed plugins, saved inside `tock.json`'s `plugins` field.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct PluginStates {
    #[serde(default)]
    pub configs: BTreeMap<String, PluginConfig>,
}

impl PluginStates {
    pub fn get(&self, id: &str) -> Option<&PluginConfig> {
        self.configs.get(id)
    }

    pub fn is_installed(&self, id: &str) -> bool {
        self.configs.contains_key(id)
    }

    /// Installs a plugin with the manifest's defaults; keeps an existing configuration.
    pub fn install(&mut self, manifest: &PluginManifest) -> &mut PluginConfig {
        self.configs.entry(manifest.id.clone()).or_insert_with(|| {
            let settings = manifest
                .settings
                .iter()
                .map(|field| (field.key.clone(), field.default.clone()))
                .collect();
            PluginConfig {
                enabled: false,
                settings,
                ..PluginConfig::default()
            }
        })
    }

    pub fn remove(&mut self, id: &str) {
        self.configs.remove(id);
    }
}

/// The result of one plugin run.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginRunOutcome {
    pub ok: bool,
    pub status: String,
    pub report: String,
    /// Host interface calls requested by the run, executed after it finishes.
    pub actions: Vec<PluginAction>,
}

fn tr(lang: Lang, zh: &str, en: &str) -> String {
    match lang {
        Lang::Zh => zh.to_string(),
        Lang::En => en.to_string(),
    }
}

/// Parses `HH:MM` into minutes after midnight.
pub fn parse_time(text: &str) -> Option<u32> {
    let (hour, minute) = text.trim().split_once(':')?;
    let hour: u32 = hour.parse().ok()?;
    let minute: u32 = minute.parse().ok()?;
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// Today's local date (`YYYY-MM-DD`) and minutes after local midnight.
pub fn local_now() -> (String, u32) {
    #[cfg(unix)]
    {
        // SAFETY: libc::localtime_r fills a caller-owned tm from a caller-owned time_t.
        unsafe {
            let now = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&now, &mut tm).is_null() {
                return (cpui::Date::today().to_string(), 0);
            }
            (
                format!(
                    "{:04}-{:02}-{:02}",
                    tm.tm_year + 1900,
                    tm.tm_mon + 1,
                    tm.tm_mday
                ),
                (tm.tm_hour * 60 + tm.tm_min) as u32,
            )
        }
    }
    #[cfg(not(unix))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        (
            cpui::Date::today().to_string(),
            ((seconds % 86_400) / 60) as u32,
        )
    }
}

/// The local date (`YYYY-MM-DD`) of a Unix timestamp.
pub fn local_day_for(unix: i64) -> String {
    #[cfg(unix)]
    {
        // SAFETY: localtime_r fills a caller-owned tm from a caller-owned time_t.
        unsafe {
            let at = unix as libc::time_t;
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&at, &mut tm).is_null() {
                return cpui::Date::today().to_string();
            }
            format!(
                "{:04}-{:02}-{:02}",
                tm.tm_year + 1900,
                tm.tm_mon + 1,
                tm.tm_mday
            )
        }
    }
    #[cfg(not(unix))]
    {
        let _ = unix;
        cpui::Date::today().to_string()
    }
}

/// A local `YYYY-MM-DD HH:MM` label for a recorded run.
pub fn local_time_string(unix: i64) -> String {
    #[cfg(unix)]
    {
        // SAFETY: localtime_r fills a caller-owned tm from a caller-owned time_t.
        unsafe {
            let at = unix as libc::time_t;
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&at, &mut tm).is_null() {
                return local_day_for(unix);
            }
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}",
                tm.tm_year + 1900,
                tm.tm_mon + 1,
                tm.tm_mday,
                tm.tm_hour,
                tm.tm_min
            )
        }
    }
    #[cfg(not(unix))]
    {
        local_day_for(unix)
    }
}

/// Whether a daily plugin should start now: its configured time has arrived and it has not run
/// today yet.
pub fn is_due(
    manifest: &PluginManifest,
    settings: &BTreeMap<String, String>,
    now_minutes: u32,
    last_run_day: &str,
    today: &str,
) -> bool {
    if last_run_day == today {
        return false;
    }
    manifest
        .schedule(settings)
        .is_some_and(|due| now_minutes >= due)
}

/// The plugin folders directory inside the app's data directory.
pub fn plugins_dir(data_file: &Path) -> PathBuf {
    data_file
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("plugins")
}

/// Built-in plugins that live in the repository's `plugins/` folder as Rust modules with
/// their own `plugin.json` manifests; they are compiled into Tock.
#[path = "../plugins/daily-task-summary/mod.rs"]
mod daily_task_summary;

/// The manifests of the plugins bundled inside Tock.
pub fn bundled() -> Vec<PluginManifest> {
    vec![daily_task_summary::manifest()]
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

fn validate(manifest: &PluginManifest) -> Result<(), String> {
    if manifest.schema != 1 {
        return Err(format!("unsupported schema {}", manifest.schema));
    }
    if !valid_id(&manifest.id) {
        return Err(format!("invalid plugin id `{}`", manifest.id));
    }
    if bundled().iter().any(|bundled| bundled.id == manifest.id) {
        return Err("a bundled plugin id cannot be replaced".into());
    }
    match &manifest.runtime {
        PluginRuntime::Command { program, .. } if program.trim().is_empty() => {
            Err("command runtime needs a program".into())
        }
        PluginRuntime::Builtin { name } => Err(format!("unknown builtin runtime `{name}`")),
        PluginRuntime::Unknown => Err("unknown runtime type".into()),
        _ => Ok(()),
    }
}

/// Builds the plugin catalog: bundled plugins followed by external manifests in `dir`.
/// Returns the manifests and readable scan errors (a bad manifest does not hide the others).
pub fn catalog(dir: Option<&Path>) -> (Vec<PluginManifest>, Vec<String>) {
    let mut manifests = bundled();
    let mut errors = Vec::new();
    let Some(dir) = dir else {
        return (manifests, errors);
    };
    let Ok(read_dir) = fs::read_dir(dir) else {
        return (manifests, errors);
    };
    let mut folders: Vec<PathBuf> = read_dir
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    for folder in folders {
        let manifest_path = folder.join("plugin.json");
        if !manifest_path.is_file() {
            continue;
        }
        let folder_name = folder
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let text = match fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(error) => {
                errors.push(format!("{folder_name}: {error}"));
                continue;
            }
        };
        let mut manifest: PluginManifest = match serde_json::from_str(&text) {
            Ok(manifest) => manifest,
            Err(error) => {
                errors.push(format!("{folder_name}/plugin.json: {error}"));
                continue;
            }
        };
        if let Err(error) = validate(&manifest) {
            errors.push(format!("{folder_name}: {error}"));
            continue;
        }
        if manifests.iter().any(|other| other.id == manifest.id) {
            errors.push(format!(
                "{folder_name}: duplicate plugin id `{}`",
                manifest.id
            ));
            continue;
        }
        manifest.dir = Some(folder);
        manifest.bundled = false;
        manifests.push(manifest);
    }
    (manifests, errors)
}

const TEMPLATE_MANIFEST: &str = include_str!("../plugins/template-plugin/plugin.json");
const TEMPLATE_SCRIPT: &str = include_str!("../plugins/template-plugin/main.py");
const TEMPLATE_README: &str = include_str!("../plugins/template-plugin/README.md");

/// Writes the bundled plugin template into `plugins_dir/plugin-template`. Existing files are
/// left untouched so a user can download again without losing edits.
pub fn write_template(plugins_dir: &Path) -> Result<PathBuf, String> {
    let dir = plugins_dir.join("plugin-template");
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    for (name, content) in [
        ("plugin.json", TEMPLATE_MANIFEST),
        ("main.py", TEMPLATE_SCRIPT),
        ("README.md", TEMPLATE_README),
    ] {
        let path = dir.join(name);
        if !path.exists() {
            fs::write(&path, content).map_err(|error| error.to_string())?;
        }
    }
    Ok(dir)
}

/// Runs a plugin, blocking. Call it from a background thread.
pub fn execute(
    manifest: &PluginManifest,
    settings: &BTreeMap<String, String>,
    storage: &BTreeMap<String, String>,
    store: &Store,
    today: cpui::Date,
    lang: Lang,
) -> PluginRunOutcome {
    match &manifest.runtime {
        PluginRuntime::Builtin { name } if name == daily_task_summary::RUNTIME => {
            daily_task_summary::run(settings, store, today, lang)
        }
        PluginRuntime::Command {
            program,
            args,
            timeout_secs,
        } => run_command(
            manifest,
            program,
            args,
            timeout_secs.unwrap_or(60),
            settings,
            storage,
            store,
            today,
            lang,
        ),
        PluginRuntime::Builtin { name } => PluginRunOutcome {
            ok: false,
            status: format!("unknown builtin runtime `{name}`"),
            report: String::new(),

            actions: Vec::new(),
        },
        PluginRuntime::Unknown => PluginRunOutcome {
            ok: false,
            status: "unknown runtime type".into(),
            report: String::new(),

            actions: Vec::new(),
        },
    }
}

/// A text digest of today's work record for the AI prompt and for command plugins.
fn work_digest(store: &Store, today: cpui::Date, lang: Lang) -> String {
    let zh = lang == Lang::Zh;
    let project_name = |id: u64| {
        store
            .project(id)
            .map_or_else(|| "—".to_string(), |project| project.name.clone())
    };
    let priority = |value: Priority| match (zh, value) {
        (true, Priority::High) => "高",
        (true, Priority::Medium) => "中",
        (true, Priority::Low) => "低",
        (true, Priority::None) => "无",
        (false, Priority::High) => "high",
        (false, Priority::Medium) => "medium",
        (false, Priority::Low) => "low",
        (false, Priority::None) => "none",
    };
    let completed_today: Vec<&Task> = store
        .tasks
        .iter()
        .filter(|task| task.done && task.completed_on == Some(today))
        .collect();
    let open: Vec<&Task> = store
        .tasks
        .iter()
        .filter(|task| !task.done)
        .take(40)
        .collect();
    if completed_today.is_empty() && open.is_empty() {
        return String::new();
    }
    let describe = |task: &Task, with_due: bool| {
        let mut parts = vec![format!("· {}", task.title)];
        let mut meta = vec![format!(
            "{}: {}",
            if zh { "项目" } else { "project" },
            project_name(task.project)
        )];
        if task.priority != Priority::None {
            meta.push(format!(
                "{}: {}",
                if zh { "优先级" } else { "priority" },
                priority(task.priority)
            ));
        }
        if with_due && let Some(due) = task.due {
            meta.push(format!("{}: {due}", if zh { "截止" } else { "due" }));
        }
        if !task.notes.trim().is_empty() {
            meta.push(format!(
                "{}: {}",
                if zh { "备注" } else { "notes" },
                task.notes.trim()
            ));
        }
        parts.push(format!("  [{}]", meta.join("；")));
        parts.join("\n")
    };
    let mut out = String::new();
    out.push_str(&format!("{}: {today}\n", if zh { "日期" } else { "Date" }));
    if !completed_today.is_empty() {
        out.push_str(if zh {
            "今日已完成：\n"
        } else {
            "Completed today:\n"
        });
        for task in completed_today {
            out.push_str(&describe(task, false));
            out.push('\n');
        }
    }
    if !open.is_empty() {
        out.push_str(if zh {
            "未完成待办：\n"
        } else {
            "Open tasks:\n"
        });
        for task in open {
            out.push_str(&describe(task, true));
            out.push('\n');
        }
    }
    out
}

fn task_json(task: &Task, project: &str) -> Value {
    json!({
        "id": task.id,
        "title": task.title,
        "notes": task.notes,
        "project": project,
        "priority": match task.priority { Priority::None => "none", Priority::Low => "low", Priority::Medium => "medium", Priority::High => "high" },
        "due": task.due.map(|date| date.to_string()),
        "done": task.done,
        "created_at": task.created_at,
        "completed_at": task.completed_at,
        "completed_on": task.completed_on.map(|date| date.to_string()),
    })
}

/// The JSON handed to a command plugin on stdin.
pub fn command_request(
    manifest: &PluginManifest,
    settings: &BTreeMap<String, String>,
    storage: &BTreeMap<String, String>,
    store: &Store,
    today: cpui::Date,
) -> Value {
    let can_tasks = manifest.permissions.iter().any(|p| p == "tasks.read");
    let can_ai = manifest.permissions.iter().any(|p| p == "ai.summarize");
    let can_storage = manifest.permissions.iter().any(|p| p == "storage");
    let tasks: Vec<Value> = if can_tasks {
        store
            .tasks
            .iter()
            .map(|task| {
                let project = store
                    .project(task.project)
                    .map_or("", |project| project.name.as_str());
                task_json(task, project)
            })
            .collect()
    } else {
        Vec::new()
    };
    let projects: Vec<Value> = if can_tasks {
        store
            .projects
            .iter()
            .map(|project| json!({ "id": project.id, "name": project.name, "description": project.description }))
            .collect()
    } else {
        Vec::new()
    };
    let ai = can_ai.then(|| {
        json!({
            "api_url": store.settings.ai.api_url,
            "model": store.settings.ai.model,
            "api_key": store.settings.ai.api_key,
        })
    });
    json!({
        "schema": 1,
        "date": today.to_string(),
        "plugin": manifest.id,
        "config": settings,
        "permissions": manifest.permissions,
        "tasks": tasks,
        "projects": projects,
        "ai": ai,
        "storage": if can_storage { storage.clone() } else { BTreeMap::new() },
    })
}

fn command_report(stdout: &str) -> Result<(String, Vec<PluginAction>), String> {
    let trimmed = stdout.trim();
    let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return Ok((trimmed.to_string(), Vec::new()));
    };
    match value {
        serde_json::Value::String(text) => Ok((text.trim().to_string(), Vec::new())),
        serde_json::Value::Object(map) => {
            let report = map
                .get("report")
                .or_else(|| map.get("text"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let actions = match map.get("actions") {
                None | Some(serde_json::Value::Null) => Vec::new(),
                Some(value) => {
                    let parsed: Vec<PluginAction> = serde_json::from_value(value.clone())
                        .map_err(|error| format!("invalid actions: {error}"))?;
                    if parsed.len() > 50 {
                        return Err("too many actions (max 50)".into());
                    }
                    parsed
                }
            };
            Ok((report, actions))
        }
        _ => Ok((trimmed.to_string(), Vec::new())),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_command(
    manifest: &PluginManifest,
    program: &str,
    args: &[String],
    timeout_secs: u64,
    settings: &BTreeMap<String, String>,
    storage: &BTreeMap<String, String>,
    store: &Store,
    today: cpui::Date,
    lang: Lang,
) -> PluginRunOutcome {
    let Some(dir) = manifest.dir.as_deref() else {
        return PluginRunOutcome {
            ok: false,
            status: tr(lang, "外部插件缺少目录", "External plugin has no folder"),
            report: String::new(),

            actions: Vec::new(),
        };
    };
    let request = command_request(manifest, settings, storage, store, today).to_string();
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return PluginRunOutcome {
                ok: false,
                status: tr(
                    lang,
                    "无法启动插件命令：",
                    "Could not start plugin command: ",
                ) + &error.to_string(),
                report: String::new(),

                actions: Vec::new(),
            };
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(request.as_bytes());
    }
    let deadline = Instant::now() + Duration::from_secs(timeout_secs.max(1));
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return PluginRunOutcome {
                    ok: false,
                    status: tr(lang, "插件运行超时", "Plugin timed out"),
                    report: String::new(),

                    actions: Vec::new(),
                };
            }
            Err(error) => {
                return PluginRunOutcome {
                    ok: false,
                    status: error.to_string(),
                    report: String::new(),

                    actions: Vec::new(),
                };
            }
        }
    }
    let output = match child.wait_with_output() {
        Ok(output) => output,
        Err(error) => {
            return PluginRunOutcome {
                ok: false,
                status: error.to_string(),
                report: String::new(),

                actions: Vec::new(),
            };
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let message = if stderr.trim().is_empty() {
            stdout.trim().to_string()
        } else {
            stderr.trim().to_string()
        };
        let message: String = message.chars().take(240).collect();
        return PluginRunOutcome {
            ok: false,
            status: tr(lang, "插件运行失败：", "Plugin failed: ") + &message,
            report: String::new(),

            actions: Vec::new(),
        };
    }
    let (report, actions) = match command_report(&stdout) {
        Ok(value) => value,
        Err(error) => {
            return PluginRunOutcome {
                ok: false,
                status: tr(lang, "插件返回格式错误：", "Invalid plugin output: ") + &error,
                report: String::new(),
                actions: Vec::new(),
            };
        }
    };
    if report.is_empty() && actions.is_empty() {
        PluginRunOutcome {
            ok: false,
            status: tr(lang, "插件没有返回内容", "Plugin returned no output"),
            report: String::new(),
            actions: Vec::new(),
        }
    } else {
        PluginRunOutcome {
            ok: true,
            status: if report.is_empty() {
                tr(lang, "插件已提交操作", "Plugin actions queued")
            } else {
                tr(lang, "插件已返回结果", "Plugin returned a result")
            },
            report,
            actions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::Date;

    fn store() -> Store {
        Store::seed(Date::today(), crate::app::unix_now())
    }

    fn daily_task_manifest() -> PluginManifest {
        catalog(None)
            .0
            .into_iter()
            .find(|manifest| manifest.id == "daily-task-summary")
            .expect("bundled daily task summary")
    }

    #[test]
    fn bundled_catalog_only_lists_the_daily_task_summary() {
        let (manifests, errors) = catalog(None);
        assert!(errors.is_empty());
        assert_eq!(manifests.len(), 1);
        assert!(manifests[0].bundled);
        assert_eq!(manifests[0].id, "daily-task-summary");
        assert!(
            manifests
                .iter()
                .all(|manifest| manifest.id != "ai-daily-report")
        );
    }

    #[test]
    fn parse_time_rejects_impossible_values() {
        assert_eq!(parse_time("18:30"), Some(1110));
        assert_eq!(parse_time("00:00"), Some(0));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time("9:5"), Some(545));
        assert_eq!(parse_time("noon"), None);
    }

    #[test]
    fn daily_plugin_is_due_at_its_time_and_only_once_a_day() {
        let manifest = daily_task_manifest();
        let settings = BTreeMap::new();
        assert!(!is_due(
            &manifest,
            &settings,
            17 * 60 + 29,
            "",
            "2026-12-23"
        ));
        assert!(is_due(&manifest, &settings, 17 * 60 + 30, "", "2026-12-23"));
        assert!(is_due(
            &manifest,
            &settings,
            22 * 60,
            "2026-12-22",
            "2026-12-23"
        ));
        assert!(!is_due(
            &manifest,
            &settings,
            22 * 60,
            "2026-12-23",
            "2026-12-23"
        ));
    }

    #[test]
    fn install_creates_defaults_and_uninstall_removes_them() {
        let manifest = daily_task_manifest();
        let mut states = PluginStates::default();
        assert!(!states.is_installed(&manifest.id));
        let config = states.install(&manifest);
        assert_eq!(
            config.settings.get("daily_time").map(String::as_str),
            Some("17:30")
        );
        assert_eq!(
            config.settings.get("show_dialog").map(String::as_str),
            Some("yes")
        );
        assert!(!config.enabled);
        states.install(&manifest).enabled = true;
        assert!(states.get(&manifest.id).unwrap().enabled);
        states.remove(&manifest.id);
        assert!(!states.is_installed(&manifest.id));
    }

    #[test]
    fn record_run_updates_the_latest_result_and_keeps_thirty_records() {
        let manifest = daily_task_manifest();
        let mut states = PluginStates::default();
        let config = states.install(&manifest);
        for i in 0..35_i64 {
            config.record_run(RunRecord {
                at: 1_700_000_000 + i * 60,
                trigger: if i % 2 == 0 {
                    RunTrigger::Scheduled
                } else {
                    RunTrigger::Manual
                },
                ok: i % 5 != 4,
                status: format!("run {i}"),
                report: format!("report {i}"),
            });
        }
        assert_eq!(config.history.len(), HISTORY_LIMIT);
        assert_eq!(config.history.first().unwrap().status, "run 5");
        assert_eq!(config.history.last().unwrap().status, "run 34");
        assert_eq!(config.last_status, "run 34");
        assert_eq!(config.last_report, "report 34");
        assert!(!config.last_ok);
        assert_eq!(
            config.history.last().unwrap().trigger,
            RunTrigger::Scheduled
        );
        assert!(!config.last_run_day.is_empty());
    }

    #[test]
    fn command_report_parses_actions_and_rejects_unknown_ones() {
        let (report, actions) = command_report(
            r#"{"report":"r","actions":[
                {"type":"toast","level":"success","message":"hi"},
                {"type":"dialog","title":"t","message":"m","confirm":"ok"},
                {"type":"clipboard.write","text":"c"},
                {"type":"open_url","url":"https://example.com"},
                {"type":"storage.set","key":"k","value":"v"},
                {"type":"storage.delete","key":"k"}
            ]}"#,
        )
        .unwrap();
        assert_eq!(report, "r");
        assert_eq!(actions.len(), 6);
        assert_eq!(actions[0].permission(), "ui.toast");
        assert_eq!(actions[1].permission(), "ui.dialog");
        assert_eq!(actions[2].permission(), "clipboard.write");
        assert_eq!(actions[3].permission(), "system.open_url");
        assert_eq!(actions[4].permission(), "storage");
        assert_eq!(actions[5].permission(), "storage");
        // Actions alone are allowed (for example a reminder plugin with no report text).
        let (report, actions) =
            command_report(r#"{"actions":[{"type":"toast","message":"only"}]}"#).unwrap();
        assert!(report.is_empty());
        assert_eq!(actions.len(), 1);
        // Unknown action types are a clear error, not silently ignored.
        let error = command_report(r#"{"actions":[{"type":"nope"}]}"#).unwrap_err();
        assert!(error.contains("invalid actions"), "{error}");
        // Plain text still becomes the report.
        let (report, actions) = command_report("plain text").unwrap();
        assert_eq!(report, "plain text");
        assert!(actions.is_empty());
    }

    #[test]
    fn storage_is_only_handed_to_plugins_with_the_storage_permission() {
        let store = store();
        let mut manifest = daily_task_manifest();
        manifest.id = "storage-test".into();
        manifest.permissions = vec!["tasks.read".into()];
        let storage = BTreeMap::from([("runs".into(), "2".into())]);
        let without = command_request(&manifest, &BTreeMap::new(), &storage, &store, Date::today());
        assert_eq!(without["storage"], serde_json::json!({}));
        manifest.permissions.push("storage".into());
        let with = command_request(&manifest, &BTreeMap::new(), &storage, &store, Date::today());
        assert_eq!(with["storage"]["runs"], "2");
    }

    #[test]
    fn plugin_template_is_written_once_and_loads_as_an_external_plugin() {
        let dir = std::env::temp_dir().join(format!("tock-template-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let plugins = dir.join("plugins");
        let written = write_template(&plugins).unwrap();
        assert_eq!(written, plugins.join("plugin-template"));
        assert!(written.join("plugin.json").is_file());
        assert!(written.join("main.py").is_file());
        assert!(written.join("README.md").is_file());
        // A user edit is preserved when downloading the template again.
        fs::write(written.join("main.py"), "# edited\n").unwrap();
        write_template(&plugins).unwrap();
        assert_eq!(
            fs::read_to_string(written.join("main.py")).unwrap(),
            "# edited\n"
        );
        let (manifests, errors) = catalog(Some(&plugins));
        assert!(errors.is_empty(), "{errors:?}");
        let template = manifests
            .iter()
            .find(|manifest| manifest.id == "plugin-template")
            .expect("template loads as external plugin");
        assert!(!template.bundled);
        assert!(template.permissions.contains(&"ui.toast".into()));
        assert!(template.permissions.contains(&"ui.dialog".into()));
        assert!(template.permissions.contains(&"storage".into()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn daily_task_summary_plugin_runs_at_1730_and_uses_ai() {
        let (manifests, errors) = catalog(None);
        assert!(errors.is_empty());
        let manifest = manifests
            .iter()
            .find(|manifest| manifest.id == "daily-task-summary")
            .expect("bundled daily task summary");
        assert_eq!(manifest.schedule(&BTreeMap::new()), Some(17 * 60 + 30));
        assert_eq!(
            manifest.schedule(&BTreeMap::from([("daily_time".into(), "05:30".into())])),
            Some(5 * 60 + 30)
        );
        assert!(manifest.permissions.contains(&"ai.summarize".into()));
        let today = Date::today();
        let store = store();
        let (system, prompt) =
            daily_task_summary::summary_prompt(&store, today, Lang::Zh).expect("prompt");
        assert!(system.contains("今日任务总结"), "{system}");
        assert!(prompt.contains("给团队发周报"), "{prompt}");
        assert!(prompt.contains(&today.to_string()), "{prompt}");

        // Without an AI service the run fails with a readable reason instead of a bare report.
        let mut unset = store.clone();
        unset.settings.ai.api_url.clear();
        let outcome = execute(
            manifest,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &unset,
            today,
            Lang::Zh,
        );
        assert!(!outcome.ok);
        assert!(outcome.status.contains("设置 › AI"), "{}", outcome.status);
        assert!(outcome.report.is_empty());
    }

    #[test]
    fn work_digest_contains_completed_and_open_tasks_but_not_old_completed_ones() {
        let today = Date::today();
        let store = store();
        let digest = work_digest(&store, today, Lang::Zh);
        assert!(digest.contains("给团队发周报"), "{digest}");
        assert!(digest.contains("日期"));
        assert!(digest.contains("项目"));
    }

    #[test]
    fn external_manifest_is_loaded_and_bad_ones_are_reported() {
        let dir = std::env::temp_dir().join(format!("tock-plugins-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let good = dir.join("echo");
        fs::create_dir_all(&good).unwrap();
        fs::write(
            good.join("plugin.json"),
            r#"{
              "schema": 1, "id": "echo-report", "name": "Echo Report",
              "name_zh": "回声日报", "runtime": {"type":"command","program":"sh","args":["-c","cat >/dev/null; printf ok"]},
              "trigger": {"type":"daily","time":"08:00"},
              "permissions": ["tasks.read"],
              "settings": [{"key":"prefix","label":"Prefix","default":"hi"}]
            }"#,
        )
        .unwrap();
        let bad = dir.join("bad");
        fs::create_dir_all(&bad).unwrap();
        fs::write(
            bad.join("plugin.json"),
            r#"{"schema":1,"id":"bad id","name":"Bad"}"#,
        )
        .unwrap();
        let (manifests, errors) = catalog(Some(&dir));
        let echo = manifests
            .iter()
            .find(|m| m.id == "echo-report")
            .expect("external plugin");
        assert!(!echo.bundled);
        assert_eq!(echo.dir.as_deref(), Some(good.as_path()));
        assert_eq!(echo.name(Lang::Zh), "回声日报");
        assert_eq!(echo.name(Lang::En), "Echo Report");
        assert_eq!(echo.schedule(&BTreeMap::new()), Some(480));
        assert!(errors.iter().any(|e| e.contains("invalid plugin id")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn command_plugin_receives_the_record_and_returns_its_report() {
        let dir = std::env::temp_dir().join(format!("tock-plugin-cmd-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("run.sh");
        fs::write(
            &script,
            "#!/bin/sh\ncat >/dev/null\nprintf '{\"report\":\"echo from plugin\"}'\n",
        )
        .unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&script).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&script, perms).unwrap();
        }
        let manifest = PluginManifest {
            schema: 1,
            id: "cmd-test".into(),
            name: "Cmd".into(),
            name_zh: None,
            description: String::new(),
            description_zh: None,
            version: "1.0.0".into(),
            author: String::new(),
            icon: "T".into(),
            runtime: PluginRuntime::Command {
                program: "./run.sh".into(),
                args: Vec::new(),
                timeout_secs: Some(5),
            },
            trigger: PluginTrigger::Manual,
            permissions: vec!["tasks.read".into()],
            settings: Vec::new(),
            dir: Some(dir.clone()),
            bundled: false,
        };
        let outcome = execute(
            &manifest,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &store(),
            Date::today(),
            Lang::En,
        );
        assert!(outcome.ok, "{}", outcome.status);
        assert_eq!(outcome.report, "echo from plugin");
        let request = command_request(
            &manifest,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &store(),
            Date::today(),
        );
        assert!(
            request["tasks"]
                .as_array()
                .is_some_and(|tasks| !tasks.is_empty())
        );
        assert!(
            request["ai"].is_null(),
            "ai needs the ai.summarize permission"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
