//! Fluent 卡片地基（CardWidget / SimpleCardWidget；规格：
//! docs/dev/components/card.md）。
//!
//! 官方无 Card 控件——锚官方 CardBackground/CardStroke 色刷（palette
//! card 系四槽，迭代㉔ CS-1/CS-5）+ Geometry 页「页内元素 4px」。设置卡
//! 的地基组件：交互语义走 settings_card 先例（双形态一函数、本体注册序
//! 先于内容闭包、加盐 id），色档走卡系链（rest `card_bg` → hover 提亮
//! `card_hover` → pressed 按压下沉 `card_pressed`——style.md 总则两型
//! 声明的卡系型）。
//!
//! 坑注（正典全文见 card.md）：dark 快击中帧「先亮后沉」属预期形态
//! （tristate 动画值 0→2 扫过 hover 亮点段，段内单调——勿按 bug 修）；
//! light card_bg=#FFFFFF 与 panel_bg 同值仍留语义位（形态由描边承担）。

use egui::{
    Align, CornerRadius, Layout, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::palette::palette;
use crate::spec::CORNER_CONTROL;
use crate::widgets::setting_card::tristate_fill;

/// 本体节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞
/// a11y 节点，settings_card 先例）
const BODY_ID_SALT: &str = "fluent2_card_body";
/// hover/pressed 底色淡入动画 id salt（per-card——animate_value_with_time）
const FADE_ID_SALT: &str = "fluent2_card_fade";

fn card_widget_info(clickable: bool, enabled: bool, label: String) -> WidgetInfo {
    if clickable {
        WidgetInfo::labeled(Role::Button, enabled, label)
    } else {
        // 名照挂（labeled 形式——enabled 槽传 `ui.is_enabled()`，settings_card
        // 静态态先例）：card 静态形态 = 可点击卡的降级形态保名语义
        WidgetInfo::labeled(Role::Group, enabled, label)
    }
}

/// Fluent 卡片（可点击卡地基）：整行撑满的圆角容器（圆角
/// `CORNER_CONTROL`(4)、底卡系三档、描边恒 1px `card_border`），内容闭包
/// 自管布局与内距（纯容器不预设 padding）。`clickable` 双形态：true 可
/// 点击（hover/pressed 档 83ms 淡入 + Enter/Space 提交 + 焦点环，本体
/// Response 消费 `clicked()`）；false 静态容器（无状态档、不进 Tab 链，
/// `Sense::hover`）。
///
/// 名通道（CS-7）：`name` 必填——可点击态产出
/// `WidgetInfo::labeled(Role::Button, enabled, name)`（kittest 默认
/// check_accessibility 对无名 input 节点必 panic，名通道是可点击卡的硬
/// 前置）；静态态名照挂 Group 节点（有名无害——降级形态保名语义）。
pub fn card(
    ui: &mut Ui,
    clickable: bool,
    name: impl Into<WidgetText>,
    contents: impl FnOnce(&mut Ui),
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let id_base = ui.next_auto_id();
    let body_id = id_base.with(BODY_ID_SALT);
    let fade_id = id_base.with(FADE_ID_SALT);
    let name_text: WidgetText = name.into();
    let label = name_text.text().to_string();
    let sense = if clickable {
        Sense::click() // 自带 FOCUSABLE：Tab 可聚焦（settings_card 同款）
    } else {
        Sense::hover() // 不进焦点链
    };
    let width = ui.available_width();

    // 背景/描边占位（Shape::Noop 占插入序——内容流渲染完按实际范围回填，
    // 内容画在底色之上；setting_expander 展开区同手法）
    let bg_shape_idx = ui.painter().add(Shape::Noop);
    let border_shape_idx = ui.painter().add(Shape::Noop);

    // 本体先挂（占位矩形最小域；流后二次 interact 回填全卡矩形——同 id
    // 合并 rect last-wins、注册序保首次，本体注册序仍在闭包控件前：
    // settings_card r2-M6 命中隔离前提）
    let placeholder = Rect::from_min_size(ui.cursor().min, vec2(width, 0.0));
    let body_first = ui.interact(placeholder, body_id, sense);
    body_first.widget_info(|| card_widget_info(clickable, enabled, label.clone()));

    // 内容流（闭包自管布局——纯容器不预设内边距；item_spacing 不动，外层
    // 主题节奏由调用方自管）
    let flow = ui.scope_builder(
        UiBuilder::new().layout(Layout::top_down(Align::LEFT)),
        |ui| contents(ui),
    );
    let flow_rect = flow.response.rect;
    let card_rect = Rect::from_min_max(
        pos2(flow_rect.left(), flow_rect.top()),
        pos2(flow_rect.left() + width, flow_rect.bottom()),
    );

    // 本体二次 interact（同 id：rect last-wins 回填全卡矩形；帧级交互标志
    // 两次取值一致，本函数返回此权威 Response——clicked 可查）
    let body = ui.interact(card_rect, body_id, sense);
    body.widget_info(|| card_widget_info(clickable, enabled, label.clone()));

    // 底色 + 描边回填（先于内容插入序——内容画在底色之上）。可点击态走
    // tristate_fill 卡档三色（card_bg→card_hover 提亮→card_pressed 按压
    // 下沉——总则卡系型）；静态态恒 card_bg（tristate 不启动）。
    if ui.is_rect_visible(card_rect) {
        let fill = if clickable {
            tristate_fill(
                ui,
                fade_id,
                enabled,
                enabled && body.hovered(),
                enabled && body.is_pointer_button_down_on(),
                p.card_bg,
                p.card_hover,
                p.card_pressed,
            )
        } else {
            p.card_bg
        };
        let painter = ui.painter();
        painter.set(
            bg_shape_idx,
            Shape::rect_filled(card_rect, CornerRadius::same(CORNER_CONTROL), fill),
        );
        painter.set(
            border_shape_idx,
            Shape::rect_stroke(
                card_rect,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(1.0, p.card_border),
                StrokeKind::Inside,
            ),
        );
        // 焦点环（家族化 Outside accent——仅可点击态）
        if clickable && body.has_focus() {
            crate::paint_focus_ring(ui, &body, card_rect, CORNER_CONTROL);
        }
    }
    body
}

/// Fluent 简单卡（静态卡地基）：`card` 的纯静态形态——底 `expander_content_bg`
/// 槽（官方 CardBackgroundFillColorSecondary 同源同值——settings_expander
/// 已消费该官方刷）+ 描边 `card_border`，无名 Group 节点（纯装饰容器非
/// input、无名不触发 kittest panic——settings_card 静态态无名先例；与
/// `card` 静态形态的有名是有意分叉）。无状态档（hover/pressed 不存在）。
pub fn simple_card(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) -> Response {
    let p = palette(ui.ctx().theme());
    let id_base = ui.next_auto_id();
    let body_id = id_base.with(BODY_ID_SALT);
    let width = ui.available_width();

    let bg_shape_idx = ui.painter().add(Shape::Noop);
    let border_shape_idx = ui.painter().add(Shape::Noop);

    let placeholder = Rect::from_min_size(ui.cursor().min, vec2(width, 0.0));
    let body_first = ui.interact(placeholder, body_id, Sense::hover());
    body_first.widget_info(|| WidgetInfo::new(Role::Group));

    let flow = ui.scope_builder(
        UiBuilder::new().layout(Layout::top_down(Align::LEFT)),
        |ui| contents(ui),
    );
    let flow_rect = flow.response.rect;
    let card_rect = Rect::from_min_max(
        pos2(flow_rect.left(), flow_rect.top()),
        pos2(flow_rect.left() + width, flow_rect.bottom()),
    );

    let body = ui.interact(card_rect, body_id, Sense::hover());
    body.widget_info(|| WidgetInfo::new(Role::Group));

    if ui.is_rect_visible(card_rect) {
        let painter = ui.painter();
        painter.set(
            bg_shape_idx,
            Shape::rect_filled(
                card_rect,
                CornerRadius::same(CORNER_CONTROL),
                p.expander_content_bg,
            ),
        );
        painter.set(
            border_shape_idx,
            Shape::rect_stroke(
                card_rect,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(1.0, p.card_border),
                StrokeKind::Inside,
            ),
        );
    }
    body
}
