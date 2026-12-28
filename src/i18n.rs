//! Interface strings in Simplified Chinese and English, and the date wording each language
//! uses for due dates, project summaries and group headings.

use cpui::Date;

use crate::model::{GroupKind, Priority, Stage, Store, View};
use crate::settings::{Accent, AiProvider, Backdrop, Lang, Layout, Page, StylePreset, UiSkin};

/// Every fixed piece of text the interface shows.
pub struct Strings {
    pub views: &'static str,
    pub projects_section: &'static str,
    pub view_all: &'static str,
    pub view_today: &'static str,
    pub view_upcoming: &'static str,
    pub view_completed: &'static str,
    pub view_projects: &'static str,
    pub search_placeholder: &'static str,
    pub search_title: &'static str,
    pub new_task: &'static str,
    pub quick_all: &'static str,
    pub quick_named: &'static str,
    pub quick_details: &'static str,
    pub quick_details_tip: &'static str,
    pub quick_hint: &'static str,
    pub quick_add_label: &'static str,
    pub picker_tip: &'static str,

    pub group_overdue: &'static str,
    pub group_today: &'static str,
    pub group_later: &'static str,
    pub group_no_date: &'static str,
    pub group_done_today: &'static str,
    pub group_done_yesterday: &'static str,
    pub group_done_earlier: &'static str,
    pub group_search_open: &'static str,
    pub group_search_done: &'static str,

    pub due_today: &'static str,
    pub due_tomorrow: &'static str,
    pub due_day_after: &'static str,

    pub priority_none: &'static str,
    pub priority_low: &'static str,
    pub priority_medium: &'static str,
    pub priority_high: &'static str,

    pub edit_task: &'static str,
    pub delete_task: &'static str,
    pub mark_done: &'static str,
    pub mark_open: &'static str,
    pub open_details: &'static str,
    pub priority_menu: &'static str,
    pub move_to_project: &'static str,

    pub editor_new: &'static str,
    pub editor_edit: &'static str,
    pub editor_desc: &'static str,
    pub field_title: &'static str,
    pub title_placeholder: &'static str,
    pub title_required: &'static str,
    pub field_notes: &'static str,
    pub notes_placeholder: &'static str,
    pub field_follow_ups: &'static str,
    pub follow_up_placeholder: &'static str,
    pub follow_up_submit: &'static str,
    pub follow_up_today: &'static str,
    pub follow_up_yesterday: &'static str,
    pub field_project: &'static str,
    pub field_due: &'static str,
    pub due_placeholder: &'static str,
    pub quick_date_today: &'static str,
    pub quick_date_tomorrow: &'static str,
    pub quick_date_next_week: &'static str,
    pub quick_date_clear: &'static str,
    pub field_priority: &'static str,
    pub field_status: &'static str,
    pub mark_completed: &'static str,
    pub save: &'static str,
    pub cancel: &'static str,
    pub create_task: &'static str,
    pub delete: &'static str,

    pub clear_completed: &'static str,
    pub clear_completed_title: &'static str,
    pub clear_completed_confirm: &'static str,

    pub empty_all_title: &'static str,
    pub empty_all_body: &'static str,
    pub empty_project_title: &'static str,
    pub empty_project_body: &'static str,
    pub empty_today_title: &'static str,
    pub empty_today_body: &'static str,
    pub empty_upcoming_title: &'static str,
    pub empty_upcoming_body: &'static str,
    pub empty_completed_title: &'static str,
    pub empty_completed_body: &'static str,
    pub empty_search_title: &'static str,
    pub empty_search_body: &'static str,
    pub empty_new_task: &'static str,
    pub empty_view_upcoming: &'static str,

    pub week_title: &'static str,
    pub week_unit: &'static str,
    pub weekday_bars: [&'static str; 7],
    pub weekday_short: [&'static str; 7],
    pub weekday_long: [&'static str; 7],
    pub month_short: [&'static str; 12],

    pub settings: &'static str,
    pub settings_title: &'static str,
    pub done: &'static str,
    pub mode_system: &'static str,
    pub mode_light: &'static str,
    pub mode_dark: &'static str,
    pub lang_zh: &'static str,
    pub lang_en: &'static str,

    pub settings_tab_general: &'static str,
    pub settings_tab_pet: &'static str,
    pub settings_tab_appearance: &'static str,
    pub settings_tab_ai: &'static str,
    pub settings_tab_data: &'static str,
    pub settings_tab_shortcuts: &'static str,
    pub settings_tab_about: &'static str,

    pub accent_names: [&'static str; 6],
    pub settings_group_theme: &'static str,
    pub setting_theme: &'static str,
    pub setting_accent: &'static str,
    pub accent_theme_default: &'static str,
    pub setting_language: &'static str,

    pub settings_search_placeholder: &'static str,
    pub settings_no_results: &'static str,
    pub settings_close: &'static str,
    pub settings_group_interface: &'static str,
    pub settings_group_skin: &'static str,
    pub settings_group_window: &'static str,
    pub settings_group_pet: &'static str,
    pub setting_pet_enabled: &'static str,
    pub settings_group_curated_pets: &'static str,
    pub settings_group_custom_pets: &'static str,
    pub pet_upload_zip: &'static str,
    pub pet_upload_hint: &'static str,
    pub pet_import_failed: &'static str,
    pub settings_group_themes: &'static str,
    pub setting_theme_default: &'static str,

    pub settings_group_presets: &'static str,
    pub settings_group_advanced: &'static str,
    pub page_switch: &'static str,
    pub settings_group_panels: &'static str,
    pub settings_group_backdrop: &'static str,
    pub settings_group_palette: &'static str,
    pub setting_palette_source: &'static str,
    pub palette_default: &'static str,
    pub palette_packs: &'static str,
    pub settings_detail_pane: &'static str,
    pub settings_backdrop_strength: &'static str,
    pub settings_more_materials: &'static str,
    pub settings_group_island: &'static str,
    pub settings_island_radius: &'static str,
    pub settings_island_pad: &'static str,
    pub settings_island_gap: &'static str,
    pub settings_island_inner_pad: &'static str,
    pub settings_reset_preset: &'static str,
    pub preset_classic: &'static str,
    pub preset_paper: &'static str,
    pub preset_bento: &'static str,
    pub preset_night_flight: &'static str,
    pub preset_rain_lantern: &'static str,
    pub preset_board: &'static str,
    pub preset_custom: &'static str,
    pub page_list: &'static str,
    pub page_board: &'static str,
    pub layout_list: &'static str,
    pub layout_bento: &'static str,
    pub backdrop_none: &'static str,
    pub backdrop_theme: &'static str,
    pub backdrop_soft_light: &'static str,
    pub show_sidebar: &'static str,
    pub hide_sidebar: &'static str,
    pub stage_todo: &'static str,
    pub stage_doing: &'static str,
    pub stage_done: &'static str,
    pub field_time: &'static str,
    pub field_duration: &'static str,
    pub duration_30: &'static str,
    pub duration_45: &'static str,
    pub duration_60: &'static str,
    pub duration_90: &'static str,
    pub board_all: &'static str,
    pub board_filter_tip: &'static str,
    pub board_start: &'static str,
    pub board_pause: &'static str,
    pub board_add: &'static str,
    pub board_overview: &'static str,
    pub board_week: &'static str,
    pub board_projects: &'static str,
    pub board_empty: &'static str,
    pub view_switcher: &'static str,
    pub palette_title: &'static str,
    pub palette_tag_command: &'static str,
    pub palette_tag_view: &'static str,
    pub palette_tag_project: &'static str,
    pub palette_tag_style: &'static str,
    pub palette_placeholder: &'static str,
    pub palette_new_task: &'static str,
    pub palette_toggle_appearance: &'static str,
    pub palette_settings: &'static str,
    pub palette_project_prefix: &'static str,
    pub palette_style_prefix: &'static str,
    pub palette_no_results: &'static str,
    pub pet_use: &'static str,
    pub pet_in_use: &'static str,
    pub pet_input_placeholder: &'static str,
    pub pet_input_label: &'static str,
    pub overdue_short: &'static str,
    pub setting_close_action: &'static str,
    pub close_minimize_tray: &'static str,
    pub close_quit: &'static str,
    pub tray_show: &'static str,
    pub tray_quit: &'static str,
    pub settings_group_data: &'static str,
    pub settings_group_app: &'static str,
    pub settings_ai_provider_desc: &'static str,
    pub settings_group_api: &'static str,
    pub settings_group_ai_test: &'static str,
    pub settings_ai_url_desc: &'static str,
    pub settings_ai_key_desc: &'static str,
    pub settings_ai_model_desc: &'static str,
    pub settings_ai_test_desc: &'static str,
    pub ai_restore_default: &'static str,
    pub ai_not_set: &'static str,
    pub settings_ai_provider: &'static str,
    pub ai_provider_names: [&'static str; 5],
    pub settings_ai_url: &'static str,
    pub settings_ai_model: &'static str,
    pub settings_ai_key: &'static str,
    pub settings_ai_test_button: &'static str,
    pub settings_ai_test_action: &'static str,
    pub settings_ai_testing: &'static str,
    pub settings_ai_missing_url: &'static str,
    pub settings_ai_missing_model: &'static str,

    pub settings_storage: &'static str,
    pub settings_clear_row: &'static str,

    pub group_tasks: &'static str,
    pub group_navigation: &'static str,
    pub group_general: &'static str,
    pub shortcut_new: &'static str,
    pub shortcut_new_details: &'static str,
    pub shortcut_search: &'static str,
    pub shortcut_clear_quick: &'static str,
    pub shortcut_clear_search: &'static str,
    pub shortcut_undo: &'static str,
    pub shortcut_settings: &'static str,

    pub plugin_market: &'static str,
    pub plugin_template_download: &'static str,
    pub plugin_template_saved: &'static str,
    pub plugin_template_failed: &'static str,
    pub plugin_back: &'static str,
    pub plugin_status_enabled: &'static str,
    pub plugin_status_disabled: &'static str,
    pub plugin_status_installed: &'static str,
    pub plugin_status_not_installed: &'static str,
    pub plugin_report_title: &'static str,
    pub plugin_reload: &'static str,
    pub plugin_open_folder: &'static str,
    pub plugin_install: &'static str,
    pub plugin_uninstall: &'static str,
    pub plugin_enable: &'static str,
    pub plugin_disable: &'static str,
    pub plugin_run: &'static str,
    pub plugin_running: &'static str,
    pub plugin_builtin: &'static str,
    pub plugin_external: &'static str,
    pub plugin_permissions: &'static str,
    pub plugin_settings: &'static str,
    pub plugin_last_run: &'static str,
    pub plugin_never_run: &'static str,
    pub plugin_no_plugins: &'static str,
    pub plugin_pick: &'static str,
    pub plugin_history: &'static str,
    pub plugin_history_empty: &'static str,
    pub plugin_trigger_manual: &'static str,
    pub plugin_trigger_scheduled: &'static str,
    pub plugin_show_report: &'static str,
    pub plugin_hide_report: &'static str,
    pub plugin_ok: &'static str,
    pub plugin_folder_hint: &'static str,
    pub plugin_scan_errors: &'static str,
    pub plugin_manual: &'static str,
    pub plugin_daily: &'static str,
    pub plugin_install_first: &'static str,
    pub about_version: &'static str,
    pub about_built_with: &'static str,
    pub about_built_with_value: &'static str,
    pub about_rendering: &'static str,
    pub about_rendering_value: &'static str,
    pub about_legal: &'static str,

    pub project_new: &'static str,
    pub project_rename: &'static str,
    pub project_new_menu: &'static str,
    pub project_name: &'static str,
    pub project_name_placeholder: &'static str,
    pub project_name_required: &'static str,
    pub project_description: &'static str,
    pub project_description_placeholder: &'static str,
    pub project_no_description: &'static str,
    pub project_color: &'static str,
    pub project_create: &'static str,
    pub project_rename_menu: &'static str,
    pub project_delete_menu: &'static str,
    pub keep_one_project: &'static str,
    pub project_open_fmt: &'static str,
    pub project_done_fmt: &'static str,

    pub undo: &'static str,
    pub restored: &'static str,
}

static ZH: Strings = Strings {
    views: "视图",
    projects_section: "项目",
    view_all: "全部待办",
    view_today: "今天",
    view_upcoming: "即将到来",
    view_completed: "已完成",
    view_projects: "所有项目",
    search_placeholder: "搜索任务…",
    search_title: "搜索",
    new_task: "新建任务",
    quick_all: "添加任务，按 Enter 保存",
    quick_named: "添加到「{}」，按 Enter 保存",
    quick_details: "详细设置",
    quick_details_tip: "打开详细编辑",
    quick_hint: "Enter",
    quick_add_label: "快速添加任务",
    picker_tip: "新任务添加到哪个项目",

    group_overdue: "已逾期",
    group_today: "今天",
    group_later: "以后",
    group_no_date: "无日期",
    group_done_today: "今天完成",
    group_done_yesterday: "昨天完成",
    group_done_earlier: "更早",
    group_search_open: "待办",
    group_search_done: "已完成",

    due_today: "今天",
    due_tomorrow: "明天",
    due_day_after: "后天",

    priority_none: "无",
    priority_low: "低",
    priority_medium: "中",
    priority_high: "高",

    edit_task: "编辑任务",
    delete_task: "删除任务",
    mark_done: "标记为已完成",
    mark_open: "标记为未完成",
    open_details: "打开详情",
    priority_menu: "优先级",
    move_to_project: "移到项目",

    editor_new: "新建任务",
    editor_edit: "任务详情",
    editor_desc: "填写细节，保存后生效。",
    field_title: "标题",
    title_placeholder: "要做什么？",
    title_required: "请输入任务标题。",
    field_notes: "备注",
    notes_placeholder: "补充细节、链接或步骤…",
    field_follow_ups: "跟进记录",
    follow_up_placeholder: "记录今天的进展…",
    follow_up_submit: "提交跟进",
    follow_up_today: "今天",
    follow_up_yesterday: "昨天",
    field_project: "项目",
    field_due: "截止日期",
    due_placeholder: "不设截止日期",
    quick_date_today: "今天",
    quick_date_tomorrow: "明天",
    quick_date_next_week: "下周一",
    quick_date_clear: "清除",
    field_priority: "优先级",
    field_status: "状态",
    mark_completed: "标记为已完成",
    save: "保存",
    cancel: "取消",
    create_task: "创建任务",
    delete: "删除",

    clear_completed: "清除已完成",
    clear_completed_title: "清除所有已完成的任务？",
    clear_completed_confirm: "清除",

    empty_all_title: "还没有待办事项",
    empty_all_body: "在上方写下第一件要做的事，按 Enter 就能添加。",
    empty_project_title: "「{}」里还没有待办",
    empty_project_body: "为这个项目添加第一项任务吧。",
    empty_today_title: "今天没有到期的任务",
    empty_today_body: "享受当下，或者去看看接下来的安排。",
    empty_upcoming_title: "还没有安排以后的任务",
    empty_upcoming_body: "给任务设置一个未来的截止日期，它就会出现在这里。",
    empty_completed_title: "还没有完成的任务",
    empty_completed_body: "完成一项任务后，它会出现在这里。",
    empty_search_title: "没有找到匹配的任务",
    empty_search_body: "没有与「{}」匹配的待办或已完成任务。",
    empty_new_task: "新建任务",
    empty_view_upcoming: "查看即将到来",

    week_title: "近 7 天完成",
    week_unit: "项",
    weekday_bars: ["一", "二", "三", "四", "五", "六", "日"],
    weekday_short: ["周一", "周二", "周三", "周四", "周五", "周六", "周日"],
    weekday_long: [
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
        "星期日",
    ],
    month_short: [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],

    settings: "设置",
    settings_title: "设置",
    done: "完成",
    mode_system: "跟随系统",
    mode_light: "浅色",
    mode_dark: "深色",
    lang_zh: "简体中文",
    lang_en: "English",
    settings_tab_general: "通用",
    settings_tab_pet: "宠物",
    settings_tab_appearance: "外观",
    settings_tab_ai: "AI",
    settings_tab_data: "数据",
    settings_tab_shortcuts: "快捷键",
    settings_tab_about: "关于",

    accent_names: ["松绿", "陶土", "琥珀", "湖蓝", "靛青", "梅紫"],
    settings_group_theme: "颜色模式",
    setting_theme: "颜色模式",
    setting_accent: "强调色",
    accent_theme_default: "跟随主题",
    setting_language: "语言",

    settings_search_placeholder: "搜索设置",
    settings_no_results: "未找到匹配的设置",
    settings_close: "关闭",
    settings_group_interface: "界面",
    settings_group_skin: "材质",
    settings_group_window: "窗口",
    settings_group_pet: "桌宠",
    setting_pet_enabled: "启用桌宠",
    settings_group_curated_pets: "宠物",
    settings_group_custom_pets: "我的宠物",
    pet_upload_zip: "上传宠物 ZIP",
    pet_upload_hint: "ZIP：pet.json + spritesheet.webp / png",
    pet_import_failed: "导入失败",
    settings_group_themes: "主题包",
    setting_theme_default: "默认",
    settings_group_presets: "风格",
    settings_group_advanced: "高级自定义",
    page_switch: "页面",
    settings_group_panels: "面板",
    settings_group_backdrop: "背景",
    settings_group_palette: "配色",
    setting_palette_source: "配色来源",
    palette_default: "默认 Winc",
    palette_packs: "主题包",
    settings_detail_pane: "右侧面板",
    settings_backdrop_strength: "背景强度",
    settings_more_materials: "更多材质",
    settings_group_island: "浮岛",
    settings_island_radius: "圆角",
    settings_island_pad: "外边距",
    settings_island_gap: "间距",
    settings_island_inner_pad: "内边距",
    settings_reset_preset: "重置为预设",
    preset_classic: "经典（默认）",
    preset_paper: "A · 宣纸雅韵",
    preset_bento: "B · 浮空温室",
    preset_night_flight: "C · 夜航旗舰",
    preset_rain_lantern: "D · 雨夜灯笼",
    preset_board: "F · 晨雾看板",
    preset_custom: "自定义",
    page_list: "任务列表",
    page_board: "看板",
    layout_list: "列表",
    layout_bento: "浮岛卡片",
    backdrop_none: "无",
    backdrop_theme: "跟随主题",
    backdrop_soft_light: "浮光",
    show_sidebar: "显示侧栏",
    hide_sidebar: "隐藏侧栏",
    stage_todo: "待办",
    stage_doing: "进行中",
    stage_done: "已完成",
    field_time: "时间",
    field_duration: "时长",
    duration_30: "30 分钟",
    duration_45: "45 分钟",
    duration_60: "60 分钟",
    duration_90: "90 分钟",
    board_all: "全部",
    board_filter_tip: "按项目筛选",
    board_start: "开始",
    board_pause: "暂停",
    board_add: "添加任务",
    board_overview: "今日概览",
    board_week: "近 7 天完成",
    board_projects: "项目分布",
    board_empty: "暂无任务",
    view_switcher: "切换视图",
    palette_title: "命令面板",
    palette_tag_command: "命令",
    palette_tag_view: "视图",
    palette_tag_project: "项目",
    palette_tag_style: "风格",
    palette_placeholder: "输入命令或搜索任务…",
    palette_new_task: "新建任务",
    palette_toggle_appearance: "切换外观（浅色 / 深色 / 跟随系统）",
    palette_settings: "打开设置",
    palette_project_prefix: "项目",
    palette_style_prefix: "风格",
    palette_no_results: "没有匹配的命令或任务",
    pet_use: "使用",
    pet_in_use: "使用中",
    pet_input_placeholder: "写点待办，回车添加",
    pet_input_label: "给桌宠的任务",
    overdue_short: "逾期",
    setting_close_action: "关闭窗口时",
    close_minimize_tray: "最小化到托盘",
    close_quit: "直接退出",
    tray_show: "显示 Tock",
    tray_quit: "退出 Tock",
    settings_group_data: "数据",
    settings_group_app: "应用",
    settings_ai_provider_desc: "选择常用服务的预设，或切到自定义自行填写",
    settings_group_api: "接口",
    settings_group_ai_test: "连通性",
    settings_ai_url_desc: "模型服务的接口地址，包含版本路径",
    settings_ai_key_desc: "保存在本机的配置文件中",
    settings_ai_model_desc: "请求时指定的模型名称",
    settings_ai_test_desc: "向模型服务发送一次最小请求，验证地址、密钥与模型是否可用",
    ai_restore_default: "恢复默认",
    ai_not_set: "未设置",
    settings_ai_provider: "提供商",
    ai_provider_names: [
        "电信 AI 网关",
        "DeepSeek",
        "OpenAI",
        "Ollama（本地）",
        "自定义（OpenAI 兼容）",
    ],
    settings_ai_url: "服务地址",
    settings_ai_model: "模型",
    settings_ai_key: "API 密钥",
    settings_ai_test_button: "测试连接",
    settings_ai_test_action: "测试",
    settings_ai_testing: "正在测试连接…",
    settings_ai_missing_url: "请先填写服务地址。",
    settings_ai_missing_model: "请先填写模型名称。",

    settings_storage: "存储位置",
    settings_clear_row: "清除已完成任务",

    group_tasks: "任务",
    group_navigation: "导航",
    group_general: "通用",
    shortcut_new: "快速添加任务",
    shortcut_new_details: "打开完整的新建面板",
    shortcut_search: "搜索任务",
    shortcut_clear_quick: "清空快速添加框",
    shortcut_clear_search: "清除搜索并回到原视图",
    shortcut_undo: "撤销上一次移除",
    shortcut_settings: "打开设置",

    plugin_market: "插件市场",
    plugin_template_download: "下载模板",
    plugin_template_saved: "插件模板已保存到 {}，可修改后重新扫描",
    plugin_template_failed: "保存插件模板失败：",
    plugin_back: "返回插件市场",
    plugin_status_enabled: "已启用",
    plugin_status_disabled: "已停用",
    plugin_status_installed: "已安装",
    plugin_status_not_installed: "未安装",
    plugin_report_title: "生成的日报",
    plugin_reload: "重新扫描",
    plugin_open_folder: "打开插件目录",
    plugin_install: "安装",
    plugin_uninstall: "卸载",
    plugin_enable: "启用",
    plugin_disable: "停用",
    plugin_run: "立即运行",
    plugin_running: "运行中…",
    plugin_builtin: "内置",
    plugin_external: "外部",
    plugin_permissions: "权限",
    plugin_settings: "设置",
    plugin_last_run: "最近运行",
    plugin_never_run: "尚未运行",
    plugin_no_plugins: "还没有插件",
    plugin_pick: "从左侧选择一个插件",
    plugin_history: "运行记录",
    plugin_history_empty: "还没有运行记录。安装并启用带定时任务的插件后，每次手动或定时运行的结果都会保存在这里。",
    plugin_trigger_manual: "手动",
    plugin_trigger_scheduled: "定时",
    plugin_show_report: "查看日报",
    plugin_hide_report: "收起",
    plugin_ok: "确定",
    plugin_folder_hint: "把插件文件夹放进 {} 后点「重新扫描」；命令行插件以当前用户权限运行，请只安装可信插件。",
    plugin_scan_errors: "未能加载的外部插件",
    plugin_manual: "手动运行",
    plugin_daily: "每天 {}",
    plugin_install_first: "安装后可填写配置并运行",
    about_version: "版本",
    about_built_with: "界面工具包",
    about_built_with_value: "CPUI 0.4.3 · Immediate Mode",
    about_rendering: "渲染方式",
    about_rendering_value: "CPU 软件渲染，不依赖 GPU",
    about_legal: "© 2026 Tock · 使用 Rust 与 CPUI 0.4.3 构建",

    project_new: "新建项目",
    project_rename: "重命名项目",
    project_new_menu: "新建项目…",
    project_name: "项目名称",
    project_name_placeholder: "例如：秋季新品发布",
    project_name_required: "请输入项目名称。",
    project_description: "简介（可选）",
    project_description_placeholder: "一句话说明这个项目",
    project_no_description: "暂无简介",
    project_color: "颜色",
    project_create: "创建",
    project_rename_menu: "重命名…",
    project_delete_menu: "删除项目",
    keep_one_project: "至少保留一个项目",
    project_open_fmt: "{} 项待办",
    project_done_fmt: "已完成 {}/{}",

    undo: "撤销",
    restored: "已恢复",
};

static EN: Strings = Strings {
    views: "Views",
    projects_section: "Projects",
    view_all: "All tasks",
    view_today: "Today",
    view_upcoming: "Upcoming",
    view_completed: "Completed",
    view_projects: "All projects",
    search_placeholder: "Search tasks…",
    search_title: "Search",
    new_task: "New task",
    quick_all: "Add a task and press Enter",
    quick_named: "Add to “{}” and press Enter",
    quick_details: "Details",
    quick_details_tip: "Open the full editor",
    quick_hint: "Enter",
    quick_add_label: "Quick add a task",
    picker_tip: "Project for new tasks",

    group_overdue: "Overdue",
    group_today: "Today",
    group_later: "Later",
    group_no_date: "No date",
    group_done_today: "Done today",
    group_done_yesterday: "Done yesterday",
    group_done_earlier: "Earlier",
    group_search_open: "Open",
    group_search_done: "Completed",

    due_today: "Today",
    due_tomorrow: "Tomorrow",
    due_day_after: "In two days",

    priority_none: "None",
    priority_low: "Low",
    priority_medium: "Medium",
    priority_high: "High",

    edit_task: "Edit task",
    delete_task: "Delete task",
    mark_done: "Mark as done",
    mark_open: "Mark as open",
    open_details: "Open details",
    priority_menu: "Priority",
    move_to_project: "Move to project",

    editor_new: "New task",
    editor_edit: "Task details",
    editor_desc: "Fill in the details, then save.",
    field_title: "Title",
    title_placeholder: "What needs to be done?",
    title_required: "Enter a title.",
    field_notes: "Notes",
    notes_placeholder: "Add details, links, or steps…",
    field_follow_ups: "Follow-ups",
    follow_up_placeholder: "Log today's progress…",
    follow_up_submit: "Add follow-up",
    follow_up_today: "Today",
    follow_up_yesterday: "Yesterday",
    field_project: "Project",
    field_due: "Due date",
    due_placeholder: "No due date",
    quick_date_today: "Today",
    quick_date_tomorrow: "Tomorrow",
    quick_date_next_week: "Next Monday",
    quick_date_clear: "Clear",
    field_priority: "Priority",
    field_status: "Status",
    mark_completed: "Mark as completed",
    save: "Save",
    cancel: "Cancel",
    create_task: "Create task",
    delete: "Delete",

    clear_completed: "Clear completed",
    clear_completed_title: "Clear all completed tasks?",
    clear_completed_confirm: "Clear",

    empty_all_title: "Nothing on your list",
    empty_all_body: "Write down the first thing on your mind above and press Enter.",
    empty_project_title: "Nothing in “{}” yet",
    empty_project_body: "Add the first task to this project.",
    empty_today_title: "Nothing due today",
    empty_today_body: "Enjoy the moment, or look ahead at what is coming.",
    empty_upcoming_title: "Nothing scheduled ahead",
    empty_upcoming_body: "Give a task a future due date and it will show up here.",
    empty_completed_title: "No completed tasks yet",
    empty_completed_body: "Finished tasks are collected here.",
    empty_search_title: "No matching tasks",
    empty_search_body: "Nothing open or completed matches “{}”.",
    empty_new_task: "New task",
    empty_view_upcoming: "View upcoming",

    week_title: "Done in 7 days",
    week_unit: "",
    weekday_bars: ["M", "T", "W", "T", "F", "S", "S"],
    weekday_short: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    weekday_long: [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ],
    month_short: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],

    settings: "Settings",
    settings_title: "Settings",
    done: "Done",
    mode_system: "System",
    mode_light: "Light",
    mode_dark: "Dark",
    lang_zh: "简体中文",
    lang_en: "English",
    settings_tab_general: "General",
    settings_tab_pet: "Pet",
    settings_tab_appearance: "Appearance",
    settings_tab_ai: "AI",
    settings_tab_data: "Data",
    settings_tab_shortcuts: "Shortcuts",
    settings_tab_about: "About",

    accent_names: ["Pine", "Clay", "Amber", "Ocean", "Indigo", "Plum"],
    settings_group_theme: "Color mode",
    setting_theme: "Color Mode",
    setting_accent: "Accent color",
    accent_theme_default: "Follow theme",
    setting_language: "Language",

    settings_search_placeholder: "Search Settings",
    settings_no_results: "No matching settings",
    settings_close: "Close",
    settings_group_interface: "Interface",
    settings_group_skin: "Material",
    settings_group_window: "Window",
    settings_group_pet: "Desktop pet",
    setting_pet_enabled: "Enable desktop pet",
    settings_group_curated_pets: "Pets",
    settings_group_custom_pets: "My pets",
    pet_upload_zip: "Upload pet ZIP",
    pet_upload_hint: "ZIP: pet.json + spritesheet.webp / png",
    pet_import_failed: "Import failed",
    settings_group_themes: "Theme packs",
    setting_theme_default: "Default",
    settings_group_presets: "Style",
    settings_group_advanced: "Advanced customization",
    page_switch: "Page",
    settings_group_panels: "Panels",
    settings_group_backdrop: "Backdrop",
    settings_group_palette: "Colours",
    setting_palette_source: "Colour source",
    palette_default: "Default Winc",
    palette_packs: "Theme packs",
    settings_detail_pane: "Right panel",
    settings_backdrop_strength: "Backdrop strength",
    settings_more_materials: "More materials",
    settings_group_island: "Islands",
    settings_island_radius: "Corner radius",
    settings_island_pad: "Outer margin",
    settings_island_gap: "Gap",
    settings_island_inner_pad: "Inner padding",
    settings_reset_preset: "Reset to preset",
    preset_classic: "Classic (default)",
    preset_paper: "A · Paper & Ink",
    preset_bento: "B · Floating Greenhouse",
    preset_night_flight: "C · Night Flight",
    preset_rain_lantern: "D · Rain Lanterns",
    preset_board: "F · Morning Mist Board",
    preset_custom: "Custom",
    page_list: "Task list",
    page_board: "Board",
    layout_list: "List",
    layout_bento: "Floating islands",
    backdrop_none: "None",
    backdrop_theme: "Follow theme",
    backdrop_soft_light: "Soft glow",
    show_sidebar: "Show sidebar",
    hide_sidebar: "Hide sidebar",
    stage_todo: "To do",
    stage_doing: "In progress",
    stage_done: "Done",
    field_time: "Time",
    field_duration: "Duration",
    duration_30: "30 min",
    duration_45: "45 min",
    duration_60: "60 min",
    duration_90: "90 min",
    board_all: "All",
    board_filter_tip: "Filter by project",
    board_start: "Start",
    board_pause: "Pause",
    board_add: "Add task",
    board_overview: "Overview",
    board_week: "Done in 7 days",
    board_projects: "Projects",
    board_empty: "No tasks",
    view_switcher: "Switch view",
    palette_title: "Command palette",
    palette_tag_command: "Command",
    palette_tag_view: "View",
    palette_tag_project: "Project",
    palette_tag_style: "Style",
    palette_placeholder: "Type a command or search tasks…",
    palette_new_task: "New task",
    palette_toggle_appearance: "Toggle appearance (light / dark / system)",
    palette_settings: "Open settings",
    palette_project_prefix: "Project",
    palette_style_prefix: "Style",
    palette_no_results: "No matching commands or tasks",
    pet_use: "Use",
    pet_in_use: "In use",
    pet_input_placeholder: "Add a task, press Enter",
    pet_input_label: "New task from the pet",
    overdue_short: "overdue",
    setting_close_action: "When closing the window",
    close_minimize_tray: "Minimize to tray",
    close_quit: "Quit",
    tray_show: "Show Tock",
    tray_quit: "Quit Tock",
    settings_group_data: "Data",
    settings_group_app: "Application",
    settings_ai_provider_desc: "Use a preset for a common service, or pick Custom to enter your own",
    settings_group_api: "API",
    settings_group_ai_test: "Connection",
    settings_ai_url_desc: "Endpoint of the model service, including the version path",
    settings_ai_key_desc: "Stored in the local config file",
    settings_ai_model_desc: "Model name specified in each request",
    settings_ai_test_desc: "Sends one tiny request to verify the URL, key, and model",
    ai_restore_default: "Reset",
    ai_not_set: "Not set",
    settings_ai_provider: "Provider",
    ai_provider_names: [
        "China Telecom AI Gateway",
        "DeepSeek",
        "OpenAI",
        "Ollama (local)",
        "Custom (OpenAI-compatible)",
    ],
    settings_ai_url: "Service URL",
    settings_ai_model: "Model",
    settings_ai_key: "API Key",
    settings_ai_test_button: "Test connection",
    settings_ai_test_action: "Test",
    settings_ai_testing: "Testing connection…",
    settings_ai_missing_url: "Enter the service URL first.",
    settings_ai_missing_model: "Enter a model name first.",

    settings_storage: "Stored at",
    settings_clear_row: "Clear completed tasks",

    group_tasks: "Tasks",
    group_navigation: "Navigation",
    group_general: "General",
    shortcut_new: "Quick add a task",
    shortcut_new_details: "Open the full editor",
    shortcut_search: "Search tasks",
    shortcut_clear_quick: "Clear the quick-add field",
    shortcut_clear_search: "Clear the search and return to the view",
    shortcut_undo: "Undo the last removal",
    shortcut_settings: "Open settings",

    plugin_market: "Plugin Market",
    plugin_template_download: "Template",
    plugin_template_saved: "Plugin template saved to {}. Edit it, then Rescan",
    plugin_template_failed: "Could not save the plugin template: ",
    plugin_back: "Back to Plugin Market",
    plugin_status_enabled: "Enabled",
    plugin_status_disabled: "Disabled",
    plugin_status_installed: "Installed",
    plugin_status_not_installed: "Not installed",
    plugin_report_title: "Generated report",
    plugin_reload: "Rescan",
    plugin_open_folder: "Open Folder",
    plugin_install: "Install",
    plugin_uninstall: "Uninstall",
    plugin_enable: "Enable",
    plugin_disable: "Disable",
    plugin_run: "Run now",
    plugin_running: "Running…",
    plugin_builtin: "Built in",
    plugin_external: "External",
    plugin_permissions: "Permissions",
    plugin_settings: "Settings",
    plugin_last_run: "Last run",
    plugin_never_run: "Not run yet",
    plugin_no_plugins: "No plugins yet",
    plugin_pick: "Pick a plugin on the left",
    plugin_history: "Run History",
    plugin_history_empty: "No runs yet. Once a scheduled plugin is installed and enabled, every manual or timed run is kept here.",
    plugin_trigger_manual: "Manual",
    plugin_trigger_scheduled: "Scheduled",
    plugin_show_report: "Show report",
    plugin_hide_report: "Hide report",
    plugin_ok: "OK",
    plugin_folder_hint: "Put plugin folders into {} and Rescan. Command plugins run with your user privileges; install only plugins you trust.",
    plugin_scan_errors: "External plugins that could not be loaded",
    plugin_manual: "Manual",
    plugin_daily: "Daily at {}",
    plugin_install_first: "Install to configure and run it",
    about_version: "Version",
    about_built_with: "Interface toolkit",
    about_built_with_value: "CPUI 0.4.3 · Immediate Mode",
    about_rendering: "Rendering",
    about_rendering_value: "CPU software rendering, no GPU needed",
    about_legal: "© 2026 Tock · Built with Rust and CPUI 0.4.3",

    project_new: "New project",
    project_rename: "Rename project",
    project_new_menu: "New project…",
    project_name: "Project name",
    project_name_placeholder: "e.g. Autumn launch",
    project_name_required: "Enter a project name.",
    project_description: "Description (optional)",
    project_description_placeholder: "What is this project about?",
    project_no_description: "No description",
    project_color: "Color",
    project_create: "Create",
    project_rename_menu: "Rename…",
    project_delete_menu: "Delete project",
    keep_one_project: "Keep at least one project",
    project_open_fmt: "{} open",
    project_done_fmt: "{} of {} done",

    undo: "Undo",
    restored: "Restored",
};

/// The strings for `lang`.
pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::Zh => &ZH,
        Lang::En => &EN,
    }
}

/// The title of a smart view or a project.
pub fn view_title(lang: Lang, store: &Store, view: View) -> String {
    let s = strings(lang);
    match view {
        View::All => s.view_all.into(),
        View::Today => s.view_today.into(),
        View::Upcoming => s.view_upcoming.into(),
        View::Completed => s.view_completed.into(),
        View::Projects => s.view_projects.into(),
        View::Project(id) => match store.project(id) {
            Some(project) => project.name.clone(),
            None => s.view_all.into(),
        },
    }
}

/// The line under the view title when no search is active.
pub fn subtitle(lang: Lang, store: &Store, view: View, today: Date) -> String {
    let counts = store.counts(today);
    match (lang, view) {
        (Lang::Zh, View::All) => {
            format!("还有 {} 项待办 · {} 项已完成", counts.all, counts.completed)
        }
        (Lang::En, View::All) => match (counts.all, counts.completed) {
            (1, 0) => "1 open task".into(),
            (1, _) => format!("1 open task · {} completed", counts.completed),
            (n, 0) => format!("{n} open tasks"),
            (n, m) => format!("{n} open tasks · {m} completed"),
        },
        (_, View::Today) => today_line(lang, today),
        (Lang::Zh, View::Upcoming) => format!("{} 项已安排", counts.upcoming),
        (Lang::En, View::Upcoming) => match counts.upcoming {
            1 => "1 scheduled task".into(),
            n => format!("{n} scheduled tasks"),
        },
        (Lang::Zh, View::Completed) => format!("共完成 {} 项", counts.completed),
        (Lang::En, View::Completed) => match counts.completed {
            1 => "1 completed task".into(),
            n => format!("{n} completed tasks"),
        },
        (Lang::Zh, View::Projects) => projects_subtitle_zh(store.projects.len(), counts.all),
        (Lang::En, View::Projects) => projects_subtitle_en(store.projects.len(), counts.all),
        (Lang::Zh, View::Project(id)) => {
            let open = store.project_open(id);
            let done = store.project_done(id);
            let mut line = format!("{open} 项待办 · {done} 项已完成");
            if let Some(description) = store
                .project(id)
                .map(|project| project.description.trim())
                .filter(|description| !description.is_empty())
            {
                line = format!("{description} · {line}");
            }
            line
        }
        (Lang::En, View::Project(id)) => {
            let open = store.project_open(id);
            let done = store.project_done(id);
            let line = format!("{open} open · {done} completed");
            match store
                .project(id)
                .map(|project| project.description.trim())
                .filter(|description| !description.is_empty())
            {
                Some(description) => format!("{description} · {line}"),
                None => line,
            }
        }
    }
}

fn projects_subtitle_zh(projects: usize, open: usize) -> String {
    format!("{projects} 个项目 · {open} 项待办")
}

fn projects_subtitle_en(projects: usize, open: usize) -> String {
    let p = if projects == 1 {
        "1 project".to_string()
    } else {
        format!("{projects} projects")
    };
    let o = if open == 1 {
        "1 open task".to_string()
    } else {
        format!("{open} open tasks")
    };
    format!("{p} · {o}")
}

/// The two small counts on a project card: open tasks, then completed of total.
pub fn project_counts(lang: Lang, open: usize, done: usize) -> (String, String) {
    let s = strings(lang);
    (
        s.project_open_fmt.replace("{}", &open.to_string()),
        s.project_done_fmt
            .replacen("{}", &done.to_string(), 1)
            .replacen("{}", &(open + done).to_string(), 1),
    )
}

/// The line under the search title.
pub fn search_subtitle(lang: Lang, query: &str, found: usize) -> String {
    match lang {
        Lang::Zh => format!("找到 {found} 项与「{}」匹配的任务", query.trim()),
        Lang::En => match found {
            1 => format!("1 result for “{}”", query.trim()),
            n => format!("{n} results for “{}”", query.trim()),
        },
    }
}

/// Today's date written out in full.
pub fn today_line(lang: Lang, today: Date) -> String {
    let s = strings(lang);
    let weekday = s.weekday_long[usize::from(today.weekday())];
    match lang {
        Lang::Zh => format!("{}月{}日 · {weekday}", today.month(), today.day()),
        Lang::En => format!(
            "{weekday}, {} {}, {}",
            s.month_short[usize::from(today.month() - 1)],
            today.day(),
            today.year()
        ),
    }
}

/// A date without the year when it is the current year.
pub fn date_short(lang: Lang, date: Date, today: Date) -> String {
    let s = strings(lang);
    let month = s.month_short[usize::from(date.month() - 1)];
    if date.year() == today.year() {
        match lang {
            Lang::Zh => format!("{month}{}日", date.day()),
            Lang::En => format!("{month} {}", date.day()),
        }
    } else {
        match lang {
            Lang::Zh => format!("{}年{month}{}日", date.year(), date.day()),
            Lang::En => format!("{month} {}, {}", date.day(), date.year()),
        }
    }
}

/// A heading for a day in the Upcoming view, such as `明天 · 12月24日 周四`.
pub fn date_heading(lang: Lang, date: Date, today: Date) -> String {
    let s = strings(lang);
    let weekday = s.weekday_short[usize::from(date.weekday())];
    let relative = match today.days_until(date) {
        0 => Some(s.due_today),
        1 => Some(s.due_tomorrow),
        2 => Some(s.due_day_after),
        _ => None,
    };
    match lang {
        Lang::Zh => {
            let date_part = if date.year() == today.year() {
                format!("{}月{}日", date.month(), date.day())
            } else {
                format!("{}年{}月{}日", date.year(), date.month(), date.day())
            };
            match relative {
                Some(word) => format!("{word} · {date_part} {weekday}"),
                None => format!("{date_part} {weekday}"),
            }
        }
        Lang::En => {
            let date_part = if date.year() == today.year() {
                format!(
                    "{}, {} {}",
                    weekday,
                    s.month_short[usize::from(date.month() - 1)],
                    date.day()
                )
            } else {
                format!(
                    "{}, {} {}, {}",
                    weekday,
                    s.month_short[usize::from(date.month() - 1)],
                    date.day(),
                    date.year()
                )
            };
            match relative {
                Some(word) => format!("{word} · {date_part}"),
                None => date_part,
            }
        }
    }
}

/// The day and time label of a follow-up note, such as `今天 14:30` or `12月24日 09:15`.
pub fn follow_up_time(lang: Lang, day: Date, minute: u16, today: Date) -> String {
    let s = strings(lang);
    let time = format!("{:02}:{:02}", minute / 60, minute % 60);
    match today.days_until(day) {
        0 => format!("{} {time}", s.follow_up_today),
        -1 => format!("{} {time}", s.follow_up_yesterday),
        _ => format!("{} {time}", date_short(lang, day, today)),
    }
}

/// The wording of a due-date chip.
pub fn due_chip(lang: Lang, due: Date, today: Date) -> String {
    let s = strings(lang);
    let days = today.days_until(due);
    match days {
        d if d < 0 => match lang {
            Lang::Zh => format!("逾期 {} 天", -d),
            Lang::En => format!("{0}d overdue", -d),
        },
        0 => s.due_today.into(),
        1 => s.due_tomorrow.into(),
        2 => s.due_day_after.into(),
        _ => date_short(lang, due, today),
    }
}

/// The heading of a group in the task list.
pub fn group_title(lang: Lang, kind: &GroupKind, today: Date) -> String {
    let s = strings(lang);
    match kind {
        GroupKind::Overdue => s.group_overdue.into(),
        GroupKind::Today => s.group_today.into(),
        GroupKind::Later => s.group_later.into(),
        GroupKind::NoDate => s.group_no_date.into(),
        GroupKind::Date(date) => date_heading(lang, *date, today),
        GroupKind::DoneToday => s.group_done_today.into(),
        GroupKind::DoneYesterday => s.group_done_yesterday.into(),
        GroupKind::DoneEarlier => s.group_done_earlier.into(),
        GroupKind::SearchOpen => s.group_search_open.into(),
        GroupKind::SearchDone => s.group_search_done.into(),
    }
}

/// The name of a priority.
pub fn priority_name(lang: Lang, priority: Priority) -> &'static str {
    let s = strings(lang);
    match priority {
        Priority::None => s.priority_none,
        Priority::Low => s.priority_low,
        Priority::Medium => s.priority_medium,
        Priority::High => s.priority_high,
    }
}

/// The placeholder of the quick-add field for the current view.
pub fn quick_placeholder(lang: Lang, store: &Store, view: View) -> String {
    let s = strings(lang);
    match view {
        View::Project(id) => match store.project(id) {
            Some(project) => s.quick_named.replace("{}", &project.name),
            None => s.quick_all.into(),
        },
        View::Today => s.quick_named.replace("{}", s.due_today),
        View::Upcoming => s.quick_named.replace("{}", s.due_tomorrow),
        _ => s.quick_all.into(),
    }
}

/// The title of the dialog that deletes a project.
pub fn delete_project_title(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Zh => format!("删除项目「{name}」？"),
        Lang::En => format!("Delete “{name}”?"),
    }
}

/// The explanation in the dialog that deletes a project.
pub fn delete_project_body(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Zh => format!("项目中的 {count} 项任务会一并删除，稍后仍可撤销。"),
        Lang::En => match count {
            0 => "The project is empty. You can undo this.".into(),
            1 => "Its 1 task will be deleted too. You can undo this.".into(),
            n => format!("Its {n} tasks will be deleted too. You can undo this."),
        },
    }
}

/// The explanation in the dialog that clears completed tasks.
pub fn clear_completed_body(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Zh => format!("将移除 {count} 项已完成的任务，稍后仍可撤销。"),
        Lang::En => match count {
            1 => "1 completed task will be removed. You can undo this.".into(),
            n => format!("{n} completed tasks will be removed. You can undo this."),
        },
    }
}

/// The toast shown after deleting a task.
pub fn deleted_task_toast(lang: Lang, title: &str) -> String {
    let short: String = if title.chars().count() > 18 {
        title.chars().take(18).collect::<String>() + "…"
    } else {
        title.to_string()
    };
    match lang {
        Lang::Zh => format!("已删除「{short}」"),
        Lang::En => format!("Deleted “{short}”"),
    }
}

/// The toast shown after deleting a project.
pub fn deleted_project_toast(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Zh => format!("已删除项目「{name}」"),
        Lang::En => format!("Deleted project “{name}”"),
    }
}

/// The toast shown after clearing completed tasks.
pub fn cleared_toast(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Zh => format!("已清除 {count} 项已完成任务"),
        Lang::En => match count {
            1 => "Cleared 1 completed task".into(),
            n => format!("Cleared {n} completed tasks"),
        },
    }
}

/// The seven weekday labels shown under the week chart, oldest first, ending on `today`'s
/// weekday so the highlighted last bar always carries today's real weekday.
pub fn week_labels(lang: Lang, today: Date) -> [&'static str; 7] {
    let bars = strings(lang).weekday_bars;
    std::array::from_fn(|index| bars[today.add_days(index as i64 - 6).weekday() as usize])
}

/// The display name of a curated style preset.
pub fn preset_name(lang: Lang, preset: StylePreset) -> &'static str {
    let s = strings(lang);
    match preset {
        StylePreset::Classic => s.preset_classic,
        StylePreset::Paper => s.preset_paper,
        StylePreset::Bento => s.preset_bento,
        StylePreset::NightFlight => s.preset_night_flight,
        StylePreset::RainLantern => s.preset_rain_lantern,
        StylePreset::Board => s.preset_board,
        StylePreset::Custom => s.preset_custom,
    }
}

/// The short letter of a curated preset card ("A".."F"), empty for Classic / Custom.
pub fn preset_letter(preset: StylePreset) -> &'static str {
    match preset {
        StylePreset::Paper => "A",
        StylePreset::Bento => "B",
        StylePreset::NightFlight => "C",
        StylePreset::RainLantern => "D",
        StylePreset::Board => "F",
        StylePreset::Classic | StylePreset::Custom => "",
    }
}

/// The display name of a top-level page structure.
pub fn page_name(lang: Lang, page: Page) -> &'static str {
    let s = strings(lang);
    match page {
        Page::List => s.page_list,
        Page::Board => s.page_board,
    }
}

/// The text shown beside the advanced header after a preset has been customized.
pub fn customized_from(lang: Lang, preset: StylePreset) -> String {
    let name = preset_name(lang, preset);
    match lang {
        Lang::Zh => format!("已基于「{name}」自定义"),
        Lang::En => format!("Customized from “{name}”"),
    }
}

pub fn layout_name(lang: Lang, layout: Layout) -> &'static str {
    let s = strings(lang);
    match layout {
        Layout::List => s.layout_list,
        Layout::Bento => s.layout_bento,
    }
}

pub fn backdrop_name(lang: Lang, backdrop: Backdrop) -> &'static str {
    let s = strings(lang);
    match backdrop {
        Backdrop::None => s.backdrop_none,
        Backdrop::Theme => s.backdrop_theme,
        Backdrop::SoftLight => s.backdrop_soft_light,
    }
}

pub fn stage_name(lang: Lang, stage: Stage) -> &'static str {
    let s = strings(lang);
    match stage {
        Stage::Todo => s.stage_todo,
        Stage::Doing => s.stage_doing,
        Stage::Done => s.stage_done,
    }
}

/// The display name of a UI skin (the overall interface style).
pub fn ui_skin_name(lang: Lang, skin: UiSkin) -> &'static str {
    match (lang, skin) {
        (Lang::Zh, UiSkin::Classic) => "经典",
        (Lang::Zh, UiSkin::Qq) => "QQ 风",
        (Lang::Zh, UiSkin::Retro) => "复古",
        (Lang::Zh, UiSkin::Cartoon) => "卡通",
        (Lang::Zh, UiSkin::Paper) => "纸感",
        (Lang::Zh, UiSkin::Soft) => "柔边",
        (Lang::Zh, UiSkin::Glass) => "冷玻璃",
        (Lang::Zh, UiSkin::DenseNight) => "高密度",
        (Lang::Zh, UiSkin::Nocturne) => "暖玻璃",
        (Lang::En, UiSkin::Classic) => "Classic",
        (Lang::En, UiSkin::Qq) => "QQ",
        (Lang::En, UiSkin::Retro) => "Retro",
        (Lang::En, UiSkin::Cartoon) => "Cartoon",
        (Lang::En, UiSkin::Paper) => "Paper",
        (Lang::En, UiSkin::Soft) => "Soft edges",
        (Lang::En, UiSkin::Glass) => "Cool glass",
        (Lang::En, UiSkin::DenseNight) => "Dense",
        (Lang::En, UiSkin::Nocturne) => "Warm glass",
    }
}

/// The heading of the pet's morning reminder bubble.
pub fn pet_reminder_heading(lang: Lang, count: usize) -> String {
    match (lang, count) {
        (Lang::Zh, 0) => "早上好！今天没有到期的任务".into(),
        (Lang::Zh, n) => format!("早上好！今天有 {n} 项待办"),
        (Lang::En, 1) => "Good morning! 1 task due today".into(),
        (Lang::En, n) => format!("Good morning! {n} tasks due today"),
    }
}

/// The trailing line when the reminder bubble cannot show every task.
pub fn pet_reminder_more(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Zh => format!("还有 {count} 项"),
        Lang::En => format!("+{count} more"),
    }
}

/// The name of an accent colour.
pub fn accent_name(lang: Lang, accent: Accent) -> &'static str {
    let index = Accent::ALL.iter().position(|&a| a == accent).unwrap_or(0);
    strings(lang).accent_names[index]
}

/// The display name of a built-in Winc theme, in the interface language.
pub fn theme_name(lang: Lang, id: &str) -> &'static str {
    match (lang, id) {
        (Lang::Zh, "winc-day") => "Winc 晴昼",
        (Lang::Zh, "winc-paper") => "Winc 宣纸",
        (Lang::Zh, "sky") => "晴空",
        (Lang::Zh, "paper") => "素纸",
        (Lang::Zh, "vermilion") => "朱砂",
        (Lang::Zh, "mist") => "晨雾",
        (Lang::Zh, "veil-snow") => "雪幕",
        (Lang::Zh, "veil-linen") => "纱幕",
        (Lang::Zh, "winc-night") => "Winc 夜航",
        (Lang::Zh, "winc-slate") => "Winc 远山",
        (Lang::Zh, "ink") => "墨蓝",
        (Lang::Zh, "ember") => "炭火",
        (Lang::Zh, "midnight") => "深夜",
        (Lang::Zh, "dusk") => "暮紫",
        (Lang::Zh, "veil-night") => "夜幕",
        (Lang::Zh, "veil-umber") => "檀幕",
        (Lang::En, "winc-day") => "Winc Daylight",
        (Lang::En, "winc-paper") => "Winc Rice Paper",
        (Lang::En, "sky") => "Clear Sky",
        (Lang::En, "paper") => "Plain Paper",
        (Lang::En, "vermilion") => "Vermilion",
        (Lang::En, "mist") => "Morning Mist",
        (Lang::En, "veil-snow") => "Snow Veil",
        (Lang::En, "veil-linen") => "Linen Veil",
        (Lang::En, "winc-night") => "Winc Night Flight",
        (Lang::En, "winc-slate") => "Winc Distant Hills",
        (Lang::En, "ink") => "Ink Blue",
        (Lang::En, "ember") => "Ember",
        (Lang::En, "midnight") => "Midnight",
        (Lang::En, "dusk") => "Dusk",
        (Lang::En, "veil-night") => "Night Veil",
        (Lang::En, "veil-umber") => "Umber Veil",
        (Lang::Zh, _) => "Winc 宣纸",
        (Lang::En, _) => "Winc Rice Paper",
    }
}

/// The name of an AI provider preset.
pub fn provider_name(lang: Lang, provider: AiProvider) -> &'static str {
    let index = AiProvider::ALL
        .iter()
        .position(|&p| p == provider)
        .unwrap_or(0);
    strings(lang).ai_provider_names[index]
}

/// The line shown after a successful connectivity test.
pub fn ai_test_ok(lang: Lang, status: u16, millis: u128) -> String {
    let seconds = millis as f64 / 1000.0;
    match lang {
        Lang::Zh => format!("连接成功 · HTTP {status} · {seconds:.2} 秒"),
        Lang::En => format!("Connected · HTTP {status} · {seconds:.2} s"),
    }
}

/// The line shown after a failed connectivity test.
pub fn ai_test_failed(lang: Lang, message: &str) -> String {
    match lang {
        Lang::Zh => format!("连接失败：{message}"),
        Lang::En => format!("Connection failed: {message}"),
    }
}

/// The theme mode's name.
pub fn mode_name(lang: Lang, mode: crate::settings::ThemeMode) -> &'static str {
    let s = strings(lang);
    match mode {
        crate::settings::ThemeMode::System => s.mode_system,
        crate::settings::ThemeMode::Light => s.mode_light,
        crate::settings::ThemeMode::Dark => s.mode_dark,
    }
}

/// The tooltip of the appearance button.
pub fn appearance_tip(lang: Lang, mode: crate::settings::ThemeMode) -> String {
    let name = mode_name(lang, mode);
    match lang {
        Lang::Zh => format!("外观：{name}（点击切换）"),
        Lang::En => format!("Appearance: {name} (click to switch)"),
    }
}

/// The tooltip of a priority flag.
pub fn priority_tip(lang: Lang, priority: Priority) -> String {
    let name = priority_name(lang, priority);
    match lang {
        Lang::Zh => format!("优先级：{name}"),
        Lang::En => format!("Priority: {name}"),
    }
}

/// The label of the button that opens the settings dialog.
pub fn settings_tip(lang: Lang) -> String {
    match lang {
        Lang::Zh => "设置".into(),
        Lang::En => "Settings".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_chips_read_naturally() {
        let today = Date::new(2026, 12, 23).unwrap();
        assert_eq!(due_chip(Lang::Zh, today, today), "今天");
        assert_eq!(due_chip(Lang::Zh, today.add_days(1), today), "明天");
        assert_eq!(due_chip(Lang::Zh, today.add_days(-2), today), "逾期 2 天");
        assert_eq!(due_chip(Lang::Zh, today.add_days(4), today), "12月27日");
        assert_eq!(due_chip(Lang::En, today.add_days(4), today), "Dec 27");
        assert_eq!(due_chip(Lang::En, today.add_days(-1), today), "1d overdue");
    }

    #[test]
    fn follow_up_stamps_read_naturally() {
        let today = Date::new(2026, 12, 23).unwrap();
        assert_eq!(
            follow_up_time(Lang::Zh, today, 14 * 60 + 30, today),
            "今天 14:30"
        );
        assert_eq!(
            follow_up_time(Lang::En, today.add_days(-1), 9 * 60 + 5, today),
            "Yesterday 09:05"
        );
        assert_eq!(
            follow_up_time(Lang::Zh, today.add_days(-5), 8 * 60, today),
            "12月18日 08:00"
        );
        assert_eq!(
            follow_up_time(Lang::En, today.add_days(-5), 8 * 60, today),
            "Dec 18 08:00"
        );
    }

    #[test]
    fn headings_include_relative_days() {
        let today = Date::new(2026, 12, 23).unwrap();
        // 2026-12-23 is a Wednesday.
        assert_eq!(
            date_heading(Lang::Zh, today.add_days(1), today),
            "明天 · 12月24日 周四"
        );
        assert_eq!(
            date_heading(Lang::En, today.add_days(1), today),
            "Tomorrow · Thu, Dec 24"
        );
        assert_eq!(today_line(Lang::Zh, today), "12月23日 · 星期三");
    }

    #[test]
    fn project_subtitles_and_counts_read_naturally() {
        let today = Date::new(2026, 12, 23).unwrap();
        let mut store = Store::seed(today, 0);
        store.settings.view = View::Projects;
        assert_eq!(
            subtitle(Lang::Zh, &store, View::Projects, today),
            "3 个项目 · 6 项待办"
        );
        assert_eq!(
            subtitle(Lang::En, &store, View::Projects, today),
            "3 projects · 6 open tasks"
        );
        store.settings.view = View::Project(2);
        assert_eq!(
            subtitle(Lang::Zh, &store, View::Project(2), today),
            "健康、家务与日常安排 · 2 项待办 · 2 项已完成"
        );
        assert_eq!(
            subtitle(Lang::En, &store, View::Project(3), today),
            "读书与长期积累 · 1 open · 0 completed"
        );
        assert_eq!(
            project_counts(Lang::Zh, 3, 1),
            ("3 项待办".to_string(), "已完成 1/4".to_string())
        );
        assert_eq!(
            project_counts(Lang::En, 3, 1),
            ("3 open".to_string(), "1 of 4 done".to_string())
        );
    }

    #[test]
    fn week_labels_follow_the_real_weekday_of_today() {
        let thursday = Date::new(2026, 12, 24).unwrap();
        assert_eq!(thursday.weekday(), 3, "Thursday with Monday = 0");
        assert_eq!(
            week_labels(Lang::Zh, thursday),
            ["五", "六", "日", "一", "二", "三", "四"]
        );
        assert_eq!(
            week_labels(Lang::En, thursday),
            ["F", "S", "S", "M", "T", "W", "T"]
        );
    }

    #[test]
    fn ai_strings_read_naturally() {
        assert_eq!(provider_name(Lang::Zh, AiProvider::Telecom), "电信 AI 网关");
        assert_eq!(
            provider_name(Lang::En, AiProvider::Telecom),
            "China Telecom AI Gateway"
        );
        assert_eq!(
            provider_name(Lang::Zh, AiProvider::Custom),
            "自定义（OpenAI 兼容）"
        );
        assert_eq!(
            ai_test_ok(Lang::Zh, 200, 1506),
            "连接成功 · HTTP 200 · 1.51 秒"
        );
        assert_eq!(
            ai_test_ok(Lang::En, 200, 1506),
            "Connected · HTTP 200 · 1.51 s"
        );
        assert_eq!(
            ai_test_failed(Lang::Zh, "HTTP 401 · Invalid key"),
            "连接失败：HTTP 401 · Invalid key"
        );
        assert_eq!(
            ai_test_failed(Lang::En, "HTTP 401"),
            "Connection failed: HTTP 401"
        );
    }
}
