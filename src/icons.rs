//! Segoe MDL2 Assets 图标码位常量与图标文本构造（SPEC §5）。
//!
//! 码位依据 Microsoft Learn MDL2 字形表 + 本机 cmap 实测（2026-11-15 复核纠错：
//! E971 是 ChevronUpMed 上箭头，月亮 = E708 QuietHours）；仅保留有消费位的条目。
//!
//! 渲染走 Proportional 族（字体链尾命中 segmdl2.ttf，见 [`crate::fonts`]）；
//! 图标字符**不得**放进 [`crate::fonts::BOLD_FAMILY`] 等命名字体族文本——命名族
//! 不含 MDL2，图标字符会走系统字体 discover 路径重演污染（实测踩坑）。

use egui::{FontFamily, RichText};

/// 图标常量（`char`）。渲染规则见模块文档。
pub mod icon {
    /// 设置齿轮
    pub const SETTINGS: char = '\u{E713}';
    /// 新增 +
    pub const ADD: char = '\u{E710}';
    /// 删除
    pub const DELETE: char = '\u{E74D}';
    /// 刷新
    pub const REFRESH: char = '\u{E72C}';
    /// 搜索放大镜
    pub const SEARCH: char = '\u{E721}';
    /// 下载/导出
    pub const DOWNLOAD: char = '\u{E896}';
    /// 导入
    pub const IMPORT: char = '\u{E8B5}';
    /// globe（网络/远程）
    pub const GLOBE: char = '\u{E774}';
    /// 页（文档/本地文件）
    pub const PAGE: char = '\u{E7C3}';
    /// 显示器（屏幕/系统）
    pub const MONITOR: char = '\u{E7F4}';
    /// 编辑铅笔
    pub const EDIT: char = '\u{E70F}';
    /// 关闭 ✕（弹窗）
    pub const CLOSE: char = '\u{E711}';
    /// 亮度 ☀（主题快切，深色时显示 = 切换目标）
    pub const BRIGHTNESS: char = '\u{E706}';
    /// 月亮 🌙（主题快切，浅色时显示 = 切换目标）
    pub const MOON: char = '\u{E708}';
    /// Win11 标题栏最小化
    pub const CAPTION_MIN: char = '\u{E921}';
    /// Win11 标题栏最大化
    pub const CAPTION_MAX: char = '\u{E922}';
    /// Win11 标题栏还原
    pub const CAPTION_RESTORE: char = '\u{E923}';
    /// Win11 标题栏关闭
    pub const CAPTION_CLOSE: char = '\u{E8BB}';
}

/// MDL2 图标 → RichText（Proportional 族；图标一律经此构造，禁止放进命名字体族）
pub fn icon_text(code: char, size: f32) -> RichText {
    RichText::new(code.to_string())
        .size(size)
        .family(FontFamily::Proportional)
}

/// 图标+文字混排（Proportional 族：PUA 码位经字体链命中 MDL2，拉丁走 Segoe/兜底；
/// 图标**不得**放进 ui-bold 等命名字体族，见模块文档）；`text` 为空时退化为纯图标
pub fn icon_label(glyph: char, text: &str, size: f32) -> RichText {
    let s = if text.is_empty() {
        glyph.to_string()
    } else {
        format!("{glyph} {text}")
    };
    RichText::new(s)
        .size(size)
        .family(FontFamily::Proportional)
}
