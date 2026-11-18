//! Fluent 单行文本框（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/text-edit.md 文档阶段）。
//!
//! egui 原生 `TextEdit` 输入/选区/光标/IME 全内建，本模块只做 Fluent 化封装：
//! builder.frame 整只换框（32px 高 + 1px `border_default` 边框 + `input_bg` 底
//! + [`CORNER_CONTROL`] 圆角）+ 聚焦底边 accent 2px 下划线 + 清除按钮。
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

use egui::{
    CornerRadius, Frame, Margin, Rect, Response, Role, Sense, Stroke, TextStyle, TextWrapMode, Ui,
    WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 框高 32px（官方 `TextControlThemeMinHeight`；install_styles 的 floor 是
/// interact_size.y 28——`.min_size` 只能抬不能压，32>28 成立）
const TEXT_BOX_HEIGHT: f32 = 32.0;
/// 内边距 x（官方 `TextControlThemePadding` 10,5,6,6 取 10/5 均值口径）
const TEXT_BOX_MARGIN_X: f32 = 10.0;
/// 内边距 y（同上）
const TEXT_BOX_MARGIN_Y: f32 = 5.0;
/// 清除按钮宽 30px（官方 DeleteButton Width=30）
const CLEAR_BUTTON_WIDTH: f32 = 30.0;
/// 清除按钮上下右内缩（官方 `TextBoxInnerButtonMargin` 0,4,4,4）
const CLEAR_BUTTON_INSET_Y: f32 = 4.0;
/// 清除按钮字形字号（官方 Clear glyph 尺寸档）
const CLEAR_BUTTON_GLYPH_SIZE: f32 = 12.0;
/// 聚焦底边下划线厚（官方聚焦厚度 1,1,1,2 底边档）
const FOCUS_UNDERLINE_HEIGHT: f32 = 2.0;

/// 清除按钮无障碍 label（辅助树与 kittest label 通道查询用；TextEdit 自身
/// 的 AccessKit 节点无 label——egui 只写 value 与 placeholder，r1-C1 实锤）
const CLEAR_BUTTON_LABEL: &str = "清除";
/// 清除按钮子节点 id salt（由 TextEdit 的 auto id 派生，禁全局常量 id——r1-M5）
const CLEAR_BUTTON_ID_SALT: &str = "fluent2_clear_button";
/// 清除按钮分流 gate 锁存子 id salt（由 TextEdit 的 auto id 派生；存「按钮
/// 上一帧已可见」，语义与冻结规则见模块坑注「案 B」条）
const CLEAR_BUTTON_LATCH_ID_SALT: &str = "fluent2_clear_button_latch";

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

/// 内边距：x=10 / y=5；按钮可见时 right 让位 `10+30=40`（Margin 字段 i8，
/// 规格常量 f32——取整收敛在此）
fn inner_margin(button_visible: bool) -> Margin {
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
/// （官方 DeleteButton Width=30 + `TextBoxInnerButtonMargin` 0,4,4,4 口径）
fn clear_button_rect(frame_rect: Rect) -> Rect {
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
