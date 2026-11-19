//! Fluent InfoBadge 族：三形态徽标（圆点 / 数字 / 图标）+ 六方位骑缝贴附
//! （规格真源：badge-hyperlink-password change 10-info-badge.md，正典回写归
//! docs/dev/components/info-badge.md）。
//!
//! 官方对应面：WinUI 3 `InfoBadge`（三形态一枚件态机：Value≥0 → 数字态、
//! IconSource 非空 → 图标态、否则圆点态）。本库按显式形态拆 API（态机推断
//! 不在库内重现——IB-4）：三便利函数就地直画 + [`BadgeSpec`] 三变体载荷经
//! [`info_badge_at`] 骑缝贴附（qfw `InfoBadgePosition` 六值直译，IB-6）。
//!
//! 视觉：胶囊（圆角 = 高/2，宽<高拉正方形——官方 MeasureOverride 直译）；
//! 五档色 IB-2/IB-3/IB-4（Attention=`accent`、Informational=`informational`、
//! Success/Caution/Critical 复用现役 success/warning/danger；前景全档
//! `on_accent_fg`）。零 a11y 节点（官方无专用 peer + IsTabStop=False 纯
//! 展示——egui `Sense::hover` 不挂 focusable 即不建 AccessKit 节点；
//! label 参数留作扩展位）。
//!
//! 坑注（与组件页同源）：
//!
//! - **官方 Image「Icon」态无本库 API 面**：`IconInfoBadgeIconMargin` 4,4,4,4、
//!   Viewbox+ContentPresenter 载体、16×16 系是 ImageSource 态；[`info_badge_icon`]
//!   是 glyph 签名，只对位 FontIcon 态（五预设档图标走 FontIconSource Glyph
//!   同态——IB-8）
//! - **glyph 字号库定 12**（= [`BADGE_ICON_WIDTH`]）：官方模板 FontIcon 无
//!   独立 FontSize 资源落盘（调研存档未捕获），取图标宽当量；绘制盒 12×8，
//!   galley 居中于盒、裁剪在徽标框内（快照内置字体链替换形不破形——
//!   判位置不判字形）
//! - **贴附是同容器直画**（IB-1）：调用方拿目标 rect 后同帧调
//!   [`info_badge_at`]，同一 Ui painter 插入序即层序（画在目标之后即在上层）；
//!   跨容器/全局层贴附后置（egui 无 overlay 基建）
//! - **两位数自然宽**：官方无 clamp（MeasureOverride 只保证 ≥ 高），调用方
//!   窄容器自裁（IB-4）；`MAX_HEIGHT` 封高
//! - **value=-1 合法落圆点、`value < -1` debug_assert**（官方 out_of_bounds
//!   对齐；[`BadgeSpec::Value`] 同契约）

use egui::{Color32, CornerRadius, FontId, Margin, Rect, Response, Sense, Ui, Vec2, pos2, vec2};

use crate::palette::{Palette, palette};

// ---- 组件专有规格（值真源：10-info-badge.md 几何表；断言面 tests/info_badge.rs）----

/// 宽高下限 4（官方 `InfoBadgeMinHeight/MinWidth`）
pub const BADGE_MIN: f32 = 4.0;
/// 高上限 16（官方 `InfoBadgeMaxHeight`）
pub const BADGE_MAX_HEIGHT: f32 = 16.0;
/// 数字态字号 11（官方 `InfoBadgeValueFontSize`）
pub const BADGE_VALUE_FONT: f32 = 11.0;
/// 数字态文本区 margin 4,0,4,2（官方模板直译）
pub const BADGE_VALUE_MARGIN: Margin = Margin {
    left: 4,
    top: 0,
    right: 4,
    bottom: 2,
};
/// 图标态绘制区 margin 4,0,4,2（官方 `IconInfoBadgeFontIconMargin`——FontIcon
/// 态直译；官方 Image 态 4,4,4,4 无本库 API 面，坑注申报）
pub const BADGE_ICON_MARGIN: Margin = Margin {
    left: 4,
    top: 0,
    right: 4,
    bottom: 2,
};
/// 图标态预设档 Padding (0,4,0,2)——**只进** attention/informational 图标态
/// （官方预设档 Padding 覆写直译；success/caution/critical 无覆写）
pub const BADGE_ICON_PADDING: Margin = Margin {
    left: 0,
    top: 4,
    right: 0,
    bottom: 2,
};
/// 图标绘制宽 12（官方 `InfoBadgeIconWidth`，dark/light 同值）
pub const BADGE_ICON_WIDTH: f32 = 12.0;
/// 图标绘制高 8（官方 dark 8 / light 9 微差取 8——勘误注 5）
pub const BADGE_ICON_HEIGHT: f32 = 8.0;
/// 圆点边长 4（官方 DotInfoBadge setFixedSize(4,4) 直译）
pub const BADGE_DOT: f32 = 4.0;

/// 贴附 id salt（由宿主 Ui id 派生，禁全局常量 id——toggle/combo 先例）
const BADGE_AT_ID_SALT: &str = "fluent2_info_badge_at";

/// 徽标档位（官方五预设档直译；色档映射见模块文档与 10-info-badge.md 色表）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeLevel {
    /// 强调档（accent 底——官方 dark accentLight2 派生系回避，IB-2）
    Attention,
    /// 信息档（中性灰 `informational` 底，IB-3）
    Informational,
    /// 成功档（现役 `success` 底）
    Success,
    /// 警告档（现役 `warning` 底）
    Caution,
    /// 危急档（现役 `danger` 底）
    Critical,
}

impl BadgeLevel {
    /// 枚举全值（遍历辅助——库内首个 ALL 先例：集成测试作为外部 crate 需公开遍历通道；消费面 = tests/info_badge.rs 五档遍历，gallery 未消费——设计外扩展申报见 10-info-badge.md API 节）
    pub const ALL: [BadgeLevel; 5] = [
        BadgeLevel::Attention,
        BadgeLevel::Informational,
        BadgeLevel::Success,
        BadgeLevel::Caution,
        BadgeLevel::Critical,
    ];

    /// 档位底色（前景全档 `on_accent_fg`——官方 InfoBadgeForeground 直译）
    fn bg(self, p: &Palette) -> Color32 {
        match self {
            BadgeLevel::Attention => p.accent,
            BadgeLevel::Informational => p.informational,
            BadgeLevel::Success => p.success,
            BadgeLevel::Caution => p.warning,
            BadgeLevel::Critical => p.danger,
        }
    }

    /// 图标态是否吃预设档 Padding 覆写（attention/informational 两档——IB-8；
    /// 决定徽标整体 20×16 / 20×10 两档）
    fn icon_padded(self) -> bool {
        matches!(self, BadgeLevel::Attention | BadgeLevel::Informational)
    }
}

/// 贴附载荷——三形态打包进 [`info_badge_at`]（IB-7）；三便利函数是各变体
/// 的就地直画糖，共用同一绘制核心。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BadgeSpec {
    /// 圆点（4×4）
    Dot(BadgeLevel),
    /// 数字胶囊；`-1` 合法落圆点态、`< -1` debug_assert（官方契约）
    Value(i32, BadgeLevel),
    /// 图标徽标（glyph 签名对位官方 FontIcon 态）
    Icon(char, BadgeLevel),
}

/// 六方位骑缝贴附（qfw `InfoBadgePosition` 六值直译，去 NAVIGATION_ITEM——
/// 官方无贴附概念，qfw 是唯一 API 锚，Top/Bottom 边中点骑缝无锚不增，IB-6）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgePosition {
    /// 目标右上角（最常用——列表项/按钮角标位）
    TopRight,
    /// 目标右下角
    BottomRight,
    /// 右缘中点
    Right,
    /// 目标左上角
    TopLeft,
    /// 目标左下角
    BottomLeft,
    /// 左缘中点
    Left,
}

impl BadgePosition {
    /// 枚举全值（遍历辅助——消费面 = tests/info_badge.rs 六方位遍历，gallery 未消费；申报同 BadgeLevel::ALL）
    pub const ALL: [BadgePosition; 6] = [
        BadgePosition::TopRight,
        BadgePosition::BottomRight,
        BadgePosition::Right,
        BadgePosition::TopLeft,
        BadgePosition::BottomLeft,
        BadgePosition::Left,
    ];

    /// 骑缝锚点：目标角/边中点（qfw `position()` 直译）
    fn anchor(self, target: Rect) -> egui::Pos2 {
        match self {
            BadgePosition::TopRight => pos2(target.right(), target.top()),
            BadgePosition::BottomRight => pos2(target.right(), target.bottom()),
            BadgePosition::Right => pos2(target.right(), target.center().y),
            BadgePosition::TopLeft => pos2(target.left(), target.top()),
            BadgePosition::BottomLeft => pos2(target.left(), target.bottom()),
            BadgePosition::Left => pos2(target.left(), target.center().y),
        }
    }
}

/// 圆点徽标（4×4 纯圆）：列表项 / 状态指示位。
pub fn info_badge_dot(ui: &mut Ui, level: BadgeLevel) -> Response {
    draw_in_layout(ui, BadgeSpec::Dot(level))
}

/// 数字徽标（胶囊）：未读计数等。`value = -1` 合法（落圆点态，官方直译）；
/// `value < -1` debug_assert（官方 out_of_bounds 对齐）。两位数自然宽
/// （官方无 clamp——调用方窄容器自裁，坑注）。
pub fn info_badge_value(ui: &mut Ui, value: i32, level: BadgeLevel) -> Response {
    draw_in_layout(ui, BadgeSpec::Value(value, level))
}

/// 图标徽标（glyph 签名——官方 FontIcon 态对位）：预设档图标档直译配对见
/// `icons::ATTENTION` / `icons::INFORMATIONAL_ICON`，Success/Caution/Critical
/// 复用现役 CHECKMARK/WARNING/CLOSE（官方同码）。徽标整体两档：
/// attention/informational 20×16、success/caution/critical 20×10（IB-8）。
pub fn info_badge_icon(ui: &mut Ui, glyph: char, level: BadgeLevel) -> Response {
    draw_in_layout(ui, BadgeSpec::Icon(glyph, level))
}

/// 六方位骑缝贴附：徽标中心落在 `target_rect` 的角/边中点上（半嵌入目标）。
/// 同帧同 Ui 直画——画在目标之后即在上层（painter 插入序=层序，IB-1）；
/// 不推进布局光标（贴附位悬浮于目标，调用方布局自掌）。返回 Response 的
/// rect = 徽标框（骑缝 rect 数学的断言面）。
pub fn info_badge_at(
    ui: &mut Ui,
    target_rect: Rect,
    position: BadgePosition,
    badge: BadgeSpec,
) -> Response {
    let size = badge_size(ui, &badge);
    let rect = Rect::from_center_size(position.anchor(target_rect), size);
    // id 由宿主 Ui + 贴附落点派生：id 已烘焙 rect 四边坐标——不同 rect 必得
    // 不同 id；全同 rect 共 id 被 egui 显式豁免（check_for_id_clash 的
    // is_same_rect 分支放行，context.rs），无 id clash 风险（r1-M5 理由更正）
    let id = ui.scope_id().with(BADGE_AT_ID_SALT).with((
        rect.left() as i32,
        rect.top() as i32,
        rect.right() as i32,
        rect.bottom() as i32,
    ));
    let resp = ui.interact(rect, id, Sense::hover());
    paint_badge(ui, rect, &badge);
    resp
}

/// 就地直画核心（布局流占位；三便利函数共用）。
fn draw_in_layout(ui: &mut Ui, badge: BadgeSpec) -> Response {
    let size = badge_size(ui, &badge);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    paint_badge(ui, rect, &badge);
    resp
}

/// 徽标尺寸（几何表逐字：胶囊圆角=高/2 的形由 paint 承担；宽<高拉正方形）。
fn badge_size(ui: &Ui, badge: &BadgeSpec) -> Vec2 {
    match *badge {
        BadgeSpec::Dot(_) => Vec2::splat(BADGE_DOT),
        BadgeSpec::Value(value, _) => {
            // value<-1 契约（官方 out_of_bounds 对齐；-1 落圆点态）
            debug_assert!(value >= -1, "value {value} 越界（官方合法域 -1..）");
            if value < 0 {
                return Vec2::splat(BADGE_DOT);
            }
            let galley = ui.painter().layout_no_wrap(
                value.to_string(),
                FontId::proportional(BADGE_VALUE_FONT),
                Color32::WHITE,
            );
            let w =
                galley.size().x + BADGE_VALUE_MARGIN.left as f32 + BADGE_VALUE_MARGIN.right as f32;
            let h = (galley.size().y + BADGE_VALUE_MARGIN.bottom as f32)
                .clamp(BADGE_MIN, BADGE_MAX_HEIGHT);
            let w = w.max(BADGE_MIN);
            // 宽 < 高拉正方形（官方 MeasureOverride 直译——纯圆点保形）
            if w < h { Vec2::splat(h) } else { vec2(w, h) }
        }
        BadgeSpec::Icon(_, level) => {
            let padded = level.icon_padded();
            let pad_top = if padded {
                BADGE_ICON_PADDING.top as f32
            } else {
                0.0
            };
            let pad_bottom = if padded {
                BADGE_ICON_PADDING.bottom as f32
            } else {
                0.0
            };
            let w =
                BADGE_ICON_MARGIN.left as f32 + BADGE_ICON_WIDTH + BADGE_ICON_MARGIN.right as f32;
            let h = BADGE_ICON_MARGIN.top as f32
                + pad_top
                + BADGE_ICON_HEIGHT
                + pad_bottom
                + BADGE_ICON_MARGIN.bottom as f32;
            vec2(w.max(BADGE_MIN), h.max(BADGE_MIN))
        }
    }
}

/// 绘制核心：胶囊底（圆角 = 高/2）+ 载荷内容（数字/图标居中绘制盒）。
fn paint_badge(ui: &Ui, rect: Rect, badge: &BadgeSpec) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = palette(ui.ctx().theme());
    let painter = ui.painter().with_clip_rect(rect);
    let level = match *badge {
        BadgeSpec::Dot(level) | BadgeSpec::Value(_, level) | BadgeSpec::Icon(_, level) => level,
    };
    painter.rect_filled(rect, corner_half(rect.height()), level.bg(p));

    match *badge {
        // 圆点态：胶囊底即全部（4×4 圆角 2 = 正圆）
        BadgeSpec::Dot(_) => {}
        BadgeSpec::Value(-1, _) => {}
        BadgeSpec::Value(value, _) => {
            let galley = painter.layout_no_wrap(
                value.to_string(),
                FontId::proportional(BADGE_VALUE_FONT),
                p.on_accent_fg,
            );
            // 文本区 margin 4,0,4,2：x = 左 margin；y = 上 margin（下 margin
            // 计入高；封高钳制时由裁剪兜底）
            painter.galley(
                pos2(
                    rect.left() + BADGE_VALUE_MARGIN.left as f32,
                    rect.top() + BADGE_VALUE_MARGIN.top as f32,
                ),
                galley,
                p.on_accent_fg,
            );
        }
        BadgeSpec::Icon(glyph, level) => {
            // 绘制盒 12×8：x = 左 margin 起；y = 上 margin + Padding.top 起
            //（attention/informational 的 Padding 把盒压向垂直居中位——
            // 16 高徽标内 4..12，上下各留 4）
            let padded = level.icon_padded();
            let pad_top = if padded {
                BADGE_ICON_PADDING.top as f32
            } else {
                0.0
            };
            let box_left = rect.left() + BADGE_ICON_MARGIN.left as f32;
            let box_top = rect.top() + BADGE_ICON_MARGIN.top as f32 + pad_top;
            let box_rect = Rect::from_min_size(
                pos2(box_left, box_top),
                vec2(BADGE_ICON_WIDTH, BADGE_ICON_HEIGHT),
            );
            let galley = painter.layout_no_wrap(
                glyph.to_string(),
                FontId::proportional(BADGE_ICON_WIDTH),
                p.on_accent_fg,
            );
            painter.galley(
                box_rect.center() - galley.size() * 0.5,
                galley,
                p.on_accent_fg,
            );
        }
    }
}

/// 胶囊圆角 = 高/2（u8 收敛；徽标高 ≤ 16 不越 u8 域）。
fn corner_half(height: f32) -> CornerRadius {
    CornerRadius::same((height * 0.5) as u8)
}
