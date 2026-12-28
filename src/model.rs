//! Application data: tasks, projects and the groupings each view shows.
//!
//! Everything here is independent of the interface, so it can be tested on its own.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use cpui::Date;
use serde::de::Error as _;
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

/// Version of the on-disk format.
pub const FORMAT_VERSION: u32 = 1;

/// How urgent a task is. Ordered from least to most urgent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    #[default]
    None,
    Low,
    Medium,
    High,
}

impl Priority {
    /// All priorities in display order.
    pub const ALL: [Priority; 4] = [
        Priority::None,
        Priority::Low,
        Priority::Medium,
        Priority::High,
    ];
}

/// Where a task is in the workflow: open todo, in progress, or done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    #[default]
    Todo,
    Doing,
    Done,
}

impl Stage {
    /// All stages in board order.
    pub const ALL: [Stage; 3] = [Stage::Todo, Stage::Doing, Stage::Done];

    pub fn key(self) -> &'static str {
        match self {
            Stage::Todo => "todo",
            Stage::Doing => "doing",
            Stage::Done => "done",
        }
    }
}

fn default_duration() -> u16 {
    45
}

/// Which slice of the tasks the main area shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum View {
    #[default]
    All,
    Today,
    Upcoming,
    Completed,
    /// The overview of every project.
    Projects,
    /// One project's open tasks. Files from older versions called this a `list`.
    #[serde(alias = "list")]
    Project(u64),
}

/// Serializes `Option<Date>` as `"YYYY-MM-DD"` or `null`.
mod date_opt {
    use super::*;

    pub fn serialize<S: serde::Serializer>(
        value: &Option<Date>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(date) => serializer.serialize_some(&date.to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Date>, D::Error> {
        match Option::<String>::deserialize(deserializer)? {
            Some(text) => parse_date(&text)
                .map(Some)
                .ok_or_else(|| D::Error::custom(format!("invalid date `{text}`"))),
            None => Ok(None),
        }
    }
}

/// Parses `YYYY-MM-DD` into a calendar date.
pub fn parse_date(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Date::new(year, month, day)
}

/// One progress note written on a task.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FollowUp {
    /// Unix seconds when the note was written.
    #[serde(default)]
    pub at: i64,
    /// The local day the note was written on.
    #[serde(default, with = "date_opt")]
    pub day: Option<Date>,
    /// Local time of day in minutes after midnight.
    #[serde(default)]
    pub minute: u16,
    pub text: String,
}

/// One thing to do.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub notes: String,
    /// The id of the project this task belongs to. Files from older versions called this a
    /// `list`.
    #[serde(alias = "list")]
    pub project: u64,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub priority: Priority,
    #[serde(default, with = "date_opt")]
    pub due: Option<Date>,
    /// Unix seconds when the task was created.
    #[serde(default)]
    pub created_at: i64,
    /// Unix seconds when the task was completed, 0 while open.
    #[serde(default)]
    pub completed_at: i64,
    /// The local day the task was completed on, used for the weekly summary.
    #[serde(default, with = "date_opt")]
    pub completed_on: Option<Date>,
    /// Workflow stage, kept in sync with `done` (`Done` when done, otherwise `Todo`/`Doing`).
    #[serde(default)]
    pub stage: Stage,
    /// Local start time in minutes after midnight when a time is set for the task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_min: Option<u16>,
    /// Planned length of the scheduled block in minutes.
    #[serde(default = "default_duration")]
    pub duration_min: u16,
    /// Progress notes submitted over time, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub follow_ups: Vec<FollowUp>,
}

impl Task {
    /// Whether the task is in progress (not done and marked `Doing`).
    pub fn doing(&self) -> bool {
        !self.done && self.stage == Stage::Doing
    }

    /// Effective stage, normalizing the legacy `done` flag.
    pub fn effective_stage(&self) -> Stage {
        if self.done {
            Stage::Done
        } else if self.stage == Stage::Doing {
            Stage::Doing
        } else {
            Stage::Todo
        }
    }
}

/// A project: a named group of tasks, marked with one of eight colors and an optional one-line
/// description.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub color: u8,
    #[serde(default)]
    pub created_at: i64,
}

/// An item removed from the store, kept so the action can be undone.
#[derive(Clone, Debug)]
pub enum Trash {
    /// Removed tasks with their indices before removal (ascending).
    Tasks(Vec<(usize, Task)>),
    /// A removed project with its original index and the tasks that were in it.
    Project {
        project: Project,
        index: usize,
        tasks: Vec<(usize, Task)>,
    },
}

/// The whole document saved to disk.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Store {
    #[serde(default = "format_version")]
    pub version: u32,
    #[serde(default)]
    pub tasks: Vec<Task>,
    /// Files from older versions called this field `lists`.
    #[serde(default, alias = "lists")]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub next_id: u64,
    #[serde(default)]
    pub settings: Settings,
    /// Installed plugins from the plugin marketplace.
    #[serde(default)]
    pub plugins: crate::plugins::PluginStates,
    /// Local date (`YYYY-MM-DD`) the pet's morning reminder was last shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pet_reminded_on: Option<String>,
    /// Custom spritesheet pets installed from user ZIP packages into the data folder.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub installed_pets: Vec<crate::pet_sheet::InstalledPet>,
}

fn format_version() -> u32 {
    FORMAT_VERSION
}

/// Numbers shown next to the smart views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Open tasks of every kind.
    pub all: usize,
    /// Open tasks due today or earlier.
    pub today: usize,
    /// Open tasks due after today.
    pub upcoming: usize,
    pub completed: usize,
}

/// A heading in the task list together with the indices of the tasks under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub kind: GroupKind,
    pub tasks: Vec<usize>,
}

/// What a group heading stands for. The interface turns it into words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupKind {
    Overdue,
    Today,
    Later,
    NoDate,
    /// One day in the Upcoming view.
    Date(Date),
    DoneToday,
    DoneYesterday,
    DoneEarlier,
    SearchOpen,
    SearchDone,
}

impl Store {
    /// A fresh store with a few sample tasks around `today`.
    pub fn seed(today: Date, now: i64) -> Store {
        let mut next = 1;
        let mut id = || {
            let value = next;
            next += 1;
            value
        };
        let work = id();
        let life = id();
        let study = id();
        let projects = vec![
            Project {
                id: work,
                name: "工作".into(),
                description: "团队协作与季度目标".into(),
                color: 3,
                created_at: now - 30 * 86_400,
            },
            Project {
                id: life,
                name: "生活".into(),
                description: "健康、家务与日常安排".into(),
                color: 0,
                created_at: now - 30 * 86_400,
            },
            Project {
                id: study,
                name: "学习".into(),
                description: "读书与长期积累".into(),
                color: 2,
                created_at: now - 30 * 86_400,
            },
        ];
        let day = 86_400;
        let task = |id: u64,
                    title: &str,
                    notes: &str,
                    project: u64,
                    priority: Priority,
                    due: Option<i64>,
                    done: Option<(i64, i64)>,
                    created_ago: i64| Task {
            id,
            title: title.into(),
            notes: notes.into(),
            project,
            done: done.is_some(),
            priority,
            due: due.map(|days| today.add_days(days)),
            created_at: now - created_ago,
            completed_at: done.map_or(0, |(_, at)| at),
            completed_on: done.map(|(on, _)| today.add_days(on)),
            stage: if done.is_some() {
                Stage::Done
            } else {
                Stage::Todo
            },
            scheduled_min: None,
            duration_min: default_duration(),
            follow_ups: Vec::new(),
        };
        let mut tasks = vec![
            task(
                id(),
                "给团队发周报",
                "附上本周进展、风险与下周计划。",
                work,
                Priority::High,
                Some(-1),
                None,
                5 * day,
            ),
            task(
                id(),
                "梳理本周工作重点",
                "先列出三件最重要的事，其余可以往后放。",
                work,
                Priority::Medium,
                Some(0),
                None,
                2 * day,
            ),
            task(
                id(),
                "预约年度体检",
                "带上身份证，早上空腹。",
                life,
                Priority::Medium,
                Some(0),
                None,
                3 * day,
            ),
            task(
                id(),
                "准备季度复盘材料",
                "整理数据看板和项目里程碑，周五前发给同事。",
                work,
                Priority::High,
                Some(2),
                None,
                4 * day,
            ),
            task(
                id(),
                "读完《置身事内》第三章",
                "",
                study,
                Priority::Low,
                Some(5),
                None,
                6 * day,
            ),
            task(
                id(),
                "买咖啡豆和燕麦奶",
                "",
                life,
                Priority::None,
                None,
                None,
                day,
            ),
            task(
                id(),
                "回复设计评审邮件",
                "",
                work,
                Priority::Medium,
                Some(0),
                Some((0, now - 3_600)),
                2 * day,
            ),
            task(
                id(),
                "整理书桌和发票",
                "",
                life,
                Priority::None,
                None,
                Some((0, now - 8_000)),
                2 * day,
            ),
            task(
                id(),
                "晨跑 5 公里",
                "",
                life,
                Priority::Low,
                Some(-1),
                Some((-1, now - day)),
                3 * day,
            ),
        ];
        // A little sample structure for the board: one task in progress
        // and a few scheduled blocks on today's calendar.
        if let Some(task) = tasks.get_mut(1) {
            task.stage = Stage::Doing;
            task.scheduled_min = Some(600);
        }
        if let Some(task) = tasks.get_mut(2) {
            task.scheduled_min = Some(840);
        }
        if let Some(task) = tasks.get_mut(6) {
            task.scheduled_min = Some(570);
        }
        if let Some(task) = tasks.get_mut(7) {
            task.scheduled_min = Some(960);
        }
        Store {
            version: FORMAT_VERSION,
            tasks,
            projects,
            next_id: next,
            settings: Settings::default(),
            plugins: crate::plugins::PluginStates::default(),
            pet_reminded_on: None,
            installed_pets: Vec::new(),
        }
    }

    /// Reads the store from `path`. A file that cannot be parsed is moved aside so it is never
    /// silently overwritten, and `None` is returned.
    pub fn load(path: &Path) -> Option<Store> {
        let text = fs::read_to_string(path).ok()?;
        match serde_json::from_str::<Store>(&text) {
            Ok(mut store) => {
                store.normalize();
                Some(store)
            }
            Err(_) => {
                let backup = path.with_extension("corrupt.json");
                let _ = fs::rename(path, &backup);
                None
            }
        }
    }

    /// Writes the store to `path` atomically, creating parent directories as needed.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, json)?;
        if fs::rename(&temporary, path).is_err() {
            // Windows does not replace an existing file with a rename.
            let _ = fs::remove_file(path);
            fs::rename(&temporary, path)?;
        }
        Ok(())
    }

    /// Repairs a loaded store so later code can rely on its invariants: at least one project,
    /// every task in an existing project, and ids that will not collide with new ones.
    pub fn normalize(&mut self) {
        if self.projects.is_empty() {
            self.projects.push(Project {
                id: 1,
                name: "我的项目".into(),
                description: String::new(),
                color: 3,
                created_at: 0,
            });
        }
        let first = self.projects[0].id;
        for task in &mut self.tasks {
            if !self
                .projects
                .iter()
                .any(|project| project.id == task.project)
            {
                task.project = first;
            }
            // Keep the workflow stage in sync with `done` and validate new optional fields.
            if task.done {
                task.stage = Stage::Done;
            } else if task.stage == Stage::Done {
                task.stage = Stage::Todo;
            }
            if task.duration_min == 0 {
                task.duration_min = default_duration();
            }
            if task.scheduled_min.is_some_and(|minute| minute >= 24 * 60) {
                task.scheduled_min = None;
            }
        }
        self.settings.normalize();
        let highest = self
            .tasks
            .iter()
            .map(|task| task.id)
            .chain(self.projects.iter().map(|project| project.id))
            .max()
            .unwrap_or(0);
        self.next_id = self.next_id.max(highest + 1);
        self.version = FORMAT_VERSION;
    }

    fn new_id(&mut self) -> u64 {
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Adds an open task at the top of its groups and returns its id.
    #[allow(clippy::too_many_arguments)]
    pub fn add_task(
        &mut self,
        title: String,
        notes: String,
        project: u64,
        priority: Priority,
        due: Option<Date>,
        created_at: i64,
    ) -> u64 {
        let id = self.new_id();
        self.tasks.insert(
            0,
            Task {
                id,
                title,
                notes,
                project,
                done: false,
                priority,
                due,
                created_at,
                completed_at: 0,
                completed_on: None,
                stage: Stage::Todo,
                scheduled_min: None,
                duration_min: default_duration(),
                follow_ups: Vec::new(),
            },
        );
        id
    }

    /// Appends a progress note to task `id`. Returns false when the text is empty or the task
    /// is gone.
    pub fn add_follow_up(
        &mut self,
        id: u64,
        text: &str,
        today: Date,
        minute: u16,
        now: i64,
    ) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) else {
            return false;
        };
        task.follow_ups.push(FollowUp {
            at: now,
            day: Some(today),
            minute: minute.min(24 * 60 - 1),
            text: text.to_string(),
        });
        true
    }

    /// Marks a task done or open, stamping the completion time and day.
    pub fn set_done(&mut self, id: u64, done: bool, today: Date, now: i64) {
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) else {
            return;
        };
        if task.done == done {
            return;
        }
        task.done = done;
        if done {
            task.completed_at = now;
            task.completed_on = Some(today);
            task.stage = Stage::Done;
        } else {
            task.completed_at = 0;
            task.completed_on = None;
            if task.stage == Stage::Done {
                task.stage = Stage::Todo;
            }
        }
    }

    /// Moves a task to `stage`, keeping `done` and the completion stamps in sync.
    pub fn set_stage(&mut self, id: u64, stage: Stage, today: Date, now: i64) {
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) else {
            return;
        };
        let done = stage == Stage::Done;
        if task.done != done {
            task.done = done;
            if done {
                task.completed_at = now;
                task.completed_on = Some(today);
            } else {
                task.completed_at = 0;
                task.completed_on = None;
            }
        }
        task.stage = stage;
    }

    /// Sets (or clears) a task's scheduled start minute and planned duration.
    pub fn set_schedule(&mut self, id: u64, scheduled_min: Option<u16>, duration_min: u16) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
            task.scheduled_min = scheduled_min.filter(|minute| *minute < 24 * 60);
            task.duration_min = duration_min.clamp(5, 12 * 60);
        }
    }

    /// Removes one task, returning what is needed to put it back.
    pub fn delete_task(&mut self, id: u64) -> Option<Trash> {
        let index = self.tasks.iter().position(|task| task.id == id)?;
        let task = self.tasks.remove(index);
        Some(Trash::Tasks(vec![(index, task)]))
    }

    /// Removes every task whose id is in `ids`.
    pub fn delete_tasks(&mut self, ids: &[u64]) -> Option<Trash> {
        let mut removed = Vec::new();
        let mut kept = Vec::with_capacity(self.tasks.len());
        for (index, task) in std::mem::take(&mut self.tasks).into_iter().enumerate() {
            if ids.contains(&task.id) {
                removed.push((index, task));
            } else {
                kept.push(task);
            }
        }
        self.tasks = kept;
        (!removed.is_empty()).then_some(Trash::Tasks(removed))
    }

    /// Removes a project and everything in it. The last project cannot be removed.
    pub fn delete_project(&mut self, id: u64) -> Option<Trash> {
        if self.projects.len() <= 1 {
            return None;
        }
        let index = self.projects.iter().position(|project| project.id == id)?;
        let project = self.projects.remove(index);
        let mut removed = Vec::new();
        let mut kept = Vec::with_capacity(self.tasks.len());
        for (position, task) in std::mem::take(&mut self.tasks).into_iter().enumerate() {
            if task.project == id {
                removed.push((position, task));
            } else {
                kept.push(task);
            }
        }
        self.tasks = kept;
        Some(Trash::Project {
            project,
            index,
            tasks: removed,
        })
    }

    /// Puts removed items back where they were.
    pub fn restore(&mut self, trash: Trash) {
        match trash {
            Trash::Tasks(items) => self.restore_tasks(items),
            Trash::Project {
                project,
                index,
                tasks,
            } => {
                let at = index.min(self.projects.len());
                self.projects.insert(at, project);
                self.restore_tasks(tasks);
            }
        }
    }

    fn restore_tasks(&mut self, mut items: Vec<(usize, Task)>) {
        items.sort_by_key(|(index, _)| *index);
        for (index, task) in items {
            let at = index.min(self.tasks.len());
            self.tasks.insert(at, task);
        }
    }

    /// Adds a project and returns its id.
    pub fn add_project(
        &mut self,
        name: String,
        description: String,
        color: u8,
        created_at: i64,
    ) -> u64 {
        let id = self.new_id();
        self.projects.push(Project {
            id,
            name,
            description,
            color,
            created_at,
        });
        id
    }

    /// The project with `id`, if it still exists.
    pub fn project(&self, id: u64) -> Option<&Project> {
        self.projects.iter().find(|project| project.id == id)
    }

    /// The name of the project with `id`, or an empty string.
    pub fn project_name(&self, id: u64) -> &str {
        self.project(id).map_or("", |project| project.name.as_str())
    }

    /// Counts for the sidebar.
    pub fn counts(&self, today: Date) -> Counts {
        let mut counts = Counts::default();
        for task in &self.tasks {
            if task.done {
                counts.completed += 1;
                continue;
            }
            counts.all += 1;
            match task.due {
                Some(due) if due <= today => counts.today += 1,
                Some(_) => counts.upcoming += 1,
                None => {}
            }
        }
        counts
    }

    /// Open tasks in a project.
    pub fn project_open(&self, project: u64) -> usize {
        self.tasks
            .iter()
            .filter(|task| !task.done && task.project == project)
            .count()
    }

    /// Completed tasks in a project.
    pub fn project_done(&self, project: u64) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.done && task.project == project)
            .count()
    }

    /// Tasks completed on each of the last seven days, oldest first, and their total.
    pub fn week(&self, today: Date) -> ([usize; 7], usize) {
        let mut days = [0usize; 7];
        for task in &self.tasks {
            let Some(on) = task.completed_on else {
                continue;
            };
            let ago = on.days_until(today);
            if (0..=6).contains(&ago) {
                days[6 - ago as usize] += 1;
            }
        }
        let total = days.iter().sum();
        (days, total)
    }
}

/// The groups `view` shows, each with indices into `tasks`. Completed tasks are only listed
/// in the Completed view; the projects overview has its own cards and no groups.
pub fn groups_for(tasks: &[Task], view: View, today: Date) -> Vec<Group> {
    let mut groups = Vec::new();
    match view {
        View::All | View::Project(_) | View::Today => {
            let (mut overdue, mut due_today, mut later, mut no_date) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let project = match view {
                View::Project(id) => Some(id),
                _ => None,
            };
            for (index, task) in tasks.iter().enumerate() {
                if task.done || project.is_some_and(|id| task.project != id) {
                    continue;
                }
                match task.due {
                    Some(due) if due < today => overdue.push(index),
                    Some(due) if due == today => due_today.push(index),
                    Some(_) => later.push(index),
                    None => no_date.push(index),
                }
            }
            // The soonest due comes first; tasks due on the same day keep their order.
            later.sort_by_key(|&index| tasks[index].due.unwrap_or(today));
            push_group(&mut groups, GroupKind::Overdue, overdue);
            push_group(&mut groups, GroupKind::Today, due_today);
            if view != View::Today {
                push_group(&mut groups, GroupKind::Later, later);
                push_group(&mut groups, GroupKind::NoDate, no_date);
            }
        }
        View::Upcoming => {
            let mut by_day: BTreeMap<Date, Vec<usize>> = BTreeMap::new();
            for (index, task) in tasks.iter().enumerate() {
                if let Some(due) = task.due.filter(|&due| due > today && !task.done) {
                    by_day.entry(due).or_default().push(index);
                }
            }
            for (date, tasks) in by_day {
                groups.push(Group {
                    kind: GroupKind::Date(date),
                    tasks,
                });
            }
        }
        View::Completed => {
            let (mut today_done, mut yesterday_done, mut earlier) =
                (Vec::new(), Vec::new(), Vec::new());
            for (index, task) in tasks.iter().enumerate() {
                if !task.done {
                    continue;
                }
                match task.completed_on {
                    Some(on) if on == today => today_done.push(index),
                    Some(on) if on == today.add_days(-1) => yesterday_done.push(index),
                    _ => earlier.push(index),
                }
            }
            for group in [&mut today_done, &mut yesterday_done, &mut earlier] {
                group.sort_by_key(|&index| std::cmp::Reverse(tasks[index].completed_at));
            }
            push_group(&mut groups, GroupKind::DoneToday, today_done);
            push_group(&mut groups, GroupKind::DoneYesterday, yesterday_done);
            push_group(&mut groups, GroupKind::DoneEarlier, earlier);
        }
        View::Projects => {}
    }
    groups
}

/// Groups for a search. Every open and completed task is searched, in its title, notes and
/// its project's name and description, ignoring letter case.
pub fn search_groups(tasks: &[Task], projects: &[Project], query: &str) -> Vec<Group> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut open = Vec::new();
    let mut done = Vec::new();
    for (index, task) in tasks.iter().enumerate() {
        let project = projects.iter().find(|project| project.id == task.project);
        let name = project.map_or("", |project| project.name.as_str());
        let description = project.map_or("", |project| project.description.as_str());
        let hit = task.title.to_lowercase().contains(&needle)
            || task.notes.to_lowercase().contains(&needle)
            || name.to_lowercase().contains(&needle)
            || description.to_lowercase().contains(&needle)
            || task
                .follow_ups
                .iter()
                .any(|follow_up| follow_up.text.to_lowercase().contains(&needle));
        if hit {
            if task.done {
                done.push(index);
            } else {
                open.push(index);
            }
        }
    }
    done.sort_by_key(|&index| std::cmp::Reverse(tasks[index].completed_at));
    let mut groups = Vec::new();
    push_group(&mut groups, GroupKind::SearchOpen, open);
    push_group(&mut groups, GroupKind::SearchDone, done);
    groups
}

fn push_group(groups: &mut Vec<Group>, kind: GroupKind, tasks: Vec<usize>) {
    if !tasks.is_empty() {
        groups.push(Group { kind, tasks });
    }
}

/// Whether `view` currently lists the open task `id`.
pub fn view_shows(store: &Store, view: View, id: u64, today: Date) -> bool {
    let Some(task) = store.tasks.iter().find(|task| task.id == id) else {
        return false;
    };
    if task.done {
        return false;
    }
    match view {
        View::All => true,
        View::Project(project) => task.project == project,
        View::Today => task.due.is_some_and(|due| due <= today),
        View::Upcoming => task.due.is_some_and(|due| due > today),
        View::Completed | View::Projects => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn day(day: u8) -> Date {
        Date::new(2026, 12, day).unwrap()
    }

    fn store() -> Store {
        let mut store = Store::seed(day(23), 1_000_000_000);
        store.settings = Settings::default();
        store
    }

    #[test]
    fn seeded_store_counts() {
        let store = store();
        let counts = store.counts(day(23));
        assert_eq!(counts.all, 6);
        assert_eq!(counts.today, 3);
        assert_eq!(counts.upcoming, 2);
        assert_eq!(counts.completed, 3);
        assert_eq!(store.projects.len(), 3);
        assert_eq!(store.project_open(1), 3);
        assert_eq!(store.project_open(2), 2);
        assert_eq!(store.project_open(3), 1);
        assert_eq!(store.project_done(1), 1);
        assert_eq!(store.project_done(2), 2);
        assert!(
            store
                .projects
                .iter()
                .all(|project| !project.description.is_empty())
        );
    }

    #[test]
    fn seeded_week_has_activity() {
        let store = store();
        let (days, total) = store.week(day(23));
        assert_eq!(total, 3);
        assert_eq!(days[6], 2);
        assert_eq!(days[5], 1);
    }

    #[test]
    fn all_view_groups_by_due() {
        let store = store();
        let groups = groups_for(&store.tasks, View::All, day(23));
        let kinds: Vec<&GroupKind> = groups.iter().map(|group| &group.kind).collect();
        assert_eq!(
            kinds,
            [
                &GroupKind::Overdue,
                &GroupKind::Today,
                &GroupKind::Later,
                &GroupKind::NoDate
            ]
        );
        assert_eq!(groups[0].tasks.len(), 1);
        assert_eq!(groups[1].tasks.len(), 2);
        assert_eq!(groups[2].tasks.len(), 2);
        assert_eq!(groups[3].tasks.len(), 1);
        let titles: Vec<&str> = groups[1]
            .tasks
            .iter()
            .map(|&i| store.tasks[i].title.as_str())
            .collect();
        assert_eq!(titles, ["梳理本周工作重点", "预约年度体检"]);
    }

    #[test]
    fn project_view_keeps_only_its_tasks() {
        let store = store();
        let groups = groups_for(&store.tasks, View::Project(3), day(23));
        let shown: usize = groups.iter().map(|group| group.tasks.len()).sum();
        assert_eq!(shown, 1);
        assert_eq!(store.tasks[groups[0].tasks[0]].project, 3);
        assert!(groups_for(&store.tasks, View::Projects, day(23)).is_empty());
    }

    #[test]
    fn today_view_keeps_only_due_and_overdue() {
        let store = store();
        let groups = groups_for(&store.tasks, View::Today, day(23));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].kind, GroupKind::Overdue);
        assert_eq!(groups[1].kind, GroupKind::Today);
    }

    #[test]
    fn upcoming_view_splits_by_day_in_order() {
        let store = store();
        let groups = groups_for(&store.tasks, View::Upcoming, day(23));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].kind, GroupKind::Date(day(25)));
        assert_eq!(groups[1].kind, GroupKind::Date(day(28)));
    }

    #[test]
    fn completed_view_groups_by_day() {
        let store = store();
        let groups = groups_for(&store.tasks, View::Completed, day(23));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].kind, GroupKind::DoneToday);
        assert_eq!(groups[0].tasks.len(), 2);
        assert_eq!(groups[1].kind, GroupKind::DoneYesterday);
        // Newest completion first.
        assert!(
            store.tasks[groups[0].tasks[0]].completed_at
                > store.tasks[groups[0].tasks[1]].completed_at
        );
    }

    #[test]
    fn search_matches_title_notes_and_project() {
        let store = store();
        let hit = |query: &str| -> usize {
            search_groups(&store.tasks, &store.projects, query)
                .iter()
                .map(|group| group.tasks.len())
                .sum()
        };
        assert_eq!(hit("周报"), 1);
        assert_eq!(hit("咖啡豆"), 1);
        assert_eq!(hit("风险"), 1); // in notes
        assert_eq!(hit("学习"), 1); // by project name
        assert_eq!(hit("季度目标"), 4); // by project description
        assert_eq!(hit("生活"), 4); // 2 open, 2 completed
        assert_eq!(hit("nothing here"), 0);
    }

    #[test]
    fn deleting_and_restoring_tasks_keeps_order() {
        let mut store = store();
        let original: Vec<u64> = store.tasks.iter().map(|task| task.id).collect();
        let trash = store.delete_task(original[2]).unwrap();
        assert_eq!(store.tasks.len(), original.len() - 1);
        store.restore(trash);
        assert_eq!(
            store.tasks.iter().map(|task| task.id).collect::<Vec<_>>(),
            original
        );
    }

    #[test]
    fn clearing_completed_can_be_undone() {
        let mut store = store();
        let done: Vec<u64> = store
            .tasks
            .iter()
            .filter(|task| task.done)
            .map(|task| task.id)
            .collect();
        let original: Vec<u64> = store.tasks.iter().map(|task| task.id).collect();
        let trash = store.delete_tasks(&done).unwrap();
        assert!(store.tasks.iter().all(|task| !task.done));
        store.restore(trash);
        assert_eq!(
            store.tasks.iter().map(|task| task.id).collect::<Vec<_>>(),
            original
        );
    }

    #[test]
    fn deleting_a_project_takes_its_tasks_and_can_be_undone() {
        let mut store = store();
        let original: Vec<u64> = store.tasks.iter().map(|task| task.id).collect();
        let trash = store.delete_project(1).unwrap();
        assert!(store.project(1).is_none());
        assert!(store.tasks.iter().all(|task| task.project != 1));
        assert_eq!(store.projects.len(), 2);
        store.restore(trash);
        assert_eq!(
            store.tasks.iter().map(|task| task.id).collect::<Vec<_>>(),
            original
        );
        assert_eq!(store.projects[0].id, 1);
        assert_eq!(store.projects[0].description, "团队协作与季度目标");

        // The last project stays.
        let _ = store.delete_project(2);
        let _ = store.delete_project(3);
        assert_eq!(store.projects.len(), 1);
        assert!(store.delete_project(store.projects[0].id).is_none());
    }

    #[test]
    fn completing_a_task_stamps_it() {
        let mut store = store();
        let id = store.tasks[5].id;
        store.set_done(id, true, day(23), 2_000);
        let task = store.tasks.iter().find(|task| task.id == id).unwrap();
        assert!(task.done);
        assert_eq!(task.completed_on, Some(day(23)));
        assert_eq!(task.completed_at, 2_000);
        store.set_done(id, false, day(23), 3_000);
        let task = store.tasks.iter().find(|task| task.id == id).unwrap();
        assert!(!task.done);
        assert_eq!(task.completed_on, None);
        assert_eq!(task.completed_at, 0);
    }

    #[test]
    fn follow_ups_append_search_and_roundtrip() {
        let mut store = store();
        let id = store.tasks[1].id;
        assert!(!store.add_follow_up(id, "   ", day(23), 600, 1_000));
        assert!(store.add_follow_up(id, "  First call  ", day(23), 600, 1_000));
        assert!(store.add_follow_up(id, "Second note", day(24), 905, 2_000));
        let task = store.tasks.iter().find(|task| task.id == id).unwrap();
        assert_eq!(task.follow_ups.len(), 2);
        assert_eq!(task.follow_ups[0].text, "First call");
        assert_eq!(task.follow_ups[0].day, Some(day(23)));
        assert_eq!(task.follow_ups[0].minute, 600);
        assert_eq!(task.follow_ups[0].at, 1_000);
        assert_eq!(task.follow_ups[1].text, "Second note");
        assert_eq!(task.follow_ups[1].minute, 905);

        let json = serde_json::to_string(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tasks, store.tasks);

        let found: usize = search_groups(&store.tasks, &store.projects, "second note")
            .iter()
            .map(|group| group.tasks.len())
            .sum();
        assert_eq!(found, 1);
        // Tasks written before follow-ups existed load with an empty list.
        let legacy: Task =
            serde_json::from_str(r#"{"id":7,"title":"Legacy","project":1}"#).unwrap();
        assert!(legacy.follow_ups.is_empty());
    }

    #[test]
    fn json_roundtrip_keeps_dates_and_projects() {
        let store = store();
        let json = serde_json::to_string(&store).unwrap();
        assert!(json.contains(r#""due":"2026-12-22""#));
        assert!(json.contains(r#""projects":"#));
        assert!(json.contains(r#""project":1"#));
        assert!(json.contains(r#""description":"团队协作与季度目标""#));
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tasks, store.tasks);
        assert_eq!(back.projects, store.projects);
        assert_eq!(back.next_id, store.next_id);
        assert_eq!(back.settings.mode, store.settings.mode);
    }

    #[test]
    fn files_from_the_lists_version_load_as_projects() {
        let json = r#"{
          "version": 1,
          "tasks": [
            {"id": 4, "title": "Old task", "list": 2, "priority": "high", "due": "2026-12-22"}
          ],
          "lists": [{"id": 2, "name": "工作", "color": 3, "created_at": 0}],
          "next_id": 5,
          "settings": {"mode": "dark", "accent": "clay", "lang": "en", "view": {"list": 2}}
        }"#;
        let mut store: Store = serde_json::from_str(json).unwrap();
        store.normalize();
        assert_eq!(store.projects.len(), 1);
        assert_eq!(store.projects[0].name, "工作");
        assert_eq!(store.projects[0].description, "");
        assert_eq!(store.tasks[0].project, 2);
        assert_eq!(store.tasks[0].priority, Priority::High);
        assert_eq!(store.tasks[0].due, Some(day(22)));
        assert_eq!(store.settings.view, View::Project(2));
        assert_eq!(store.settings.lang, crate::settings::Lang::En);
        assert_eq!(store.settings.theme_light, "winc-paper");
        assert_eq!(store.settings.theme_dark, "winc-night");
    }

    #[test]
    fn load_moves_a_broken_file_aside() {
        let dir = std::env::temp_dir().join(format!("tock-test-{}", std::process::id()));
        let path = dir.join("tock.json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "{ not json").unwrap();
        assert!(Store::load(&path).is_none());
        assert!(!path.exists());
        assert!(dir.join("tock.corrupt.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_normalizes_missing_projects() {
        let json = r#"{"version":1,"tasks":[{"id":9,"title":"x","project":77}],"projects":[],"next_id":3}"#;
        let mut store: Store = serde_json::from_str(json).unwrap();
        store.normalize();
        assert_eq!(store.projects.len(), 1);
        assert_eq!(store.tasks[0].project, store.projects[0].id);
        assert_eq!(store.next_id, 10);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("tock-save-{}", std::process::id()));
        let path = dir.join("nested").join("tock.json");
        let store = store();
        store.save(&path).unwrap();
        let loaded = Store::load(&path).unwrap();
        assert_eq!(loaded.tasks, store.tasks);
        assert_eq!(loaded.projects, store.projects);
        assert_eq!(loaded.next_id, store.next_id);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod stage_tests {
    use super::*;

    #[test]
    fn stages_stay_in_sync_with_done_and_completion_stamps() {
        let today = Date::today();
        let mut store = Store::seed(today, 1_000);
        let doing = store.tasks.iter().find(|task| task.doing()).unwrap().id;
        assert!(!store.tasks.iter().find(|t| t.id == doing).unwrap().done);
        // Doing -> Done stamps completion.
        store.set_stage(doing, Stage::Done, today, 5_000);
        let task = store.tasks.iter().find(|t| t.id == doing).unwrap();
        assert!(task.done);
        assert_eq!(task.stage, Stage::Done);
        assert_eq!(task.completed_on, Some(today));
        // Done -> Todo clears it again.
        store.set_stage(doing, Stage::Todo, today, 6_000);
        let task = store.tasks.iter().find(|t| t.id == doing).unwrap();
        assert!(!task.done);
        assert_eq!(task.stage, Stage::Todo);
        assert_eq!(task.completed_at, 0);
        // The legacy done toggle keeps the stage consistent.
        store.set_done(doing, true, today, 7_000);
        assert_eq!(
            store.tasks.iter().find(|t| t.id == doing).unwrap().stage,
            Stage::Done
        );
        store.set_done(doing, false, today, 8_000);
        assert_eq!(
            store.tasks.iter().find(|t| t.id == doing).unwrap().stage,
            Stage::Todo
        );
    }

    #[test]
    fn schedules_validate_and_clamp() {
        let mut store = Store::seed(Date::today(), 1_000);
        let id = store.tasks[0].id;
        store.set_schedule(id, Some(600), 45);
        let task = store.tasks.iter().find(|t| t.id == id).unwrap();
        assert_eq!(task.scheduled_min, Some(600));
        assert_eq!(task.duration_min, 45);
        store.set_schedule(id, Some(2000), 1);
        let task = store.tasks.iter().find(|t| t.id == id).unwrap();
        assert_eq!(task.scheduled_min, None);
        assert_eq!(task.duration_min, 5);
        store.set_schedule(id, None, 30);
        assert_eq!(
            store
                .tasks
                .iter()
                .find(|t| t.id == id)
                .unwrap()
                .scheduled_min,
            None
        );
    }

    #[test]
    fn legacy_tasks_default_to_todo_and_normalize_done() {
        let legacy: Task =
            serde_json::from_str(r#"{"id":7,"title":"Legacy","project":1}"#).unwrap();
        assert_eq!(legacy.stage, Stage::Todo);
        assert_eq!(legacy.scheduled_min, None);
        assert_eq!(legacy.duration_min, 45);
        let done_legacy: Task =
            serde_json::from_str(r#"{"id":8,"title":"Done legacy","project":1,"done":true}"#)
                .unwrap();
        assert_eq!(done_legacy.effective_stage(), Stage::Done);
        // A file with done=true but no stage normalizes to Done on load.
        let json = r#"{"version":1,"tasks":[{"id":1,"title":"A","project":1,"done":true}],"projects":[{"id":1,"name":"P","color":0,"created_at":0}],"settings":{}}"#;
        let mut store: Store = serde_json::from_str(json).unwrap();
        store.normalize();
        assert_eq!(store.tasks[0].stage, Stage::Done);
        assert_eq!(store.tasks[0].duration_min, 45);
    }
}
