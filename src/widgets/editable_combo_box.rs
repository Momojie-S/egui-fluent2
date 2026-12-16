//! Fluent EditableComboBox（可编辑下拉选择；规格：迭代 change 10-ui.md
//! 权威表，正典回写归 docs/dev/components/editable-combo-box.md 文档阶段）。
//!
//! WinUI ComboBox 编辑档（`IsEditable=true`）直译：选中语义为主体的选择
//! 器、文本框内前缀补全、允许项集外自定义值。关闭态呈文本框形态（单相
//! 载体——S0/S1 共用同一只自建单行 [`egui::TextEdit`]，差异仅在焦点档；
//! number_box 手法），点击文本区进入编辑（全选 + 前缀搜索登记），右缘
//! 箭头带开合**全量项弹层**（键入不过滤——键入过滤建议是
//! auto_suggest_box 的官方通道，两件勿混），Enter / 失焦提交——命中项集
//! 则选中，未命中作为自定义值提交（`selected` 空出、`text` 保留，经
//! `submitted` 上报）；Escape 还原登记锚（官方 m_restoreIndexSet 门生命
//! 周期直译）。
//!
//! 值模型双轨（官方 SelectedItem + Text 双 DP 直译）：`selected` /
//! `text` 双入参均调用方持，控件维护联动不变式（改 `selected` 联动写
//! `text`；改 `text` 不联动 `selected`；自定义值 = `selected` 为 None ∧
//! `text` 非空且不匹配任何项 label——无第三存储位）。
//!
//! 坑注（迭代设计 review + 实现期核实的机制结论，随实现留档）：
//!
//! - **清除钮天然缺席**：官方 ComboBox 模板无清除通道（编辑态模板件仅
//!   EditableText + DropDownOverlay + DropDownGlyph）；本件载体自建
//!   （不消费 text_edit 公开函数——其 margin 体系绑死清除钮让位），
//!   非官方形态不引入有结构性保证，勿补
//! - **键入不开层是编辑档正解**：官方弹层覆盖分支显式层开门——键入只
//!   做原位补全，恒全量弹层；键入过滤建议是 auto_suggest_box 的官方
//!   通道，勿混。层关时命中滚入动作悬空 = 官方同构非缺失
//! - **匹配规范化收敛**：大小写不敏感 + 项文本去前导空格；官方语言学
//!   语义忽略（假名 / 全半角 / 变音）维度不复制（egui 无对应通道）
//! - **粘贴与键入统一触发搜索**：egui 无逐字符分档通道——官方「粘贴
//!   不触发搜索」分支不复刻，申报
//! - **Enter 提交后保持编辑态**：官方 commit 不收拢文本框、焦点不变 +
//!   全选同步；egui singleline Enter 即 surrender_focus（number_box
//!   坑注同源）——commit + 显式 refocus 同帧承接；Tab 提交后焦点照走；
//!   层关态 Escape 还原后落 S0（egui 全局 Esc 清焦不回置——载体差异）
//! - **防误报门 = 双条件**：提交路径要求提交文本非空白且 ≠ 焦点期起点
//!   文本（session_text——「聚焦即失焦」不发 submitted）**且 ≠ custom
//!   引用**（引用等值门直译——custom 提交后无编辑再失焦不重发）。
//!   **四态 quirk 钉死勿当 bug 修**：①nav 提交后无编辑再失焦——官方
//!   重发 TextSubmitted（E10b 断言钉死），设计同构重发；②关态 Escape
//!   后聚焦-失焦无编辑——官方发 TextSubmitted(呈现值)，设计保守化
//!   不发（申报面内差异）；③程序置乱值后聚焦-失焦无编辑——同按
//!   「未编辑不误报」保守化不发；④同值提交后抑制位重聚焦-失焦（E1 型
//!   后接失焦）——官方重发 TextSubmitted(呈现值)（flag 未设 +
//!   m_searchString 持存去重 + 引用空三条件叠加），设计 session_text 门
//!   命中（提交文本 == 起点 text）保守化不发——quirk ② 同族申报
//!   （r4 M-26 勘补，E1 断言不含接续失焦步、零波及）
//! - **层开 Alt+↓/↑ = 导航（官方直译）+ 修饰档匹配语义按 egui
//!   matches_logically（r4 M-28 校准）**：官方导航分支先行且不查修饰
//!   （editable + 编辑面聚焦态）——Alt 方向键与无修饰同；本件消费加
//!   ALT 修饰档显式同构（ALT 档先行、NONE 档随后——先查的档先消费）。
//!   机制实勘：NONE 档经 `matches_logically` 本就盖 Alt 系（modifiers.rs
//!   只强制 pattern 显式声明的位、`cmd_ctrl_matches` 对 NONE 匹配一切无
//!   ctrl/command 事件）——ALT 档冗余但无害（行为面不变），理由为同构
//!   官方「不查修饰」面而非修补。**Ctrl 系分叉申报**：官方两分支均不查
//!   修饰（Ctrl+↓/↑ 在 editable nav 与开层皆可达），本件 NONE/ALT 档经
//!   cmd_ctrl 门均不消费 → Ctrl 系落编辑面光标移动——申报面内差异
//! - **focus gain 前缀命中档选区延伸 = 统一规则裁定（r4 M-29 申报）**：
//!   后缀选区起点统一取 prefix_len（两调用路径共用 `search_register`）；
//!   官方该档（focus gain 路径）Select 起点 = 写前 SelectionStart
//!   （SelectAll 后 = 0 → 呈全选）——唯一可达源 = caller 程序置严格
//!   前缀缓冲后聚焦，官方呈全选、本件呈后缀选区，续键入整段替换面随之
//!   分叉（官方 "X" / 本件 "BlX" 形）。等值早退档（D1b）两态一致；无
//!   断言钉该档选区态
//! - **本体带外点击关层提交（U19 贴官方接管，r1-I-2）**：层开态点击本体
//!   文本区（带外）——官方 light dismiss→关层→commit 且焦点在锚件未移
//!   失；egui 涌现语义 =「关层不提交」（关闭判定含锚件自身区域、焦点不
//!   移失致失焦提交不触发）——本件显式 commit + 关层（提交后留编辑态
//!   全选）
//! - **弹层非项区点击 = 豁免帧显式 refocus（U20 贴官方裁定，r2-I-5）**：
//!   egui 涌现三链（SurrenderFocusOn 失焦 + clicked_elsewhere 对弹层内
//!   false 层不关 + pressing_in_popup 豁免不提交）造成「层开+焦点失+
//!   键盘死」悬置态——官方焦点在控件子树内不丢、弹层保持可导航。本件在
//!   豁免帧显式 refocus 编辑面 + 抑制位（点弹层项的按下-释放失焦同走此
//!   通道，选择动作由弹层渲染后的点项分支承接）
//! - **pressing_in_popup 探针含点击帧判别**：ASB 同源探针的 any_down +
//!   press_origin 分支只盖「按住」帧（拖拽/长按）；kittest click 事件
//!   press 与 release 分帧落——release 帧 any_down 已 false、press_origin
//!   已清，探针补 any_click + interact_pos 落弹层判别（真实鼠标同帧
//!   press+release 语义同构）
//! - **Handled 通道不搬**：immediate-mode 无事件参数回传通道——控件恒
//!   完成兜底（精确匹配→选中 / 未命中→自定义值），拒绝语义 = 调用方
//!   同帧覆盖 `selected` / `text`
//! - **caller 程序自改不回声**：`selected_changed` 只报控件写入的值
//!   变化——调用方自行改 `selected` 的帧不产生回声信号（差异申报）
//! - **两扩展位**：搜索开关（官方 IsTextSearchEnabled 默认 true——恒
//!   启用）与导航提交档（恒 Committed——高亮不提交）未参数化，坑注
//!   留档按需增长
//! - **还原锚 = 官方登记门生命周期（m_restoreIndexSet 直译）**：登记
//!   仅两处且均带门卫（门开不覆盖）——开层帧登记当前选中索引（T6）、
//!   选中变化帧登记旧值（T20）；提交与还原尾段**无条件重置**（门关 +
//!   锚清）；焦点进入编辑**不登记**。**门只盖选中轨回退**：门关时
//!   Escape 跳过回退（选中保持），但**尾段无条件照跑**——文本回写
//!   呈现值（选中 label / custom 引用文本 / 无引用清空）+ 全选（键入
//!   值丢弃为官方预期形态非缺陷）。custom 引用随自定义值提交登记、
//!   锚重置不清，nav 命中提交与精确匹配重试命中两路径清除；门开且锚
//!   为无选中时回退引用文本、无引用清空。restore 选中轨按当帧项集
//!   索引取值——调用方会话中换项集属退化输入不设防（越界按无选中退化）
//! - **nav clamp 与建议框边界回落是两正源**：本件官方语义 = clamp
//!   （不循环不回落）；auto_suggest_box 官方语义 = 边界回落还原——
//!   两件各随各的正源勿互推
//! - **本体无 hover/pressed 档**：官方编辑态带外悬停无任何视觉档（空档
//!   直译）——S0 悬停本体不变色为预期，勿按缺失修
//! - **带未聚焦 pressed 档主键交互不可达**：单相载体下按带即授焦
//!   （press 帧授焦——text_edit 家族同源），恒呈聚焦 pressed 档；
//!   判定序分支按官方四档保留（采样构造 = 按住跨 Escape 清焦保按住，
//!   申报归验收文档）
//! - **孤儿键不立槽**：官方模板资源在册、状态块零消费的聚焦 hover 键
//!   （ControlFillColorTertiary 系）不立槽——零消费者不立值，官方
//!   将来启用时再立
//! - **提交/还原收尾恒全选**：官方尾段无条件全选（含失焦提交——失焦
//!   态下全选不可观察，随例程统一申报）；继续键入为整段替换，非旧
//!   光标位插入
//! - **hint 通道**：hint 色真源 = install_styles `weak_text_color`
//!   （与 combo placeholder 同值不同通道——per-instance 无通道）
//! - **文本纵向居中**：官方无居中档（贴顶 + padding 补偿观感），本库
//!   单行家族口径显式 `LEFT_CENTER`；非标准高下行为分叉随 text_edit
//!   家族坑注
//! - **宽度冻结等价承载**：官方编辑期宽不变由 XAML 布局承担，本库以
//!   会话起点宽存档（width_basis）等价——未聚焦且层关帧重算，会话内
//!   用存值（键入抖宽为 bug 非形态）
//! - **程序化选区 accesskit 同帧补推**（实现期机制结论；**控件生产路径
//!   在役**——`search_register` 两处写回帧调用，非测试专属通道）：TextEdit
//!   的选区绘制与 accesskit 推送均在 `ui.add` 内部、早于本件 post-add
//!   store（number_box GotFocus 全选同通道）——同帧 store 次帧才反映。
//!   补全写回帧经 [`push_text_selection`] 把写定选区直接覆盖进当前
//!   pass 的节点树。必要性两面：①D3 断言的正案面单帧选区读通道（
//!   raw_text_selection 直读——r2-I-6）；②a11y 一致性——写回帧 text
//!   已改 label 而选区仍旧值（次帧才跟上）的**同帧 text/selection 错位
//!   消除**（读屏面，非测试专属收益）。边界钉源：TextPosition 公式复刻
//!   egui `text_run_position`（单行 row 0、255 字符分块边界规则随源），
//!   **egui 0.38 同版锁（Cargo.toml 铁律）下恒定；跨版漂移需随源跟随**
//!   。选区高亮绘制仍次帧收敛（绘制读 add 内状态，无同帧通道——续键
//!   入整段替换语义不受影响，探针实证）
//! - **disabled 手绘位**：glyph 直换 `text_muted`（手绘位吃不到框架
//!   alpha——combo 箭头同法先例）；hint 淡化偏强为通道固有限度
//! - **a11y 缺位申报**：expand/collapse 状态语义 egui 框架不承载
//!   （现役 combo 坑注同源）；读屏实效差异随家族申报
//! - **砍留申报**：触摸 / gamepad / IME 候选窗避让 / Header /
//!   Validation / RTL / HighContrast / 多行编辑（官方编辑档内嵌
//!   TextBox 为单行模板件）——官方桌面无关面或全库无通道面

use egui::text::{CCursor, CCursorRange};
use egui::widgets::text_edit::TextEditState;
use egui::{
    Align, Align2, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers,
    Popup, PopupCloseBehavior, PopupKind, Rect, Response, Role, ScrollArea, Sense, Stroke,
    TextStyle, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::button::hover_fade_factor;
use super::combo_box::{
    COMBO_ARROW_GLYPH_SIZE, COMBO_ARROW_MARGIN_RIGHT, COMBO_CONTENT_MARGIN, COMBO_HEIGHT,
    COMBO_ITEM_CORNER, COMBO_ITEM_MARGIN, COMBO_ITEM_PADDING, COMBO_MAX_DROPDOWN_HEIGHT,
    COMBO_MIN_WIDTH, COMBO_PILL_CORNER, COMBO_PILL_HEIGHT, COMBO_PILL_WIDTH, COMBO_POPUP_MIN_WIDTH,
};
use super::progress::corner_radius;
use super::text_edit::FOCUS_UNDERLINE_HEIGHT;
use crate::icons;
use crate::palette::palette;
use crate::spec::{CORNER_CONTROL, CORNER_WINDOW};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// overlay 带宽 30px（官方 DropDownOverlay `Width=30` 直译）
pub const EDITABLE_COMBO_OVERLAY_WIDTH: f32 = 30.0;
/// overlay 带上下右内缩 4px（官方 DropDownOverlay `Margin=4` 直译）
pub const EDITABLE_COMBO_OVERLAY_MARGIN: f32 = 4.0;
/// overlay 带圆角 4px（官方 `ComboBoxDropDownButtonBackgroundCornerRadius`）
pub const EDITABLE_COMBO_OVERLAY_CORNER: f32 = 4.0;
/// 文本区内距（官方 `ComboBoxEditableTextPadding` "11,5,38,6" 直译——左 11
/// 非 12、右 38 让位箭头带、下 6 非 7；不取 text_edit `TEXT_BOX_MARGIN_X`
/// 10——官方编辑档独立键值）
pub const EDITABLE_COMBO_TEXT_MARGIN: Margin = Margin {
    left: 11,
    right: 38,
    top: 5,
    bottom: 6,
};

/// 库内状态子 id salt（由本件的 auto id 派生，禁全局常量 id——ASB
/// STATE_SALT 同纪律）
const STATE_SALT: &str = "fluent2_editable_combo_state";
/// 呈现面探针节点子 id salt（hover-only 不夺点击——combo_box a11y 探针同法）
const PROBE_ID_SALT: &str = "fluent2_editable_combo_probe";
/// overlay 带子节点子 id salt（hover 感知 + 淡入动画锚共用——id 派生 salt
/// 同纪律）
const BAND_ID_SALT: &str = "fluent2_editable_combo_band";

/// 自定义值提交载荷（官方 ComboBoxTextSubmittedEventArgs.Text 直译；
/// Handled 通道不搬——控件恒完成兜底，拒绝语义 = 调用方同帧覆盖
/// `selected` / `text`，载体差异坑注申报）。
#[derive(Clone, Debug)]
pub struct TextSubmit {
    /// 提交文本
    pub text: String,
}

/// 可编辑下拉返回面（owned 信号——ASB 风格；**非泛型**：两信号字段
/// 均不携带 `T`，泛型化留给未来真实载荷面、不预置 PhantomData）。
#[derive(Clone, Debug)]
pub struct EditableComboBoxResponse {
    /// 本帧选中轨值变化（项点击 / 提交命中 / 自定义值提交清选 Some→None
    /// ——值变化才置位；官方 SelectionChanged 直译面。caller 程序自改
    /// 不回声——immediate-mode 载体裁定，模块坑注）
    pub selected_changed: bool,
    /// 自定义值提交（官方 TextSubmitted 直译；关层同帧）
    pub submitted: Option<TextSubmit>,
}

/// 库内状态机（非泛型——T 不进 Memory；跨帧持久，state id 派生自
/// next_auto_id salt，ASB STATE_SALT 同纪律）。
#[derive(Clone, Default)]
struct EcbState {
    /// 还原锚·登记门（官方 m_restoreIndexSet 直译）：仅开层帧（T6）/
    /// 选中变化帧（门关时）置开；commit/restore 尾段无条件关
    anchor_gate: bool,
    /// 还原锚·选中轨（官方 m_indexToRestoreOnCancel 直译——选中项在项集
    /// 内的索引；None = 登记时无选中或 custom；restore 时按当帧 items
    /// 索引取值，越界按 None 退化——调用方会话中换项集属退化输入不设防）
    anchor_index: Option<usize>,
    /// custom 引用（官方 m_customValueRef 对位）：custom 提交帧登记提交
    /// 文本（唯一登记点——程序置选中不登记，T 无字符串出口），锚重置
    /// 不清（持久）；nav 命中 commit 与精确匹配重试命中两路径清除；
    /// 门开 + anchor_index None 时 Escape 回退引用文本、无引用清空
    anchor_custom: Option<String>,
    /// 会话起点文本（防误报门参照——gained_focus 帧 text 原值，搜索
    /// 登记前缓冲；只供提交门「未编辑不误报」，与还原锚解耦）
    session_text: String,
    /// 弹层内 nav / 键入命中索引（官方 m_searchResultIndex 单槽——nav /
    /// 键入命中 / T20 程序置选中三方共用；层开时兼作高亮单高亮通道）
    nav: Option<usize>,
    /// 弹层开合命令（U3/U4/U5 开层通道写位；commit/restore 尾段与
    /// light dismiss 写回关位——open_bool 契约）
    open: bool,
    /// Escape / 点项 / Enter / 弹层非项区 refocus 重聚焦帧的 gained_focus
    /// 抑制（只抑搜索登记/session_text——SelectAll 由例程收尾统一承载）
    suppress_got_focus: bool,
    /// 上帧末文本（last-seen 双轨之文本轨）
    last_seen_text: String,
    /// 上帧末选中轨（当前帧 items 内命中索引；None = 无选中 / custom）
    last_seen_sel: Option<usize>,
    /// 编辑会话起点冻结宽（width_basis——未聚焦且层关帧重算，会话内用存值）
    width_basis: f32,
}

/// 可编辑下拉选择（官方 ComboBox 编辑档 `IsEditable=true` 直译）：
/// 选中语义为主体的选择器 + 文本框内前缀补全 + 允许项集外自定义值。
/// 关闭态呈文本框形态（`text` 缓冲 / 无选中且空时 `placeholder`），
/// 点击文本区进入编辑（全选 + 前缀搜索登记——未命中文本原样保留，
/// 官方 focus 例程无文本覆盖），右缘箭头带开合**全量项弹层**
/// （键入不过滤——过滤建议弹层是 `auto_suggest_box` 的职责，两件
/// 官方即不同控件家族）；Enter / 失焦提交——命中项集则选中，未命中
/// 作为自定义值提交（`selected` 空出、`text` 保留，经 `submitted`
/// 上报）；Escape 还原到登记锚（官方 m_restoreIndexSet 门生命周期
/// 直译——还原锚只登记于开层帧与选中变化帧（带门卫），提交/还原/
/// 关层即重置；门关时 Escape 仅跳过选中轨回退，尾段照跑：文本回写
/// 呈现值（选中 label / custom 引用 / 清空）+ 全选）。
///
/// 值模型（双轨，官方 SelectedItem + Text 双 DP 直译）：
/// - 改 `selected` → 控件联动写 `text` 为命中项 label；`selected` 值
///   不在项集内不动作（退化输入不设防）
/// - 改 `text` → 不联动 `selected`（不一致态由搜索登记 / 提交收敛
///   ——焦点进入编辑不覆盖文本；S0 呈现实效 = `text` 优先）
/// - 自定义值 = `selected == None` ∧ `text` 非空且不匹配任何项 label
///   （无第三存储位）
///
/// # 同帧双信号指引
///
/// `selected_changed` = 本帧选中轨值变化（项点击 / 提交命中 / 自定义
/// 值提交清选 Some→None——值变化才置位）；`submitted` = 文本提交信号
/// （提交门三条件：非空白 ∧ ≠ 会话起点文本 ∧ ≠ custom 引用——官方
/// TextSubmitted 直译；未编辑帧经防误报门静默，关层同帧。项集内文本
/// 过门照发——官方重发 quirk，E10b 断言钉死；信号后控件恒完成兜底
/// 精确匹配：命中选中 / 未命中转自定义值）。自定义值提交帧两信号
/// 并存（官方 put_SelectedItem + TextSubmitted 双事件直译）——以
/// `submitted` 为自定义值动作信号、`selected_changed` 为选中轨变化
/// 信号，勿当互斥信号双执行。
/// `alternatives` 传可重迭代源（数组/切片）——按值迭代器首帧耗尽
/// （combo_box 同坑）。disabled 走外层 `add_enabled_ui` 家族口径。
pub fn editable_combo_box<T: PartialEq + Clone>(
    ui: &mut Ui,
    selected: &mut Option<T>,
    text: &mut String,
    placeholder: impl Into<WidgetText>,
    alternatives: impl IntoIterator<Item = (T, impl Into<WidgetText>)>,
) -> EditableComboBoxResponse {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let placeholder_text: WidgetText = placeholder.into();
    let placeholder_str = placeholder_text.text().to_string();

    // 项集每帧收集（内容闭包逐帧执行——调用方须传可重迭代源，模块坑注）
    let items: Vec<(T, String)> = alternatives
        .into_iter()
        .map(|(value, label)| (value, label.into().text().to_string()))
        .collect();

    // id 预查（text_edit 单行版同法——peek 不消费；本函数在载体 add 前
    // 无其他 id 分配）。首帧判别：首帧不存在「帧间程序置选中」——初始
    // 双轨由调用方同刻各给（text 缓冲独立呈现，不做 T20 联动写），只做
    // last-seen 初始同步（帧末统一）；「settle 初始同步」语义。
    let id = ui.next_auto_id();
    let state_id = id.with(STATE_SALT);
    let (fresh_state, mut st) = match ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<EcbState>(state_id))
    {
        Some(st) => (false, st),
        None => (true, EcbState::default()),
    };

    // ---- 宽度冻结（width_basis——ECB-宽度）：未聚焦且层关帧重算自然宽
    //      （跟随 caller 改值），会话内（有焦点 ∨ 层开）用存值 ----
    let focused_at_frame_start = ui.ctx().memory(|mem| mem.has_focus(id));
    let session_active = focused_at_frame_start || st.open;
    if !session_active {
        // S0 呈现 = text 缓冲（空时 hint）——自然宽公式与载体同源
        let shown: WidgetText = if text.is_empty() {
            placeholder_text.clone()
        } else {
            text.clone().into()
        };
        let galley = shown.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        st.width_basis = (EDITABLE_COMBO_TEXT_MARGIN.left as f32
            + galley.size().x
            + EDITABLE_COMBO_TEXT_MARGIN.right as f32
            + 2.0)
            .max(COMBO_MIN_WIDTH);
    }
    let desired_width = st.width_basis.max(COMBO_MIN_WIDTH);

    // ---- 载体：TextEdit::singleline 整只换框（number_box 手法）----
    let frame = Frame {
        fill: p.input_bg,
        inner_margin: EDITABLE_COMBO_TEXT_MARGIN,
        // 层开时底部两内角直角（KeepInteriorCornersSquare——连体直角前提，
        // 决策 13 同构）
        corner_radius: if st.open {
            CornerRadius {
                nw: CORNER_CONTROL,
                ne: CORNER_CONTROL,
                sw: 0,
                se: 0,
            }
        } else {
            CornerRadius::same(CORNER_CONTROL)
        },
        stroke: Stroke::new(1.0, p.border_default),
        ..Frame::default()
    };
    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(placeholder_text.clone())
        .frame(frame)
        // 垂直居中（官方无居中档、贴顶 + padding 补偿观感——单行家族口径，
        // 模块坑注）
        .align(Align2::LEFT_CENTER)
        // 官方高 32（COMBO_HEIGHT 复用现役）；宽 = 冻结宽公式
        .min_size(vec2(0.0, COMBO_HEIGHT))
        .desired_width(desired_width);
    if !enabled {
        // disabled 键入文字 text_muted（显式——theme 槽位是 text_primary，
        // number_box 同法）
        edit = edit.text_color(p.text_muted);
    }
    // show 而非 add（TextEditOutput 带 galley/galley_pos——程序化选区
    // accesskit 同帧补推通道需要，模块坑注）
    let output = edit.show(ui);
    let resp = output.response;

    // 本帧选中轨（T20 判定 + 帧末 last-seen 同步共用一份）
    let current_sel_idx = selected
        .as_ref()
        .and_then(|sel| items.iter().position(|(value, _)| value == sel));

    let mut selected_changed = false;
    let mut submitted: Option<TextSubmit> = None;
    // 滚入目标（U8 nav ±1 / U6 S2 键入命中——弹层内容闭包消费；单帧有效）
    let mut scroll_to: Option<usize> = None;

    // ---- U18 T20 程序置选中同步（官方属性变更处理器直译；首帧跳过——
    //      初始同步语义，见 state 装载处注）----
    if !fresh_state && current_sel_idx != st.last_seen_sel {
        // nav 槽同步三分支无条件（官方 L1336 处理器首个动作）
        st.nav = current_sel_idx;
        if let Some(i) = current_sel_idx {
            // 有效索引：text 联动写 + 门关登记旧值 + 关态补 commit
            let label = items[i].1.clone();
            if *text != label {
                *text = label;
            }
            if !st.anchor_gate {
                // 选中变化帧登记旧值（官方 L1474-1483「首个旧值」门）
                st.anchor_index = st.last_seen_sel;
                st.anchor_gate = true;
            }
            if !st.open {
                // 关态补 commit（官方 L1352-1357「already closed… do that
                // now」——§5.2 全例程：nav 已登记走 nav 分支、put 同值无
                // 信号；尾段重置——门终态关、锚清）
                let (sc, sub) = commit_routine(ui, resp.id, selected, text, &items, &mut st);
                selected_changed |= sc;
                submitted = sub.or(submitted);
            }
        } else {
            // None / 无命中：text 不动（无命中不动作——退化输入不设防）+
            // 门关登记旧值（门开）；无补 commit（index -1）；custom 置位
            // 不登记引用（T 无字符串出口）
            if !st.anchor_gate {
                st.anchor_index = st.last_seen_sel;
                st.anchor_gate = true;
            }
        }
    }

    // ---- 键盘通道预读（帧内一次判定一次消费）----
    let esc_now = ui.input(|input| input.key_pressed(Key::Escape));
    let enter_now = ui.input(|input| input.key_pressed(Key::Enter));
    let backspace_now = ui.input(|input| input.key_pressed(Key::Backspace));

    // 「按在自家弹层上」探针（ASB 同源——U14/U13/U20 互斥判据）：按住帧
    // 走 any_down + press_origin（拖拽/长按面）；释放帧补 any_click +
    // interact_pos 落弹层判别——kittest click 的 press 与 release 分帧落，
    // release 帧 any_down 已 false、press_origin 已清（模块坑注）
    let popup_area_id = Popup::default_response_id(&resp);
    let popup_rect_last = ui.ctx().read_response(popup_area_id).map(|r| r.rect);
    let pressing_in_popup = ui.input(|input| {
        let down_in_popup = input.pointer.any_down()
            && input
                .pointer
                .press_origin()
                .zip(popup_rect_last)
                .is_some_and(|(pos, rect)| rect.contains(pos));
        let click_in_popup = input.pointer.any_click()
            && popup_rect_last.is_some_and(|rect| {
                input
                    .pointer
                    .interact_pos()
                    .is_some_and(|pos| rect.contains(pos))
            });
        down_in_popup || click_in_popup
    });

    // ---- U4/U5/U8 键盘通道（会话键门 = S1/S2——S0 裸态键通道不可达，
    //      40 G 组头注；焦点恒在编辑面——弹层非 Menu kind，层内键盘走
    //      库内索引模型）----
    if enabled && (resp.has_focus() || st.open) {
        // U4/U8 ↓↑ 双修饰档消费（ALT 档先行、NONE 档随后——先查的档先
        // 消费；修饰档匹配语义按 egui matches_logically：NONE 档本就盖
        // Alt 系、ALT 档显式同构官方不查修饰面——r4 M-28 校准，模块坑注）
        let down = ui.input_mut(|input| {
            input.count_and_consume_key(Modifiers::ALT, Key::ArrowDown)
                + input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown)
        });
        let up = ui.input_mut(|input| {
            input.count_and_consume_key(Modifiers::ALT, Key::ArrowUp)
                + input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp)
        });
        if st.open {
            // U8 nav ±1 clamp（0 处 ↑ 不动 / 尾处 ↓ 不动——不循环不回落，
            // 与 ASB 边界回落两正源勿互推）+ 高亮项 label 写回 + 全选 +
            // 滚入；起点三级 = 已有 nav → 当前选中项索引 → 无选中/custom
            // 索引 -1 起算（↓ -1+1 = 0、↑ -2 钳 0 均落首项——官方 L2882，
            // r1-I-1）
            if (down > 0 || up > 0) && !items.is_empty() {
                let last = items.len() - 1;
                let base = st
                    .nav
                    .filter(|i| *i < items.len())
                    .or(current_sel_idx)
                    .map_or(-1, |i| i as isize);
                let next = if down > 0 { base + 1 } else { base - 1 };
                let next = next.clamp(0, last as isize) as usize;
                st.nav = Some(next);
                *text = items[next].1.clone();
                store_text_cursor(ui, resp.id, Some(CCursorRange::select_all_str(text)));
                scroll_to = Some(next);
            }
            // U5 F4 关向（开合切换——官方编辑态 open 态 F4 未载，对称切换
            // 裁定；关向与 overlay 带同规 = commit 不还原，G2 断言钉死）
            if ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, Key::F4)) > 0 {
                let (sc, sub) = commit_routine(ui, resp.id, selected, text, &items, &mut st);
                selected_changed |= sc;
                submitted = sub.or(submitted);
            }
        } else if down > 0 || up > 0 {
            // U4 S1 ↓/↑（含 Alt 系）开层——键通道先聚焦后开层（官方 T4/T9
            // 在单相载体合流，坑注申报）；门关登记还原锚（门卫同 U3——
            // 官方 L1641-1645）
            if !st.anchor_gate {
                st.anchor_index = current_sel_idx;
                st.anchor_gate = true;
            }
            st.open = true;
        }
        // U5 F4 开向（S1——门关登记锚同 U3）
        if !st.open
            && ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, Key::F4)) > 0
        {
            if !st.anchor_gate {
                st.anchor_index = current_sel_idx;
                st.anchor_gate = true;
            }
            st.open = true;
        }
    }

    // ---- U1/U2 gained_focus：SelectAll + 前缀搜索登记 + session_text
    //      登记（锚登记不在焦点 gain——登记两处为开层帧/选中变化帧）----
    if resp.gained_focus() {
        if st.suppress_got_focus {
            // 重聚焦帧抑制：只跳过搜索登记 + session_text（SelectAll 由
            // commit/restore/点项例程收尾统一承载——r1-I-3）
            st.suppress_got_focus = false;
        } else {
            // ① SelectAll（number_box GotFocus 全选同法——store 后下帧生效）
            store_text_cursor(ui, resp.id, Some(CCursorRange::select_all_str(text)));
            // ③ session_text 登记（= gain 帧 text 原值——搜索登记前缓冲）
            st.session_text = text.clone();
            // ② 前缀搜索登记（官方 OnGotFocus ProcessSearch 直译——无文本
            //    覆盖：命中补全写回含等值早退，未命中文本原样保留）
            search_register(ui, resp.id, text, &items, &mut st);
        }
    }

    // ---- U6/U7 用户编辑帧：前缀搜索 + 补全写回 / Backspace 精确匹配 ----
    // 同文跳过（官方 m_searchString 同串早退对位——last-seen 天然承载）
    if resp.changed() && *text != st.last_seen_text {
        if backspace_now {
            // U7 精确匹配（命中才登记、无补全写回——防补全「卡住」退格，
            // 官方 L4098-4107 直译）；大小写不敏感 = 两侧 to_lowercase
            // （10-ui §4.1 设计文本同口径——t2-r1 Minor-5 裁定对齐：三处
            // 匹配路径同法，消除「前缀命中补全、同串精确不中」的非 ASCII
            // 自内不对称）
            st.nav = if text.trim().is_empty() {
                None
            } else {
                let needle = text.to_lowercase();
                items
                    .iter()
                    .position(|(_, label)| label.to_lowercase() == needle)
            };
        } else {
            // U6 前缀搜索（键入/粘贴统一触发——egui 无逐字符分档，坑注）
            search_register(ui, resp.id, text, &items, &mut st);
            // S2 键入命中滚入（层开时命中项高亮 + 滚入视野——官方
            // `if (isDropDownOpen)` 门内分支；层关悬空 = 官方同构非缺失）
            if st.open
                && let Some(i) = st.nav.filter(|i| *i < items.len())
            {
                scroll_to = Some(i);
            }
        }
    }

    // ---- U15/U16/U17 失焦帧分支（Enter 丢焦内建 / Escape 全局清焦——
    //      同帧 lost_focus 语义，number_box/ASB 先例同构）----
    if resp.lost_focus() {
        // blur 清抑制位（防残留误抑后续真 gain——suppress 只该盖 refocus
        // 邻域；本帧内分支可再置位）
        st.suppress_got_focus = false;
        if esc_now {
            if st.open {
                // U11 S2 Escape：关层 + restore + 重聚焦 + 抑制位（层关
                // 命令在 restore 尾段承载；重聚焦防 egui 清焦后悬置）
                let sc = restore_routine(ui, resp.id, selected, text, &items, &mut st);
                selected_changed |= sc;
                st.suppress_got_focus = true;
                ui.ctx().memory_mut(|mem| mem.request_focus(resp.id));
            } else {
                // U16 S1 Escape：restore（门关跳过选中轨回退而尾段照跑）
                // + 落 S0（egui 清焦通道不回置——载体差异申报）
                let sc = restore_routine(ui, resp.id, selected, text, &items, &mut st);
                selected_changed |= sc;
            }
        } else if enter_now {
            // U15 S1 Enter：commit + 重聚焦 + 全选（官方 commit 不收拢
            // 文本框直译——ECB-Enter 语义；全选在 commit 尾段）
            let (sc, sub) = commit_routine(ui, resp.id, selected, text, &items, &mut st);
            selected_changed |= sc;
            submitted = sub.or(submitted);
            st.suppress_got_focus = true;
            ui.ctx().memory_mut(|mem| mem.request_focus(resp.id));
        } else if pressing_in_popup {
            // U20 弹层内点击豁免帧（自家弹层按下——失焦提交不触发；层由
            // CloseOnClickOutside 判定不关）显式 refocus 编辑面 + 抑制位
            // ——消除「层开+焦点失+键盘死」悬置态，贴官方层内不丢焦
            // （r2-I-5；点弹层项的选择动作在弹层渲染后 U13 分支承接）
            st.suppress_got_focus = true;
            ui.ctx().memory_mut(|mem| mem.request_focus(resp.id));
        } else {
            // U17 失焦提交（点外部 / Tab 出；自家弹层点击豁免已上行分流）
            let (sc, sub) = commit_routine(ui, resp.id, selected, text, &items, &mut st);
            selected_changed |= sc;
            submitted = sub.or(submitted);
        }
    }

    // ---- U3/U3b/U9/U19 本体点击分流（带命中判定 x ≥ right−34 全高——
    //      视觉带外扩带同法 SL-5 口径；带 hover 子节点 Sense::hover 不夺
    //      点击——带内点击即 TextEdit 本体点击，焦点白得/保持，S0 帧同帧
    //      gained_focus 分支承接 SelectAll/搜索登记）----
    if enabled && resp.clicked() {
        let band_hit_left =
            resp.rect.right() - EDITABLE_COMBO_OVERLAY_WIDTH - EDITABLE_COMBO_OVERLAY_MARGIN;
        let in_band = resp
            .interact_pointer_pos()
            .is_some_and(|pos| pos.x >= band_hit_left);
        if st.open {
            // U9 带点击 / U19 带外点击（层开态）：关层 + commit——贴官方
            // light dismiss→commit 接管（egui 涌现「关层不提交」被覆盖，
            // r1-I-2）；收尾全选由尾段承载、焦点未移失留 S1（本体点击
            // hover 面无 surrender）
            let (sc, sub) = commit_routine(ui, resp.id, selected, text, &items, &mut st);
            selected_changed |= sc;
            submitted = sub.or(submitted);
        } else if in_band {
            // U3/U3b 带点击开层 + 门关登记还原锚（门卫 if
            // (!m_restoreIndexSet) 直译——门开不覆盖，官方 L1641-1645，
            // r2-M-9；开层授焦由 TextEdit 载体白得——官方开层焦点入文本框）
            if !st.anchor_gate {
                st.anchor_index = current_sel_idx;
                st.anchor_gate = true;
            }
            st.open = true;
        }
    }

    // ---- 本体绘制块（S0/S1 差异仅在焦点档——单相载体）----
    if ui.is_rect_visible(resp.rect) {
        let painter = ui.painter();
        let rect = resp.rect;

        // overlay 带四档（判定序 10-ui §2.2 直译——带悬停/按下先行，按
        // 本体焦点二分；带外悬停/按下无任何档）。命中带 = x ≥ right−34
        // 全高（视觉带外扩带同法——SL-5 口径）；带未聚焦 pressed 档主键
        // 交互不可达（press 帧即授焦——模块坑注），判定序分支按官方保留
        let band_hit_left =
            rect.right() - EDITABLE_COMBO_OVERLAY_WIDTH - EDITABLE_COMBO_OVERLAY_MARGIN;
        let band_zone = Rect::from_min_max(
            pos2(band_hit_left, rect.top()),
            pos2(rect.right(), rect.bottom()),
        );
        let in_band = resp
            .interact_pointer_pos()
            .is_some_and(|pos| pos.x >= band_hit_left);
        let band_pressed = enabled && resp.is_pointer_button_down_on() && in_band;
        let band_node = ui.interact(band_zone, id.with(BAND_ID_SALT), Sense::hover());
        let band_hovered = enabled && !band_pressed && band_node.hovered();

        let band_target = if band_pressed {
            if resp.has_focus() {
                Some(p.combo_overlay_focused_pressed_bg)
            } else {
                Some(p.pressed_bg)
            }
        } else if band_hovered {
            // 带聚焦 hover 与未聚焦 hover 同槽（官方两状态实吃同一键——
            // vendor 实勘定案）
            Some(p.hover_bg)
        } else {
            None
        };
        // 带淡入 0.083s（hover_fade_factor 单源——alpha 缩放直绘；disabled
        // 不进插值链——enabled 已在档判定守门）。动画锚每帧驱动（button.rs
        // 同法——恒调用保时间轴连续，inactive 帧不绘制）
        let factor = hover_fade_factor(
            ui.ctx(),
            id.with(BAND_ID_SALT),
            band_pressed || band_hovered,
        );
        if let Some(target) = band_target
            && factor > 0.0
        {
            let alpha = (factor.clamp(0.0, 1.0) * 255.0).round() as u8;
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(
                        rect.right() - EDITABLE_COMBO_OVERLAY_MARGIN - EDITABLE_COMBO_OVERLAY_WIDTH,
                        rect.top() + EDITABLE_COMBO_OVERLAY_MARGIN,
                    ),
                    pos2(
                        rect.right() - EDITABLE_COMBO_OVERLAY_MARGIN,
                        rect.bottom() - EDITABLE_COMBO_OVERLAY_MARGIN,
                    ),
                ),
                corner_radius(EDITABLE_COMBO_OVERLAY_CORNER),
                Color32::from_rgba_unmultiplied(target.r(), target.g(), target.b(), alpha),
            );
        }

        // 箭头 glyph：CHEVRON_DOWN 12px 右距 14 垂直居中（复用 combo 现役
        // 位——glyph 中心与带中心重合，官方模板 Grid 列同构）；色恒
        // text_secondary（disabled text_muted——官方聚焦档与 rest 收敛
        // 同值，零视觉开关；渲染走 Proportional 族链尾，快照内置字体无
        // MDL2 为替换形——判位置不判字形）
        let glyph: WidgetText =
            icons::icon_text(icons::icon::CHEVRON_DOWN, COMBO_ARROW_GLYPH_SIZE).into();
        let glyph_galley = glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        painter.galley(
            pos2(
                rect.right() - COMBO_ARROW_MARGIN_RIGHT - glyph_galley.size().x,
                rect.center().y - glyph_galley.size().y * 0.5,
            ),
            glyph_galley,
            if enabled {
                p.text_secondary
            } else {
                p.text_muted
            },
        );

        // S1 聚焦 accent 2px 底边下划线（内缩 1px 对齐边框内侧——text_edit
        // 家族档；无外扩焦点环——官方编辑态聚焦指示 = TextBox 聚焦档直译）
        if resp.has_focus() {
            let underline = Rect::from_min_max(
                pos2(rect.left() + 1.0, rect.bottom() - FOCUS_UNDERLINE_HEIGHT),
                pos2(rect.right() - 1.0, rect.bottom()),
            );
            painter.rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
        }
    }

    // a11y 呈现面探针节点：Role::ComboBox + label = 呈现值（hover-only
    // 不夺点击——combo_box.rs:182 同法；S0 呈现实效 = text 优先）。
    // **无条件 widget_info**（可见性门只包绘制——combo/combo_item/suggest_item
    // 家族口径对齐，t2-r1 Minor-4 裁定：滚出视口帧探针节点仍在 accesskit
    // 树，kittest role+label 定位通道不缺席）
    let probe = ui.interact(resp.rect, id.with(PROBE_ID_SALT), Sense::hover());
    let shown_label = if text.is_empty() {
        selected
            .as_ref()
            .and_then(|sel| {
                items
                    .iter()
                    .find(|(value, _)| value == sel)
                    .map(|(_, label)| label.clone())
            })
            .unwrap_or_else(|| placeholder_str.clone())
    } else {
        text.clone()
    };
    probe.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, shown_label.clone()));

    // ---- S2 弹层（combo frame 同构 + PopupKind::Popup——非 Menu：焦点恒
    //      在编辑面、层内键盘走库内索引模型，ASB-11① 同构；combo_box.rs
    //      零触碰的结构性保证——Menu kind 的层内方向键导航/首焦点不搬）：
    //      gap 0 贴紧 + CloseOnClickOutside light dismiss + 宽两段式链
    //      （builder .width 定下限 + 内容 set_min_width 撑宽——combo 同构，
    //      裸 set_min_width 无 .width() 时 Area 回退 600 坑注）+
    //      COMBO_MAX_DROPDOWN_HEIGHT 滚动 ----
    let mut popup_open = st.open;
    let mut clicked_index: Option<usize> = None;
    if popup_open {
        // 高亮单高亮：nav 优先、nav 清空归位真实选中（OverrideSelected-
        // IndexForVisualStates 对位——10-ui §4.2）
        let highlight = st.nav.filter(|i| *i < items.len()).or(current_sel_idx);
        let frame = Frame {
            inner_margin: COMBO_CONTENT_MARGIN,
            fill: p.layer_bg,
            stroke: Stroke::new(1.0, p.border_default),
            corner_radius: CornerRadius::same(CORNER_WINDOW),
            ..Frame::new()
        };
        Popup::from_response(&resp)
            .open_bool(&mut popup_open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .kind(PopupKind::Popup)
            .layout(Layout::top_down(Align::LEFT))
            .gap(0.0)
            .frame(frame)
            .width(desired_width.max(COMBO_POPUP_MIN_WIDTH))
            .show(|ui| {
                // 撑宽预算（combo 两段式同构）：手绘 item 的 galley 宽不进
                // min_rect，预算最长项顶 min_rect 才有「长项下帧放大」通路；
                // 34 = item padding 左右 22 + 沟 10 + 弹层 stroke 2
                let mut max_text_width = 0.0_f32;
                for (_, label) in &items {
                    let galley = WidgetText::from(label.clone()).into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextStyle::Body,
                    );
                    max_text_width = max_text_width.max(galley.size().x);
                }
                ui.set_min_width(ui.available_width().max(max_text_width + 34.0));
                // 项距全由 item margin 上下 2+2 承担，勿叠 egui 默认项距
                ui.spacing_mut().item_spacing.y = 0.0;
                ScrollArea::vertical()
                    .max_height(COMBO_MAX_DROPDOWN_HEIGHT)
                    .show(ui, |ui| {
                        for (i, (_, label)) in items.iter().enumerate() {
                            let row = nav_item(ui, label, highlight == Some(i));
                            if scroll_to == Some(i) {
                                ui.scroll_to_rect(row.rect, None);
                            }
                            if row.clicked() {
                                clicked_index = Some(i);
                            }
                        }
                    });
            });
        // egui light dismiss 写回（Escape / 点击层外同步回命令位——open_bool
        // 契约；提交/还原/点项/带点击的显式关层已前置写 st.open，此处只兜
        // light dismiss 面）
        st.open = popup_open;
        if let Some(i) = clicked_index {
            // U13 点项（选择即提交——不发 submitted，官方 L1339 选中变化
            // 路径恒全选）：nav 暂置命中项走 commit 例程（nav 分支——值
            // 变化才信号 + custom 引用清除 + 尾段 nav 清/层关/呈现值/
            // 全选/锚重置——提交即重置锚与 F1b E6 子条断言一致）+
            // refocus + 抑制位（只抑搜索登记/session_text——r1-I-3）
            st.nav = Some(i);
            let (sc, sub) = commit_routine(ui, resp.id, selected, text, &items, &mut st);
            selected_changed |= sc;
            // nav 分支结构性不发 submitted（nav 在界恒走选中分支）
            debug_assert!(sub.is_none(), "点项选择即提交不发 submitted");
            st.suppress_got_focus = true;
            ui.ctx().memory_mut(|mem| mem.request_focus(resp.id));
        }
    }

    // ---- last-seen 双轨同步（帧末权威值——写回/提交/还原后统一，下帧
    //      比对不误报）+ 状态回存 ----
    st.last_seen_text = text.clone();
    st.last_seen_sel = selected
        .as_ref()
        .and_then(|sel| items.iter().position(|(value, _)| value == sel));
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(state_id, st));

    EditableComboBoxResponse {
        selected_changed,
        submitted,
    }
}

/// 前缀搜索登记 + 补全写回（U1/U2 gain 登记 与 U6 编辑帧共用；官方
/// ProcessSearch 直译）：needle = 当前 text 全串（空白不搜索、nav 清），
/// item 文本去前导空格后 StartsWith、大小写不敏感。命中 → nav 登记 +
/// label 整串写回 + 后缀选区 [前缀长, label 长]（**含等值早退**——text
/// == label 时连选区设置一并跳过，SelectAll 存续）；未命中 → nav 清、
/// text 原样保留（无文本覆盖）。
fn search_register<T: PartialEq>(
    ui: &Ui,
    edit_id: Id,
    text: &mut String,
    items: &[(T, String)],
    st: &mut EcbState,
) {
    if text.trim().is_empty() {
        st.nav = None; // 空白不搜索（nav 清——官方空串缓冲 focus 呈空白对位）
        return;
    }
    let needle = text.to_lowercase();
    let prefix_len = text.chars().count();
    let hit = items
        .iter()
        .position(|(_, label)| label.trim_start().to_lowercase().starts_with(&needle));
    match hit {
        Some(i) => {
            st.nav = Some(i);
            let label = &items[i].1;
            if *text != *label {
                *text = label.clone();
                let range = CCursorRange::two(
                    CCursor::new(prefix_len),
                    CCursor::new(label.chars().count()),
                );
                store_text_cursor(ui, edit_id, Some(range));
                // 程序化选区 accesskit 同帧补推（模块坑注——D3 单帧断言
                // 通道；绘制高亮仍次帧收敛）
                push_text_selection(ui.ctx(), edit_id, range);
            }
        }
        None => st.nav = None, // 未命中：nav 清、text 原样保留
    }
}

/// commit 例程（U15/U17 与 T20 关态补 commit 共用——10-ui §5.2 官方直译）。
/// 返回本帧信号（selected_changed 轨变化 / submitted 自定义值提交——
/// 调用方合并进帧信号）。
fn commit_routine<T: PartialEq + Clone>(
    ui: &Ui,
    edit_id: Id,
    selected: &mut Option<T>,
    text: &mut String,
    items: &[(T, String)],
    st: &mut EcbState,
) -> (bool, Option<TextSubmit>) {
    let mut selected_changed = false;
    let mut submitted: Option<TextSubmit> = None;
    // nav 已登记且在界 → 选中该项（值变化才置信号；不发 submitted）
    if let Some(i) = st.nav.filter(|i| *i < items.len()) {
        let (value, label) = &items[i];
        if selected.as_ref() != Some(value) {
            *selected = Some(value.clone());
            selected_changed = true;
        }
        *text = label.clone();
        st.anchor_custom = None; // 命中路径清除（官方 L2482-2486）
    } else {
        // 提交文本路径：防误报门双条件（非空白 + ≠ session_text + ≠
        // custom 引用）——官方 TextSubmitted 直译
        if !text.trim().is_empty()
            && *text != st.session_text
            && st.anchor_custom.as_deref() != Some(text.as_str())
        {
            submitted = Some(TextSubmit { text: text.clone() });
            // 兜底精确匹配（大小写不敏感 = 两侧 to_lowercase——10-ui §4.1
            // 同口径，t2-r1 Minor-5 裁定对齐，与 Backspace 精确匹配同法）
            let needle = text.to_lowercase();
            match items
                .iter()
                .find(|(_, label)| label.to_lowercase() == needle)
                .map(|(value, label)| (value.clone(), label.clone()))
            {
                Some((value, label)) => {
                    if selected.as_ref() != Some(&value) {
                        *selected = Some(value);
                        selected_changed = true;
                    }
                    *text = label;
                    st.anchor_custom = None; // 命中路径清除（官方 L2518-2524）
                }
                None => {
                    // 自定义值：selected 空出（值变化才置信号）+ text 保留
                    // + custom 引用登记（还原回退供源——重置不清）
                    if selected.is_some() {
                        *selected = None;
                        selected_changed = true;
                    }
                    st.anchor_custom = Some(text.clone());
                }
            }
        }
        // 空白 / 未编辑 / 与引用等值 → 无信号；选中保持
    }
    commit_restore_tail(ui, edit_id, selected, text, items, st);
    (selected_changed, submitted)
}

/// restore 例程（U11/U16 共用——10-ui §5.3 官方直译）：门只盖选中轨回退
/// （门开回锚值——防御写；门关跳过），尾段无条件照跑，不发任何信号。
/// 返回选中轨是否因防御写实际变化（门关路径恒 false）。
fn restore_routine<T: PartialEq + Clone>(
    ui: &Ui,
    edit_id: Id,
    selected: &mut Option<T>,
    text: &mut String,
    items: &[(T, String)],
    st: &mut EcbState,
) -> bool {
    let mut selected_changed = false;
    if st.anchor_gate {
        // 选中轨回退：锚 = 项索引 → 防御写回（通常已相等）；锚为无选中
        // → selected 保持 None（custom 引用进尾段呈现）
        if let Some(idx) = st.anchor_index
            && let Some((value, _)) = items.get(idx)
            && selected.as_ref() != Some(value)
        {
            *selected = Some(value.clone());
            selected_changed = true;
        }
    }
    // 门关 → 选中轨回退跳过（selected 保持——门 L2450 只盖这一轨）
    commit_restore_tail(ui, edit_id, selected, text, items, st);
    selected_changed
}

/// commit / restore 共用收尾（官方尾段直译——无条件）：nav 清 + 层关 +
/// text = 尾段呈现值（变化才写）+ 全选写 + 还原锚重置（门关 + 锚清）。
/// last-seen 由主函数帧末统一同步。
fn commit_restore_tail<T: PartialEq>(
    ui: &Ui,
    edit_id: Id,
    selected: &mut Option<T>,
    text: &mut String,
    items: &[(T, String)],
    st: &mut EcbState,
) {
    st.nav = None;
    st.open = false;
    // 尾段呈现值：选中命中 label；无选中 → custom 引用文本，无引用清空
    let tail = selected
        .as_ref()
        .and_then(|sel| {
            items
                .iter()
                .find(|(value, _)| value == sel)
                .map(|(_, label)| label.clone())
        })
        .or_else(|| st.anchor_custom.clone())
        .unwrap_or_default();
    if *text != tail {
        *text = tail;
    }
    // 全选写（恒全选——官方 L2585 尾段 selectAll 直译；失焦提交态下 moot
    // 不可观察，随例程统一申报）
    store_text_cursor(ui, edit_id, Some(CCursorRange::select_all_str(text)));
    // 还原锚重置（门关 + 锚清——官方 L2594-2596 无条件重置）
    st.anchor_gate = false;
    st.anchor_index = None;
}

/// 程序化光标/选区写（TextEditState load → set_char_range → store——
/// number_box GotFocus 全选同通道；store 后下帧 TextEdit 载入生效）
fn store_text_cursor(ui: &Ui, edit_id: Id, range: Option<CCursorRange>) {
    let mut tstate = TextEditState::load(ui.ctx(), edit_id).unwrap_or_default();
    tstate.cursor.set_char_range(range);
    tstate.store(ui.ctx(), edit_id);
}

/// 程序化选区的 accesskit 同帧补推（模块坑注「程序化选区 accesskit 同帧
/// 补推」——控件生产路径：`search_register` 两处写回帧调用）。TextEdit
/// 的选区 accesskit 推送在 `ui.add` 内部（早于本件 post-add store），
/// 同帧 store 次帧才反映——补全写回帧把写定选区直接覆盖进当前 pass 的
/// 节点树，消除「text 已改 label 而选区仍旧值」的同帧 a11y 错位并支撑
/// D3 单帧断言通道。TextPosition 公式复刻 egui `text_run_position`
/// （单行 row 0；255 字符分块边界规则随源）——egui 0.38 同版锁下恒定，
/// 跨版漂移需随源跟随。
fn push_text_selection(ctx: &Context, edit_id: Id, range: CCursorRange) {
    const MAX_CHARS_PER_TEXT_RUN: usize = 255; // egui accesskit_text 同值
    let position = |char_index: usize| {
        // 分块边界规则（egui text_run_position 直译）：column 恰落在块
        // 边界（如 255）时指向前一块末尾而非新块开头
        let chunk = if char_index > 0 && char_index.is_multiple_of(MAX_CHARS_PER_TEXT_RUN) {
            char_index / MAX_CHARS_PER_TEXT_RUN - 1
        } else {
            char_index / MAX_CHARS_PER_TEXT_RUN
        };
        egui::accesskit::TextPosition {
            node: edit_id.with(0usize).with(chunk).accesskit_id(),
            character_index: char_index - chunk * MAX_CHARS_PER_TEXT_RUN,
        }
    };
    let sorted = range.as_sorted_char_range();
    let (start, end) = (sorted.start.0, sorted.end.0);
    ctx.accesskit_node_builder(edit_id, |builder| {
        builder.set_text_selection(egui::accesskit::TextSelection {
            anchor: position(start),
            focus: position(end),
        });
    });
}

/// 弹层项（私有——combo_item 绘制全档直引：`COMBO_ITEM_PADDING`/
/// `COMBO_ITEM_MARGIN`/`COMBO_ITEM_CORNER`/`COMBO_PILL_*` 常量直引不复制
/// ——suggest_item 先例同法）。`Sense::CLICK` **常量**非 focusable——焦点
/// 恒在编辑面、Tab 焦点链不进弹层（ASB-11② 同法）；**恒全高 pill 无按压
/// 动画**（点击即关层、动画无可观察窗口——combo_item 的 pill 压缩不搬，
/// overview ECB-预算申报）；无焦点环（非 focusable——键盘选中态只走库内
/// 索引 + 视觉档）。widget_info 无条件注册（可见性门只包绘制——combo_item
/// 同法，滚出视口项 MenuItem 节点仍在树）。命中区 = item 本体（点沟 =
/// 点弹层体 = 非项区——U20 豁免通道）；`clicked()` 为选择判定。
fn nav_item(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let text: WidgetText = label.into();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    // 自然高 = item padding 纵和（5+7=12）+ 文本行高（combo_item 决策 14 同式）
    let natural_height =
        COMBO_ITEM_PADDING.top as f32 + COMBO_ITEM_PADDING.bottom as f32 + galley.size().y;

    // 纵向前后各 2px（XAML margin 上下不折叠——项距全由这里承担）
    ui.add_space(COMBO_ITEM_MARGIN.top as f32);
    let response = ui
        .horizontal(|ui| {
            // 左沟（官方 gutter 5）：命中区不含沟（点沟=点弹层体=不选择）
            ui.add_space(COMBO_ITEM_MARGIN.left as f32);
            let (rect, response) = ui.allocate_exact_size(
                vec2(
                    ui.available_width() - COMBO_ITEM_MARGIN.right as f32,
                    natural_height,
                ),
                Sense::CLICK, // 常量非 focusable——ASB-11②
            );
            // AccessKit：role=MenuItem + selected 态（kittest toggled 断言
            // 通道；selected 通道随 nav 高亮——含真实选中项归位帧）
            response.widget_info(|| {
                WidgetInfo::selected(Role::MenuItem, enabled, selected, label.to_owned())
            });

            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                let pressed = enabled && response.is_pointer_button_down_on();
                let hovered = enabled && response.hovered();

                // 底色档序（combo_item 同表：hover/pressed 判定优先于
                // selected 底；selected 视觉全档 = 淡底 + pill——nav 高亮
                // 与真实选中共用，10-ui §4.2 单高亮）
                let fill = if !enabled {
                    None
                } else if pressed {
                    Some(if selected { p.hover_bg } else { p.pressed_bg })
                } else if hovered {
                    Some(if selected { p.pressed_bg } else { p.hover_bg })
                } else if selected {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, corner_radius(COMBO_ITEM_CORNER), fill);
                }

                // 选中 pill：左缘 accent 竖条 16×3 圆角 1.5，恒全高
                // （无按压压缩——点击即关层动画无可观察窗口，模块坑注）
                if selected {
                    let pill_rect = Rect::from_min_size(
                        pos2(rect.left(), rect.center().y - COMBO_PILL_HEIGHT * 0.5),
                        vec2(COMBO_PILL_WIDTH, COMBO_PILL_HEIGHT),
                    );
                    painter.rect_filled(pill_rect, corner_radius(COMBO_PILL_CORNER), p.accent);
                }

                // 文本档（combo_item 同表：pressed 退 text_secondary）
                let text_color = if !enabled {
                    p.text_muted
                } else if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                painter.galley(
                    pos2(
                        rect.left() + COMBO_ITEM_PADDING.left as f32,
                        rect.top() + COMBO_ITEM_PADDING.top as f32,
                    ),
                    galley,
                    text_color,
                );

                // 无焦点环：项恒非 focusable（键盘选中态只走库内索引 +
                // 视觉档表达，不借 egui 焦点——ASB-11③ 同法）
            }
            response
        })
        .inner;
    ui.add_space(COMBO_ITEM_MARGIN.bottom as f32);
    response
}
