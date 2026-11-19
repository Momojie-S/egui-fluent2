//! Fluent 字阶九档薄函数族（Typography ramp；规格：
//! docs/dev/components/typography.md）。
//!
//! 官方「Typography in Windows」Type ramp 九档全对齐（TR-1）：Caption 12 /
//! Body 14 / Body Strong / Body Large 18 / Body Large Strong / Subtitle 20 /
//! Title 28 / Title Large 40 / Display 68。薄函数族（TR-3）——egui Label +
//! 字号经 `WidgetText::size` 直设（全变体保样式——调用方 RichText 挂的
//! color 等变体**透传**），非新控件非枚举；Semibold(600) 档 → `ui-bold`
//! 命名族（TR-4——style.md「SemiBold→Bold 槽映射」先例直引）；色不预设
//! （默认 text_primary 随 egui Label；调用方 RichText::color 自定——字阶
//! 封装只管字号+字重）。
//!
//! 坑注（正典全文见 typography.md）：行高 ramp（12/16、14/20、28/36…）
//! 不进常量面——egui 无 per-widget 行高直控；官方 ramp 无 16 档
//! （`FONT_SIZE_HEADING` 16 是本库既有消费面、非 ramp 档）；Heading role
//! v1 不挂（零噪声）——扩展位留档；bold 档对 LayoutJob/Galley 入参不
//! 注入 ui-bold 族（样式内嵌于 section/galley，family 无注入通道——该类
//! 入参的字体族/字号调用方自管，字号经 WidgetText::size 的 LayoutJob
//! section 通道仍透传）。

use std::sync::Arc;

use egui::{FontFamily, Label, Response, RichText, Ui, WidgetText};

use crate::fonts::BOLD_FAMILY;
use crate::spec::{
    FONT_SIZE_BODY, FONT_SIZE_BODY_LARGE, FONT_SIZE_DISPLAY, FONT_SIZE_SMALL, FONT_SIZE_SUBTITLE,
    FONT_SIZE_TITLE, FONT_SIZE_TITLE_LARGE,
};

/// 九档共用壳：字号经 `WidgetText::size` 直设（全变体保样式——RichText
/// 变体原地加字号，调用方 color 等**透传**；Text 变体转 RichText；LayoutJob
/// 逐 section 改 font_id.size；Galley 已布局 no-op）；`bold` 档切 `ui-bold`
/// 命名族（Semibold→Bold 槽映射）；色不预设（PLACEHOLDER 随 egui Label
/// 默认视觉色 = text_primary，调用方 RichText::color 自定生效）。
fn label_at_size(ui: &mut Ui, text: impl Into<WidgetText>, size: f32, bold: bool) -> Response {
    let mut text = text.into().size(size);
    if bold {
        text = with_bold_family(text);
    }
    ui.add(Label::new(text))
}

/// bold 档 `ui-bold` 命名族注入（WidgetText 无现成 family 方法——match
/// 变体）：RichText 变体原地改 family **保 color 等样式**；Text 变体转
/// RichText 加 family；LayoutJob/Galley 样式内嵌（section 自带 font_id/
/// color、galley 已布局）——bold 档 family 不透传，调用方自管（模块注
/// 坑注申报）。
fn with_bold_family(text: WidgetText) -> WidgetText {
    let bold = FontFamily::Name(BOLD_FAMILY.into());
    match text {
        WidgetText::Text(s) => WidgetText::from(RichText::new(s).family(bold)),
        WidgetText::RichText(rt) => {
            WidgetText::RichText(Arc::new(Arc::unwrap_or_clone(rt).family(bold)))
        }
        other => other,
    }
}

/// Caption 档：12px Regular（最小文字——注解、时间戳、accelerator）。
pub fn label_caption(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_SMALL, false)
}

/// Body 档：14px Regular（正文默认档）。
pub fn label_body(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_BODY, false)
}

/// Body Strong 档：14px Semibold（正文中强调——ui-bold 映射）。
pub fn label_body_strong(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_BODY, true)
}

/// Body Large 档：18px Regular（大正文——对话开场、说明段）。
pub fn label_body_large(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_BODY_LARGE, false)
}

/// Body Large Strong 档：18px Semibold（大正文强调——ui-bold 映射）。
pub fn label_body_large_strong(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_BODY_LARGE, true)
}

/// Subtitle 档：20px Semibold（次级标题——卡片/区块标题；ui-bold 映射）。
pub fn label_subtitle(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_SUBTITLE, true)
}

/// Title 档：28px Semibold（页面标题；ui-bold 映射）。
pub fn label_title(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_TITLE, true)
}

/// Title Large 档：40px Semibold（大页面标题；ui-bold 映射）。
pub fn label_title_large(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_TITLE_LARGE, true)
}

/// Display 档：68px Semibold（最大展示文字——数字统计、大屏标题；
/// ui-bold 映射）。
pub fn label_display(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    label_at_size(ui, text, FONT_SIZE_DISPLAY, true)
}
