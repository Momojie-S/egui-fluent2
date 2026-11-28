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
/// 先例）；家族钮消费 = 自拼帧 inner_margin 直填（迭代㉛——原「子 Ui 作用域
/// 覆盖主题值」通道随 egui::Button 载体退役，家族不吃全局 Style 槽位）。
/// 全局 Style 槽位 (12,6) 不动（content_dialog 的 egui::Button 仍吃全局值）。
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

// ---- 滚动样式基建（scroll_viewer——17 枚全 pub 公开档，lib.rs 单条
//      re-export；官方出处逐枚见各 doc 注——mux 模板资源键为主，混含
//      容器侧资源与代码常量、learn 布局建议）----

/// 滚动条总宽 12（官方 `ScrollBarSize`——= 展开 thumb 宽 = 箭头钮边长）
pub const SCROLL_BAR_SIZE: f32 = 12.0;
/// 收起态 thumb 宽 8（官方 `ScrollBarVerticalThumbMinWidth`）
pub const SCROLL_BAR_THIN_WIDTH: f32 = 8.0;
/// 收起态 thumb 偏移 2（官方 `ScrollBarThumbOffset`——条带内左隙 2 右隙 2）
pub const SCROLL_BAR_THUMB_OFFSET: f32 = 2.0;
/// thumb 最小长 30（官方 `ScrollBarVerticalThumbMinHeight`）
pub const SCROLL_BAR_THUMB_MIN_LENGTH: f32 = 30.0;
/// thumb/root 圆角 3（官方 `ScrollBarCornerRadius`；轨道 6 = ×2 官方
/// converter 口径内联，不另立常量）
pub const SCROLL_BAR_CORNER_RADIUS: u8 = 3;
/// 条与视口边距 1（官方 `ScrollViewScrollBarsMargin` Padding 1）
pub const SCROLL_BAR_MARGIN: f32 = 1.0;
/// 覆盖命中带 16（learn「overlaid as 16px」布局建议直译——视觉 12 +
/// 边距 1 + 命中余量 3；唯一非模板几何值）
pub const SCROLL_BAR_HIT_BAND: f32 = 16.0;
/// 箭头钮边长 12（官方 `ScrollBarSize` 同值——模板按钮 Width/MinHeight）
pub const SCROLL_ARROW_SIZE: f32 = 12.0;
/// 箭头字形字号 8（官方 `ScrollBarButtonArrowIconFontSize`）
pub const SCROLL_ARROW_GLYPH_SIZE: f32 = 8.0;
/// 箭头按压缩放 0.875（官方 `ScrollBarButtonArrowScalePressed`——瞬切）
pub const SCROLL_ARROW_PRESSED_SCALE: f32 = 0.875;
/// 箭头字形钮内偏移 4（官方 `ScrollBarVerticalDecreaseMargin` 四键族
/// ——各键单方向 4，字形朝 thumb 侧偏移非几何居中）
pub const SCROLL_ARROW_GLYPH_MARGIN: f32 = 4.0;
/// 展开起始延迟 0.40s（官方 `ScrollBarExpandBeginTime`）
pub const SCROLL_EXPAND_DELAY_SECS: f32 = 0.40;
/// 收回起始延迟 0.50s（官方 `ScrollBarContractBeginTime`）
pub const SCROLL_CONTRACT_DELAY_SECS: f32 = 0.50;
/// 停止滚动全隐延迟 2.0s（官方出处在容器侧——ScrollView 倒计时
/// `s_noIndicatorCountdown` 与过渡关键帧 `ScrollViewScrollBarsSeparatorContractDelay`
/// 同为 2s；ScrollBar 资源键 `ScrollBarContractDelay` 同值但仅声明、模板零引用）
pub const SCROLL_HIDE_DELAY_SECS: f32 = 2.0;
/// thumb 宽度展开/收起时长 0.167s（官方 `ScrollBarExpandDuration` /
/// `ScrollBarContractDuration` 双键同值收敛单常量——官方分叉时拆双）
pub const SCROLL_WIDTH_ANIM_SECS: f32 = 0.167;
/// 箭头/轨道按住重复间隔 0.05s（官方 RepeatButton `Interval="50"`——
/// f64 承载 `Duration::from_secs_f64`，SPIN_REPEAT 先例）
pub const SCROLL_REPEAT_SECS: f64 = 0.05;
/// 步进档比 8.0（官方 `s_defaultViewportToSmallChangeRatio`——
/// SmallChange = max(1, viewport/8)）
pub const SCROLL_SMALL_CHANGE_DIVISOR: f32 = 8.0;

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
        // 滚动样式常量 17 枚（官方出处逐枚见 doc 注——值源 change 20-api §4）
        assert_eq!(SCROLL_BAR_SIZE, 12.0);
        assert_eq!(SCROLL_BAR_THIN_WIDTH, 8.0);
        assert_eq!(SCROLL_BAR_THUMB_OFFSET, 2.0);
        assert_eq!(SCROLL_BAR_THUMB_MIN_LENGTH, 30.0);
        assert_eq!(SCROLL_BAR_CORNER_RADIUS, 3);
        assert_eq!(SCROLL_BAR_MARGIN, 1.0);
        assert_eq!(SCROLL_BAR_HIT_BAND, 16.0);
        assert_eq!(SCROLL_ARROW_SIZE, 12.0);
        assert_eq!(SCROLL_ARROW_GLYPH_SIZE, 8.0);
        assert_eq!(SCROLL_ARROW_PRESSED_SCALE, 0.875);
        assert_eq!(SCROLL_ARROW_GLYPH_MARGIN, 4.0);
        assert_eq!(SCROLL_EXPAND_DELAY_SECS, 0.40);
        assert_eq!(SCROLL_CONTRACT_DELAY_SECS, 0.50);
        assert_eq!(SCROLL_HIDE_DELAY_SECS, 2.0);
        assert_eq!(SCROLL_WIDTH_ANIM_SECS, 0.167);
        assert_eq!(SCROLL_REPEAT_SECS, 0.05);
        assert_eq!(SCROLL_SMALL_CHANGE_DIVISOR, 8.0);
    }
}
