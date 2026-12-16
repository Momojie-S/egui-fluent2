//! Fluent 文本框（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/text-edit.md 文档阶段）。
//!
//! egui 原生 `TextEdit` 输入/选区/光标/IME 全内建，本模块只做 Fluent 化封装，
//! 四形态（前三形态官方单模板实证——多行迭代 research 勘误 1，视觉逐项同
//! 语言；搜索 = TextBox + QueryIcon 查询钮锚，右缘首对双钮并列）：
//!
//! - [`text_edit`] / [`text_edit_with_hint`] **单行**：builder.frame 整只换框
//!   （32px 高 + 1px `border_default` 边框 + `input_bg` 底 + [`CORNER_CONTROL`]
//!   圆角）+ 聚焦底边 accent 2px 下划线 + 清除按钮（输入非空、聚焦、且框宽
//!   大于 5 倍字号时出现）
//! - [`password_edit`] **密码**（PasswordBox 直译——与 TextBox 同源同刷）：
//!   单行框复用 + egui 原生圆点掩码 + 显隐钮（聚焦后键入内容才出现；按住
//!   临时显明文、释放写回 `reveal_visible = false`——契约见函数 doc）；框
//!   体系全复用现役档
//! - [`search_line_edit`] **搜索**（TextBox + QueryIcon 查询钮直译——qfw
//!   SearchLineEdit 组装语义）：单行框复用 + 右缘双钮并列（清除居左现役
//!   全套、搜索恒显 34px）+ 搜索提交信号面（[`SearchLineEditResponse`]：
//!   `search` / `cleared` 双布尔）；回车不触发搜索（qfw 源码实效——调用方
//!   自接指引见函数 doc）；框体系全复用现役档
//! - [`multiline_text_edit`] **多行**：官方 TextBox 多行模式直译——Enter 换行
//!   不丢焦、高度随内容自适应（100ms 插值动画四门槛）、`max_height` 封顶 +
//!   内建纵向滚动、**无清除钮**（官方多行恒无）；框 = 视口外沿（Frame 包
//!   ScrollArea），内层 TextEdit 无框（margin 10,5 文本 inset）——结构见
//!   函数 doc 与坑注「框外沿」条
//! - [`text_edit_with_width`] / [`password_edit_with_width`] /
//!   [`search_line_edit_with_width`] / [`multiline_text_edit_with_width`]
//!   **宽度变体**（家族变体函数直排惯例——主函数全参 + width 尾追）：语义 =
//!   主函数 + `desired_width(width)` 单点覆盖，其余行为逐字同主函数
//!
//! 坑注（迭代 review 实锤的机制结论，随实现留档）：
//!
//! - **hint 色真源是 install_styles 的 `weak_text_color`**（=text_secondary，
//!   r1-I5）：hint 色在 egui atom 构造期由主题写死，`text_color()` 只影响
//!   键入文本、不影响 hint——disabled+空框的 hint 呈 text_secondary 经框架
//!   disabled_alpha 淡化，非官方 TextFillColorDisabled 档，偏差坑注留档
//! - **Active 边框槽位 selection.stroke 一槽两用**：egui 默认主题给聚焦
//!   TextEdit 的边框取 `selection.stroke`（选中文本色同槽，research 84/89）。
//!   整只换框后本控件边框恒 1px `border_default`，不再消费该槽——T1 把
//!   selection.stroke 装配成 accent_fg（选中文本色）对本控件边框零影响，
//!   但库内未换框的裸 `TextEdit` 聚焦边框会随该槽变白，属装配层语义
//! - **清除按钮案 B（点击分流）与手势锁存 gate**（r1-C2/r4-N9；锁存为
//!   2026-11-17 漏洞修复）：不建独立可点 widget——egui 默认
//!   SurrenderFocusOn::Clicks 下，独立按钮的点击会令 TextEdit 被框架丢焦
//!   （下划线闪灭 + `lost_focus()` 假触发）。点击命中区就是 TextEdit 自身：
//!   `clicked()` 且指针落按钮 30px 区内且 gate 开 → 清空并 `mark_changed()`。
//!   gate = per-id 锁存「按钮上一帧已可见」（帧首读、渲染收尾写，**按住本框
//!   期间冻结写入**），语义=手势开始时按钮已存在才分流。锁存动因（kittest
//!   裸单事件逐帧实测 2026-11-17）：点击授焦落在按下帧（pointer_interaction
//!   → request_focus，builder.rs:891-897 实锤），真实点击按下与释放隔帧到达，
//!   释放帧帧首聚焦预查已见聚焦——单纯帧首聚焦 gate 挡不住「未聚焦首点按钮
//!   区误清空」（修复前实测 "草稿" 被清成 ""，10-ui 官方语义=只落光标）；
//!   冻结写入把判定钉在手势开始前的值，settle 帧里按钮中途出现（聚焦后出现，
//!   官方语义）也不污染判定；按下/释放同帧打包的输入同样被挡。锁存只管
//!   分流——按钮**出现**时点按授焦路径分两档：**点击授焦**自释放帧起可见
//!   （当帧分流生效）；**Tab/键盘授焦**在按键帧帧内经 interested_in_focus
//!   落定（context.rs:1558），按钮**次帧**出现。守卫断言见 tests/text_edit.rs
//!   first_click_on_button_zone_of_unfocused_box_only_places_caret 与
//!   focused_box_button_zone_click_clears（正向对照）
//! - **拖选帧序**（r3-N3 实锤 text_cursor_state.rs:204-218）：egui 拖选扩展
//!   只在「按下且已移位」的帧发生——press 与 release 之间必须有移动帧，缺
//!   移动帧则选区停在起点（kittest 每事件一帧，hover_at/drag_at/hover_at/
//!   drop_at 天然满足；测试见 tests/text_edit.rs 快照 focus-选中 档）
//! - **多行框外沿结构（多行迭代探针修正，10-ui 核实项 3 回填）**：框
//!   （input_bg 底 + 边框 + 圆角）画在 ScrollArea **视口外沿**（Frame 包
//!   ScrollArea），内层 TextEdit `frame(NONE)`——「内层带 frame」在封顶态
//!   会把边框画到内容自然高底（视口外被裁，框无底边）。官方「固定高框内
//!   滚动」同构
//! - **多行 ScrollArea 两项地板/收缩口径（探针实证）**：
//!   `min_scrolled_height(0)` 压平 egui 默认 64 地板（否则 None 态矮内容
//!   稳定态 ≠ 自然高）；`auto_shrink([true, false])` 纵向不收缩是高度动画
//!   双向前提（纵向收缩会让减高向瞬时贴内容无动画——视口 = anim_height
//!   逐帧插值，减高向视口内暂留空白 = 官方 Height 动画同视觉）
//! - **多行动画期 bring-into-view 白得**：egui changed() 时
//!   scroll_to_rect 光标跟随滚动内建（官方光标跟随滚动直译）；官方「动画
//!   期禁 bring-into-view」无免费路径关闭——100ms 过渡期光标滚动 egui
//!   白得，偏离坑注留档
//! - **多行无清除钮**：官方多行恒无（research A 节）——单行案 B 手法
//!   （点击分流/gate 锁存）不迁移
//! - **宽度通道与多行默认撑满（迭代㉙）**：家族四件 `_with_width` 变体 =
//!   主函数 + `desired_width` 单点覆盖（width = egui 直传、**无下限钳制**
//!   ——退化/零宽随载体语义，不做防御）。**多行默认宽 280 → 撑满是本库
//!   载体有意偏离**（egui 0.38 builder 的 desired_width 缺省无多行分支
//!   builder.rs:580-584，`TextEdit::multiline` 缺省同单行一样吃
//!   `text_edit_width` =280——「撑满」非 egui 缺省语义：依据 = 多行编辑器
//!   撑满是场景预期 + XAML 布局缺省 HorizontalAlignment.Stretch 同向；
//!   **视觉破坏性变更
//!   ——README 申报**）。返回 rect 口径分叉（at_most 钳制）：变体传值
//!   ≤ 内容可用宽（不出滚动条态 = available − 2）不触发钳制 → 多行返回
//!   = 传值 + 2（Frame 外沿含 stroke 每侧 1px）；默认撑满 desired(available)
//!   触发钳制 → 返回恰 == available。单行无 +2：框画在 builder 内（无
//!   外挂 Frame），desired_width 分配即框外沿 == 直传值
//! - **单行垂直居中（迭代㉙）**：官方无「单行 = 垂直居中」机制档（模板
//!   零 VerticalContentAlignment 绑定、官方文档缺省 Top——贴顶 + padding
//!   10,5,6,6 补偿观感），本库 `.align(LEFT_CENTER)` 直取观感；**非标准高
//!   下行为分叉**（官方加高仍贴顶、本库加高文本居中）——标准 32 高观感
//!   一致
//! - **多行返回 Response rect 口径**：信号面（changed/lost_focus/焦点）
//!   = 内层 TextEdit 逐字透传；rect = 可见框外沿（视口 + 2px 边框——
//!   20-api「全透传」的 rect 口径注记，多行迭代回填）
//! - **多行 id 预查走真实 Id 捕获（content_dialog I-5 手法）**：单行版
//!   `next_auto_id` peek 前提是 edit 直接 `ui.add` 在调用 ui 上；多行
//!   edit 分配在 Frame + ScrollArea 双层子 ui 下，外层 auto id ≠ TextEdit
//!   真实 id——上帧真实 id 存 Memory temp，本帧帧首聚焦预查消费（授焦
//!   滞后一帧与单行版坑注同型；帧末回写见函数体）
//! - **多行高度动画帧序（锚回写在帧末）**：内容变化帧本帧显示高仍是旧值
//!   （自然高帧内才可测），次帧起逼近新目标——门槛③（无焦点直落）呈
//!   「次帧 == 新自然高、无插值中间帧」，与 egui 帧间直跳同型（10-ui
//!   核实项 2 口径）；插值未收敛帧 `request_repaint` 驱动帧循环（
//!   content_dialog M-1 手法）
//! - **封顶态 a11y 节点中心在视口外**：a11y 节点 rect = 内容自然高
//!   （> 视口）——指针点击打节点中心会落到框外背景（kittest `node.click()`
//!   不可用）；测试聚焦走 accesskit Focus action（`node.focus()`，egui
//!   request_focus 通路与几何无关）。另：kittest 默认往帧面合成白色软
//!   指针，指针入场的像素断言/快照必须 `set_render_cursor(false)`
//!   （combo_box 家规）

use egui::{
    Align2, CornerRadius, Frame, Id, Margin, Rect, Response, Role, Sense, Stroke, TextStyle,
    TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----
//
// number_box 迭代（2026-11-18）将下列七常量与两几何 helper 晋升 pub(crate)：
// number_box.rs `use super::text_edit` 引用非复制（单一真源）；公开 API
// 面零变化（crate 内可见性，非破坏——20-api 决策 #14）。

/// 框高 32px（官方 `TextControlThemeMinHeight`；install_styles 的 floor 是
/// interact_size.y 28——`.min_size` 只能抬不能压，32>28 成立）
pub(crate) const TEXT_BOX_HEIGHT: f32 = 32.0;
/// 内边距 x（官方 `TextControlThemePadding` 10,5,6,6 取 10/5 均值口径）
pub(crate) const TEXT_BOX_MARGIN_X: f32 = 10.0;
/// 内边距 y（同上）
pub(crate) const TEXT_BOX_MARGIN_Y: f32 = 5.0;
/// 清除按钮宽 30px（官方 DeleteButton Width=30）
pub(crate) const CLEAR_BUTTON_WIDTH: f32 = 30.0;
/// 清除按钮上下右内缩（官方 `TextBoxInnerButtonMargin` 0,4,4,4）
pub(crate) const CLEAR_BUTTON_INSET_Y: f32 = 4.0;
/// 清除按钮字形字号（官方 Clear glyph 尺寸档）
pub(crate) const CLEAR_BUTTON_GLYPH_SIZE: f32 = 12.0;
/// 聚焦底边下划线厚（官方聚焦厚度 1,1,1,2 底边档）
pub(crate) const FOCUS_UNDERLINE_HEIGHT: f32 = 2.0;

// ---- 按钮显示门槛（迭代㊼；官方 TextBox / PasswordBox 的 ArrangeOverride
//      宽度位 + PasswordBox 内容位——单行清除钮 / 密码显隐钮 / 搜索清除钮
//      三件共用宽度位，内容位只属密码框）----

/// 按钮显示的最小框宽 = 5 倍字号（官方 `value.AsFloat() * 5`——TextBox.cpp:288 /
/// PasswordBox.cpp:240 逐字；字号基准 = 控件字号，本库 = 正文字号
/// `TextStyle::Body`）。私有——消费者只有本文件的三个可见性谓词
const BUTTON_MIN_WIDTH_EM: f32 = 5.0;

// ---- password_edit 专有（迭代㉕ PW-2；显隐钮 = 清除钮「案 B」手法迁移）----

/// 显隐钮区宽 34（官方 RevealButton MinWidth 34 直译——≠ clear 的 30，独立值）
pub(crate) const REVEAL_BUTTON_WIDTH: f32 = 34.0;
/// 显隐钮上下内缩 4（官方 HelperButtonThemePadding 0,0,-2,0 右负 margin 无
/// egui 载体——右缩进取 0、上下沿 clear 钮 4，PW-19 定死）
pub(crate) const REVEAL_BUTTON_INSET_Y: f32 = 4.0;
/// 显隐钮字形字号（官方 RevealButton FontSize 12 直译，PW-2）
pub(crate) const REVEAL_BUTTON_GLYPH_SIZE: f32 = 12.0;

// ---- search_line_edit 专有（迭代㉗ SL-4/SL-6；右缘首对双钮并列——清除钮
//      「案 B」zone 手法扩展为双 zone 分流）----

/// 搜索钮区宽 34（官方 QueryButton MinWidth 34 直译——**视觉宽 = 让位量**，
/// 与 [`CLEAR_BUTTON_WIDTH`] 同构：[`CLEAR_BUTTON_INSET_Y`] 只缩 rect 位置
/// 不进让位公式，SL-4 同构语义）
pub(crate) const SEARCH_BUTTON_WIDTH: f32 = 34.0;
/// 搜索钮无障碍 label（官方查询钮无自动化名补 "Search" 直译中文——
/// R-1119 A.2.4；[`CLEAR_BUTTON_LABEL`] 先例同型）
const SEARCH_BUTTON_LABEL: &str = "搜索";
/// 搜索钮子节点 id salt（由 TextEdit 的 auto id 派生，禁全局常量 id——r1-M5）
const SEARCH_BUTTON_ID_SALT: &str = "fluent2_search_button";

/// 清除按钮无障碍 label（辅助树与 kittest label 通道查询用；TextEdit 自身
/// 的 AccessKit 节点无 label——egui 只写 value 与 placeholder，r1-C1 实锤）
const CLEAR_BUTTON_LABEL: &str = "清除";
/// 清除按钮子节点 id salt（由 TextEdit 的 auto id 派生，禁全局常量 id——r1-M5）
const CLEAR_BUTTON_ID_SALT: &str = "fluent2_clear_button";
/// 清除按钮分流 gate 锁存子 id salt（由 TextEdit 的 auto id 派生；存「按钮
/// 上一帧已可见」，语义与冻结规则见模块坑注「案 B」条）
const CLEAR_BUTTON_LATCH_ID_SALT: &str = "fluent2_clear_button_latch";
/// 显隐钮无障碍 label（官方按钮自动化名默认本地化 "Show Password" 语义直译
/// 中文——kittest get_by_label 与读屏的可观察面；CLEAR_BUTTON_LABEL 先例同型）
const REVEAL_BUTTON_LABEL: &str = "显示密码";
/// 显隐钮子节点 id salt（由 TextEdit 的 auto id 派生）
const REVEAL_BUTTON_ID_SALT: &str = "fluent2_reveal_button";
/// 显隐钮 gate 锁存子 id salt（存「按钮上一帧已可见」——案 B 迁移；按住本身
/// 是被检测手势，锁存必需：未聚焦首点不误触发写回）
const REVEAL_BUTTON_LATCH_ID_SALT: &str = "fluent2_reveal_button_latch";
/// 显隐钮「上帧按住」锁存子 id salt（帧末写、帧首读——掩码态须在 builder
/// 构造前定，显隐临档比 TextEdit response 预读晚一帧，与家族 hover 预读
/// 同构；gate 过滤后写，未聚焦手势不入档）
const REVEAL_PRESSED_LATCH_ID_SALT: &str = "fluent2_reveal_pressed_latch";
/// 上帧框宽 temp 子 id salt（宽度位数据源——官方 ArrangeOverride 的
/// finalSize.width 对位；加完文本框后写、帧首读；读不到时取 0.0 = 没有空间）
const FRAME_WIDTH_SALT: &str = "fluent2_frame_width";
/// 显隐钮内容位 temp 子 id salt（官方 m_fCanShowRevealButton 对位；帧末写、
/// 帧首读；读不到时取 false）
const REVEAL_GATE_SALT: &str = "fluent2_reveal_gate";
/// 多行高度动画时长（官方 OnSizeChanged Height DoubleAnimation 100ms 直译）
const MULTILINE_HEIGHT_ANIM_SECS: f32 = 0.100;
/// 多行高度动画锚 temp 子 id salt（由 TextEdit 的 auto id 派生——content
/// dialog 动画锚同款防全局 id）
const ML_HEIGHT_ANIM_SALT: &str = "fluent2_ml_height_anim";
/// 多行真实 Id 捕获 temp 子 id salt（content_dialog I-5 手法：TextEdit
/// 实际分配在 Frame + ScrollArea 双层子 ui 下，外层 `next_auto_id` ≠
/// TextEdit 真实 id——上帧真实 id 存 temp，本帧帧首聚焦预查用）
const ML_REAL_ID_SALT: &str = "fluent2_ml_real_id";
/// 多行内层 ScrollArea 的 id salt（由外层 `next_auto_id` 派生——同调用位置、
/// 控件序不变时同实例跨帧稳定；多实例并排防 egui 缺省 "scroll_area" 默认
/// id 撞号：两个多行框的 Frame 子 ui scope 相同、缺省 salt 同源 ⇒ 共用滚动
/// 状态 + 画 ID 冲突警告）
const ML_SCROLL_ID_SALT: &str = "fluent2_ml_scroll";
/// 多行视口高扣减（框边框 1px×2 计入框高——官方 MinHeight 含边框口径，
/// 单行版 TEXT_BOX_HEIGHT 同口径）
const ML_VIEWPORT_INSET: f32 = 2.0;
/// 多行首帧视口高（门槛①：temp 缺省帧的临时值——desired_rows(2) 地板
/// 实测当量 32.25（kittest 内置字体下框高 34.25 − 2px 边框），次帧起实测
/// 自然高跟踪；框内口径，不含 2px 边框。取实测值使首帧 == 稳定地板，
/// 零首帧跳动）
const ML_FIRST_VIEWPORT_H: f32 = 32.25;

/// 多行高度动画锚（Memory temp——content_dialog 防御手法）：`natural` =
/// 上一帧实测内容自然高（插值目标）；`from`/`start` = 当前插值锚
/// （from == natural 即无进行中动画，显示高直落 natural）
#[derive(Clone, Copy)]
struct HeightAnim {
    natural: f32,
    from: f32,
    start: f64,
}

/// Fluent 单行文本框：高 32、1px 边框、聚焦底边 accent 下划线、输入非空且
/// 聚焦且框宽大于 5 倍字号时右缘出现清除按钮（框宽不大于 5 倍字号——默认
/// 字号下 70px——时不显示，文本区右内边距回到 10）。Enter 丢焦点（egui
/// 内建），`Response` 信号全透传（`changed()` / `lost_focus()` 等）。
pub fn text_edit(ui: &mut Ui, text: &mut String) -> Response {
    text_edit_with_hint_inner(ui, text, "", None)
}

/// 同 [`text_edit`]，带占位文本（缓冲空时显示，`text_secondary` 色）。
pub fn text_edit_with_hint(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
) -> Response {
    text_edit_with_hint_inner(ui, text, hint, None)
}

/// [`text_edit`] 宽度变体（家族变体函数直排惯例——主函数全参 + width 尾追）：
/// 语义 = 主函数 + `desired_width(width)` 单点覆盖，其余行为（框体系 /
/// 清除按钮 / 信号面）逐字同主函数。`width` = egui `desired_width` 直传，
/// **无下限钳制**（退化/零宽行为随 egui 载体语义，不做防御）。
pub fn text_edit_with_width(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    text_edit_with_hint_inner(ui, text, "", Some(width))
}

/// 单行底座核心（text_edit / text_edit_with_hint / text_edit_with_width
/// 三口同源）；`desired_width = None` 走 egui 缺省（`spacing.text_edit_width`
/// = 280——现役行为逐字不变），`Some(w)` 变体单点覆盖。
fn text_edit_with_hint_inner(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    desired_width: Option<f32>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查：builder 不设显式 id 时 show() 内部取 `ui.next_auto_id()`
    // （builder.rs:538-549 实锤，peek 不消费）——同一 id 做帧首聚焦预查
    let id = ui.next_auto_id();

    // 清除按钮可见性（帧首预查，与让位 margin / hover 子节点同一判定源）：
    // 可编辑 + 非空 + `ui.add` 之前的聚焦态 + 宽度位——两条授焦路径下聚焦都
    // 滞后一帧（授焦一律发生在帧中，时点表见模块坑注「案 B」条逐帧实测）；
    // 宽度位读上帧框宽，同样滞后一帧，两者并行不叠加
    let button_visible = enabled
        && !text.is_empty()
        && ui.ctx().memory(|mem| mem.has_focus(id))
        && button_fits_prev_frame(ui, id);

    // 分流 gate 锁存（帧首读、渲染收尾写、按住本框期间冻结）：语义=手势开始
    // 时按钮已存在才分流。动因：点击授焦落在按下帧，真实点击按下/释放隔帧，
    // 释放帧帧首聚焦预查已见聚焦——纯聚焦 gate 挡不住未聚焦首点误清空
    // （逐帧实测见模块坑注「案 B」条）
    let clear_latch_id = id.with(CLEAR_BUTTON_LATCH_ID_SALT);
    let button_visible_at_gesture_start = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<bool>(clear_latch_id))
        .unwrap_or(false);

    // builder.frame 整只换框（决策 4/5）：全态 1px border_default 边框 +
    // input_bg 底（rest/hover/聚焦恒定，官方半透明分层收敛）+ CORNER_CONTROL
    // 圆角 + inner_margin(10,5)；按钮可见时 right 让位 10+30=40（官方「按钮
    // 可见时文本列收缩」同语义，r1-I3）。整只换框同时绕开 egui 默认
    // 「聚焦边框走 selection.stroke」的一槽两用机制（模块坑注）
    let frame = Frame {
        fill: p.input_bg,
        inner_margin: inner_margin(button_visible),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        stroke: Stroke::new(1.0, p.border_default),
        ..Frame::default()
    };

    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(hint.into())
        .frame(frame)
        // 垂直居中——官方无居中档、贴顶 + padding 补偿观感，标准 32 高下
        // 显式居中对齐官方观感（载体差异坑注归组件页，3.5）
        .align(Align2::LEFT_CENTER)
        // 官方高 32；宽度：None 走 egui text_edit_width(280) 缺省（随可用宽
        // 收缩），Some(w) = 变体单点覆盖
        .min_size(vec2(0.0, TEXT_BOX_HEIGHT));
    // 宽度通道（desired_width 直传——载体语义为准，无下限钳制）
    if let Some(w) = desired_width {
        edit = edit.desired_width(w);
    }
    if !enabled {
        // disabled 键入文字 text_muted（显式——theme 槽位是 text_primary，
        // 框架 alpha 弱化只降不换色）；hint 色无 per-instance 通道（坑注）
        edit = edit.text_color(p.text_muted);
    }

    let mut response = ui.add(edit);
    // 宽度位回写（帧末实测框宽，下一帧帧首的宽度位读它）
    store_frame_width(ui, id, response.rect);

    // 清除按钮点击分流（案 B，模块坑注）：gate=锁存「手势开始时按钮已可见」，
    // 通过且 `clicked()` 且指针落按钮区内 → 清空。焦点恒在 TextEdit：无框架
    // surrender、无下划线闪灭、`lost_focus()` 不假触发；`mark_changed()`
    // 兑现 changed() 信号（清空不走 egui 输入管线，r4-N10）
    let button_rect = clear_button_rect(response.rect);
    if button_visible_at_gesture_start
        && response.clicked()
        && response
            .interact_pointer_pos()
            .is_some_and(|pos| button_rect.contains(pos))
    {
        text.clear();
        response.mark_changed();
    }

    // 聚焦底边 accent 2px 下划线（决策 5：官方聚焦厚度 1,1,1,2 底边 accent，
    // 渐变收敛纯色）：内缩 1px 对齐边框内侧、底边 2px，本帧生效。让位 margin
    // 基于帧首预查值（滞后授焦一帧）晚一帧收敛（r2-M4）——下划线先行一帧、
    // 边距随后跟上，机制自洽，settle 后快照稳定
    if response.has_focus() {
        let rect = response.rect;
        let underline = Rect::from_min_max(
            pos2(rect.left() + 1.0, rect.bottom() - FOCUS_UNDERLINE_HEIGHT),
            pos2(rect.right() - 1.0, rect.bottom()),
        );
        ui.painter()
            .rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
    }

    // 清除按钮 hover 感知子节点 + 视觉（案 B：只挂 Sense::hover——click 自带
    // FOCUSABLE 会进 Tab 序，r1-I4；点击不由此节点承接，无障碍经 labeled 走）
    if button_visible {
        let button = ui.interact(button_rect, id.with(CLEAR_BUTTON_ID_SALT), Sense::hover());
        button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, CLEAR_BUTTON_LABEL));

        if ui.is_rect_visible(button_rect) {
            // hover 底（官方 Subtle Secondary 档；本控件无 pressed 档，不叠）
            if button.hovered() {
                ui.painter().rect_filled(
                    button_rect,
                    CornerRadius::same(CORNER_CONTROL),
                    p.hover_bg,
                );
            }
            // 字形 U+E894 Clear 居中（生产 Segoe 渲染真字形；快照内置字体链
            // 无 MDL2 为替换形，判位置不判字形）
            let glyph: WidgetText =
                icons::icon_text(icons::icon::CLEAR, CLEAR_BUTTON_GLYPH_SIZE).into();
            let galley = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            ui.painter().galley(
                pos2(
                    button_rect.center().x - galley.size().x * 0.5,
                    button_rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                p.text_secondary,
            );
        }
    }

    // 锁存写入（渲染收尾）：指针按住本框期间冻结——按下帧授焦会让按钮中途
    // 出现（官方语义：聚焦后出现），不冻结会把「手势开始时不存在」误记成
    // 「存在」，未聚焦首点仍会误清空（2026-11-17 逐帧实测）
    if !response.is_pointer_button_down_on() {
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(clear_latch_id, button_visible));
    }

    response
}

/// Fluent 密码输入框（PasswordBox 直译——官方 PasswordBox 与 TextBox 同源
/// 同刷，框体系全复用单行现役档，PW-5 零新增）：egui `TextEdit::password()`
/// 原生圆点掩码（PW-4）；聚焦后键入内容才出现显隐钮（按住临时显明文）。
///
/// `reveal_visible` 由调用方持（text_edit 家族惯例——显隐态权威态）：true =
/// 持久明文档（调用方显式置入）。**释放写回契约（PW-1 🔁）**：按住显隐钮
/// （无论持久态如何）临时显明文，释放 → 复掩码 + **强制写回
/// `*reveal_visible = false`**（官方正源释放复位 unchecked 直译）——预置
/// true 的持久档一并被复位，复开持久明文须调用方重新置 true。非按钮区
/// 点击（落光标等）不动该值。
///
/// 显隐钮可见性（官方 `CanInvokeRevealButton` 三条件同时成立）：框有焦点、
/// **本次聚焦期间发生过由输入造成的「从空变为非空」且现在非空**、框宽大于
/// 5 倍字号（宽度位与清除钮共用）；外加可编辑。所以：空框聚焦不出钮，
/// 键入后才出；预填密码后聚焦不出钮；失焦后重新聚焦不再出钮，清空重输
/// 才再出；聚焦期间调用方在两帧之间改写文本不算输入，不出钮。清除钮的
/// 「非空 + 聚焦」谓词不套用在这里。
///
/// `Response` 信号全透传 text_edit 面（`changed()` / `lost_focus()` 等）。
/// 不设防项坑注：IME 禁用 / InputScope / 右键菜单剪贴板语义均无
/// per-widget 通道（官方有——差异申报）。
pub fn password_edit(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    reveal_visible: &mut bool,
) -> Response {
    password_edit_inner(ui, text, hint, reveal_visible, None)
}

/// [`password_edit`] 宽度变体（家族变体函数直排惯例——主函数全参 + width
/// 尾追）：语义 = 主函数 + `desired_width(width)` 单点覆盖，其余行为
/// （掩码 / 显隐钮 / 框体系 / 信号面）逐字同主函数；`width` = egui
/// `desired_width` 直传，**无下限钳制**。
pub fn password_edit_with_width(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    reveal_visible: &mut bool,
    width: f32,
) -> Response {
    password_edit_inner(ui, text, hint, reveal_visible, Some(width))
}

/// 密码框核心（password_edit / password_edit_with_width 两口同源）；
/// `desired_width = None` 走 egui 缺省（现役行为逐字不变），`Some(w)` 变体
/// 单点覆盖。
fn password_edit_inner(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    reveal_visible: &mut bool,
    desired_width: Option<f32>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查（单行版同款 peek——edit 直接 ui.add 在调用 ui 上）
    let id = ui.next_auto_id();

    // 调用开始时的空判——必须在 ui.add 之前读（ui.add 内部会把本帧键入写进
    // text）。对位官方 OnContentChanged 首段读到的「变更前」值：调用方在两帧
    // 之间写进来的内容，这一刻已经在里面
    let was_empty = text.is_empty();

    // 显隐钮可见性（帧首预查）：可编辑 + 内容位 + 聚焦 + 宽度位。谓词直连
    // 三处（inner_margin 右让位帧序 / gate 锁存输入 / 快照聚焦摆拍），本帧
    // 全部以此帧首预查值为准
    let reveal_can_show = read_reveal_gate(ui, id);
    let button_visible = enabled
        && reveal_can_show
        && ui.ctx().memory(|mem| mem.has_focus(id))
        && button_fits_prev_frame(ui, id);

    // gate 锁存（案 B 迁移——帧首读、渲染收尾写、按住本框期间冻结）：
    // 手势开始时钮已存在才参与显隐分流/写回。显隐钮比清除钮更需要锁存：
    // 按住本身是被检测手势（未聚焦首点按钮区按下不得误触发）
    let reveal_latch_id = id.with(REVEAL_BUTTON_LATCH_ID_SALT);
    let button_visible_at_gesture_start = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<bool>(reveal_latch_id))
        .unwrap_or(false);

    // 「上帧按住」临档（帧末写、帧首读——掩码态须在 builder 构造前定，
    // 1 帧延迟与家族 hover 预读同构）：经 gate 过滤的按住档，未聚焦手势
    // 不入档
    let pressed_latch_id = id.with(REVEAL_PRESSED_LATCH_ID_SALT);
    let reveal_prev_pressed = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<bool>(pressed_latch_id))
        .unwrap_or(false);

    // builder.frame 整只换框（单行版同款）；按钮可见时 right 让位 10+34=44
    //（可见性谓词与让位谓词同帧一致——同取上方「显隐钮可见性（帧首预查）」值）
    let frame = Frame {
        fill: p.input_bg,
        inner_margin: password_inner_margin(button_visible),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        stroke: Stroke::new(1.0, p.border_default),
        ..Frame::default()
    };

    // 掩码态（PW-1 状态矩阵）：明文 = 持久档（调用方持）或按住临档；
    // egui password() 原生圆点（官方掩码字符 ● = U+25CF，PasswordBox.cpp:339）
    let show_plain = *reveal_visible || reveal_prev_pressed;
    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(hint.into())
        .password(!show_plain)
        .frame(frame)
        // 垂直居中（单行家族底座同款——官方无居中档、贴顶 + padding 补偿
        // 观感，标准 32 高下显式居中对齐官方观感；坑注归组件页）
        .align(Align2::LEFT_CENTER)
        .min_size(vec2(0.0, TEXT_BOX_HEIGHT));
    // 宽度通道（None = egui 缺省、Some(w) = 变体单点覆盖——同单行底座口径）
    if let Some(w) = desired_width {
        edit = edit.desired_width(w);
    }
    if !enabled {
        edit = edit.text_color(p.text_muted);
    }

    let response = ui.add(edit);
    // 宽度位回写（帧末实测框宽，下一帧帧首的宽度位读它）
    store_frame_width(ui, id, response.rect);
    // 内容位帧末转移（每帧一次；结束时空判与 changed() 都在 ui.add 之后读——
    // 本帧键入已写进 text，changed() 只在本帧的 Response 上有效）
    store_reveal_gate(
        ui,
        id,
        reveal_can_show_next(
            reveal_can_show,
            response.gained_focus(),
            was_empty,
            text.is_empty(),
            response.changed(),
        ),
    );
    let button_rect = reveal_button_rect(response.rect);

    // PW-1 释放写回契约：上帧按住（gate 过滤——手势开始时钮已存在的手势才
    // 入档）且本帧指针释放且释放点落按钮区 → 强制写回 false（预置 true 的
    // 持久档一并复位）。载体是 press-release 手势边沿（官方 IsPressed 监听
    // 直译），**不是** `clicked()`——egui click 有 max_click_duration(0.8s)
    // 时长窗，长按（显隐手势常态）释放超窗不判 click，实测踩坑（2026-11-20）。
    // 已申报边沿（r1-M2）：同帧 press+release（亚帧机速点击）帧末按住旗标
    // 已清 → 临档全程 false → 不显明文亦不写回（官方该情形复位 unchecked
    // ——人手速度下几乎必隔帧，影响趋零不改行为）
    let released_now = ui.input(|input| input.pointer.any_released());
    if button_visible_at_gesture_start
        && reveal_prev_pressed
        && released_now
        && ui
            .input(|input| input.pointer.latest_pos())
            .is_some_and(|pos| button_rect.contains(pos))
    {
        *reveal_visible = false;
    }

    // 聚焦底边 accent 2px 下划线（单行版同款——框体系全复用）
    if response.has_focus() {
        let rect = response.rect;
        let underline = Rect::from_min_max(
            pos2(rect.left() + 1.0, rect.bottom() - FOCUS_UNDERLINE_HEIGHT),
            pos2(rect.right() - 1.0, rect.bottom()),
        );
        ui.painter()
            .rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
    }

    // 本帧按住档（视觉与写档共用判定源）：TextEdit 自身被按住且指针落
    // 按钮区——press-capture 语义（按住期间指针滑出仍算按住，官方
    // ToggleButton IsPressed 同语义）
    let pressed_in_zone = response.is_pointer_button_down_on()
        && response
            .interact_pointer_pos()
            .is_some_and(|pos| button_rect.contains(pos));

    // 显隐钮 hover 感知子节点 + 视觉（案 B：只挂 Sense::hover——点击由
    // TextEdit 承接分流；色档 PW-3）
    if button_visible {
        let button = ui.interact(button_rect, id.with(REVEAL_BUTTON_ID_SALT), Sense::hover());
        button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, REVEAL_BUTTON_LABEL));

        if ui.is_rect_visible(button_rect) {
            // 色档（PW-3）：pressed bg=accent + fg=accent_fg（text_edit 家族
            // 首个 accent 底档——只进密码框，坑注防扩散）；hover fg=accent
            // **无底**（官方密码钮 hover 与 clear 钮有底分叉，坑注）；rest
            // fg=text_secondary（避 OS dark 黑字形怪癖——勘误注 10）
            let (glyph_color, bg) = if pressed_in_zone {
                (p.accent_fg, Some(p.accent))
            } else if button.hovered() {
                (p.accent, None)
            } else {
                (p.text_secondary, None)
            };
            if let Some(bg) = bg {
                ui.painter()
                    .rect_filled(button_rect, CornerRadius::same(CORNER_CONTROL), bg);
            }
            // 字形 U+E052 RedEye 居中（生产 Segoe 渲染真字形；快照内置字体链
            // 为替换形，判位置不判字形）
            let glyph: WidgetText =
                icons::icon_text(icons::icon::REVEAL, REVEAL_BUTTON_GLYPH_SIZE).into();
            let galley = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            ui.painter().galley(
                pos2(
                    button_rect.center().x - galley.size().x * 0.5,
                    button_rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                glyph_color,
            );
        }
    }

    // 锁存写入（渲染收尾）：
    // - 「上帧按住」临档：经 gate 过滤——手势开始时钮不存在的手势不入档
    //   （未聚焦首点按下不得在次帧显明文）
    // - 「按钮已可见」gate：按住本框期间冻结（同清除钮——按下帧授焦会让
    //   按钮中途出现，不冻结会污染手势判定）
    ui.ctx().memory_mut(|mem| {
        mem.data.insert_temp(
            pressed_latch_id,
            button_visible_at_gesture_start && pressed_in_zone,
        )
    });
    if !response.is_pointer_button_down_on() {
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(reveal_latch_id, button_visible));
    }

    response
}

/// [`search_line_edit`] 返回面：本体 Response + 搜索/清空双请求信号
/// （qfw searchSignal / clearSignal 双通道直译；derive 面随
/// SplitButtonResponse 现役先例——无 derive，字段直读）。
pub struct SearchLineEditResponse {
    /// 本体 TextEdit Response（`changed()` / `lost_focus()` 等编辑器交互面
    /// 逐字透传；清除钮分流 `mark_changed()` 兑现 `changed()`）
    pub response: Response,
    /// 本帧搜索请求：搜索钮点击且 `text.trim()` 非空（strip 仅用于空判定；
    /// 文本面调用方持 `&mut String` 原文自读——信号无载荷，qfw 信号带
    /// strip 文本的家族范式差异坑注）
    pub search: bool,
    /// 本帧清空请求：清除钮点击 **或** 搜索钮点击且 strip 后空（qfw
    /// clearSignal 双通道直译）。注意：**空文本搜索不清文本**——qfw
    /// search() 只发信号，文本清空仅清除钮通道
    pub cleared: bool,
}

/// Fluent 搜索框（TextBox + QueryIcon 查询钮直译——qfw SearchLineEdit
/// 组装语义，迭代㉗）：[`text_edit`] 单行框体系全复用（32 高、1px 边框、
/// 聚焦 accent 下划线、hint 占位），右缘**双钮并列**——清除钮居左（现役
/// 谓词/手势/字形全套不动）、搜索钮最右恒显（官方 QueryButton MinWidth 34）。
///
/// 信号面（[`SearchLineEditResponse`]）与回车语义：
///
/// - `search` = 搜索钮点击且文本 strip 后非空；`cleared` = 清除钮点击或
///   搜索钮点击且 strip 后空（详见结构体字段 doc）。`search`/`cleared`
///   同帧互斥（一次点击只落一边）
/// - **回车不触发搜索**（SL-3）：qfw 文档站「回车也发 searchSignal」声明
///   与源码不符（v1.7.0 + master 双实证无接线——勘误注 1），官方 QueryIcon
///   通道亦无回车语义。需要回车提交的调用方自接一行：`r.response.lost_focus()
///   && ui.input(|i| i.key_pressed(egui::Key::Enter))`（egui 现役通道）
/// - **非聚焦首点搜索区点击 = 提交且照常授焦**（SL-5 v3 翻案）：egui
///   builder press 帧必然授焦是机制实况，显式夺焦会产生 gained/lost_focus
///   假信号对污染透传；qfw「独立控件点击不夺焦」的载体在本库案 B（点击
///   分流于同一 TextEdit 命中区）下不存在——载体差异留档
///
/// 产品分工与偏离申报（SL-1/SL-6）：
///
/// - 本件 = **纯提交框**（qfw 直译）；需要建议弹层（键入过滤 / 键盘导航 /
///   还原缓冲官方全链）用 [`auto_suggest_box`] 一体件（官方正源）——两件
///   互不依赖，坑注申报分工
/// - 搜索钮**恒显**：qfw 便捷件立场（官方 QueryIcon 默认 null 不显示的
///   偏离申报）；disabled 时恒显不响应（search/cleared 不发；字形
///   `text_muted` 换色、hover 底不激活——SL-8）
pub fn search_line_edit(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
) -> SearchLineEditResponse {
    search_line_edit_inner(ui, text, hint, None)
}

/// [`search_line_edit`] 宽度变体（家族变体函数直排惯例——主函数全参 +
/// width 尾追）：语义 = 主函数 + `desired_width(width)` 单点覆盖，其余行为
/// （双钮让位 / zone 分流 / 信号面）逐字同主函数。`width` = 框总宽（egui
/// `desired_width` 直传，**无下限钳制**）——双钮让位 / zone 公式全部从右缘
/// 推导、与框宽零耦合（窄框下文本区相应收窄，无 zone 反转防御）。
pub fn search_line_edit_with_width(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    width: f32,
) -> SearchLineEditResponse {
    search_line_edit_inner(ui, text, hint, Some(width))
}

/// 搜索框核心（search_line_edit / search_line_edit_with_width 两口同源）；
/// `desired_width = None` 走 egui 缺省（现役行为逐字不变），`Some(w)` 变体
/// 单点覆盖。
fn search_line_edit_inner(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    desired_width: Option<f32>,
) -> SearchLineEditResponse {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查（单行版同款 peek——edit 直接 ui.add 在调用 ui 上）
    let id = ui.next_auto_id();

    // 清除钮可见性（帧首预查——现役谓词 + 宽度位：可编辑 + 非空 + 聚焦 +
    // 框宽大于 5 倍字号）；搜索钮恒显不进谓词（SL-6），恒让位（SL-4）
    let clear_visible = enabled
        && !text.is_empty()
        && ui.ctx().memory(|mem| mem.has_focus(id))
        && button_fits_prev_frame(ui, id);

    // 清除钮 gate 锁存（案 B 现役手法原样——帧首读、渲染收尾写、按住本框
    // 期间冻结）：未聚焦首点清除带点击只落光标（SL-8 红线：锁存不动）
    let clear_latch_id = id.with(CLEAR_BUTTON_LATCH_ID_SALT);
    let clear_visible_at_gesture_start = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<bool>(clear_latch_id))
        .unwrap_or(false);

    // builder.frame 整只换框（单行版同款）；让位分档（SL-4）：搜索钮恒让位
    // right=10+34=44，清除钮可见再叠 30 → 74。可见性谓词与让位谓词同帧一致
    let frame = Frame {
        fill: p.input_bg,
        inner_margin: search_inner_margin(clear_visible),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        stroke: Stroke::new(1.0, p.border_default),
        ..Frame::default()
    };

    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(hint.into())
        .frame(frame)
        // 垂直居中（单行家族底座同款——官方无居中档、贴顶 + padding 补偿
        // 观感，标准 32 高下显式居中对齐官方观感；坑注归组件页）
        .align(Align2::LEFT_CENTER)
        .min_size(vec2(0.0, TEXT_BOX_HEIGHT));
    // 宽度通道（None = egui 缺省、Some(w) = 变体单点覆盖——同单行底座口径）
    if let Some(w) = desired_width {
        edit = edit.desired_width(w);
    }
    if !enabled {
        edit = edit.text_color(p.text_muted);
    }

    let mut response = ui.add(edit);
    // 宽度位回写（帧末实测框宽，下一帧帧首的宽度位读它）
    store_frame_width(ui, id, response.rect);
    let frame_rect = response.rect;

    // 双 zone 点击分流（SL-5——视觉 rect 外扩带 + 半开区间 + x 判定全高；
    // 口径变更申报：现役清除钮判定 y 有界 inset 4，本件扩为全高 x 判定）。
    // 搜索带 [right−38, right]（视觉 rect + 右 4px 条带——右缘到框缘贴齐）、
    // 清除带 [right−72, right−38)：边界 right−38 归搜索带，零重叠互斥
    let search_zone_left = frame_rect.right() - CLEAR_BUTTON_INSET_Y - SEARCH_BUTTON_WIDTH;
    let clear_zone_left = search_zone_left - CLEAR_BUTTON_WIDTH - CLEAR_BUTTON_INSET_Y;
    let pointer_x = response.interact_pointer_pos().map(|pos| pos.x);
    let in_search_zone =
        pointer_x.is_some_and(|x| x >= search_zone_left && x <= frame_rect.right());
    let in_clear_zone = pointer_x.is_some_and(|x| x >= clear_zone_left && x < search_zone_left);

    let mut search = false;
    let mut cleared = false;

    // 清除带分流（gate=锁存现役原样——手势开始时清除钮已存在才分流）；
    // mark_changed 兑现 changed()（清空不走 egui 输入管线，r4-N10）
    if clear_visible_at_gesture_start && response.clicked() && in_clear_zone {
        text.clear();
        response.mark_changed();
        cleared = true;
    }
    // 搜索带分流（恒显无锁存——非聚焦首点照常提交且授焦，v3 翻案）；strip
    // 仅用于空判定，文本原文不动（空文本搜索只发信号不清文本——qfw search()
    // 直译）。指针通道无 consume 语义，zone 判定直接置位（帧内一次判定一次
    // 消费——SL-2）
    if enabled && response.clicked() && in_search_zone {
        if text.trim().is_empty() {
            cleared = true;
        } else {
            search = true;
        }
    }

    // 聚焦底边 accent 2px 下划线（单行版同款——框体系全复用）
    if response.has_focus() {
        let underline = Rect::from_min_max(
            pos2(
                frame_rect.left() + 1.0,
                frame_rect.bottom() - FOCUS_UNDERLINE_HEIGHT,
            ),
            pos2(frame_rect.right() - 1.0, frame_rect.bottom()),
        );
        ui.painter()
            .rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
    }

    // 清除钮 hover 感知子节点 + 视觉（现役档原样——锚点换 search 变体：
    // 右缘 = 搜索钮视觉左缘，SL-4）
    if clear_visible {
        let clear_rect = search_clear_button_rect(frame_rect);
        let clear_button = ui.interact(clear_rect, id.with(CLEAR_BUTTON_ID_SALT), Sense::hover());
        clear_button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, CLEAR_BUTTON_LABEL));

        if ui.is_rect_visible(clear_rect) {
            // hover 底（官方 Subtle Secondary 档；无 pressed 档——现役同款）
            if clear_button.hovered() {
                ui.painter().rect_filled(
                    clear_rect,
                    CornerRadius::same(CORNER_CONTROL),
                    p.hover_bg,
                );
            }
            // 字形 U+E894 Clear 居中（生产 Segoe 渲染真字形；快照内置字体链
            // 无 MDL2 为替换形，判位置不判字形）
            let glyph: WidgetText =
                icons::icon_text(icons::icon::CLEAR, CLEAR_BUTTON_GLYPH_SIZE).into();
            let galley = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            ui.painter().galley(
                pos2(
                    clear_rect.center().x - galley.size().x * 0.5,
                    clear_rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                p.text_secondary,
            );
        }
    }

    // 搜索钮 hover 感知子节点 + 视觉（SL-6 镜像清除钮现役档：hover
    // `hover_bg` + 字形 `text_secondary`、无 pressed 档；disabled = 字形
    // `text_muted` 换色（手绘位吃不到框架 alpha——现役三手法取换色先例）+
    // hover 底不激活）。恒显——clear_visible 之外无条件挂节点与画档
    let search_rect = search_button_rect(frame_rect);
    let search_button = ui.interact(search_rect, id.with(SEARCH_BUTTON_ID_SALT), Sense::hover());
    search_button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, SEARCH_BUTTON_LABEL));

    if ui.is_rect_visible(search_rect) {
        if enabled && search_button.hovered() {
            ui.painter()
                .rect_filled(search_rect, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
        }
        // 字形 U+E721 Search 居中（生产 Segoe 渲染真字形；快照内置字体链
        // 为替换形，判位置不判字形）；字号随清除钮现役口径（SL-6）
        let glyph: WidgetText =
            icons::icon_text(icons::icon::SEARCH, CLEAR_BUTTON_GLYPH_SIZE).into();
        let galley = glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        ui.painter().galley(
            pos2(
                search_rect.center().x - galley.size().x * 0.5,
                search_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            if enabled {
                p.text_secondary
            } else {
                p.text_muted
            },
        );
    }

    // 清除钮锁存写入（渲染收尾——现役原样：按住本框期间冻结）
    if !response.is_pointer_button_down_on() {
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(clear_latch_id, clear_visible));
    }

    SearchLineEditResponse {
        response,
        search,
        cleared,
    }
}

/// Fluent 多行文本框（官方 TextBox 多行模式直译——官方单模板，视觉
/// 与单行 [`text_edit`] 逐项同语言）：Enter 换行不丢焦、高度随内容
/// 自适应、`max_height` 封顶 + 内建纵向滚动、聚焦 accent 2px 底边
/// 下划线、hint 支持。**无清除钮**（官方多行恒无）。换行 Wrap 单档
/// （NoWrap 后置——egui 无免费路径，坑注）。
///
/// `text` 调用方持；`hint` 为空串等效无占位；`max_height = None`
/// 不封顶自然长高、`Some(h)` 封顶 + 超出滚动。高度变化 100ms 插值
/// 动画（官方多行专有直译——首帧/<1px/无焦点/封顶态四道门槛不动画）。
/// `Response` 信号全透传（`changed()` / `lost_focus()` 等；rect = 可见
/// 框外沿——模块坑注口径）。
///
/// 结构（模块坑注「框外沿」条——探针修正）：Frame 包 ScrollArea（视口
/// 外沿画框），内层 TextEdit 无框、`desired_rows(2)` 地板（官方 MinHeight
/// 32 当量——10-ui 核实项 1 探针结论）；统一 ScrollArea 两态：
/// `Some(h)` 视口恒 `h − 2`（边框计入框高）；None 态视口 = anim_height
/// 插值（稳定态 == 内容自然高）。下划线分形态：未封顶画内容底、封顶画
/// 视口底（10-ui 聚焦下划线节）。
pub fn multiline_text_edit(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    max_height: Option<f32>,
) -> Response {
    // 默认撑满可用宽（**载体有意偏离**——egui 0.38 builder 的
    // desired_width 缺省无多行分支，`TextEdit::multiline` 缺省同单行一样吃
    // `text_edit_width` = 280；多行编辑器撑满是场景预期 + XAML 布局缺省
    // HorizontalAlignment.Stretch 同向。视觉破坏性变更：默认宽 280 → 撑满
    // ——README 申报）
    multiline_text_edit_inner(ui, text, hint, max_height, Some(ui.available_width()))
}

/// [`multiline_text_edit`] 宽度变体（家族变体函数直排惯例——主函数全参 +
/// width 尾追）：语义 = 主函数 + `desired_width(width)` 单点覆盖（不撑满、
/// 按传入宽；返回 rect = Frame 外沿含 stroke 每侧 1px——desired_width 只定
/// 视口宽），其余行为（框体系 / 高度动画 / 信号面）逐字同主函数；
/// `width` = egui `desired_width` 直传，**无下限钳制**。
pub fn multiline_text_edit_with_width(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    max_height: Option<f32>,
    width: f32,
) -> Response {
    multiline_text_edit_inner(ui, text, hint, max_height, Some(width))
}

/// 多行框核心（multiline_text_edit / multiline_text_edit_with_width 两口
/// 同源）；`desired_width` 由两口各给（主函数 = `Some(available_width)`
/// 撑满、变体 = `Some(width)`）。
fn multiline_text_edit_inner(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
    max_height: Option<f32>,
    desired_width: Option<f32>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查（content_dialog I-5 真实 Id 捕获手法——单行版 next_auto_id
    // peek 在多层子 ui 嵌套下失效）：TextEdit 真实 id 上帧存 temp，本帧
    // 帧首聚焦预查用（首帧无捕获 → 无焦点——门槛①同帧语义；授焦滞后一
    // 帧与单行版「滞后授焦一帧」坑注同型）
    let id = ui.next_auto_id();
    let focused = ui.ctx().memory(|mem| {
        mem.data
            .get_temp::<Id>(id.with(ML_REAL_ID_SALT))
            .is_some_and(|real_id| mem.has_focus(real_id))
    });
    let now = ui.ctx().input(|input| input.time);
    let anim_id = id.with(ML_HEIGHT_ANIM_SALT);
    let anim = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<HeightAnim>(anim_id));

    // ---- 高度动画（四道门槛直译；载体 = ScrollArea max_height 侧——egui
    // min_size 是下限语义 only raise，增高向插值无效，10-ui 高度节实证）----
    // 门槛①：首帧 temp 缺省 → ML_FIRST_VIEWPORT_H 直落（次帧起实测跟踪）
    // 门槛③：无焦点 → 直落实测自然高（布局性变化即变）
    // 门槛④：Some(h) 封顶态 → 恒 h−2（无动画面，anim 不消费）
    let display_h = match (max_height, anim) {
        (Some(h), _) => (h - ML_VIEWPORT_INSET).max(1.0),
        (None, None) => ML_FIRST_VIEWPORT_H,
        (None, Some(a)) => {
            if !focused || a.from == a.natural {
                a.natural
            } else {
                let progress =
                    ((now - a.start) as f32 / MULTILINE_HEIGHT_ANIM_SECS).clamp(0.0, 1.0);
                if progress < 1.0 {
                    // 插值未收敛——请求下一帧（动画推进驱动，content_dialog
                    // M-1 手法；收敛帧不再请求，帧循环自然停）
                    ui.ctx().request_repaint();
                }
                a.from + (a.natural - a.from) * progress
            }
        }
    };

    // builder.frame 整只换框——**画在视口外沿**（模块坑注「框外沿」条）：
    // 框 = 视口 + 2px 边框；内层 TextEdit 无框、margin(10,5) 文本 inset
    // （单行版框 margin 同值迁移）、desired_rows(2) 地板（核实项 1 结论）
    let frame = Frame {
        fill: p.input_bg,
        inner_margin: Margin::ZERO,
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        stroke: Stroke::new(1.0, p.border_default),
        ..Frame::default()
    };

    let mut edit = egui::TextEdit::multiline(text)
        .hint_text(hint.into())
        .frame(egui::Frame::NONE)
        .desired_rows(2)
        .margin(Margin {
            left: TEXT_BOX_MARGIN_X as i8,
            right: TEXT_BOX_MARGIN_X as i8,
            top: TEXT_BOX_MARGIN_Y as i8,
            bottom: TEXT_BOX_MARGIN_Y as i8,
        });
    if !enabled {
        // disabled 键入文字 text_muted（单行版同口径——hint 色无 per-instance
        // 通道，坑注）
        edit = edit.text_color(p.text_muted);
    }
    // 宽度通道（主函数 = Some(available) 撑满、变体 = Some(width)——desired
    // 直传 builder，at_most(available) 钳制与 Frame 外沿加回见坑注口径）
    if let Some(w) = desired_width {
        edit = edit.desired_width(w);
    }

    // 统一 ScrollArea（10-ui 高度节）：两态都套；纵向不收缩（双向动画前提）
    // + 压平 egui 64 地板（探针实证——模块坑注）
    let mut viewport_rect = Rect::NOTHING;
    let frame_out = frame.show(ui, |ui| {
        let scroll = egui::ScrollArea::vertical()
            .id_salt(id.with(ML_SCROLL_ID_SALT))
            .auto_shrink([true, false])
            .min_scrolled_height(0.0)
            .max_height(display_h)
            .show(ui, |sa| sa.add(edit));
        viewport_rect = scroll.inner_rect;
        scroll.inner
    });
    let edit_resp = frame_out.inner;
    let box_rect = frame_out.response.rect;

    // ---- 高度动画锚回写（帧末：本帧实测自然高 → 下一帧插值目标）----
    let natural = edit_resp.rect.height();
    let new_anim = match anim {
        // 门槛①：首帧首测——无动画直落
        None => HeightAnim {
            natural,
            from: natural,
            start: now,
        },
        Some(a) => {
            if (natural - a.natural).abs() < 1.0 {
                // 门槛②：<1px 变化不动画——锚不动（进行中动画照常推进）
                a
            } else if !focused || max_height.is_some() {
                // 门槛③/④：无焦点（布局性变化即变）或封顶态（恒高）——直落
                HeightAnim {
                    natural,
                    from: natural,
                    start: now,
                }
            } else {
                // 有焦点 + 变化 ≥1px → 新插值锚（from = 本帧显示高）
                HeightAnim {
                    natural,
                    from: display_h,
                    start: now,
                }
            }
        }
    };
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(anim_id, new_anim));
    // 真实 Id 捕获回写（帧末——本帧实测，下帧帧首聚焦预查消费）
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(id.with(ML_REAL_ID_SALT), edit_resp.id));

    // 聚焦底边 accent 2px 下划线——分形态目标（10-ui 聚焦下划线节）：
    // 未封顶画内容自然高底边（稳定态与视口底重合）；封顶态画视口底缘
    // 内缩 1px（内容滚动后下划线位置恒定——画内容底会随内容滚走不可见）
    if edit_resp.has_focus() {
        let bottom = if max_height.is_some() {
            viewport_rect.bottom() - 1.0
        } else {
            edit_resp.rect.bottom()
        };
        let underline = Rect::from_min_max(
            pos2(box_rect.left() + 1.0, bottom - FOCUS_UNDERLINE_HEIGHT),
            pos2(box_rect.right() - 1.0, bottom),
        );
        ui.painter()
            .rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
    }

    // Response 全透传（信号面 = 内层 TextEdit 逐字）；rect = 可见框外沿
    //（模块坑注「多行返回 Response rect 口径」条）
    let mut response = edit_resp;
    response.rect = box_rect;
    response
}

/// 内边距：x=10 / y=5；按钮可见时 right 让位 `10+30=40`（Margin 字段 i8，
/// 规格常量 f32——取整收敛在此；pub(crate) 晋升供 number_box use 引用）
pub(crate) fn inner_margin(button_visible: bool) -> Margin {
    let x = TEXT_BOX_MARGIN_X as i8;
    let y = TEXT_BOX_MARGIN_Y as i8;
    Margin {
        left: x,
        right: if button_visible {
            x + CLEAR_BUTTON_WIDTH as i8
        } else {
            x
        },
        top: y,
        bottom: y,
    }
}

/// 清除按钮几何：框右缘内侧 30px 宽，上下右各缩 [`CLEAR_BUTTON_INSET_Y`]（4）
/// （官方 DeleteButton Width=30 + `TextBoxInnerButtonMargin` 0,4,4,4 口径；
/// pub(crate) 晋升供 number_box use 引用）
pub(crate) fn clear_button_rect(frame_rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(
            frame_rect.right() - CLEAR_BUTTON_INSET_Y - CLEAR_BUTTON_WIDTH,
            frame_rect.top() + CLEAR_BUTTON_INSET_Y,
        ),
        pos2(
            frame_rect.right() - CLEAR_BUTTON_INSET_Y,
            frame_rect.bottom() - CLEAR_BUTTON_INSET_Y,
        ),
    )
}

/// password 内边距：x=10 / y=5；显隐钮可见时 right 让位 `10+34=44`
/// （官方「按钮可见时文本列收缩」同语义——可见性谓词与让位谓词同帧一致）
fn password_inner_margin(button_visible: bool) -> Margin {
    let x = TEXT_BOX_MARGIN_X as i8;
    let y = TEXT_BOX_MARGIN_Y as i8;
    Margin {
        left: x,
        right: if button_visible {
            x + REVEAL_BUTTON_WIDTH as i8
        } else {
            x
        },
        top: y,
        bottom: y,
    }
}

/// 显隐钮几何：框右缘贴边 34px 宽（右 inset 0——官方 HelperButtonThemePadding
/// 右负 margin 无载体收敛），上下各缩 [`REVEAL_BUTTON_INSET_Y`]（4）
fn reveal_button_rect(frame_rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(
            frame_rect.right() - REVEAL_BUTTON_WIDTH,
            frame_rect.top() + REVEAL_BUTTON_INSET_Y,
        ),
        pos2(
            frame_rect.right(),
            frame_rect.bottom() - REVEAL_BUTTON_INSET_Y,
        ),
    )
}

/// search 内边距：x=10 / y=5；搜索钮**恒让位**（10+34=44），清除钮可见再叠
/// 30 → 74（SL-4 同构语义：视觉宽即让位量、[`CLEAR_BUTTON_INSET_Y`] 不进
/// 公式）。`button_visible` = **清除钮**可见——搜索钮恒显恒让位，不进判定
fn search_inner_margin(button_visible: bool) -> Margin {
    let x = TEXT_BOX_MARGIN_X as i8;
    let y = TEXT_BOX_MARGIN_Y as i8;
    Margin {
        left: x,
        right: if button_visible {
            x + SEARCH_BUTTON_WIDTH as i8 + CLEAR_BUTTON_WIDTH as i8
        } else {
            x + SEARCH_BUTTON_WIDTH as i8
        },
        top: y,
        bottom: y,
    }
}

/// 搜索钮几何：框右缘缩 4、宽 34，上下各缩 [`CLEAR_BUTTON_INSET_Y`]（视觉
/// rect 公式 SL-4；y 区间靠 [`CLEAR_BUTTON_INSET_Y`] 隐含；右 4px 条带不进
/// 本 rect——归点击 zone 外扩带）
fn search_button_rect(frame_rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(
            frame_rect.right() - CLEAR_BUTTON_INSET_Y - SEARCH_BUTTON_WIDTH,
            frame_rect.top() + CLEAR_BUTTON_INSET_Y,
        ),
        pos2(
            frame_rect.right() - CLEAR_BUTTON_INSET_Y,
            frame_rect.bottom() - CLEAR_BUTTON_INSET_Y,
        ),
    )
}

/// search 变体清除钮几何：宽 30、右缘 = 搜索钮视觉左缘（零中缝并列锚——
/// SL-4；y 同 [`CLEAR_BUTTON_INSET_Y`]）。现役 [`clear_button_rect`] **零
/// 改动红线**（SL-8：number_box.rs 直接消费）——本函数是并列布局的变体
fn search_clear_button_rect(frame_rect: Rect) -> Rect {
    let search_left = frame_rect.right() - CLEAR_BUTTON_INSET_Y - SEARCH_BUTTON_WIDTH;
    Rect::from_min_max(
        pos2(
            search_left - CLEAR_BUTTON_WIDTH,
            frame_rect.top() + CLEAR_BUTTON_INSET_Y,
        ),
        pos2(search_left, frame_rect.bottom() - CLEAR_BUTTON_INSET_Y),
    )
}

// ---- 按钮显示门槛（迭代㊼）：两个纯判定 + 四个暂存读写 ----
//
// 宽度位读的是**上一帧**的实测框宽：框宽要到加完文本框才量得到，让位内边距
// 却要在构造文本框时就给定——所以帧末写、帧首读，可见性 / 让位 / 绘制 / 点击
// 分流用的同一个值恒同帧一致。内容位是密码框按控件存的一个布尔，每帧末转移
// 一次（官方每次内容变化回调一次；一帧里内容只变一次时两者等价）。

/// 宽度位：框宽严格大于 5 倍字号（官方 `finalSize.width >
/// minimumWidthToEnableButton`——等于不算；TextBox.cpp:286-298 与
/// PasswordBox.cpp:238-250 逐字同式）。单行清除钮 / 密码显隐钮 / 搜索清除钮
/// 三处共用
fn button_fits_width(frame_width: f32, font_size: f32) -> bool {
    frame_width > font_size * BUTTON_MIN_WIDTH_EM
}

/// 内容位状态转移（每帧末一次；处理先后 = 官方事件先后：先获得焦点，再内容
/// 变化）。返回新的内容位——本次聚焦期间是否发生过**由输入造成的**「从空
/// 变为非空」且现在非空（对位官方 `m_fCanShowRevealButton`）。
///
/// - `prev`：上帧的内容位（暂存读不到时为假）
/// - `gained_focus`：[`Response::gained_focus`]
/// - `was_empty`：**调用开始时**（`ui.add` 之前）文本是否为空——官方
///   「变更前」的本帧对应物
/// - `is_empty`：`ui.add` 之后文本是否为空（本帧键入已经算进去）
/// - `changed`：[`Response::changed`]——本帧变更是否来自输入事件
///
/// 置位要同时满足「调用开始时为空」与「本帧变更是输入事件」。调用方在两帧
/// 之间改写文本时，调用开始时读到的已经是改写后的值，不置位（对齐官方：程序
/// 设置 `Password` 属性不置位）。`changed()` 门控在 egui 0.38 下是防御性的
/// ——文本从空变非空只能经输入事件发生，真值表里它只在「调用开始空、本帧
/// 非空、无输入事件」那一行上有判别力；留着它把「只认输入」写进判定式，不靠
/// egui 内部实现来保证
fn reveal_can_show_next(
    prev: bool,
    gained_focus: bool,
    was_empty: bool,
    is_empty: bool,
    changed: bool,
) -> bool {
    let mut can_show = prev;
    // 对位 OnGotFocus：获得焦点先清零——同帧还有输入也先清（下面再判置位）
    if gained_focus {
        can_show = false;
    }
    if is_empty {
        // 对位 OnContentChanged 尾段：现在为空就清位——不看变更来源
        can_show = false;
    } else if was_empty && changed {
        // 对位 OnContentChanged 首段：只认「从空变为非空」且由输入造成
        can_show = true;
    }
    can_show
}

/// 帧首：读上帧框宽并判宽度位（字号 = 正文字号，运行时读——官方读控件的
/// `FontSize` 属性；暂存读不到时框宽取 0.0 = 没有空间）
fn button_fits_prev_frame(ui: &Ui, id: Id) -> bool {
    let frame_width = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<f32>(id.with(FRAME_WIDTH_SALT)))
        .unwrap_or(0.0);
    let font_size = TextStyle::Body.resolve(ui.style()).size;
    button_fits_width(frame_width, font_size)
}

/// 帧末：回写本帧实测框宽
fn store_frame_width(ui: &Ui, id: Id, frame_rect: Rect) {
    ui.ctx().memory_mut(|mem| {
        mem.data
            .insert_temp(id.with(FRAME_WIDTH_SALT), frame_rect.width())
    });
}

/// 帧首：读内容位（暂存缺省 false）
fn read_reveal_gate(ui: &Ui, id: Id) -> bool {
    ui.ctx()
        .memory(|mem| mem.data.get_temp::<bool>(id.with(REVEAL_GATE_SALT)))
        .unwrap_or(false)
}

/// 帧末：写内容位
fn store_reveal_gate(ui: &Ui, id: Id, can_show: bool) {
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(id.with(REVEAL_GATE_SALT), can_show));
}

// ---- 让位/几何直断（SL-8/r2-M-B——纯函数内部通道：search_* helper 不出
//      crate，外部 tests/ 不可见；split_button.rs 内部单元测试先例。几何外
//      通道 = tests/text_edit.rs 按钮节点 rect 断言——TextInput a11y 节点
//      rect = 框外沿不可用于让位断言，坑注）----
#[cfg(test)]
mod search_geometry_tests {
    use super::*;

    /// 让位直断：right = 10+34 = 44（仅搜索）/ 10+34+30 = 74（双钮）；
    /// 原函数零改动红线对照（[`inner_margin`] 仍 10/40——number_box 消费面）
    #[test]
    fn search_inner_margin_right_matches_spec() {
        assert_eq!(search_inner_margin(false).right, 44);
        assert_eq!(search_inner_margin(true).right, 74);
        assert_eq!(inner_margin(false).right, 10);
        assert_eq!(inner_margin(true).right, 40);
    }

    /// 视觉 rect 公式逐字（SL-4）：搜索钮 [right−4−34, right−4]、清除钮右缘
    /// = 搜索视觉左缘；[`SEARCH_BUTTON_WIDTH`] == 34.0 直断（官方 QueryButton
    /// MinWidth 锚）
    #[test]
    fn search_button_rects_match_official_anchor() {
        assert_eq!(SEARCH_BUTTON_WIDTH, 34.0);
        let frame = Rect::from_min_max(pos2(0.0, 0.0), pos2(320.0, 32.0));
        let search = search_button_rect(frame);
        assert_eq!(search.right(), 316.0, "右缘缩 4");
        assert_eq!(search.left(), 282.0, "宽 34 → left = right−4−34 = right−38");
        assert_eq!(search.width(), 34.0);
        assert_eq!(search.top(), 4.0, "y 靠 CLEAR_BUTTON_INSET_Y 隐含（上 4）");
        assert_eq!(search.height(), 24.0, "框高 32 − 4×2");
        let clear = search_clear_button_rect(frame);
        assert_eq!(clear.right(), search.left(), "清除钮右缘 = 搜索视觉左缘");
        assert_eq!(clear.width(), 30.0, "清除钮宽现役不变");
        assert_eq!(clear.left(), 252.0, "left = right−4−34−30 = right−68");
    }
}

// ---- 按钮显示门槛直断（迭代㊼——纯函数内部通道：button_fits_width /
//      reveal_can_show_next 不出 crate，外部 tests/ 不可见；集成层只能读
//      「钮节点在不在档」，真值表与小数边界在这里钉。改动的归类是纯逻辑
//      改动——断言先行，函数体先落现役语义让这两条跑红，再换真实现转绿）----
#[cfg(test)]
mod button_gate_tests {
    use super::*;

    /// U1 宽度判定（官方 TextBox.cpp:288 `value.AsFloat() * 5`；:289 `>` 严格大于）
    #[test]
    fn button_fits_width_is_strictly_above_five_em() {
        assert_eq!(BUTTON_MIN_WIDTH_EM, 5.0, "官方 value.AsFloat() * 5 直译");
        assert!(!button_fits_width(0.0, 14.0), "暂存缺省 0 → 没有空间");
        assert!(
            !button_fits_width(64.0, 14.0),
            "官方最小宽 64 的框不显示钮（64 ≤ 70）"
        );
        assert!(!button_fits_width(69.99, 14.0));
        assert!(
            !button_fits_width(70.0, 14.0),
            "恰等阈值 → 没有空间（官方 > 严格大于）"
        );
        assert!(button_fits_width(70.01, 14.0));
        assert!(
            button_fits_width(280.0, 14.0),
            "egui 缺省 text_edit_width → 有空间"
        );
        assert!(
            !button_fits_width(100.0, 20.0),
            "阈值随字号变（官方读控件 FontSize 属性）"
        );
        assert!(button_fits_width(100.01, 20.0));
    }

    /// U2 内容位状态转移（官方 m_fCanShowRevealButton 四写点；真值表 10-ui §3.5）
    /// 十一行的输入态与真值表逐行相同。行号 {1}–{11} 对应真值表的行号。
    /// 五个入参依次是：上一帧的位、刚获得焦点（`Response::gained_focus()`）、
    /// 调用开始时文本是否为空（`ui.add` 之前读）、本帧结束时文本是否为空
    /// （`ui.add` 之后读）、本帧变更是否来自输入事件（`Response::changed()`）。
    #[test]
    fn reveal_can_show_next_matches_official_truth_table() {
        let f = reveal_can_show_next;
        assert!(
            !f(true, false, false, true, true),
            "位为真、本帧变空：用户删空也清零"
        ); // {1} 用户删空 → 清零（S3）
        assert!(
            !f(true, false, true, true, false), // {2} 调用方在两帧之间清空 → 清零
            "调用开始时已空、本帧结束空：不看变更来源"
        );
        assert!(
            f(false, false, true, false, true), // {3} 空 → 非空（用户键入）：置位（S2 / S4）
            "调用开始时为空 + 输入事件 → 置位；调用方清空与键入同帧也是这一行"
        );
        assert!(
            !f(false, false, false, false, true), // {4} 在非空内容上续键：不置位（S7）
            "调用开始时非空 → 不置位；调用方填入与键入同帧也是这一行"
        );
        assert!(
            !f(false, false, false, false, false), // {5} 调用方把空填成非空（帧间）：不置位（S11）
            "调用开始时已非空、没有输入事件"
        );
        assert!(
            f(true, false, false, false, true),
            "位为真、文本仍非空：保持"
        ); // {6} 持续键入：保持（S10）
        assert!(
            f(true, false, false, false, false),
            "位为真、没有变更：保持"
        ); // {7} 稳定帧：保持
        assert!(
            !f(true, true, false, false, true), // {8} 获得焦点清零——同帧有输入、调用开始非空，也不置位
            "获得焦点先清零；调用开始时非空所以不置位"
        );
        assert!(!f(true, true, false, false, false)); // {9} 获得焦点清零（S6 / S9）
        assert!(
            f(false, true, true, false, true), // {10} 同帧：未聚焦空框获得焦点并有输入 → 先清零后置位
            "中键粘贴路径：先清零后置位，位为真"
        );
        assert!(
            !f(false, false, true, false, false), // {11} 防御行：调用开始空、本帧非空、无输入事件
            "egui 0.38 下到不了；changed() 门控的判别点"
        );
    }
}
