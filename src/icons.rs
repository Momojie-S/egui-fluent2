//! Segoe MDL2 Assets 图标码位常量与图标文本构造（docs/dev/foundations/fonts.md）。
//!
//! 码位依据 Microsoft Learn 图标码位表（官方参考-4，docs/dev/README：MDL2 专页已下架，现指
//! Segoe Fluent Icons 字形表，E700–E9FF 码位兼容，现库含 E921–E923/E946 等
//! E9xx 条目）+ 本机 cmap 实测（2026-11-15 复核纠错：E971 是 ChevronUpMed
//! 上箭头，月亮 = E708 QuietHours）；仅保留有消费位的条目。
//!
//! **声明段外条目**（迭代㉕，fonts.md 口径注）：`ATTENTION`(EA38) /
//! `INFORMATIONAL_ICON`(F13F) / `REVEAL`(E052) 超 E700–E9FF 段——均官方表
//! 实条目，本机 segmdl2.ttf cmap 三码位实测在案（2026-11-20）。
//! 迭代㊴增 `PIPS_CHEVRON_UP`(EDDB) / `PIPS_CHEVRON_DOWN`(EDDC) 两枚
//! 表外条目——官方 WinUI PipsPager 模板 Glyph 直译、learn 表未载（segmdl2
//! cmap + 轮廓几何实测在案），同口径注。
//! 迭代㊵增 `SCROLL_ARROW_UP`(EDDB) / `SCROLL_ARROW_DOWN`(EDDC)（与
//! PIPS_CHEVRON 两枚同码位双名——官方 ScrollBar 模板同源码位，消费位
//! 命名消歧）+ `SCROLL_ARROW_LEFT`(EDD9) / `SCROLL_ARROW_RIGHT`(EDDA)
//! 两枚新表外条目——官方 ScrollBar 模板 Glyph 直译、learn 表未载
//! （segmdl2 cmap + 轮廓几何实测锚定通道，EDDB/EDDC 先例），同口径注。
//! 迭代㊶增 `SCROLL_UP_DOWN`(EC8F)——官方 NumberBox 模板 Glyph 直译、learn
//! 表实条目（ScrollUpDown），码位超 E700–E9FF 声明段，segmdl2 cmap + 轮廓
//! 几何实测在案，同口径注。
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
    /// 下拉 chevron（ComboBox 关闭态箭头）
    pub const CHEVRON_DOWN: char = '\u{E70D}';
    /// 上 chevron（消费位：设置卡展开器展开态 chevron；官方
    /// ExpanderChevronUpGlyph 直译——勿与相邻码位 E70F（EDIT，本库现役）
    /// 混引，r1-M3）
    pub const CHEVRON_UP: char = '\u{E70E}';
    /// 下 chevron 小箭头（消费位：DropDownButton 下拉箭头；官方
    /// ChevronDownSmall E96E 直译——勿与 E70D（CHEVRON_DOWN，ComboBox 箭头
    /// 另一字形）混用；SplitButton 同码位（双迭代共用常量））
    pub const CHEVRON_DOWN_SMALL: char = '\u{E96E}';
    /// 关闭 ✕（弹窗）
    pub const CLOSE: char = '\u{E711}';
    /// 清除 ✕（文本框内清除按钮，Segoe Fluent Icons 名 Clear）
    pub const CLEAR: char = '\u{E894}';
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
    /// 信息 ⓘ（消费位：rust-switchhosts 首启导入 InfoBar info 档）
    pub const INFO: char = '\u{E946}';
    /// 警告 ⚠（消费位：rust-switchhosts 首启导入 InfoBar warning 档）
    pub const WARNING: char = '\u{E7BA}';
    /// CheckMark 对勾（消费位：rust-switchhosts 验证解析按钮/结果面板）
    pub const CHECKMARK: char = '\u{E73E}';
    /// Error ✗（消费位：InfoBar error 档；E784 是 GripperBarVertical 勿误引）
    pub const ERROR: char = '\u{E783}';
    /// 右中 chevron ›（消费位：SettingCard 可点击态右缘箭头；E76C 是
    /// ChevronRight 小箭头、E970 是 ChevronRightSmall——勿按记忆 E76C 误引）
    pub const CHEVRON_RIGHT_MED: char = '\u{E974}';
    /// 导航汉堡钮（消费位：NavigationView 汉堡钮；官方
    /// GlobalNavigationButton fallback 字形直译）
    pub const NAV_MENU: char = '\u{E700}';
    /// 剪切（消费位：EditMenu 编辑动作预设；官方 StandardUICommand Cut
    /// 预设 Symbol 直译）
    pub const CUT: char = '\u{E8C6}';
    /// 复制（消费位：EditMenu 编辑动作预设；官方 StandardUICommand Copy）
    pub const COPY: char = '\u{E8C8}';
    /// 粘贴（消费位：EditMenu 编辑动作预设；官方 StandardUICommand Paste）
    pub const PASTE: char = '\u{E77F}';
    /// 撤销（消费位：EditMenu 编辑动作预设；官方 StandardUICommand Undo）
    pub const UNDO: char = '\u{E7A7}';
    /// 重做（消费位：EditMenu 编辑动作预设；官方 StandardUICommand Redo。
    /// SelectAll 预设 E8B3 **禁加**——官方 TextCommandBarFlyout 特例显式抹
    /// 图标（IconSource(nullptr)），无消费位）
    pub const REDO: char = '\u{E7A6}';
    /// More 三点省略号（消费位：CommandBar MoreButton 字形；官方
    /// CommandBar 模板 res §839 `Glyph="&#xE712;"` 直译——Segoe Fluent
    /// Icons 字形表 More 条目锚，迭代㉚）
    pub const MORE: char = '\u{E712}';
    /// Attention 感叹号圆标（消费位：InfoBadge attention 图标档预设字形；
    /// 官方 AttentionIconInfoBadgeStyle 直译。码位超 E700–E9FF 声明段——
    /// segmdl2 cmap 实测在案，fonts.md 口径注）
    pub const ATTENTION: char = '\u{EA38}';
    /// Informational 信息 i 圆标（消费位：InfoBadge informational 图标档
    /// 预设字形；官方 InformationalIconInfoBadgeStyle 直译。码位超 E700–E9FF
    /// 声明段——segmdl2 cmap 实测在案，fonts.md 口径注）
    pub const INFORMATIONAL_ICON: char = '\u{F13F}';
    /// 显示密码 RedEye（消费位：password_edit 显隐钮字形；官方 PasswordBox
    /// RevealButton `Text="&#xE052;"` 直译。码位在 E700 段**之前**——
    /// segmdl2 cmap 实测在案，fonts.md 口径注）
    pub const REVEAL: char = '\u{E052}';
    /// PipsPager 上小 chevron（消费位：竖直布局 Previous 导航钮；官方
    /// PipsPager 模板 Glyph EDDB 直译——MDL2 ChevronUpSmall 8px 优选族，
    /// learn 表未载、segmdl2 cmap + 轮廓几何实测在案（尖顶朝上）；与
    /// E96D legacy Small 族同名代际不同形，advance 2048 满宽专为 8px
    /// 小字号设计。码位超 E700–E9FF 声明段——fonts.md 口径注）
    pub const PIPS_CHEVRON_UP: char = '\u{EDDB}';
    /// PipsPager 下小 chevron（消费位：竖直布局 Next 导航钮；官方模板
    /// EDDC 直译——ChevronDownSmall 8px 优选族，几何实测尖顶朝下；
    /// 口径同 PIPS_CHEVRON_UP）
    pub const PIPS_CHEVRON_DOWN: char = '\u{EDDC}';
    /// PipsPager 左小 chevron（消费位：水平布局 Previous 导航钮——官方
    /// RotateTransform −90° 换向的码位映射对位，视觉终点 = 朝左小
    /// chevron；MDL2 ChevronLeftSmall E96F，learn 表载段位）
    pub const PIPS_CHEVRON_LEFT: char = '\u{E96F}';
    /// PipsPager 右小 chevron（消费位：水平布局 Next 导航钮；MDL2
    /// ChevronRightSmall E970——勿与 E974（CHEVRON_RIGHT_MED 中箭头）
    /// 误引，icons.rs 现役注释已区分）
    pub const PIPS_CHEVRON_RIGHT: char = '\u{E970}';
    /// 滚动条上箭头（消费位：纵向条 Decrease 端钮；官方 ScrollBar 模板
    /// VerticalDecrementTemplate Glyph EDDB 直译——与 `PIPS_CHEVRON_UP`
    /// 同码位双名（官方两控件模板同源码位，消费位命名消歧——TT-8 纪律
    /// icons 面），迭代㊵）
    pub const SCROLL_ARROW_UP: char = '\u{EDDB}';
    /// 滚动条下箭头（消费位：纵向条 Increase 端钮；VerticalIncrementTemplate
    /// EDDC 直译——与 `PIPS_CHEVRON_DOWN` 同码位双名，口径同上）
    pub const SCROLL_ARROW_DOWN: char = '\u{EDDC}';
    /// 滚动条左箭头（消费位：横向条 Decrease 端钮；HorizontalDecrementTemplate
    /// EDD9 直译——MDL2 8px 小 chevron 族对称位，learn 表未载（E700–E9FF
    /// 声明段外同 EDDB/EDDC），segmdl2 cmap + 轮廓几何实测锚定通道
    /// （EDDB/EDDC 先例；字体轮廓实测尖朝左）；出处
    /// `ScrollBar_themeresources.xaml` L301，TabView 左滚动钮同码位
    /// （`TabView.xaml` L159）；fonts.md 口径注随 icons.rs 模块 doc）
    pub const SCROLL_ARROW_LEFT: char = '\u{EDD9}';
    /// 滚动条右箭头（消费位：横向条 Increase 端钮；HorizontalIncrementTemplate
    /// EDDA 直译——族对称位 EDD9 对偶，实测通道同上；字体轮廓实测尖朝右；
    /// 出处 `ScrollBar_themeresources.xaml` L258，TabView 右滚动钮同码位
    /// （`TabView.xaml` L165））
    pub const SCROLL_ARROW_RIGHT: char = '\u{EDDA}';
    /// 上下双箭头（消费位：NumberBox Compact 档框右缘弹层指示符；官方 NumberBox
    /// 模板 PopupIndicator Glyph EC8F 直译，Segoe Fluent Icons 名 ScrollUpDown
    /// ——learn 字形表实条目；码位超 E700–E9FF 声明段，segmdl2 cmap + 轮廓
    /// 几何实测在案（上 ^ 下 v 两枚 chevron 竖排合一），fonts.md 口径注）
    pub const SCROLL_UP_DOWN: char = '\u{EC8F}';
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
    RichText::new(s).size(size).family(FontFamily::Proportional)
}
