//! 全库共享的非颜色规格常量（几何、间距、字阶、动效时长、焦点环宽）——
//! 颜色不在此处，住 [`crate::palette`] 的 `Palette`。
//!
//! 值真源：`docs/dev/foundations/tokens.md`「共享几何 / 动效常量」节。
//! 控件专有规格（开关 40×20、行高 34px 等）不进本模块，以具名常量住各控件
//! 代码旁。
//!
//! `pub(crate)` 内部纪律值，不构成公开 API 面。

// 零消费者期处置（overview 决策 6）：常量的消费者随组件重建渐进出现，
// 本期不接线 style.rs（非目标），裸 `pub(crate)` 必报 14 条 dead_code
// 警告；全部常量均有消费者后移除本 allow。
#![allow(dead_code)]

use egui::Vec2;

pub(crate) const CORNER_CONTROL: u8 = 4;
pub(crate) const CORNER_WINDOW: u8 = 8;
/// Fluent ButtonPadding 11,5,11,6 的 Vec2 收敛（非对称上下差 1px 取 5——
/// egui 对称通道容不下，坑注）。公开面（lib.rs 单条 re-export，FONT_SIZE_SUBTITLE
/// 先例）；per-widget 消费用子 Ui 作用域覆盖主题 `spacing.button_padding`
/// （egui Button 无 padding API——内距真源是主题样式）。全局 Style 槽位
/// (12,6) 不动（content_dialog 的 egui::Button 仍吃全局值）。
pub const BUTTON_PADDING: Vec2 = Vec2::new(11.0, 5.0);
pub(crate) const ITEM_SPACING_X: f32 = 8.0;
pub(crate) const ITEM_SPACING_Y: f32 = 8.0;
pub(crate) const INTERACT_HEIGHT: f32 = 28.0;
pub(crate) const FONT_SIZE_HEADING: f32 = 16.0;
/// 官方 Subtitle 档（ramp 九档序 20/28）——原 `FONT_SIZE_TITLE` 正名
/// （历史误译：20 实为官方 Subtitle 档，v2.xaml ContentDialog 标题直译）；
/// 消费者 content_dialog.rs / label_subtitle（公开 re-export 面，lib.rs）。
/// 破坏性变更申报落 README
pub const FONT_SIZE_SUBTITLE: f32 = 20.0;
/// 官方 Title 档（Typography ramp 九档：Caption 12 / Body 14 / Body Large
/// 18 / Subtitle 20 / Title 28 / Title Large 40 / Display 68）——正名重立
/// （原名 20 档历史误译，改名 `FONT_SIZE_SUBTITLE`）；消费者 label_title
/// （公开 re-export 面，lib.rs）
pub const FONT_SIZE_TITLE: f32 = 28.0;
/// 官方 Body Large 档（ramp 九档）；消费者 label_body_large（公开
/// re-export 面，lib.rs）
pub const FONT_SIZE_BODY_LARGE: f32 = 18.0;
/// 官方 Title Large 档（ramp 九档）；消费者 label_title_large（公开
/// re-export 面，lib.rs）
pub const FONT_SIZE_TITLE_LARGE: f32 = 40.0;
/// 官方 Display 档（ramp 九档顶）；消费者 label_display（公开
/// re-export 面，lib.rs）
pub const FONT_SIZE_DISPLAY: f32 = 68.0;
pub(crate) const FONT_SIZE_BODY: f32 = 14.0;
pub(crate) const FONT_SIZE_SMALL: f32 = 12.0;
pub(crate) const FONT_SIZE_MONO: f32 = 13.0;
pub(crate) const FOCUS_RING_WIDTH: f32 = 1.5;
pub(crate) const ANIM_FADE_SECS: f32 = 0.083;
pub(crate) const PRESS_OFFSET_Y: f32 = 1.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// 值源：docs/dev/foundations/tokens.md「共享几何 / 动效常量」
    /// （AGENTS.md §4.4 值前置）
    #[test]
    fn t_constants_match_foundations() {
        assert_eq!(CORNER_CONTROL, 4);
        assert_eq!(CORNER_WINDOW, 8);
        assert_eq!(BUTTON_PADDING, Vec2::new(11.0, 5.0));
        assert_eq!(ITEM_SPACING_X, 8.0);
        assert_eq!(ITEM_SPACING_Y, 8.0);
        assert_eq!(INTERACT_HEIGHT, 28.0);
        assert_eq!(FONT_SIZE_HEADING, 16.0);
        // 字阶九档（官方 ramp——Caption 12 / Body 14 / Body Large 18 /
        // Subtitle 20 / Title 28 / Title Large 40 / Display 68；Heading 16
        // 与 Mono 13 非 ramp 档——本库既有消费面）
        assert_eq!(FONT_SIZE_SMALL, 12.0);
        assert_eq!(FONT_SIZE_BODY, 14.0);
        assert_eq!(FONT_SIZE_BODY_LARGE, 18.0);
        assert_eq!(FONT_SIZE_SUBTITLE, 20.0);
        assert_eq!(FONT_SIZE_TITLE, 28.0);
        assert_eq!(FONT_SIZE_TITLE_LARGE, 40.0);
        assert_eq!(FONT_SIZE_DISPLAY, 68.0);
        assert_eq!(FONT_SIZE_MONO, 13.0);
        assert_eq!(FOCUS_RING_WIDTH, 1.5);
        assert_eq!(ANIM_FADE_SECS, 0.083);
        assert_eq!(PRESS_OFFSET_Y, 1.0);
    }
}
