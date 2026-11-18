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

pub(crate) const CORNER_CONTROL: u8 = 4;
pub(crate) const CORNER_WINDOW: u8 = 8;
pub(crate) const BUTTON_PADDING_X: f32 = 12.0;
pub(crate) const BUTTON_PADDING_Y: f32 = 6.0;
pub(crate) const ITEM_SPACING_X: f32 = 8.0;
pub(crate) const ITEM_SPACING_Y: f32 = 8.0;
pub(crate) const INTERACT_HEIGHT: f32 = 28.0;
pub(crate) const FONT_SIZE_HEADING: f32 = 16.0;
/// 官方 ContentDialog 标题字阶（v2.xaml §238 直译）——字阶 ramp 新档；
/// 消费者 content_dialog.rs（公开 re-export 面，lib.rs）
pub const FONT_SIZE_TITLE: f32 = 20.0;
pub(crate) const FONT_SIZE_BODY: f32 = 14.0;
pub(crate) const FONT_SIZE_SMALL: f32 = 12.0;
pub(crate) const FONT_SIZE_MONO: f32 = 13.0;
pub(crate) const FOCUS_RING_WIDTH: f32 = 1.5;
pub(crate) const ANIM_FADE_SECS: f32 = 0.08;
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
        assert_eq!(BUTTON_PADDING_X, 12.0);
        assert_eq!(BUTTON_PADDING_Y, 6.0);
        assert_eq!(ITEM_SPACING_X, 8.0);
        assert_eq!(ITEM_SPACING_Y, 8.0);
        assert_eq!(INTERACT_HEIGHT, 28.0);
        assert_eq!(FONT_SIZE_HEADING, 16.0);
        assert_eq!(FONT_SIZE_TITLE, 20.0);
        assert_eq!(FONT_SIZE_BODY, 14.0);
        assert_eq!(FONT_SIZE_SMALL, 12.0);
        assert_eq!(FONT_SIZE_MONO, 13.0);
        assert_eq!(FOCUS_RING_WIDTH, 1.5);
        assert_eq!(ANIM_FADE_SECS, 0.08);
        assert_eq!(PRESS_OFFSET_Y, 1.0);
    }
}
