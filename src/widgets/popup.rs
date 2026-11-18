//! Fluent 弹层基建（flyout / menu_flyout + menu_item / menu_item_accelerator /
//! menu_separator；规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/popup.md 文档阶段）。
//!
//! 包装 egui 0.37 自带 [`egui::Popup`] 容器——锚件定位/自动翻屏/关闭语义/
//! Escape/层内方向键导航全链继承（不白手起家），叠 Fluent 视觉预设：
//! `layer_bg` 底、1px `border_default` 边、`CORNER_WINDOW`(8) 容器圆角、
//! 官方 padding 栅格（XAML "left,top,right,bottom" 逐项映射）、无阴影
//! （install_styles 已清零 popup_shadow——本库层级 = 色块差 + 1px 描边）。
//!
//! 坑注（九轮设计 review + 探针实测的框架事实，随实现留档）：
//!
//! - **egui 无「层外点击吸收」**（WinUI tap absorption 在 egui hit-test 单目标
//!   模型下不可达）：flyout 开时点击层外控件 = 关层**且该控件照常触发**；只有
//!   被弹层覆盖的区域才吞击（不关层不落下层）
//! - **menu_flyout 显式构造，不走 [`egui::Popup::menu`] helper**——其
//!   `.style(menu_style)` 注入会污染内容 Style，与 Fluent 显式 palette 取色
//!   打架；Menu kind 的层内方向键导航两条路径等效（显式 kind 同样被接管）
//! - **menu presenter 布局非 justified**：egui sizing pass 首帧强制
//!   `cross_justify=false` + Area 尺寸逐帧自锁，「整行 allocate(available_width)」
//!   首帧顶满全窗宽 → 弹层全宽翻屏；`set_width(96)` 固定宽（= min = max）+
//!   item allocate 固定 88 宽与布局解耦，宽度彻底稳定
//! - **弹层至少两帧可见**（首帧 sizing pass 不可见）；**关闭当帧 show 先渲染
//!   后判关**（a11y 树仍含层内容）——测试统一「开 → run() 收敛 → 断言/快照」
//!   时序，关闭类断言统一双帧推进 `run(); run()`
//! - **`FLYOUT_MIN_WIDTH`(96) 两容器共用同一官方数值、方向随容器**：flyout 作
//!   内容下限（`set_min_width`）、menu 作固定宽（`set_width`）——勿按名字误会
//!   方向
//! - **accelerator 行溢出裁剪**：官方 presenter MinWidth 是下限、遇长加速键串
//!   自动加宽；本库 menu 内容固定宽 96——现实加速键串在该宽度下横向预算必超支
//!   （行内预算 66 = item 本体 88 − padding 22），钉死文本列裁剪、加速键列恒
//!   完整（官方 TextTrimming=Clip 对齐）——长串文本被截是与官方的可见行为差异
//! - **分隔线全宽通边**：官方 `Margin::symmetric(-4,1)` 负横向 padding 是 XAML
//!   「抵消 item margin」手段，egui 等价实现为直接 allocate 容器全宽——−4 在
//!   本布局下无操作，常量不设；纵向前后各 1px = 官方分隔线 padding 纵向半边的
//!   直译（项↔分隔线 3px = item margin 2 + sep padding 1）
//! - **弹层内容含 TextEdit 时按 Escape 关层**（TextEdit 不消费 Escape）——与
//!   WinUI light dismiss 行为一致
//!
//! 关闭判定当帧弹层仍渲染、容器函数仍返回 `Some`（内容闭包多跑一帧），`None`
//! 从下一帧起——调用方勿在内容闭包里做依赖开合态的副作用。

use egui::{
    Align, CornerRadius, Frame, Layout, Margin, Popup, PopupCloseBehavior, PopupKind, Rect,
    Response, Role, Sense, Stroke, TextStyle, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::palette::{Palette, palette};
use crate::spec::{CORNER_CONTROL, CORNER_WINDOW};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// flyout 内容 padding（官方 FlyoutContentPadding "16,15,16,17"）
const FLYOUT_PADDING: Margin = Margin {
    left: 16,
    right: 16,
    top: 15,
    bottom: 17,
};
/// 两容器共用的官方 MinWidth 数值（FlyoutThemeMinWidth）；方向随容器：
/// flyout 作内容下限、menu 作固定宽（见模块坑注）
const FLYOUT_MIN_WIDTH: f32 = 96.0;
/// menu presenter padding（官方 MenuFlyoutPresenterThemePadding "0,2,0,2"）
const MENU_PRESENTER_PADDING: Margin = Margin::symmetric(0, 2);
/// menu_item padding（官方 MenuFlyoutItemThemePadding "11,8,11,9"）
const MENU_ITEM_PADDING: Margin = Margin {
    left: 11,
    right: 11,
    top: 8,
    bottom: 9,
};
/// menu_item 外边距（官方 MenuFlyoutItemMargin "4,2,4,2"；四向全有载体：
/// 左右 4 = 沟宽 inset——item 块 88 宽浮于 96 容器内的官方 gutter、
/// 上下 2 = 纵向间隙——项距 4px 的载体）
const MENU_ITEM_MARGIN: Margin = Margin::symmetric(4, 2);
/// accelerator 列 margin（官方 KeyboardAcceleratorTextBlock "24,4,0,0"：
/// 左=列间距 24、上=顶微调 4——手绘两列的列间距与纵移载体）
const MENU_ACCELERATOR_MARGIN: Margin = Margin {
    left: 24,
    right: 0,
    top: 4,
    bottom: 0,
};
/// 分隔线高（官方 MenuFlyoutSeparatorHeight；全宽通边见模块坑注）
const MENU_SEPARATOR_HEIGHT: f32 = 1.0;
/// 弹层与锚件间距（官方无数值出处，取 egui menu 先例 0 紧贴）
const POPUP_GAP: f32 = 0.0;

/// Fluent flyout：任意内容弹层（FlyoutPresenter 预设：layer_bg 底、
/// 1px 边框、CORNER_WINDOW 圆角、官方 padding 栅格、无阴影）。
/// 点击弹层外 / Escape 关闭（light dismiss），层内点击不关、交互正常。
///
/// 注意：点击弹层外的**控件**会关层且该控件照常触发（egui 无层外点击
/// 吸收，与 WinUI tap absorption 不同）；锚件开合惯用法「点击锚件
/// toggle」不受影响（锚件在弹层覆盖区外）。
///
/// `open` 由调用方持态（多 flyout 并存语义）；返回层内容产出。
/// 关闭判定当帧弹层仍渲染、本函数仍返回 `Some`（内容闭包多跑一帧），
/// `None` 从下一帧起——调用方勿在内容闭包里做依赖开合态的副作用。
pub fn flyout<R>(
    ui: &mut Ui,
    anchor: &Response,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let frame = popup_frame(palette(ui.ctx().theme()), FLYOUT_PADDING);
    Popup::from_response(anchor)
        .open_bool(open)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(POPUP_GAP)
        .frame(frame)
        .show(|ui| {
            // 内容最小宽 = 官方 presenter MinWidth（官方 96 为总宽含 padding，
            // 封装施加在内容层，实际总宽 ≥128）；无 justify 无整行 allocate，
            // min_width 自锁稳定
            ui.set_min_width(FLYOUT_MIN_WIDTH);
            add_contents(ui)
        })
        .map(|response| response.inner)
}

/// Fluent 菜单弹层（MenuFlyout 预设：同 [`flyout`] 视觉 + presenter padding
/// 0,2,0,2 + 项距 4px）。点击任意处关闭（项点执行即关）。
/// 边角语义同 [`flyout`]（层外控件照常触发、关闭当帧仍 Some）。
pub fn menu_flyout<R>(
    ui: &mut Ui,
    anchor: &Response,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let frame = popup_frame(palette(ui.ctx().theme()), MENU_PRESENTER_PADDING);
    // 显式构造（不走 Popup::menu：其 menu_style 注入污染内容 Style——模块坑注）；
    // 布局显式钉 top_down 非 justified（决策 15：item 固定 88 宽与布局解耦，
    // 首帧不顶满——与 Popup 默认 Layout::default() 等效，显式写出防默认值
    // 变化），Menu kind 同时接管层内方向键导航与 Escape（egui 内建）
    Popup::from_response(anchor)
        .open_bool(open)
        .kind(PopupKind::Menu)
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .layout(Layout::top_down(Align::LEFT))
        .gap(POPUP_GAP)
        .frame(frame)
        .show(|ui| {
            // 固定宽 = min = max（决策 15：窄条稳定 98 = 内容 96 + stroke 2，
            // BOTTOM_START 锚下不翻屏）；项距全由 item margin 上下 2+2 承担，
            // 勿叠 egui 默认 8px 项距
            ui.set_width(FLYOUT_MIN_WIDTH);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui)
        })
        .map(|response| response.inner)
}

/// 菜单项：整行命中，hover/pressed Fluent 档；`clicked()` 为动作判定，
/// 层随 CloseOnClick 自动关。
pub fn menu_item(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let text = text.into();
    let label = text.text().to_string();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    // 自然高 = item padding 纵和（8+9=17）+ 文本行高（≈16.7，实测总和 ≈33，
    // 官方 32-40 区间）——不是常量（随文本行高走）
    let natural_height =
        MENU_ITEM_PADDING.top as f32 + MENU_ITEM_PADDING.bottom as f32 + galley.size().y;

    // 纵向前后各 2px（XAML margin 上下不折叠：首项顶 2+presenter 2=4、相邻
    // 2+2=4、末项底 2+2=4——项距 4px 全由这里承担）
    ui.add_space(MENU_ITEM_MARGIN.top as f32);
    let response = ui
        .horizontal(|ui| {
            // 左沟（官方 gutter）：item 块 88 宽浮于 96 容器内，命中区不含沟
            // （点沟=点容器=CloseOnClick 关层，与纵向空档同构口径）
            ui.add_space(MENU_ITEM_MARGIN.left as f32);
            let (rect, response) = ui.allocate_exact_size(
                vec2(
                    ui.available_width() - MENU_ITEM_MARGIN.right as f32,
                    natural_height,
                ),
                Sense::click(), // 自带 FOCUSABLE：可点 + 可被方向键聚焦
            );
            // AccessKit：role=MenuItem（kittest get_by_label 断言查询依赖）
            response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, label.clone()));

            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                // hover/pressed 底（官方 Subtle Secondary/Tertiary 同源收敛；
                // disabled 无底色，Sense 保留 hover 无响应由框架 enabled 门承担）
                let fill = if !enabled {
                    None
                } else if response.is_pointer_button_down_on() {
                    Some(p.pressed_bg)
                } else if response.hovered() {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, CornerRadius::same(CORNER_CONTROL), fill);
                }
                let text_color = if enabled {
                    p.text_primary
                } else {
                    p.text_muted
                };
                painter.galley(
                    pos2(
                        rect.left() + MENU_ITEM_PADDING.left as f32,
                        rect.top() + MENU_ITEM_PADDING.top as f32,
                    ),
                    galley,
                    text_color,
                );

                // 焦点环（Outside）：键盘方向键导航聚焦为必然运行态
                // （egui 内建 focusable_widgets_in_layer），radio_button 家族先例
                if response.has_focus() {
                    crate::paint_focus_ring(ui, &response, rect, CORNER_CONTROL);
                }
            }
            response
        })
        .inner;
    ui.add_space(MENU_ITEM_MARGIN.bottom as f32);
    response
}

/// 菜单项 + 右列加速键文本（`text_secondary`、右对齐、margin 24,4,0,0）；
/// 不换行，溢出时文本列裁剪保加速键完整。
pub fn menu_item_accelerator(
    ui: &mut Ui,
    text: impl Into<WidgetText>,
    accelerator: impl Into<WidgetText>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let text = text.into();
    let accel = accelerator.into();
    let label = text.text().to_string();
    // no-wrap 两列手绘（官方 TextTrimming=Clip）：换行走 egui 会引入竖排折行，
    // 官方模板为单行两列 Grid——手绘 galley 是唯一对齐载体
    let t_gal = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let a_gal = accel.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let natural_height = MENU_ITEM_PADDING.top as f32
        + MENU_ITEM_PADDING.bottom as f32
        + t_gal.size().y.max(a_gal.size().y);

    ui.add_space(MENU_ITEM_MARGIN.top as f32);
    let response = ui
        .horizontal(|ui| {
            ui.add_space(MENU_ITEM_MARGIN.left as f32);
            let (rect, response) = ui.allocate_exact_size(
                vec2(
                    ui.available_width() - MENU_ITEM_MARGIN.right as f32,
                    natural_height,
                ),
                Sense::click(),
            );
            response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, label.clone()));

            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                let fill = if !enabled {
                    None
                } else if response.is_pointer_button_down_on() {
                    Some(p.pressed_bg)
                } else if response.hovered() {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, CornerRadius::same(CORNER_CONTROL), fill);
                }

                let text_color = if enabled {
                    p.text_primary
                } else {
                    p.text_muted
                };
                // accelerator 文本色 enabled 档恒 text_secondary（官方 Pressed→
                // Tertiary 变体本库不随动）；disabled 随主文本 text_muted
                let accel_color = if enabled {
                    p.text_secondary
                } else {
                    p.text_muted
                };

                // 横向预算 = item 本体 − padding 左右 22；超支时文本列裁剪、
                // 加速键列恒完整（列右缘 = item 本体右缘 − padding 右）
                let budget =
                    rect.width() - MENU_ITEM_PADDING.left as f32 - MENU_ITEM_PADDING.right as f32;
                let text_w =
                    (budget - MENU_ACCELERATOR_MARGIN.left as f32 - a_gal.size().x).max(0.0);
                let text_x = rect.left() + MENU_ITEM_PADDING.left as f32;
                let accel_x = rect.right() - MENU_ITEM_PADDING.right as f32 - a_gal.size().x;
                let accel_y =
                    rect.top() + MENU_ITEM_PADDING.top as f32 + MENU_ACCELERATOR_MARGIN.top as f32;

                let clip =
                    Rect::from_min_size(pos2(text_x, rect.top()), vec2(text_w, rect.height()));
                // 预算精确为零时整列不画（TextTrimming=Clip 语义：装不下任何
                // 东西=空）；预算为正时按列宽裁剪，半字形残迹是 Clip 的预期形态
                if text_w > 0.0 {
                    painter.with_clip_rect(clip).galley(
                        pos2(text_x, rect.top() + MENU_ITEM_PADDING.top as f32),
                        t_gal,
                        text_color,
                    );
                }
                painter.galley(pos2(accel_x, accel_y), a_gal, accel_color);

                if response.has_focus() {
                    crate::paint_focus_ring(ui, &response, rect, CORNER_CONTROL);
                }
            }
            response
        })
        .inner;
    ui.add_space(MENU_ITEM_MARGIN.bottom as f32);
    response
}

/// 菜单分隔线：1px、全宽直通容器边、纵向前后各 1px 间隙（项↔分隔线 3px
/// 节奏）。返回行 Response（高 1px 断言载体；家族一致——progress_bar
/// 先例，egui 内建 Separator 同返 Response）。
pub fn menu_separator(ui: &mut Ui) -> Response {
    let p = palette(ui.ctx().theme());
    // 纵向前后各 1px（官方项↔分隔线 3px 节奏 = item 后 space 2 + sep 前 space 1，
    // 两侧对称；官方 MenuFlyoutSeparatorThemePadding 纵向 1 的直译——数值与
    // 分隔线高同源，非同一概念，不作常量）
    ui.add_space(1.0);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), MENU_SEPARATOR_HEIGHT),
        Sense::hover(),
    );
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 0, p.border_strong);
    }
    ui.add_space(1.0);
    response
}

/// 弹层 Frame 预设（两容器同构）：`layer_bg` 底 + 1px `border_default` 边 +
/// `CORNER_WINDOW` 容器圆角 + 官方 padding 栅格；无阴影（`Frame::new` 阴影
/// 为 NONE，install_styles 已全局清零 popup_shadow）
fn popup_frame(p: &Palette, inner_margin: Margin) -> Frame {
    Frame {
        inner_margin,
        fill: p.layer_bg,
        stroke: Stroke::new(1.0, p.border_default),
        corner_radius: CornerRadius::same(CORNER_WINDOW),
        ..Frame::new()
    }
}
