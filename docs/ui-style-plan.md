# Tock UI 风格系统落地方案

> 目标：把六套高保真方案（A 宣纸雅韵 / B 浮空温室 / C 夜航旗舰 / D 雨夜灯笼 / E 日晷时间轴 / F 晨雾看板）落进现有 Rust + CPUI 0.4.3 的 Tock，并给用户可自由组合的设置项，而不是做六套硬编码皮肤。

---

## 0. 结论先行

1. **六套方案不是六个互斥皮肤，而是四个正交维度 + 若干一键预设**：
   - **配色**：现有 Winc 16 套主题 / 6 套 Antigravity 主题包 / 自定义 AI 主题（保留不变）。
   - **材质皮肤 Skin**：圆角、描边、阴影、面板透明度、字体层级、选中态、控件造型。
   - **页面布局 Layout**：列表、三栏（含右侧详情）、Bento 浮岛、时间轴议程、看板。
   - **背景氛围 Backdrop**：无 / 跟随主题场景 / 柔光温室 / 雨夜灯笼（全窗口动态壁纸）。
2. **用户设置分两层**：
   - **一键方案**：默认（经典）、A–F 共 7 张卡片，一点即切换「皮肤 + 布局 + 背景 + 推荐配色」。
   - **自定义微调**：单独选皮肤、布局、背景、右侧详情开关、侧栏形态、背景强度；任一项微调后标记为「自定义」。
3. **落地顺序建议**：先做底层的 `Look` 设计令牌与设置模型 → 新皮肤 + 全窗口背景 + 预设选择（立即有「可选的多种视觉风格」）→ 右侧详情与 Bento 外壳（A/B/C/D 完整）→ 扩展数据模型（状态、时间）→ 时间轴与看板（E/F）→ 打磨。
4. **工作量粗估**：约 14–18 个开发日；其中 **2–3 天完成底层 + 预设选择后，用户就已经能选六种视觉风格**（只是在现有两栏列表上呈现）；再做 5–6 天可把 A/B/C/D 的结构差异全部补齐。

---

## 1. 现有系统能力盘点

| 模块 | 现在有什么 | 关键位置 |
|---|---|---|
| 配色 | 16 套 Winc 浅/深主题、6 套 Antigravity 主题包（浅/深 palette + 场景）、强调色覆盖、AI 生成/导入主题 | `src/theme.rs`、`src/theme_pack.rs`、`themes/` |
| 动态壁纸 | CPU 实时绘制 6 种场景（雨夜灯笼、深海微光、温室、极光、余烬、樱花），支持静态壁纸图片；**只在主内容列下方绘制**，侧栏不透明盖住 | `src/wallpaper.rs`、`src/app.rs` 中 `App::ui` 根布局 |
| 界面皮肤 | `UiSkin::{Classic, Qq, Retro, Cartoon}`：改圆角、描边粗细/颜色、分组底色、阴影、侧栏底色、导航选中样式 | `src/theme.rs::build_theme_with / tuned_palette`、`src/app.rs::nav_row / project_row / sidebar` |
| 皮肤读取方式 | `theme::ui_skin(&Theme)` 靠 `radius` 阈值反推皮肤；`radius()/border_width()` 按比例缩放 | `src/theme.rs:933` |
| 布局 | 写死两栏：侧栏 256px + 分隔线 + 主区（标题/搜索 + quick add + 分组列表 / 项目总览）；编辑任务走模态 `task_sheet`；窗口 1080×744，最小 880×600 | `src/app.rs::ui / sidebar / main_view / header / group_list / task_sheet` |
| 设置窗口 | 独立窗口 800×560（Options 单独创建），外观页已有：颜色模式、主题包画廊、皮肤网格、Winc 主题网格、强调色 | `src/app.rs::open_settings / ui_settings / settings_*`、`src/settings.rs` |
| 字体 | CPUI 支持 `FontSet` + `FontKind::Custom(n)` 自定义字体栈（`Options::fonts`），文本可 `.font(kind)` / `.mono()`；Tock 目前**没有配置自定义字体**，仅一处 `.mono()` | `src/app.rs::window_options`、`cpui-render::text::font` |
| 数据模型 | `Task { id, title, notes, project, done, priority, due: Option<Date>, created_at, completed_at, completed_on }`；只有日期，没有时刻/时长，没有「进行中」状态 | `src/model.rs` |
| 组件能力 | CPUI 有 button / text_input / segmented / select / menu / context_menu / popup / tabs / calendar / time_input / resizable / reorderable / canvas / floating_panel 等；**没有 CSS 意义上的 backdrop-filter 毛玻璃** | cpui 0.4.3 |
| 自绘部分 | 品牌标、圆形复选框、空状态插画、主题/皮肤缩略图均硬编码圆角/造型（未读皮肤） | `src/art.rs` |
| 测试 | 主题对比度单测、设置/皮肤/主题切换 e2e、`preview` 截图脚本 | `src/theme.rs`、`tests/ui.rs`、`tests/preview.rs` |

一个重要现状：**主题包模式下皮肤只改圆角和描边**（`theme_from_palette` 传 `tune=false`，不应用 `tuned_palette` 的面板改色）。新皮肤（琉璃/夜航/雨夜）的「面板材质」如果继续烘焙进 `Theme`，会和主题包叠加不自然。方案改为：**材质独立成 `Look` 层**，叠加在任意 palette 之上。

---

## 2. 六套方案与现有系统的差异

| 方案 | 可直接复用 | 现有系统缺什么 | 需要新增的能力 |
|---|---|---|---|
| **A 宣纸雅韵** | Winc 宣纸主题色、双栏列表、项目/优先级/日期、周统计 | 宋体展示字体；右侧悬浮详情卡；无边框分隔行与纸感底纹；标签/优先级文字化排版 | `Skin::Paper` + `Layout::ThreePane` + 详情检查器 + 展示字体栈 |
| **B 浮空温室** | 主题/主题包引擎、动画重绘时钟、卡片组件、森系配色可新建主题 | **全窗口背景**（现在壁纸只在主列）；三块浮动圆角浮岛外壳；半透明玻璃面板（CPUI 无真模糊）；右侧详情；状态胶囊「动态壁纸运行中」 | `Skin::Glass` + `Layout::Bento` + `Backdrop::SoftLight` + 全窗口 backdrop + 新场景（缓慢漂浮柔光/微粒） |
| **C 夜航旗舰** | 深色主题、快捷键体系、右键菜单、紧凑控件高度、命令面板思路 | 顶部命令栏 + `⌘K` 命令面板；高密度行（39px 思路）；右侧属性/动态检查器；**「进行中」状态**；项目/日期/优先级 chip 控件；活动动态记录 | `Skin::DenseNight` + `Layout::ThreePane`（紧凑密度）+ `TaskStage` + 可选命令面板；动态记录可先做静态/简化 |
| **D 雨夜灯笼** | `wallpaper.rs` 已有完整雨夜灯笼/鸟居/涟漪场景；京都夜雨主题包 palette；主题时钟 | 背景要铺满**整个窗口**并垫在侧栏/面板后面；侧栏与列表改为半透明暖色玻璃；右侧详情；暖琥珀 chip 造型；品牌宋体 | `Skin::Nocturne` + `Layout::Bento`（或三栏浮岛）+ 全窗口 `Backdrop::RainLantern`（绑定京都夜雨或任意 palette） |
| **E 日晷时间轴** | Today 分组、`store.week` 周统计、进度条/环形绘制能力、`time_input` 组件 | **新页面结构**：周视图条 + 纵向整点时间轴 + 当前时间线 + 空闲时段；任务**时刻/时长字段**；无侧栏时的视图切换与右侧进度/即将到来栏 | `Layout::Agenda` + `Task.scheduled_min / duration_min` + 编辑器时间项 + 顶栏视图切换 |
| **F 晨雾看板** | 项目/优先级/截止日/完成、任务卡、拖拽重排基础（`reorderable`/`drag`） | **新页面结构**：待办 / 进行中 / 已完成三列卡片墙；项目筛选 chips；列内添加；开始/暂停/完成；右侧统计栏；无侧栏布局 | `Layout::Board` + `TaskStage` + 看板拖拽/菜单移动 + 统计栏 |

> 结论：A/B/D/C 的差异主要是「皮肤 + 外壳 + 详情面板」，**不动数据模型**；E/F 必须动数据模型（状态、时刻）与新增页面骨架，放到后两阶段最稳。

---

## 3. 目标架构

### 3.1 四个正交维度

```
Settings
├─ 配色（现有，不改语义）
│   mode, theme_light, theme_dark, theme(主题包 id), accent_override
└─ style: StyleSettings（新增）
    ├─ preset: Classic(默认) | Paper | Bento | NightFlight | RainLantern | Timeline | Board | Custom
    ├─ skin: Classic | Qq | Retro | Cartoon | Paper | Soft | Glass | DenseNight | Nocturne
    ├─ layout: List | ThreePane | Bento | Agenda | Board
    ├─ detail_pane: bool
    ├─ sidebar: Full | Compact | Hidden
    ├─ backdrop: None | Theme | SoftLight | RainLantern
    └─ backdrop_strength: 0..=100
```

- **`preset`** 只是「上次点过哪个一键方案」的标记；真正决定渲染的是 `skin / layout / backdrop / detail_pane / sidebar` 五个字段。手动改动任一字段 → `preset = Custom`。
- **一键方案的推荐配色**：点击预设时，如果用户勾选「同时使用推荐配色」（默认开启，可关），写入现有 `theme / theme_light / theme_dark / accent_override`；关闭则**保留用户当前主题**，只换皮肤/布局/背景。配色永远是现有的那一套字段，不新增第二套主题系统。
- **明暗**：每个方案都同时设计浅/深两态（例：浮空温室浅色=薄荷玻璃，深色=深林玻璃；雨夜灯笼深色=雨夜琥珀，浅色=晨雾暖玻璃）。预设只给「推荐明暗」作为提示，不强行切换用户的 `mode`。

### 3.2 预设与维度映射

| 预设 | 推荐配色 | Skin | Layout | Backdrop | 备注 |
|---|---|---|---|---|---|
| 经典（默认） | 用户当前（Winc 宣纸/夜航） | Classic | List | Theme（现状） | 现有 UI/行为完全不变 |
| A 宣纸雅韵 | Winc 宣纸 + 墨夜 | Paper | ThreePane | None | 宋体标题、朱砂、纸纹、悬浮白卡 |
| B 浮空温室 | 薄荷/暖白（新内置 palette） | Glass | Bento | SoftLight | 三浮岛、半透明、森绿胶囊 |
| C 夜航旗舰 | 石墨黑/靛蓝（新内置 palette） | DenseNight | ThreePane | None（可选微光） | 紧凑密度、命令栏、属性检查器；推荐深色 |
| D 雨夜灯笼 | 京都夜雨主题包 | Nocturne | Bento | RainLantern | 全窗口雨夜场景 + 暖玻璃面板；推荐深色 |
| E 日晷时间轴 | 晴空蓝/雾白（新内置 palette） | Soft | Agenda | None / Mist | 需要时刻字段；推荐浅色 |
| F 晨雾看板 | 雾紫/靛蓝（新内置 palette） | Soft | Board | None / Mist | 需要状态字段；推荐浅色 |

布局兼容性（避免组合出坏页面）：

| 视图 \ 布局 | List | ThreePane / Bento | Agenda | Board |
|---|---|---|---|---|
| 全部 / 今天 / 即将到来 / 项目 | ✅ | ✅ | 仅「今天 / 即将到来」→ 否则自动回退 List | ✅ |
| 已完成 | ✅ | ✅（只读检查器） | 回退 List | 仅看「已完成」列或回退 List |
| 所有项目（概览） | ✅ | ✅（右侧栏隐藏） | 回退 List | 回退 List |

回退策略：`Layout` 对当前 `View` 不适用时临时用 List 渲染，不改用户设置；侧栏在 Agenda / Board 下默认 `Hidden`（顶部放视图切换 + 搜索 + 新建），用户可手动改为 Compact/Full。

### 3.3 代码分层（新增/改动文件）

| 文件 | 职责 |
|---|---|
| `src/style.rs`（新） | `Skin / Layout / Backdrop / SidebarMode / StyleSettings` 枚举与默认值；`Look` 设计令牌（圆角、描边、阴影、面板填充、透明度、字体角色、密度、控件造型）；`Look::from(palette, skin, density)`；预设定义与兼容回退 |
| `src/settings.rs` | `Settings` 新增 `style: StyleSettings`；兼容反序列化旧 `ui_skin`（读入映射到 `style.skin`，旧预设=经典）；序列化默认值；迁移单测 |
| `src/theme.rs` | 保留 palette 引擎与对比度校正；`build_theme_with` 改为接收 `Look`（或 `(Skin, density)`）；不再靠 `radius` 阈值反推；`themes_from_pack` 同样应用材质描边/圆角；新增新预设的 palette（薄荷、石墨、晴空、雾紫；深浅各一套） |
| `src/theme_pack.rs` | 不变（palette + scene）；可选给内置主题包加 `suggested_backdrop` 元数据 |
| `src/wallpaper.rs` | 现有 6 场景复用；新增 `SoftLight`（缓慢漂浮的柔光团 + 微粒，颜色取自 palette）与可选 `Mist`；提供全窗口尺寸绘制（已按传入 rect 工作即可） |
| `src/app.rs` | 根布局拆出「背景层 + 外壳层」；新增 `shell_list / shell_bento / shell_agenda / shell_board`；右侧 `inspector` 组件；侧栏 Compact/Hidden 变体；顶栏（Bento 状态、Board 筛选、Agenda 周条）；选中任务状态 `selected_task`；重绘调度（仅在动态背景可见时定时刷新） |
| `src/art.rs` | `brand_mark / checkbox / empty_art / theme_tile / skin_tile` 接受 `Look` 或皮肤参数；新增预设/布局缩略图绘制（复用现有 `mini_window` 思路，按预设画对应骨架）；纸纹、玻璃高光等材质细节 |
| `src/model.rs` | `TaskStage { Todo, Doing, Done }`（`#[serde(default)]` 与 `done` 同步映射）；`scheduled_min: Option<u16>`、`duration_min: u16`（默认 45）；编辑器校验；不改已有字段语义 |
| `src/i18n.rs` | 预设/皮肤/布局/背景/检查器/看板/时间轴/时间字段的中英文文案 |
| `tests/ui.rs`、`tests/preview.rs`、`src/style.rs` 测试 | 设置迁移、组合渲染、对比度、交互 e2e、每预设浅/深预览图 |

### 3.4 关键技术点与做法

1. **`Look` 设计令牌替代「从 Theme 猜皮肤」**
   - 目前 `theme::ui_skin(&Theme)` 用 `radius` 区间猜皮肤，4 个皮肤勉强可行，9 个皮肤必然冲突且脆弱。
   - 方案：`Tock` 持有当前 `Look`（在 `apply_themes` 时按 `settings.style` 生成），控件绘制显式用 `self.look()` 或传参；CPUI 组件仍吃由 `Look` 生成的 `Theme`（按钮、输入框、菜单、toast、设置窗全部一致）。
   - 保留 `theme::ui_skin` 仅给旧的预览辅助函数，不再作为主路径。
2. **材质层分开，才能「任意皮肤 × 任意主题包」**
   - Palette 负责颜色关系；`Look` 负责面板表面积（如玻璃：`surface` 混合 palette + alpha；宣纸：`surface` 加纸纹与描边；夜航：压暗/降饱和）。
   - 主题包 + 琉璃/雨夜 时：面板半透明垫在主题包壁纸/场景上，不再依赖 `tuned_palette` 的面板改色；默认经典皮肤保持现状。
3. **字体**
   - CPUI 字体只能在 `Options` 创建窗口时配置（`FontSet`），运行中换字体必须重建窗口——所以**一次性注册所有候选字体栈**：
     - `custom(0)`：展示宋体栈（`Songti SC` → `STSong` → `Noto Serif SC` → `Source Han Serif SC` → `SimSun` → 回退 UI 字体）
     - `custom(1)`：等宽强调栈（可选，用于夜航数字/快捷键）
   - 主窗口 `window_options`、设置窗口 `open_settings`、以及后续新开窗口都加 `.fonts(font_set)`。
   - CPU 侧只按 `FontKind` 选角色（如 `look.font_display`），换皮肤不重开窗口。非 macOS 系统缺字体时自然回退到系统中文字体，不崩。
4. **全窗口背景层**
   - 现在 `App::ui` 是 `row(sidebar, separator, [壁纸 + main_view])`，所以背景只出现在主列。
   - 改为根 `stack`：底层 `backdrop`（图片或 `wallpaper::paint`，全窗口 rect）→ 上层 `shell`（侧栏/主区/详情/浮岛，按 `Look` 决定是否透明）→ 对话框/弹层仍在最上。
   - 访问 `京都将夜雨` 这类主题包壁纸时，现有壁纸/图片即作为 `Backdrop::Theme` 的来源；`Backdrop::SoftLight / RainLantern` 直接复用 `wallpaper.rs` 场景函数，使用当前 palette 取色。
   - 动画节流：保持现有 `request_repaint_after(80ms)` 节奏；主窗口不可见/最小化不请求重绘；`ctx` 的减少动态效果或 `Theme.motion == 0` 时画静态帧。
5. **玻璃拟态的取舍**
   - CPUI 0.4.3 没有 backdrop blur。落地用「**半透明填充 + 内高光 1px 亮边 + 柔和透明阴影 + 背景本身预先柔和**」模拟：
     - 背景场景（柔光团、雨夜、雾）都是低高频细节的柔化图形，透过 0.6–0.8 透明度的面板已有磨砂观感；
     - 面板填充 alpha 由 `Look` 控制（浅色 0.70–0.86 / 深色 0.55–0.78），并加不透明度下限保证文字对比度 ≥ 4.5；
     - 如果后续觉得不够「磨砂」，再加一个实验项：把背景场景先画到低分辨率离屏再放大（半模糊），只对静态图片壁纸启用，动画场景保持轻量方案。
6. **详情检查器（三栏右栏）**
   - `Tock` 增加 `selected_task: Option<u64>`（会话级，不持久化）。
   - 行点击 = 选中并更新右栏；再次点击/回车/双击打开原有 `task_sheet`；复选框仍是完成切换。
   - 右栏直接改：标题（输入）、备注、所属项目、截止日期、优先级、删除；复用的仍是现有 store 修改与 undo toast。
   - 窄窗口（< ~1040px）自动折叠右栏（或 `detail_pane=false`），退回原有弹窗编辑；`detail_pane` 设置可完全关闭。
   - Bento 下右栏是第三块浮岛；C 夜航增加「状态」chips（联动 `TaskStage`）与简化的活动动态（由 created_at/priority 等拼出，不新增事件日志存储）。
7. **侧栏与外壳**
   - `Full`：现状 256px（A/C/经典用，A 为无分隔线纸面侧栏）。
   - Bento：侧栏是独立的圆角浮岛卡片，外壳留 16–18px 边距与 12–14px 间距；顶栏「动态壁纸运行中」等状态放在主浮岛头部。
   - `Compact`：图标 + 计数窄栏（可选）。
   - `Hidden`：Agenda/Board 默认；顶栏放视图切换（今天/即将到来/全部/项目…）、搜索、新建任务；保留 ⌘1–5 快捷键。
   - 拖拽窗口：macOS 集成标题栏下，每个浮岛/顶栏留可 `.drag_window()` 的顶部条带，避免浮岛布局拖不动窗口。
8. **数据模型扩展（Phase 3）**
   - `TaskStage { Todo, Doing, Done }`，默认 `Todo`；加载时 `done == true` → `stage = Done`；所有旧逻辑仍以 `done` 为准，保存时同步写两者（`stage` 与 `done` 保持一致），不破坏旧版本文件与现有测试。
   - `scheduled_min: Option<u16>`（0–1439 本地分钟）、`duration_min: u16`（默认 30/45，编辑时 +30 步进）。`due: Option<Date>` 语义不变。
   - 编辑面板（`task_sheet`）增加「时间」可选项（使用 CPUI `time_input`）+ 时长；不填时间 → 时间轴进入「全天 / 待安排」区。
   - 时间轴算法：按 `scheduled_min` 排序；块高固定/按分钟映射；同时间重叠时按现有实现做下推堆叠；刻度 09:00–20:00（可滚动扩展）；`now` 线用本地时间；当前时间落在空闲段时 `now` 线穿过空闲块（文字放左上避免遮挡）；右侧 rail 显示今日完成环、即将到来、周统计（复用 `store.week`）。
   - 看板：三列由 `stage` 决定；筛选按项目；卡片显示优先级/日期/项目/描述；「开始/暂停/勾选」改 `stage`；拖拽跨列是增强项，先用卡片底部按钮 + 右键菜单「移到进行中/已完成/待办」保证可用，CPUI `drag`/`reorderable` 验证后再加拖拽（避免拖拽成为阻塞项）。

---

## 4. 设置项设计（让用户自己选）

### 4.1 数据模型（`src/settings.rs`）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StylePreset {
    #[default] Classic, Paper, Bento, NightFlight, RainLantern, Timeline, Board, Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Skin {
    #[default] Classic, Qq, Retro, Cartoon,   // 保留现有 4 个
    Paper, Soft, Glass, DenseNight, Nocturne, // 新增 5 个
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    #[default] List, ThreePane, Bento, Agenda, Board,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Backdrop { #[default] None, Theme, SoftLight, RainLantern }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SidebarMode { #[default] Full, Compact, Hidden }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleSettings {
    pub preset: StylePreset,
    pub skin: Skin,
    pub layout: Layout,
    pub detail_pane: bool,        // 默认 true：三栏/Bento 显示右栏，List 忽略
    pub sidebar: SidebarMode,
    pub backdrop: Backdrop,
    pub backdrop_strength: u8,    // 0..=100，默认 80
}
```

- `Settings` 增加 `pub style: StyleSettings`。
- **旧配置迁移**：读到旧 `"ui_skin": "retro"` → `style = { preset: Classic, skin: Retro, layout: List, backdrop: Theme, detail_pane: false, sidebar: Full, ..默认 }`；旧字段保留反序列化兼容（可写回或忽略），保证旧 `tock.json` 打开后还是原来的样子。
- **`detail_pane`**：经典列表布局不使用；选 A/C 方案（ThreePane）或 B/D（Bento）默认 `true`。用户可按方案记忆，也可单独关掉只看两栏。
- **`backdrop_strength`**：只影响背景可见度/遮罩，不改变文字对比度下限。
- 组合规则由 `Look::resolve(style, theme, mode, window_size)` 统一处理（包含窄窗口自动折叠右栏、Agenda/Board 不适用视图回退 List）。

### 4.2 设置界面（外观页改版）

外观页保持现有骨架（设置窗 800×560，可滚动），从上到下：

1. **颜色模式**（不变：跟随系统 / 浅色 / 深色）
2. **风格方案**（新，放在最上）
   - 7 张卡片：`经典（默认）` + 方案 A–F；每张 = 小号真实缩略图 + 名称 + 一行特征；点一下立即生效（主窗口和设置窗同步刷新）。
   - 卡片下方一行开关：`同时使用方案推荐配色`（开：写入推荐主题/强调色；关：保留当前主题，只换皮肤/布局/背景）。
   - 手改下面的任何选项后，此组显示 `自定义`（无高亮方案，或高亮最近来源）。
3. **布局与面板**（新，可折叠「微调」）
   - 布局 5 选：列表 / 三栏详情 / 浮岛卡片 / 时间轴议程 / 看板（48px 高图标/缩略图 tile）。
   - 开关：`右侧详情面板`（ThreePane/Bento 生效）；`侧栏`（完整 / 紧凑 / 隐藏）。
   - 不适用当前视图时在下方小字提示会自动回退，不弹窗打扰。
4. **背景氛围**（新）
   - 4 选：无 / 跟随当前主题（现有主题包场景或壁纸）/ 柔光温室 / 雨夜灯笼；强度滑杆 0–100；动态效果遵守系统「减少动态效果」。
5. **界面皮肤**（现有网格扩展）
   - 新皮肤：宣纸 / 柔光 / 玻璃 / 夜航 / 雨夜 + 现有经典/QQ风/复古/卡通；放在「更多材质」分组，避免与上面的方案卡片争主次。
6. **主题**（现有主题包画廊 + Winc 浅/深主题网格 + 强调色）
   - 顺序与分组保持现有，仍在方案/布局/背景之后；选择主题只换配色，不改变布局与背景设置（`Backdrop::Theme` 或主题包壁纸继续按规则生效）。

交互要求：
- 任何选项改变立即 `apply_themes + persist`，和现有皮肤切换一致；不要求重启。
- 方案/皮肤/布局 tile 的缩略图由 `art.rs` 按当前浅深模式实时绘制（复用 `mini_window` 思路）。
- 右键/长按不隐藏功能；键盘可 Tab 聚焦并用 Space/Enter 选择（沿用现有 RadioButton 角色与 aria 标签）。
- 设置窗口本身跟随新 `Theme` 与 `Look`（控件圆角、字体、强调色一致），但不放背景壁纸（保持设置清晰可读）。

### 4.3 优先级与兼容规则

- 现有 `ui_skin` 字段与 4 个旧皮肤永远可读；`theme_light / theme_dark / theme / accent_override / mode` 语义不变。
- 任意皮肤 × 任意主题/主题包都可用：皮肤只叠材质/形状/字体，颜色来自 palette；新皮肤在主题包下不再被 `tune=false` 跳过（材质在 `Look` 里，不进 palette）。
- 自定义 AI 主题：自带 palette + 场景/壁纸图片；选 `Backdrop::Theme` 时全窗口铺该主题的场景/图片；玻璃/雨夜材质半透明叠在上面并加可读遮罩。
- 对比度硬约束：所有「皮肤 × 内置主题 × 浅/深」的文字/填充/描边/胶囊/选中态 ≥ 4.5:1（延续现有 `theme.rs` 单测风格），背景半透明时按最坏底色（palette.background 与场景平均色）计算并提高面板不透明度。

---

## 5. 分阶段落地计划

| 阶段 | 内容 | 交付/可见效果 | 粗估 |
|---|---|---|---|
| **P0 打底** | `src/style.rs`（Skin/Layout/Backdrop/Look/StyleSettings/预设表）；`Settings` 迁移；`FontSet` 注册并接入所有窗口；`theme.rs` 改为 `Look` 驱动；`tests` 迁移 + 新迁移/对比度测试 | 行为与外观默认不变（经典=现状），但底层可切换皮肤/布局/背景；所有测试绿 | 2–3 天 |
| **P1 视觉风格可选（用户最先感知）** | 新皮肤 5 个：Paper / Soft / Glass / DenseNight / Nocturne（含浅深配色）；新内置 palette 4 组（薄荷、石墨、晴空、雾紫）；全窗口背景层 + `SoftLight` 场景 + 雨夜全窗口；外观页「风格方案」卡片 + 「背景氛围」+「界面皮肤」扩展；预设 A–F 在现有 List 布局上先可用 | 用户已经能在设置里一键选七种视觉氛围（A/B/C/D/E/F 的颜色、材质、字体、背景），各有浅/深；B/D 背景铺满窗口 | 2–3 天 |
| **P2 外壳与详情** | 右侧 `inspector`（选中任务、属性 chips、删除、与现有 store/undo 打通）；窄窗自动折叠；`Layout::ThreePane` 与 `Layout::Bento` 外壳（浮岛/边距/拖窗条带/侧栏半透明）；设置页「布局与面板」开关；Bento 状态胶囊；`art.rs` 图标/复选框/品牌标按 `Look` 绘制 | A/B/C/D 四个方案达到原型级复刻（布局 + 皮肤 + 详情），E/F 暂用 Soft 皮肤 + List | 2–3 天 |
| **P3 数据模型扩展** | `TaskStage`（todo/doing/done，与 `done` 双向兼容）+ 迁移；`scheduled_min` / `duration_min`；`task_sheet` 增加时间/时长控件；视图分组与计数适配（「进行中」不影响现有列表分组逻辑） | 可为任务设状态与具体时间；旧数据无损 | 1–2 天 |
| **P4 新页面结构** | `Layout::Agenda`：周视图条、时间刻度、时间块布局/重叠堆叠、now 线、空闲块、全天/待安排、右侧今日进度环 + 即将到来 + 周统计；`Layout::Board`：三列、列计数、卡片、开始/暂停/完成、项目筛选、列内添加、右侧统计；顶栏视图切换/搜索/筛选/权限；`⌘K` 命令面板（可选，先用顶栏搜索/菜单） | E/F 完整落地；看板支持跨列状态流转（菜单/按钮必做，拖拽视 `drag`/`reorderable` 验证结果增强） | 4–5 天 |
| **P5 打磨与验收** | 动画节流与性能；减少动态效果；所有弹窗/设置页/桌宠与皮肤一致；i18n；快捷键与焦点；空状态/错误态；预览截图脚本覆盖每预设浅/深与布局；端到端测试；README/docs 更新 | 可发布质量；文档与预览图齐全 | 2 天 |

依赖与可裁剪点：
- **P1 结束即可先给用户使用「风格方案」选择**（约 4–6 天），后续阶段逐步解锁结构变化。
- P4 的拖动排序可独立延后，不影响时间轴/看板的功能可用（状态按钮/菜单先完成）。
- `⌘K` 命令面板可延后到 P5 或作为独立特性；C 的顶部命令栏本身仍保留（点击等同于现有搜索聚焦）。

---

## 6. 风险与待确认项

| 风险/问题 | 影响 | 应对/建议 |
|---|---|---|
| CPUI 没有 backdrop blur | 琉璃/雨夜无法做真毛玻璃 | 先做「半透明 + 高光边 + 柔化场景 + 可读遮罩」；预留可选「静态背景离屏模糊」实验；不阻塞方案 |
| 全窗口动态背景的 CPU 开销 | 每 80ms 重绘整个窗口（现为仅主列） | 背景用低复杂度场景；限制重绘只在整个窗口内容区；窗口隐藏/后台停止；减少动态效果时画静态帧；实测后再决定是否缓存底图 |
| 字体（宋体栈）跨平台 | Windows/Linux 可能没有 Songti SC | `FontStack` 顺序回退系统宋体/衬线（SimSun / Noto Serif CJK / 默认 UI 字体）；设置页文案仍用 UI 字体 |
| `app.rs` 单文件 7700+ 行 | 改布局/外壳回归风险高 | 先抽 `src/style.rs`、`src/views/` 或至少拆出 `shell`/`inspector` 模块并以 `preview` 截图 + e2e 兜底；纯增量迁移 |
| 新皮肤 × 任意主题/主题包的对比度 | 半透明/纸感可能降低可读性 | 单测覆盖全组合（含最坏底色）；`Look` 生成 Theme 时沿用现有 `ensure_contrast` 类校正；提供背景强度滑杆 |
| 鼠标拖拽跨列/时间轴拖拽 | CPUI 拖拽 API 需要验证 | 先实现按钮/菜单/编辑器（100% 可用）；拖拽作为 P4 增强项，先做小验证再排期 |
| E/F 无侧栏后的视图切换/项目筛选 | 入口消失 | 顶栏提供视图切换菜单（今天/即将到来/全部/项目）+ 搜索 + 新建；保留 ⌘1–5 快捷键 |
| 旧皮肤与新皮肤命名冲突 | 「经典」同时是预设和皮肤 | 预设名「经典（默认）」单一；皮肤区叫「材质」；文案区分「方案 / 布局 / 材质 / 背景」 |

**需要你拍板的 4 件事**：
1. **范围**：按推荐顺序 P0→P1→P2→P3→P4 全做（约 14–18 人日），还是先停在 P1/P2 看效果？建议至少做到 P2（A/B/C/D 完整），E/F 作为第二阶段。
2. **预设与配色**：点方案卡片时默认「同时套用推荐配色」，还是默认「保留我现在的主题」再给个开关？（建议：开关默认开，可关）
3. **旧皮肤去留**：QQ 风 / 复古 / 卡通继续保留在「更多材质」里（建议保留，旧配置零破坏），还是收进高级选项？
4. **C 的「活动动态」与命令面板**：第一版保留简化版（静态/简单动态 + 顶栏命令栏）可接受吗？还是必做 `⌘K` 与事件日志？

---

## 7. 验收清单（摘要）

- [ ] 旧 `tock.json`（含 `ui_skin: retro/cartoon/qq`、Winc 主题、主题包、自定义主题）升级后外观不变，无数据丢失。
- [ ] 设置页可选择：预设 7 种、布局 5 种、材质 9 种、背景 4 种 + 强度、详情面板/侧栏开关、现有颜色模式/主题/强调色；全部即时生效并持久化。
- [ ] 预设 A–F 在浅/深两种模式下与设计稿一致（P2 后 A–D，P4 后 E–F）。
- [ ] 任意「皮肤 × 内置主题 × 浅/深」文本与控件对比度 ≥ 4.5:1 单测通过。
- [ ] 三栏详情：选中、改属性、删除（含撤销）、窄窗口回退全部可用；复选框与右键菜单不回归。
- [ ] 看板：开始/暂停/完成/重新打开、列计数、项目筛选、列内添加、右栏统计联动；旧任务默认进入「待办」。
- [ ] 时间轴：有时间的今日任务按时间排布、重叠自动下推、无时间任务进「全天/待安排」、当前时间线与进度环正确；旧任务无时间时正常回退。
- [ ] 动态背景仅在前台主窗口且允许动画时重绘；最小化/后台无重绘；系统减少动态效果时静止。
- [ ] `cargo test`、`tests/ui.rs`、`cargo test --test preview -- --ignored` 生成各预设/布局的浅深预览图并与设计稿复核。


---

## 8. 执行状态（已落地）

- **P0**：`src/style.rs`（`Look`、`UiSkin` 9 种、`Layout` / `Backdrop` / `SidebarMode` / `StylePreset`、`StyleSettings`、7 个预设、`FontSet` 展示宋体栈）；`Settings` 旧 `ui_skin` 迁移并同步；`theme.rs` 扩展 5 种新皮肤并按 `radius` 精确识别；主题包 × 全部皮肤对比度单测。
- **P1**：`src/wallpaper.rs` 抽出 `paint_scene` / `paint_soft_light`；`App::ui` 根层全窗口背景（主题图片/场景、柔光温室、雨夜灯笼、强度滑杆）；`Appearance` 页新增「风格方案」「布局与面板」「背景氛围」与 9 格皮肤库。
- **P2**：详情检查器（标题/备注/状态/优先级/项目/日期/时间/删除，窄窗 <1040 自动折叠，可开关）；`ThreePane` / `Bento` 浮岛外壳、紧凑/隐藏侧栏、头部视图切换；`art.rs` 预设/布局缩略图与按皮肤的复选框/品牌标。
- **P3**：`TaskStage`（待办/进行中/已完成，与 `done` 双向同步）、`scheduled_min` / `duration_min`；任务编辑表单加入状态、时间、时长；`Store::set_stage` / `set_schedule`。
- **P4**：`Agenda` 时间轴（周视图条、整点刻度、时间块重叠下推、当前时间线、空闲时段、待安排/逾期、今日进度/即将到来/周统计右栏）；`Board` 看板（三列状态、开始/暂停/勾选、项目筛选、列内添加、概览/周统计/项目分布右栏）；顶栏视图切换与搜索。
- **P5**：e2e 与单测（76 单测 + 65 界面测试）；`preview` 覆盖 7 预设浅/深与设置页；预览截图见 `docs/screenshot-style-*.png`。
- 可选增强已补齐：`⌘K` 命令面板（搜索/跳转视图与项目、应用风格预设、打开设置、切换外观、打开任务）与看板跨列拖拽（拖拽高亮目标列 + 跟随指针的卡片预览，拖到完成列自动标记完成、拖回待办列自动重新打开）。
- 窗口拖动：所有布局顶部都有集成标题栏拖拽区（Agenda / Board 顶栏、浮岛间隙与详情面板均可拖动）；Agenda 仅用于「今天」视图，其余视图自动回退列表。

- 外观页收敛为渐进式披露：默认只展示「风格」预设卡片、「颜色模式」和折叠的「高级自定义」一行（预设始终连同推荐配色一起应用，移除了容易混淆的「同时使用方案推荐配色」开关）；布局、背景、材质、主题与强调色全部收进高级自定义，手动修改后标记为「自定义」，下次打开设置会自动展开高级区。

---

## 9. 外观去重与单一职责（已落地）

- **数据模型迁移**：`StyleSettings` 新增 `Page`（任务列表 / 时间轴 / 看板）与 `base`（自定义来源预设），`Layout` 仅保留列表布局（列表 / 三栏详情 / 浮岛卡片），`Backdrop` 移除独立 `RainLantern`。自定义反序列化把旧 `layout: agenda|board` 迁移为 `page` + `layout: list`，旧 `backdrop: rain_lantern` 迁移为 `theme`，旧 `preset: custom` 的 `base` 回退为经典。
- **材质只负责形**：删除 `theme::tuned_palette` 与所有按皮肤染色（宣纸米黄、冷玻璃/暖玻璃/QQ/复古/卡通的固定色相）；材质只影响圆角、描边权重、透明度、阴影与字体，配色永远来自主题。材质缩略图用当前配色绘制。主网格 6 种材质（经典 / 纸感 / 柔边 / 冷玻璃 / 高密度 / 暖玻璃），旧版 QQ 风 / 复古 / 卡通折叠进「更多材质」。
- **页面与布局拆开**：时间轴与看板成为独立页面并固定展示今天 / 全部状态，不再依赖或回退当前视图，也不再出现在页面顶栏的视图切换菜单中；从命令面板选择视图会切回任务列表页。预设 E/F 设置页面而非视图，所有预设不再修改当前视图。只有「浮岛卡片」列表布局绘制浮岛。
- **背景与配色去重**：背景只保留无 / 跟随主题 / 浮光，强度滑杆只在背景实际能绘制时出现；D 预设与京都夜雨主题包提供雨夜灯笼场景。配色改为「默认 Winc | 主题包」二选一，默认显示 Winc 浅/深主题与强调色，主题包显示画廊（移除「默认」卡）。预设 B 保留「浮空温室」，主题包 greenhouse 改名「晴日温室 / Sunny Greenhouse」，背景 SoftLight 改名「浮光 / Soft glow」，材质按新命名展示。
- **上下文控件与自定义**：手动改动任意高级项自动标记自定义并记录 `base`；预设网格不再出现「自定义」空卡，高级标题改为「已基于「X」自定义」+「重置为预设」。右侧面板只在有右栏时显示（三栏/浮岛/时间轴/看板），侧栏只在任务列表页显示，列表布局只在任务列表页显示。
- **测试**：新增迁移、预设不改视图、预览调色板与上下文切换测试；测试总数 78 单测 + 67 界面测试，预览图已重新生成至 `docs/screenshot-style-*.png`。

---

## 10. 右侧详情面板按需弹出（已落地）

- 三栏详情（ThreePane）与浮岛卡片（Bento）布局下，未选中任务时右侧详情面板不再渲染，也不显示空状态占位；列表/主区占满宽度，浮岛布局只显示侧栏与列表两块浮岛。
- 点击任务行选中后，右侧面板从右边缘以 `Motion` 缓出曲线（0.26s，cubic-bezier ease-out）滑出：flat 布局动画面板宽度与 1px 分隔线，island 布局动画浮岛宽度及岛间间距；主区同步平滑收窄。关闭（×）、删除当前任务、关闭详情开关或切换到无详情布局时，面板滑回宽度 0 并停止渲染。
- `inspector_body` 在选中任务不存在时保持空白仅用于收起动画过渡，不再显示「Select a task to see its details」占位文案。
- 测试：更新三栏详情测试并新增浮岛详情动画测试（校验滑出过程中的控件横向位置变化、关闭后隐藏）；共 78 单测 + 68 界面测试通过。

---

## 11. 命令面板布局修复（已落地）

- 原来的搜索/命令面板把每条结果画成 `ui.button(...).w_fill()`：CPUI 按钮内容固定居中，于是结果变成一列居中的按钮（首个选中项还是整条实心主色），缺乏左对齐与层级。
- 改为自绘的整行结果 `palette_row`（Canvas，`Role::Button` + `aria_label` 保持可点击、可键盘操作）：左侧 16px 图标、左对齐标签（选中时中等字重）、右侧小号弱化标签显示分类或所属项目（命令 / 视图 / 项目 / 风格 / 任务所属项目）；选中行用强调色淡底 + 1px 描边并随方向键滚动可见，悬停行用弱底色；长标题自动省略截断。
- 搜索框、方向键选择、Enter 执行、Esc 关闭、点击行执行与无障碍按钮名称保持原有行为；`tests/ui.rs` 命令面板测试通过；预览图 `docs/screenshot-command-palette.png`；目前 78 单测 + 68 界面测试。

---

## 12. 浮岛描边阴影与 macOS 窗口按钮（已落地）

- **浮岛去投影**：三栏浮岛（Bento）下侧栏、主内容与右侧详情浮岛原先都带 `.shadow(16–22, 4, t.shadow)`，CPUI 的大圆角裁剪 + 外阴影会在描边圆角外露出一块方形灰色阴影角（截图中可见）。现移除三块浮岛的所有投影（`main_style`、`sidebar`、`compact_sidebar`、`inspector` 的 island 分支），只保留 `glass_edge` 细描边与圆角，任务卡/其他圆角控件保持不变。
- **窗口按钮落入左浮岛（改按钮位置，不动浮岛）**：浮岛恢复原来的外边距排布（外层 `row().p(island_pad)`，侧栏浮岛宽度回到 `sidebar_width` / `62`，不再贴窗口角）。新增 `src/mac_window.rs`：每帧在主线程用 `NSApplication.sharedApplication.windows` 找到标题为 `Tock` 的主窗口，记录 AppKit 原始的三个 `standardWindowButton:` frame（按窗口地址缓存），再按当前布局设置 `setFrameOrigin:`：浮岛布局（`Layout::Bento` 且当前页面是列表页或主题市场）时右移/下移 `island_pad`，其他布局传 0 偏移即精确恢复系统默认位置；全屏、非标题栏窗口、隐藏按钮时跳过。AppKit 原始位置记录在首次见到窗口时，之后每帧只在位置有偏差时才写 frame，因此系统重新布局按钮后也会被纠正。已在真实 macOS 窗口截图验证：浮岛布局下按钮位于左浮岛圆角内部，列表布局下按钮回到窗口角。
- **测试**：`cargo test` 全部通过（78 单测 + 68 界面测试）；重新生成 `docs/screenshot-style-bento*.png`（详情面板截图已在第 13 节随功能一起移除）。

---

## 13. 去掉三栏详情与浮岛右侧模块（已落地）

- **列表布局只剩两种**：`Layout` 去掉 `ThreePane`，`Layout::ALL = [List, Bento]`；设置页「列表布局」磁贴按数量自适应宽度。旧配置里的 `layout: "three_pane"`（以及更早的 `agenda` / `board`）在反序列化时统一落到 `Layout::List`，不会报错。
- **浮岛不再有第三块模块**：`island_shell` 只画侧栏浮岛 + 主区浮岛；`flat_shell` 也不再画右侧面板。右侧详情面板整体删除（`inspector` / `inspector_body` / `inspector_progress` / `uses_inspector` / `has_selected_task`），`Look::inspector_width` 与 `inspector_*` 文案一并移除。
- **点击任务统一走列表布局的方式**：任何布局下点击一行都打开任务详情弹框（`selected_task` 记录 + `open_existing`），任务行不再保留「选中」高亮，只保留悬停高亮。
- **「右侧面板」开关**现在只属于仍有统计栏的页面（时间轴 / 看板），任务列表页不再出现该开关；`detail_pane` 字段保留给这两页的统计栏使用。
- **预设**：`Paper`（宣纸雅韵）与 `NightFlight`（夜航旗舰）原先带 `ThreePane`，现在使用 `Layout::List`，其余预设不变。
- **缩略图**：`art.rs` 的布局缩略图去掉三栏与浮岛第三块的绘制，浮岛只画两块。
- **测试**：`tests/ui.rs` 用 `rows_open_the_task_sheet_in_list_and_bento_layouts` 取代原三栏/浮岛详情测试，`sidebar_modes_stay_navigable_and_rows_open_the_sheet` 取代原禁用详情面板测试；`tests/preview.rs` 删除详情动画预览。

---

## 14. 去掉时间轴页面（已落地）

- **页面结构只剩两种**：`Page` 去掉 `Timeline`，`Page::ALL = [List, Board]`，设置页「页面结构」分段只剩「任务列表 / 看板」。时间轴页面代码整体删除（`agenda_view` / `agenda_block` / `agenda_rail`），`agenda_*` 文案与 `page_timeline` 一并移除。
- **预设 E（日晷时间轴）一并移除**：它唯一的作用就是切到时间轴页；`StylePreset` 去掉 `Timeline`，画廊剩「经典默认 + A/B/C/D + F 晨雾看板」，`preset_timeline` 文案删除。
- **旧配置照常加载**：`Page` 与 `StylePreset` 改为自定义反序列化——`page: "timeline"` 与旧 `layout: "agenda"` 都落到任务列表；`preset` / `base` 里的 `"timeline"` 读作「自定义」（`base` 回退为经典），其余已保存字段保持不变，不会因为枚举少了一个变体而整份配置解析失败。
- **模型字段保留**：任务的时刻 / 时长（`scheduled_min` / `duration_min`）与详情弹框里的时间输入不变，看板与列表照常可用。
- **缩略图**：`art.rs` 去掉时间轴页面缩略图。
- **测试**：`tests/ui.rs` 删除时间轴页面测试，页面选择与预设断言改为看板；新增「旧 `page: timeline` / `layout: agenda` 仍能加载」的迁移断言。

---

## 15. 顶栏只放这一页要用的功能（已落地）

- **窗口里不再有 logo 和应用名**：侧栏品牌块、紧凑侧栏的品牌标、看板顶栏的 logo +「Tock」+「看板」标签全部删除（`art::brand_mark`、`tagline`、`board_tag` 一并移除）。打开应用看到的就是功能本身；窗口标题与 macOS 菜单栏已经说明了这是哪个应用。
- **看板顶栏重排**（从左到右）：「任务列表 / 看板」页面切换分段 → 项目筛选下拉 → 弹性空白 → 搜索框（148 → 200）→ 外观 / 设置图标 → 唯一主色按钮「新建任务」。
  - **页面切换**：看板页没有侧栏，原先只能从设置或 ⌘K 回到列表；现在顶栏分段直接切换，行为与设置页的「页面结构」一致（手动改动 → `mark_custom()` + 写回）。
  - **项目筛选改下拉**（`board_project_filter`）：触发按钮带当前项目色点 + 名称（未筛选时为「全部」），展开后是「全部 + 各项目」，选中项打勾、其余显示色点。宽度固定，项目再多也不会挤掉右侧按钮；被删除的项目不再让筛选卡在空结果上（进入看板时自动回落到「全部」）。
- **测试**：看板测试改为通过下拉筛选项目，并断言顶栏没有「Tock」标签；新增 `board_top_bar_switches_back_to_the_task_list`（顶栏分段切回任务列表页、记为自定义、看板控件消失）。`cargo test` 全部通过（78 单测 + 67 界面测试），`docs/screenshot-*.png` 已重新生成。

---

## 16. 浮岛尺寸可配置 / 危险按钮白字（已落地）

- **浮岛收紧默认值**：`Look::island_radius` 冷玻璃 26 → 20、暖玻璃 24 → 18、纸感 14 → 12、高密度 10 → 8、其余 12；`island_pad` 统一 12（原 14/16/18），`island_gap` 统一 10（原 12/14）；浮岛模式下面板内边距按皮肤收紧（冷玻璃·暖玻璃 24 → 18，纸感 20、柔边 22、高密度 14、其余 26），侧栏内边距取同一数值的 0.6 / 0.55 倍（默认 11 / 6）。
- **用户可定义**：`StyleSettings` 新增四个可选字段 `island_radius` / `island_pad` / `island_gap` / `island_inner_pad`（`None` 跟随皮肤，序列化时省略；`normalize()` 夹紧到 0–44 / 0–32 / 0–32 / 4–40）。`Look::new` 透传给 `island_radius()` / `island_pad()` / `island_gap()` / `island_inner_pad()`，浮岛外壳、侧栏、主面板与 macOS 窗口按钮偏移（`place_window_buttons` 用 `island_pad()`）都读同一份值。
- **设置页入口**：外观 › 高级自定义 ›「浮岛」组（仅任务列表页 + 浮岛卡片布局时出现）四根滑杆：圆角 / 外边距 / 间距 / 内边距；拖动即写入三项覆盖值、记为自定义并落盘。
- **危险按钮白底黑字修正**：危险色填充现在一律配白字（`Theme.danger = white_ink_fill(tokens.error)`，`danger_foreground = 白`）；深色主题与深色主题包里原先偏粉的危险色会被压暗到与白色对比度 ≥ 4.5，删除按钮（任务弹框、项目菜单、确认框）从此是红底白字白图标。`white_ink_fill` 的迭代上限从 12 提到 80，避免很浅的填充压不到目标对比度。
- **测试**：新增 `island_geometry_is_configurable_and_clamped`（配置读写与夹紧）、`look_honours_island_geometry`（`Look` 覆盖值生效）、布局测试里断言「浮岛」组只在浮岛布局出现；`cargo test` 全部通过（80 单测 + 66 界面测试）。

---

## 17. 页面切换回到页面里 / 外观去掉页面结构与列表布局（已落地）

- **去掉两组重复设置**：外观 › 高级自定义不再有「页面结构」（任务列表 / 看板）与「列表布局」（列表 / 浮岛卡片）两组；页面切换直接在页面里完成，列表布局跟随风格预设（B · 浮空温室、D · 雨夜灯笼 为浮岛卡片，其余为列表）。`settings_page_controls`、`settings_layout_controls` 与 `settings_group_page` / `settings_group_layout` 文案删除；`StyleSettings.page` 保留为导航状态（`tock.json` 兼容），不再记为自定义。
- **页面内切换**：新增 `App::page_switcher`（任务列表 / 看板分段，`aria_label` 为「页面 / Page」），任务列表页头部最左与看板顶栏最左共用；在列表页即可一键切到看板。切换页面不再 `mark_custom()`，`StylePreset` 的 `PresetSpec` 去掉 `page`，应用预设不再跳页（预设卡缩略图仍为看板预设画看板缩略图）。
- **面板组常驻**：`settings_panels_controls` 同时显示「右侧面板」开关与「侧栏」模式分段（按页生效），不再随页面隐藏。
- **浮岛组**：`settings_island_controls` 只看 `layout == Layout::Bento`（不再要求当前在任务列表页）。
- **测试**：重写 `style_presets_and_manual_controls_choose_the_look`（断言无页面/列表布局组、预设不切页、浮岛组仅浮岛布局出现、面板组常驻）；`board_top_bar_switches_back_to_the_task_list` 覆盖看板→列表→看板且预设不变；看板相关测试显式设置 `page = Board`。`cargo test` 全部通过（80 单测 + 66 界面测试），`docs/screenshot-*.png` 已更新。

---

## 18. 去掉紧凑侧栏 / 左上角侧边栏按钮（已落地）

- **紧凑侧栏退役**：`SidebarMode` 去掉 `Compact`，只剩 `Full` / `Hidden`（`ALL` 与 `sidebar_name` 一并删除，i18n 的 `sidebar_full` / `sidebar_compact` / `sidebar_hidden` 换成 `show_sidebar` / `hide_sidebar`）；`compact_sidebar()` 与 `flat_shell` / `island_shell` 里的 `Compact` 分支删除。旧配置 `sidebar: "compact"` 通过自定义 `Deserialize` 读作 `Full`，`hidden` 保持隐藏。设置页外观 ›「面板」组只剩「右侧面板」开关（`settings_panels_controls`），侧栏模式分段移除。
- **左上角侧边栏按钮**（参考 Winc）：`App::sidebar_toggle` 是一个小号幽灵图标按钮，侧栏展开时显示 `IconName::Sidebar`（提示「隐藏侧栏」），收起时显示 `IconName::SidebarCollapsed`（提示「显示侧栏」），点击在 `Full` 与 `Hidden` 间切换并写回 `tock.json`；属于导航状态，不 `mark_custom()`，不改预设。
  - **有系统标题栏时**：按钮绝对定位在标题栏里，紧跟红黄绿按钮右侧（`App::ui` 中记录 `title_left = title_bar.left - 2 * button_inset` 还原浮岛偏移；浮岛布局下 left/top 再叠加 `island_pad`，随 `place_window_buttons` 一起落入最左浮岛）。它绘制在窗口拖拽条之后，不会被拖拽条吞掉点击。
  - **无系统标题栏时**（全屏、测试、预览）：侧栏展开时按钮是侧栏内容的第一行；侧栏隐藏时按钮落在页头最左（仅隐藏侧栏且任务列表页的 `show_switcher` 场景），之后是标题，最后是右侧工具区（视图切换、页面切换、搜索、新建）。侧栏隐藏时主区域顶到窗口左侧。
  - 看板页与右侧详情弹框没有侧栏，因而不出现该按钮；插件市场开着时（沿用任务列表壳）按列表页处理。
- **测试**：`sidebar_modes_stay_navigable_and_rows_open_the_sheet` 重写为 `sidebar_toggle_hides_and_shows_the_sidebar_and_rows_open_the_sheet`（校验初始显示「隐藏侧栏」、点击后侧栏行消失且出现「显示侧栏」与视图切换、隐藏态仍可选项目、预设不变、再点恢复）；`style_presets_and_manual_controls_choose_the_look` 去掉「紧凑」分段断言；`settings.rs` 新增 `sidebar: compact` → `Full`、`hidden` → `Hidden` 迁移断言。`cargo test` 全部通过（80 单测 + 66 界面测试），`docs/screenshot-*.png` 已重新生成（侧栏顶部可见展开/收起按钮）。


---

## 19. 任务列表页头整理（已落地）

- **标题独占左缘，控件归到右侧同一组**：`header()` 原来把「任务列表 / 看板」分段放在最左、紧挨 28px 大标题，再跟小号视图切换、搜索框、主按钮，一行里高低不齐、视觉重心发散。现在顺序为：可选侧栏按钮（无系统标题栏时）→ 标题 + 副标题（占满剩余宽度）→ 右侧工具区：视图切换（隐藏侧栏时）→ 页面切换分段 → 搜索框 → 主按钮。
- **统一控件高度**：`page_switcher` 与 `view_switcher` 去掉 `.small()`，使用与搜索框、主按钮相同的标准高度，右侧四个控件对齐成一条整齐的工具栏；看板顶栏的分段也随之统一为同一高度（仍位于看板顶栏最左）。
- **测试与截图**：`cargo test` 全部通过（80 单测 + 66 界面测试），预览与 `docs/screenshot-*.png` 已重新生成；隐藏侧栏态经临时预览确认标题在左、工具区在右、侧栏按钮在标题左侧。

---

## 20. 侧栏展开 / 收起动画（已落地）

- **动画状态**：`App::ui` 顶部用 `ui.animate_with("sidebar-open", target, Motion::new(0.22).cubic_bezier(0.2, 0.0, 0.0, 1.0))` 得到 0–1 的展开度，`target` 由 `SidebarMode` 决定（展开 1 / 隐藏 0）。状态键在根层稳定，窗口重绘由 CPUI 过渡自动驱动；`Theme.motion == 0`（系统减弱动态效果）时直接跳到目标值。
- **侧栏与主区联动**：`flat_shell` / `island_shell` 改为接收 `sidebar_open`。侧栏宽度按 `sidebar_width * open` 取整收放，浮岛间距按 `gap * open` 同步收窄；宽度归零的那一帧才真正移除侧栏与分隔线/间距块。主区域是 `Grow`，随侧栏收放自然让开或收回。
- **面板与内容**：`sidebar()` 收窄外层面板宽度（`overflow_hidden`）并把浮岛圆角夹到不超过半宽，避免窄条时出现方角；内容仍按完整侧栏宽度布局后整体 `opacity(open)` 淡出，不产生文字逐列换行的抖动。
- **测试**：新增 `sidebar_toggle_slides_closed_and_settles_back_open`（开启 `Setup::motion(true)`）：点击使配置立即变为 `Hidden` 且首帧侧栏仍在绘制，`settle()` 后内容消失、按钮变为「Show sidebar」，再展开后布局坐标与初始一致；其余测试无动画直跳，不受影响。

---

## 21. 主题包卡片圆角收敛（已落地）

- **问题**：`theme_pack_tile` 的卡片外框用 `theme::radius(&t, 12.0)`，会按材质皮肤比例放大；冷玻璃 / 暖玻璃等皮肤的 `radius` 为 20，主题包卡片圆角被算到 30pt，网格看上去圆得发胀。
- **改法**：`theme_pack_tile` 的 `tile_radius` 与绘制用 `radius` 统一为 `theme::radius(&t, 10.0).min(10.0)`，经典皮肤保持 10pt，各放大皮肤最高 10pt；预览缩略图仍为 6pt、选中描边与悬停外环同步收口。外观页主题包网格（以及当时主题工坊的「当前主题」大卡片）共用该函数，一起生效。
- **验证**：冷玻璃皮肤下的外观 › 主题包渲染确认卡片、选中绿框与缩略图层次干净；`cargo test` 全部通过（80 单测 + 68 界面测试）。

---

## 22. 外观设置收敛（已落地）

- **删掉重复的 Winc 配色入口**：外观页原有的浅色主题 / 深色主题两套 8 格 Winc 网格与 6 个风格预设、主题包重复。现在 `settings_appearance` 不再调用 `settings_theme_grid`（函数、`settings_light_theme` / `settings_dark_theme` 文案与设置搜索条目一并删除）；Winc 的 16 套配色的底层数据、`theme_light` / `theme_dark` 设置与预设映射保持不变，`theme_light` / `theme_dark` 由当前风格预设（或历史配置）决定，颜色模式只切明暗。
- **配色组只留两个决定**：`settings_palette_controls` 变成既有「配色来源（默认 Winc | 主题包）」又在默认来源时把「强调色」行并进同一个「配色」组（`settings_accent_controls` 与单独的「界面」组删除）；主题包来源沿用下方主题包画廊。
- **材质 / 背景 / 浮岛 / 右侧面板继续作为局部覆盖**：风格预设是主入口；展开「高级自定义」后内容缩减为浮岛（仅浮岛布局）、面板、背景、材质、配色五个组，主题包时再加主题包画廊。
- **测试与截图**：`settings_change_skin_appearance_theme_and_language` 改为验证无 Light/Dark Theme 与旧 Winc 网格、来源切换/主题包/强调色仍正常；`cargo test` 全部通过（80 单测 + 68 界面测试）；外观高级预览窗口高度从 1820 收到 1200，预览与 `docs/screenshot-*.png` 重新生成。

---

## 23. 移除主题工坊（已落地）

- **设置页去掉一栏**：`SettingsPage::ThemeStudio` 从枚举、`ALL`、图标、导航文案、面包屑、搜索索引与页面分发中删除，设置左侧栏现为 通用 / 外观 / 宠物 / AI / 数据 / 快捷键 / 关于 七项；`settings_tab_theme_studio` 及主题工坊全部文案（主题描述、生成、导入、主题目录、重新扫描、灵感、当前主题、AI 主题分组、失败提示等）删除。
- **连带清理**：主题提示词 `theme_prompt`、生成状态 `theme_generating` / `theme_rx` / `theme_error` / `theme_focus_pending`、后台生成与轮询 `start_theme_generation` / `poll_theme_generation`、导入 `import_theme_file`、`store_custom_theme` / `store_generated_theme`、`rescan_themes` / `open_themes_folder`、`theme_scan_errors` 与 `theme_pack::ai_system_prompt` / `ai_user_prompt` 全部移除。启动时仍会读取应用数据 `themes/` 目录里的主题 JSON（兼容旧版把自定义主题内联在 `tock.json` 的迁移写入），已存在于目录里的自定义主题仍会出现在外观的主题包画廊里。
- **测试与文档**：移除主题工坊的界面测试、模拟 AI 生成主题测试与预览截图（`docs/screenshot-theme-studio.png`、`docs/screenshot-theme-generated.png` 已删）；`cargo test` 全部通过（80 单测 + 66 界面测试）；README 与设置截图同步。
