//! Fluent 文本框（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/text-edit.md 文档阶段）。
//!
//! egui 原生 `TextEdit` 输入/选区/光标/IME 全内建，本模块只做 Fluent 化封装，
//! 三形态（官方单模板实证——多行迭代 research 勘误 1，视觉逐项同语言）：
//!
//! - [`text_edit`] / [`text_edit_with_hint`] **单行**：builder.frame 整只换框
//!   （32px 高 + 1px `border_default` 边框 + `input_bg` 底 + [`CORNER_CONTROL`]
//!   圆角）+ 聚焦底边 accent 2px 下划线 + 清除按钮
//! - [`password_edit`] **密码**（PasswordBox 直译——与 TextBox 同源同刷）：
//!   单行框复用 + egui 原生圆点掩码 + 显隐钮（按住临时显明文、释放写回
//!   `reveal_visible = false`——契约见函数 doc）；框体系全复用现役档
//! - [`multiline_text_edit`] **多行**：官方 TextBox 多行模式直译——Enter 换行
//!   不丢焦、高度随内容自适应（100ms 插值动画四门槛）、`max_height` 封顶 +
//!   内建纵向滚动、**无清除钮**（官方多行恒无）；框 = 视口外沿（Frame 包
//!   ScrollArea），内层 TextEdit 无框（margin 10,5 文本 inset）——结构见
//!   函数 doc 与坑注「框外沿」条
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
//!   → request_focus，builder.rs:880-882 实锤），真实点击按下与释放隔帧到达，
//!   释放帧帧首聚焦预查已见聚焦——单纯帧首聚焦 gate 挡不住「未聚焦首点按钮
//!   区误清空」（修复前实测 "草稿" 被清成 ""，10-ui 官方语义=只落光标）；
//!   冻结写入把判定钉在手势开始前的值，settle 帧里按钮中途出现（聚焦后出现，
//!   官方语义）也不污染判定；按下/释放同帧打包的输入同样被挡。锁存只管
//!   分流——按钮**出现**时点按授焦路径分两档：**点击授焦**自释放帧起可见
//!   （当帧分流生效）；**Tab/键盘授焦**在按键帧帧内经 interested_in_focus
//!   落定（context.rs:1539），按钮**次帧**出现。守卫断言见 tests/text_edit.rs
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
    CornerRadius, Frame, Id, Margin, Rect, Response, Role, Sense, Stroke, TextStyle, TextWrapMode,
    Ui, WidgetInfo, WidgetText, pos2, vec2,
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

// ---- password_edit 专有（迭代㉕ PW-2；显隐钮 = 清除钮「案 B」手法迁移）----

/// 显隐钮区宽 34（官方 RevealButton MinWidth 34 直译——≠ clear 的 30，独立值）
pub(crate) const REVEAL_BUTTON_WIDTH: f32 = 34.0;
/// 显隐钮上下内缩 4（官方 HelperButtonThemePadding 0,0,-2,0 右负 margin 无
/// egui 载体——右缩进取 0、上下沿 clear 钮 4，PW-19 定死）
pub(crate) const REVEAL_BUTTON_INSET_Y: f32 = 4.0;
/// 显隐钮字形字号（官方 RevealButton FontSize 12 直译，PW-2）
pub(crate) const REVEAL_BUTTON_GLYPH_SIZE: f32 = 12.0;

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
/// 多行高度动画时长（官方 OnSizeChanged Height DoubleAnimation 100ms 直译）
const MULTILINE_HEIGHT_ANIM_SECS: f32 = 0.100;
/// 多行高度动画锚 temp 子 id salt（由 TextEdit 的 auto id 派生——content
/// dialog 动画锚同款防全局 id）
const ML_HEIGHT_ANIM_SALT: &str = "fluent2_ml_height_anim";
/// 多行真实 Id 捕获 temp 子 id salt（content_dialog I-5 手法：TextEdit
/// 实际分配在 Frame + ScrollArea 双层子 ui 下，外层 `next_auto_id` ≠
/// TextEdit 真实 id——上帧真实 id 存 temp，本帧帧首聚焦预查用）
const ML_REAL_ID_SALT: &str = "fluent2_ml_real_id";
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

/// Fluent 单行文本框：高 32、1px 边框、聚焦底边 accent 下划线、
/// 输入非空且聚焦时右缘出现清除按钮。Enter 丢焦点（egui 内建），
/// `Response` 信号全透传（`changed()` / `lost_focus()` 等）。
pub fn text_edit(ui: &mut Ui, text: &mut String) -> Response {
    text_edit_with_hint(ui, text, "")
}

/// 同 [`text_edit`]，带占位文本（缓冲空时显示，`text_secondary` 色）。
pub fn text_edit_with_hint(
    ui: &mut Ui,
    text: &mut String,
    hint: impl Into<WidgetText>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查：builder 不设显式 id 时 show() 内部取 `ui.next_auto_id()`
    // （builder.rs:531-537 实锤，peek 不消费）——同一 id 做帧首聚焦预查
    let id = ui.next_auto_id();

    // 清除按钮可见性（帧首预查，与让位 margin / hover 子节点同一判定源）：
    // 可编辑 + 非空 + `ui.add` 之前的聚焦态——两条授焦路径下都滞后授焦一帧
    // （授焦一律发生在帧中，时点表见模块坑注「案 B」条逐帧实测）
    let button_visible = enabled && !text.is_empty() && ui.ctx().memory(|mem| mem.has_focus(id));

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
        // 官方高 32；宽度沿用 egui text_edit_width(280) 默认，随可用宽收缩
        .min_size(vec2(0.0, TEXT_BOX_HEIGHT));
    if !enabled {
        // disabled 键入文字 text_muted（显式——theme 槽位是 text_primary，
        // 框架 alpha 弱化只降不换色）；hint 色无 per-instance 通道（坑注）
        edit = edit.text_color(p.text_muted);
    }

    let mut response = ui.add(edit);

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
/// 原生圆点掩码（PW-4）；聚焦时右缘出现显隐钮（按住临时显明文）。
///
/// `reveal_visible` 由调用方持（text_edit 家族惯例——显隐态权威态）：true =
/// 持久明文档（调用方显式置入）。**释放写回契约（PW-1 🔁）**：按住显隐钮
/// （无论持久态如何）临时显明文，释放 → 复掩码 + **强制写回
/// `*reveal_visible = false`**（官方正源释放复位 unchecked 直译）——预置
/// true 的持久档一并被复位，复开持久明文须调用方重新置 true。非按钮区
/// 点击（落光标等）不动该值。
///
/// 显隐钮可见性（PW-6）：`enabled && focused`——聚焦才显、与文本内容无关
/// （空文本聚焦也有钮）；清除钮谓词（可编辑+非空+聚焦）不套用。官方触发
/// 正源在 CPasswordBox core 层未落盘——本库口径坑注申报。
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
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查（单行版同款 peek——edit 直接 ui.add 在调用 ui 上）
    let id = ui.next_auto_id();

    // 显隐钮可见性（PW-6）：enabled 且聚焦——与文本内容无关。谓词直连三处
    // （inner_margin 右让位帧序 / gate 锁存输入 / 快照聚焦摆拍），本帧全部
    // 以此帧首预查值为准
    let button_visible = enabled && ui.ctx().memory(|mem| mem.has_focus(id));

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
    //（可见性谓词与让位谓词同帧一致——PW-6）
    let frame = Frame {
        fill: p.input_bg,
        inner_margin: password_inner_margin(button_visible),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        stroke: Stroke::new(1.0, p.border_default),
        ..Frame::default()
    };

    // 掩码态（PW-1 状态矩阵）：明文 = 持久档（调用方持）或按住临档；
    // egui password() 原生圆点（官方 ● 正源未落盘，坑注注记）
    let show_plain = *reveal_visible || reveal_prev_pressed;
    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(hint.into())
        .password(!show_plain)
        .frame(frame)
        .min_size(vec2(0.0, TEXT_BOX_HEIGHT));
    if !enabled {
        edit = edit.text_color(p.text_muted);
    }

    let response = ui.add(edit);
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

    // 统一 ScrollArea（10-ui 高度节）：两态都套；纵向不收缩（双向动画前提）
    // + 压平 egui 64 地板（探针实证——模块坑注）
    let mut viewport_rect = Rect::NOTHING;
    let frame_out = frame.show(ui, |ui| {
        let scroll = egui::ScrollArea::vertical()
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
/// （官方「按钮可见时文本列收缩」同语义——可见性谓词与让位谓词同帧一致，
/// PW-6）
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
