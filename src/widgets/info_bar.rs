//! Fluent InfoBar（信息条；规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/info-bar.md 文档阶段）。
//!
//! WinUI InfoBar：四档严重级别 inline 常驻横幅（Informational/Success/
//! Warning/Error）——彩色实心盘 + 反色字形图标、Title+Message 文本、可选
//! 动作钮（accent 文字形态闭包槽）、右上关闭钮。占布局空间非浮层，点关后
//! 布局塌回（官方 Collapsed 直译）；`open` 由调用方持态（官方 IsOpen 直译）。
//! 宽度不足时 Title/Message/Action 整组换向为纵向三行（官方 InfoBarPanel
//! 语义直译——横排内不二次换行）。
//!
//! 坑注（十轮设计 review + 实现期核实的机制结论，随实现留档）：
//!
//! - **官方资源名错位**：Informational 档官方走 Attention 系资源、Warning 档
//!   走 Caution 系资源（Severity 枚举名与资源名不对位）——本库按枚举名映射
//!   色 token，勿按官方资源名对号
//! - **盘色 = 语义色升级官方值**：success/warning/danger 官方
//!   SystemFillColorSuccess/Caution/Critical 值；Informational 盘官方为
//!   SystemAccentColorLight2 系统色变体（无静态值），本库收敛固定 `accent`
//! - **图标构造官方为双层字形**（F136 盘底字形 + F13x severity 字形同位
//!   叠绘）——本库 `circle_filled` 手绘盘 + 字形表组 E9xx 线性字形等效
//!   （F136/F13x 超出 icons 声明区间且官方字形表无名称收录）；**E784 不是
//!   Warning**（是 GripperBarVertical），勿按记忆误引
//! - **横排文本垂直居中**（本库行高 16 居中位 ≈16）与官方顶距 14（行高 20
//!   的居中位）在各自行高下等效——不直译官方 margin top 14（XAML 顶部对齐
//!   定位制直译无意义）；横排下 action 的 top 8 同理不消费
//! - **纵排顶位是两资源叠加**：panel padding top 14 + Title 行上 margin 14
//!   = 28；无 Title 时 Message 直落 panel padding（段距 4 属 Title→Message
//!   段间，Title 缺席不消费）
//! - **换向预算**：横排总宽（图标区 + 各段 Extend galley 宽 + 间距组 +
//!   关闭钮区 + action 预留 `INFOBAR_ACTION_WIDTH_BUDGET` 上限估值——闭包宽
//!   不可预知，预留取大更易转纵向、横排不溢出）对 `available_width`，超限
//!   转纵向；极端长动作钮（实宽超预留且余量吃尽）横排溢出行为未定义，归
//!   调用方文案纪律
//! - **本体 a11y**：Role = `Role::Dialog`（核实项结论——egui 0.38
//!   `WidgetInfo::labeled` 直收 accesskit Role，`Role::Dialog` 构造可用，
//!   官方 IsDialog 直译）；label = [`INFOBAR_LABEL`] 组件级固定名（取
//!   Title/Message 文本则与段节点同名，kittest label 查询双匹配 panic）；
//!   本体 hover 级不抢命中（hit_test click 只在 `senses_click` 控件里解析
//!   ——egui hit_test.rs 实读，hover 级节点不拦截关闭钮/动作钮点击）
//! - **动作钮槽样式隔离**：闭包包子 Ui（scope_builder/horizontal）执行，
//!   accent 前景与透明钮底样式只落子 Ui——直接 style_mut 落外层 ui 即样式
//!   泄漏（egui ui.rs:408-421 实读，r3-m4 钉死）
//! - **纵向自然高的实现手法**：背景/描边先占 painter 插入序（`Shape::Noop`
//!   占位，Frame::show 同手法），内容流渲染完按实际范围回填——内容画在底色
//!   之上且本体高度由内容（含动作钮实际高）自然决定
//! - 官方 Closing 事件可取消关闭（args.Cancel）——本库不暴露（egui 无事件
//!   系统），点关即关；`IsClosable=false` 形态未做（恒带关闭钮）；出入场
//!   动画官方模板即无，本库不做
//! - `Option<impl Trait>` 实参 `None` 需 turbofish 类型标注
//!   （`None::<&str>` / `None::<fn(&mut Ui)>`）——推断限制（E0283），doc
//!   注释已注明

use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 本体最小高 48px（官方 `InfoBarMinHeight`；横排恒等式 = 图标 margin 纵和 32
/// + 字形 16，多行文本自然撑高无上限）
pub const INFOBAR_MIN_HEIGHT: f32 = 48.0;
/// 内容左距（官方 ContentRootPadding "16,0,0,0"）
pub const INFOBAR_CONTENT_LEFT_PADDING: Margin = Margin {
    left: 16,
    right: 0,
    top: 0,
    bottom: 0,
};
/// 图标盘径 16px（官方 InfoBarIconFontSize 尺寸档）
pub const INFOBAR_ICON_SIZE: f32 = 16.0;
/// 图标区外边距（官方 "0,16,14,16"；盘心 = 图标区中心——两向 margin 16/16
/// 对称，盘心恒 = 本体竖向中线，横纵排同式）
pub const INFOBAR_ICON_MARGIN: Margin = Margin {
    left: 0,
    right: 14,
    top: 16,
    bottom: 16,
};
/// 关闭钮边长 38px（官方 CloseButton Size 38）
pub const INFOBAR_CLOSE_BUTTON_SIZE: f32 = 38.0;
/// 关闭钮字形字号（官方 Cancel glyph 尺寸档）
pub const INFOBAR_CLOSE_GLYPH_SIZE: f32 = 16.0;
/// 关闭钮贴边 margin（官方 CloseButton Margin 5——右上角贴边）
pub const INFOBAR_CLOSE_BUTTON_MARGIN: Margin = Margin::same(5);
/// 内容区右距（官方 InfoBarPanelMargin "0,0,16,0"）
pub const INFOBAR_PANEL_RIGHT_MARGIN: f32 = 16.0;
/// 横排 Title–Message 间距（官方 Message 横向 margin left 12）
pub const INFOBAR_TITLE_MESSAGE_GAP: f32 = 12.0;
/// 动作钮横排间距（官方 "16,8,0,0"；横排下 top 8 不消费——action 随文本行
/// 垂直居中）
pub const INFOBAR_MESSAGE_ACTION_MARGIN: Margin = Margin {
    left: 16,
    right: 0,
    top: 8,
    bottom: 0,
};
/// 纵排 panel padding top（官方 `InfoBarPanelVerticalOrientationPadding` 上档
/// ——与 Title 行上 margin 叠加顶位 28）
pub const INFOBAR_VERTICAL_PADDING_TOP: f32 = 14.0;
/// 纵排 Title 行上 margin（与 panel padding top 叠加顶位 28，两资源叠加直译）
pub const INFOBAR_VERTICAL_TITLE_GAP: f32 = 14.0;
/// 纵排 Title→Message 段距（无 Title 直落 panel padding，本值不消费）
pub const INFOBAR_VERTICAL_MESSAGE_GAP: f32 = 4.0;
/// 纵排 Action 行段距
pub const INFOBAR_VERTICAL_ACTION_GAP: f32 = 12.0;
/// 纵排 panel padding bottom
pub const INFOBAR_VERTICAL_MARGIN_BOTTOM: f32 = 18.0;
/// 换向预算 action 上限估值（闭包宽不可预知、FnOnce 不可试跑——预留取大更
/// 易转纵向、横排不溢出；代价是偶发不必要纵排，可接受）
pub const INFOBAR_ACTION_WIDTH_BUDGET: f32 = 120.0;

/// 关闭钮 a11y label（辅助树与 kittest label 通道查询用；text_edit「清除」先例）
pub const INFOBAR_CLOSE_BUTTON_LABEL: &str = "关闭";
/// 本体 a11y label（组件级固定名——取 Title/Message 文本则与段节点同名，
/// kittest label 查询双匹配无条件 panic）
pub const INFOBAR_LABEL: &str = "信息条";

/// 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 与本体撞号会吞
/// a11y 节点，r1-I4④ 探针实证）
const BODY_ID_SALT: &str = "fluent2_info_bar_body";
/// Title 段节点 id salt
const TITLE_ID_SALT: &str = "fluent2_info_bar_title";
/// Message 段节点 id salt
const MESSAGE_ID_SALT: &str = "fluent2_info_bar_message";
/// 关闭钮 id salt
const CLOSE_ID_SALT: &str = "fluent2_info_bar_close";

/// 本体与段节点 a11y Role（核实项结论：`WidgetInfo::labeled` 对
/// `Role::Dialog` 构造可用——accesskit 0.25.2 枚举在档，官方 IsDialog 直译）
const BODY_ROLE: Role = Role::Dialog;

/// InfoBar 严重级别（官方 Severity 枚举名直译）。
///
/// 色资源错位坑注：官方模板中 Informational 档走 Attention 系资源、
/// Warning 档走 Caution 系资源（Severity 枚举名与资源名不对位）——
/// 本库按枚举名映射色 token（见 10-ui 四档色面表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InfoBarSeverity {
    /// 信息（官方默认档）
    #[default]
    Informational,
    /// 成功
    Success,
    /// 警告
    Warning,
    /// 错误
    Error,
}

/// Fluent InfoBar：四档严重级别信息条（inline 常驻横幅，占布局空间
/// 非浮层）。`open` 由调用方持态（官方 IsOpen 直译）——false 时完全不
/// 渲染（布局塌回）；点关闭钮置 false。右上关闭钮恒显示（官方
/// IsClosable 默认 true）；无 Title 只显示 Message；`action` 闭包为
/// 可选动作钮槽（accent 文字形态槽位，调用方在闭包内自掌行为与样式
/// 覆盖——官方 ActionButton 点击不自动关层）。
///
/// 官方 Closing/Cancel 取消语义未暴露（坑注）；出入场动画官方模板即无
/// （坑注）。宽度不足时 Title/Message/Action 自动换向为纵向三行
/// （官方 InfoBarPanel 语义直译）。
///
/// `Option<impl Trait>` 推断限制（r1-I4③）：`None` 实参需类型标注——
/// `None::<&str>`（title）与 `None::<fn(&mut Ui)>`（action）；`Some(..)`
/// 无需标注。
pub fn info_bar(
    ui: &mut Ui,
    open: &mut bool,
    severity: InfoBarSeverity,
    title: Option<impl Into<WidgetText>>,
    message: impl Into<WidgetText>,
    action: Option<impl FnOnce(&mut Ui)>,
) -> Response {
    // open 门（官方 Collapsed 直译）：false 时完全不渲染。空 Response 钉死
    // 可编译形态（egui 0.38 Response 无 Default impl——r1-I4② 探针实证）
    if !*open {
        return ui.allocate_exact_size(Vec2::ZERO, Sense::hover()).1;
    }

    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——text_edit 先例）：本体 allocate 与各 interact
    // 节点全部由同一基值加盐派生，杜绝撞号吞 a11y 节点
    let id_base = ui.next_auto_id();
    let title_id = id_base.with(TITLE_ID_SALT);
    let message_id = id_base.with(MESSAGE_ID_SALT);
    let close_id = id_base.with(CLOSE_ID_SALT);

    let title_text: Option<WidgetText> = title.map(Into::into);
    let message_text: WidgetText = message.into();
    let has_title = title_text.is_some();
    let title_label = title_text.as_ref().map(|t| t.text().to_string());
    let message_label = message_text.text().to_string();

    // 预算 galley（Extend 精确宽——galley 预算手法 combo 撑宽先例；Title 用
    // Extend 单行语义与官方横排一致）
    let title_galley = title_text.clone().map(|t| {
        t.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        )
    });
    let message_galley = message_text.clone().into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );

    // 四档色面（Severity → 底/盘/字形；官方资源名错位坑注——按枚举名映射，
    // 勿按官方资源名对号）；字形色恒 text_inverse
    let (bg, disc, glyph_code) = match severity {
        InfoBarSeverity::Informational => (p.info_bg, p.accent, icons::icon::INFO),
        InfoBarSeverity::Success => (p.success_bg, p.success, icons::icon::CHECKMARK),
        InfoBarSeverity::Warning => (p.warning_bg, p.warning, icons::icon::WARNING),
        InfoBarSeverity::Error => (p.error_bg, p.danger, icons::icon::ERROR),
    };

    let full_width = ui.available_width();
    let close_area = INFOBAR_CLOSE_BUTTON_SIZE
        + INFOBAR_CLOSE_BUTTON_MARGIN.left as f32
        + INFOBAR_CLOSE_BUTTON_MARGIN.right as f32;
    // 文本列 x = 内容左距 16 + 图标区（盘 16 + 右距 14）= 46（横纵排同式）
    let text_indent = INFOBAR_CONTENT_LEFT_PADDING.left as f32
        + INFOBAR_ICON_MARGIN.left as f32
        + INFOBAR_ICON_SIZE
        + INFOBAR_ICON_MARGIN.right as f32;
    // 文本列右侧收进 = 关闭钮区 48 + 内容区右距 16
    let right_inset = close_area + INFOBAR_PANEL_RIGHT_MARGIN;

    // 换向预算（决策 9/17，按段存在性收缩——title=None 无 gap12，action=None
    // 无预留）：横排总宽 vs available_width，超限整组转纵向（官方
    // InfoBarPanel 换向语义——横排内不二次换行）
    let mut budget = INFOBAR_CONTENT_LEFT_PADDING.left as f32
        + INFOBAR_ICON_SIZE
        + INFOBAR_ICON_MARGIN.right as f32
        + message_galley.size().x
        + INFOBAR_PANEL_RIGHT_MARGIN
        + close_area;
    if let Some(g) = &title_galley {
        budget += g.size().x + INFOBAR_TITLE_MESSAGE_GAP;
    }
    if action.is_some() {
        budget += INFOBAR_MESSAGE_ACTION_MARGIN.left as f32 + INFOBAR_ACTION_WIDTH_BUDGET;
    }

    let close_rect_from_bar = |bar: Rect| {
        Rect::from_min_size(
            pos2(
                bar.right() - INFOBAR_CLOSE_BUTTON_MARGIN.right as f32 - INFOBAR_CLOSE_BUTTON_SIZE,
                bar.top() + INFOBAR_CLOSE_BUTTON_MARGIN.top as f32,
            ),
            vec2(INFOBAR_CLOSE_BUTTON_SIZE, INFOBAR_CLOSE_BUTTON_SIZE),
        )
    };

    if budget <= full_width {
        // ---- 横排：图标 + [Title + gap12 + Message + action] 单行流 ----
        // 整行撑满（官方 HorizontalAlignment Stretch 直译）+ 最小高 48
        let (bar_rect, body) =
            ui.allocate_exact_size(vec2(full_width, INFOBAR_MIN_HEIGHT), Sense::hover());
        body.widget_info(|| WidgetInfo::labeled(BODY_ROLE, true, INFOBAR_LABEL));

        // 文本区（单行、垂直居中声明——官方顶距 14 系行高 20 的居中位，本库
        // 行高 16 居中位 16，各自行高下视觉等效，坑注）
        let center_y = bar_rect.center().y;
        let mut cursor_x = bar_rect.left() + text_indent;
        if let Some(g) = &title_galley {
            let rect = Rect::from_min_size(pos2(cursor_x, center_y - g.size().y * 0.5), g.size());
            // 段级 a11y 节点（hover 级不抢命中，text_edit hover 子节点先例；
            // id 加盐防与本体撞号）
            ui.interact(rect, title_id, Sense::hover()).widget_info(|| {
                WidgetInfo::labeled(BODY_ROLE, true, title_label.clone().unwrap_or_default())
            });
            cursor_x += g.size().x + INFOBAR_TITLE_MESSAGE_GAP;
        }
        let message_rect = Rect::from_min_size(
            pos2(cursor_x, center_y - message_galley.size().y * 0.5),
            message_galley.size(),
        );
        ui.interact(message_rect, message_id, Sense::hover())
            .widget_info(|| WidgetInfo::labeled(BODY_ROLE, true, message_label.clone()));

        if ui.is_rect_visible(bar_rect) {
            let painter = ui.painter();
            // 色档 = severity 参数化（本体非焦点目标，无 hover/pressed 本体档
            // ——10-ui 交互汇总）
            painter.rect_filled(bar_rect, CornerRadius::same(CORNER_CONTROL), bg);
            painter.rect_stroke(
                bar_rect,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            );
            // 文本（Title/Message 前景恒 text_primary）
            if let Some(g) = &title_galley {
                let rect = Rect::from_min_size(
                    pos2(bar_rect.left() + text_indent, center_y - g.size().y * 0.5),
                    g.size(),
                );
                painter.galley(rect.min, g.clone(), p.text_primary);
            }
            painter.galley(message_rect.min, message_galley, p.text_primary);
            // 图标：实心盘（径 16）+ 反色字形同位叠绘（官方双层字形等效）；
            // 盘心 = 图标区中心（内容左距 + margin 左 0 + 盘半径）= 本体竖向
            // 中线（margin 上 16/下 16 对称，恒等式 48 = 32 + 16）
            let icon_center = pos2(
                bar_rect.left()
                    + INFOBAR_CONTENT_LEFT_PADDING.left as f32
                    + INFOBAR_ICON_MARGIN.left as f32
                    + INFOBAR_ICON_SIZE * 0.5,
                center_y,
            );
            painter.circle_filled(icon_center, INFOBAR_ICON_SIZE * 0.5, disc);
            let glyph: WidgetText = icons::icon_text(glyph_code, INFOBAR_ICON_SIZE).into();
            let glyph_galley = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            painter.galley(
                pos2(
                    icon_center.x - glyph_galley.size().x * 0.5,
                    icon_center.y - glyph_galley.size().y * 0.5,
                ),
                glyph_galley,
                p.text_inverse,
            );
        }

        // 动作钮槽（横排：Message 右侧 left 16——top 8 不消费，随文本行垂直
        // 居中；右界收到文本列右缘，防区域矩形压关闭钮命中区）。置于本体
        // 绘制块之后——同层 painter 按插入序叠绘，先渲染子 Ui 会被底色覆盖
        if let Some(action) = action {
            let action_x = message_rect.right() + INFOBAR_MESSAGE_ACTION_MARGIN.left as f32;
            let region = Rect::from_min_max(
                pos2(action_x, bar_rect.top()),
                pos2(
                    (bar_rect.right() - right_inset).max(action_x),
                    bar_rect.bottom(),
                ),
            );
            // 闭包子 Ui 执行（scope_builder = scope 带定位——accent 样式只落
            // 子 Ui，不泄漏外层）；left_to_right(Center) 让闭包内容随 48 高
            // 行垂直居中
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(region)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    apply_action_style(ui, p.accent);
                    action(ui);
                },
            );
        }

        // 关闭钮（恒显示，右上角贴边 38×38 margin 5；独立 Sense::click 节点
        // ——本体非交互目标，本函数返回即此钮 Response）
        let close_rect = close_rect_from_bar(bar_rect);
        let close = ui.interact(close_rect, close_id, Sense::click());
        close.widget_info(|| WidgetInfo::labeled(Role::Button, true, INFOBAR_CLOSE_BUTTON_LABEL));
        if ui.is_rect_visible(close_rect) {
            let painter = ui.painter();
            // 底色档序 pressed→hovered；Rest 透明不涂底（本体底透出）；无
            // 红色档（不随 severity 变色，官方模板重刷表即无）
            let pressed = close.is_pointer_button_down_on();
            if pressed {
                painter.rect_filled(close_rect, CornerRadius::same(CORNER_CONTROL), p.pressed_bg);
            } else if close.hovered() {
                painter.rect_filled(close_rect, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
            }
            // glyph CLOSE（E711 与官方 Cancel 同码位）居中；pressed 前景退档
            let glyph: WidgetText =
                icons::icon_text(icons::icon::CLOSE, INFOBAR_CLOSE_GLYPH_SIZE).into();
            let glyph_galley = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            painter.galley(
                pos2(
                    close_rect.center().x - glyph_galley.size().x * 0.5,
                    close_rect.center().y - glyph_galley.size().y * 0.5,
                ),
                glyph_galley,
                if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                },
            );
            // 焦点环（家族化——官方 UseSystemFocusVisuals 口径）；本体无聚焦态
            if close.has_focus() {
                crate::paint_focus_ring(ui, &close, close_rect, CORNER_CONTROL);
            }
        }
        if close.clicked() {
            *open = false;
        }
        close
    } else {
        // ---- 纵向：Title 行 / Message 行 / action 行各占一行 ----
        // 背景/描边占位（Shape::Noop 占插入序，Frame::show 同手法）——内容流
        // 渲染完按实际范围回填，本体高度由内容（含动作钮实际高）自然决定
        let bg_shape_idx = ui.painter().add(Shape::Noop);
        let border_shape_idx = ui.painter().add(Shape::Noop);

        let flow = ui.scope_builder(
            UiBuilder::new().layout(Layout::top_down(Align::LEFT)),
            |ui| {
                // 流内行距全由规格间距组精确承担——egui 默认 item_spacing 8
                // 不入数（外层不受影响：隔离在子 Ui 内）；动作钮闭包内恢复
                // 正常节奏（多控件闭包不被压扁）
                let saved_spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let x0 = ui.cursor().left();
                let y0 = ui.cursor().top();
                let wrap_width = full_width - text_indent - right_inset;
                // 换向宽 galley（默认 wrap——官方 WrapWholeWords 语义）
                let title_wrap = title_text
                    .clone()
                    .map(|t| t.into_galley(ui, None, wrap_width, TextStyle::Body));
                let message_wrap = message_text.into_galley(ui, None, wrap_width, TextStyle::Body);

                // 纵排间距组（10-ui 纵排表直译）：panel padding top 14 →
                // Title 行（行上 margin 14，叠加顶位 28）→ Message（段距 4；
                // 无 Title 直落 padding 不消费段距）→ action（段距 12）→
                // padding bottom 18
                ui.add_space(INFOBAR_VERTICAL_PADDING_TOP);
                if let Some(g) = &title_wrap {
                    ui.add_space(INFOBAR_VERTICAL_TITLE_GAP);
                    let (row, _) =
                        ui.allocate_exact_size(vec2(wrap_width, g.size().y), Sense::hover());
                    let seg =
                        Rect::from_min_size(pos2(row.left() + text_indent, row.top()), g.size());
                    ui.interact(seg, title_id, Sense::hover()).widget_info(|| {
                        WidgetInfo::labeled(
                            BODY_ROLE,
                            true,
                            title_label.clone().unwrap_or_default(),
                        )
                    });
                    if ui.is_rect_visible(bar_top_rect(x0, y0, full_width)) {
                        ui.painter().galley(seg.min, g.clone(), p.text_primary);
                    }
                }
                if has_title {
                    ui.add_space(INFOBAR_VERTICAL_MESSAGE_GAP);
                }
                {
                    let (row, _) = ui.allocate_exact_size(
                        vec2(wrap_width, message_wrap.size().y),
                        Sense::hover(),
                    );
                    let seg = Rect::from_min_size(
                        pos2(row.left() + text_indent, row.top()),
                        message_wrap.size(),
                    );
                    ui.interact(seg, message_id, Sense::hover())
                        .widget_info(|| {
                            WidgetInfo::labeled(BODY_ROLE, true, message_label.clone())
                        });
                    if ui.is_rect_visible(bar_top_rect(x0, y0, full_width)) {
                        ui.painter().galley(seg.min, message_wrap, p.text_primary);
                    }
                }
                // action 行（段距 12）：横排 child 内缩文本列 + 恢复闭包内
                // 正常节奏；样式隔离在 child（不泄漏外层）
                if let Some(action) = action {
                    ui.add_space(INFOBAR_VERTICAL_ACTION_GAP);
                    ui.horizontal(|ui| {
                        ui.add_space(text_indent);
                        ui.spacing_mut().item_spacing = saved_spacing;
                        apply_action_style(ui, p.accent);
                        action(ui);
                    });
                }
                ui.add_space(INFOBAR_VERTICAL_MARGIN_BOTTOM);
            },
        );
        // 本体矩形 = 全宽 × 流实际范围（纵向恒超最小高；下限兜底）
        let flow_rect = flow.response.rect;
        let bar_rect = Rect::from_min_max(
            pos2(flow_rect.left(), flow_rect.top()),
            pos2(
                flow_rect.left() + full_width,
                (flow_rect.top() + INFOBAR_MIN_HEIGHT).max(flow_rect.bottom()),
            ),
        );

        // 本体 a11y（整节点；纵排下 hover 级、声明序在关闭钮前——hit_test
        // click 只在 senses_click 控件里解析，本体不拦关闭钮点击）
        ui.interact(bar_rect, id_base.with(BODY_ID_SALT), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(BODY_ROLE, true, INFOBAR_LABEL));

        // 底色 + 描边回填（先于内容插入序——内容画在底色之上）
        let painter = ui.painter();
        painter.set(
            bg_shape_idx,
            Shape::rect_filled(bar_rect, CornerRadius::same(CORNER_CONTROL), bg),
        );
        painter.set(
            border_shape_idx,
            Shape::rect_stroke(
                bar_rect,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            ),
        );
        // 图标（盘心 = 本体竖向中线——margin 上 16/下 16 对称）
        let icon_center = pos2(
            bar_rect.left()
                + INFOBAR_CONTENT_LEFT_PADDING.left as f32
                + INFOBAR_ICON_MARGIN.left as f32
                + INFOBAR_ICON_SIZE * 0.5,
            bar_rect.center().y,
        );
        painter.circle_filled(icon_center, INFOBAR_ICON_SIZE * 0.5, disc);
        let glyph: WidgetText = icons::icon_text(glyph_code, INFOBAR_ICON_SIZE).into();
        let glyph_galley = glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        painter.galley(
            pos2(
                icon_center.x - glyph_galley.size().x * 0.5,
                icon_center.y - glyph_galley.size().y * 0.5,
            ),
            glyph_galley,
            p.text_inverse,
        );

        // 关闭钮（同横排：右上角贴边、独立 click 节点、家族焦点环）
        let close_rect = close_rect_from_bar(bar_rect);
        let close = ui.interact(close_rect, close_id, Sense::click());
        close.widget_info(|| WidgetInfo::labeled(Role::Button, true, INFOBAR_CLOSE_BUTTON_LABEL));
        if ui.is_rect_visible(close_rect) {
            let pressed = close.is_pointer_button_down_on();
            if pressed {
                painter.rect_filled(close_rect, CornerRadius::same(CORNER_CONTROL), p.pressed_bg);
            } else if close.hovered() {
                painter.rect_filled(close_rect, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
            }
            let glyph: WidgetText =
                icons::icon_text(icons::icon::CLOSE, INFOBAR_CLOSE_GLYPH_SIZE).into();
            let glyph_galley = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            painter.galley(
                pos2(
                    close_rect.center().x - glyph_galley.size().x * 0.5,
                    close_rect.center().y - glyph_galley.size().y * 0.5,
                ),
                glyph_galley,
                if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                },
            );
            if close.has_focus() {
                crate::paint_focus_ring(ui, &close, close_rect, CORNER_CONTROL);
            }
        }
        if close.clicked() {
            *open = false;
        }
        close
    }
}

/// 纵排流首帧的本体上界矩形（is_rect_visible 预判用——完整矩形流后才可知，
/// 可见性以内容起点区域近似判定）
fn bar_top_rect(x0: f32, y0: f32, width: f32) -> Rect {
    Rect::from_min_size(pos2(x0, y0), vec2(width, INFOBAR_MIN_HEIGHT))
}

/// 动作钮槽样式（官方 HyperlinkButton 重刷形态：accent 前景、无框透明底）——
/// 只在动作槽子 Ui 上设置（落外层 ui 即样式泄漏，模块坑注）；同时覆盖
/// override_text_color（闭包自绘 label 走此槽）与三态 widget fg_stroke
/// （闭包 `ui.button` 文字走此槽）
fn apply_action_style(ui: &mut Ui, accent: Color32) {
    let v = &mut ui.style_mut().visuals;
    v.override_text_color = Some(accent);
    for state in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        state.fg_stroke = Stroke::new(state.fg_stroke.width, accent);
        state.weak_bg_fill = Color32::TRANSPARENT;
        state.bg_fill = Color32::TRANSPARENT;
        state.bg_stroke = Stroke::NONE;
    }
}
