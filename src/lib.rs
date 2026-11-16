//! egui-fluent2：自用 Fluent 2（Windows 11 / WinUI 3）主题与控件子集，实现于 egui 0.37。
//!
//! 从 rust-switchhosts R3–R5 三轮实机打磨的手绘控件提炼而来；不追求覆盖 Fluent 2
//! 全集，只沉淀自己用得上的部分（`docs/SPEC.md` 是唯一规格依据，token 表即验收
//! 标准）。非 Windows 平台可编译运行，但字体安装（Segoe/MDL2）与图标码位是
//! Windows 语义——缺失时退化到兜底字体链，观感降级但可用。
//!
//! # 两条铁律（违反即 bug）
//!
//! 1. 手绘位取色一律**每帧** `palette(ctx.theme())`，禁止启动时缓存 `Theme`——
//!    `System` 偏好下 OS 深浅切换后，缓存的手绘色会与 egui Style 脱钩
//! 2. 字体安装**只用 `add_font`**（按名幂等追加），禁止 `set_fonts`（整体替换
//!    语义，会抹掉生态已装字体——包括图标字体）
//!
//! # 接入三连（setup 阶段完成，避免首帧闪烁）
//!
//! ```text
//! install_fonts(ctx, &FontFallback { regular: Some(INTER_REGULAR), bold: Some(INTER_SEMIBOLD) });
//! install_styles(ctx);                               // 深浅各装一份完整 Style
//! apply_preference(ctx, ThemePreference::Dark);      // 按偏好生效
//! ```
//!
//! 之后每帧手绘位：`let p = palette(ctx.theme());`；主题切换用
//! `apply_preference(ctx, pref)`（egui 在 `System` 偏好下自动跟随 OS 深浅）。

pub mod fonts;
pub mod icons;
pub mod palette;
pub mod style;
pub mod widgets;

pub use fonts::{BOLD_FAMILY, FontFallback, install_fonts};
pub use icons::{icon, icon_label, icon_text};
pub use palette::{DARK, LIGHT, Palette, mix_colors, palette};
pub use style::{apply_preference, install_styles};
pub use widgets::{
    badge, caption_button_at, card_frame, filled_button, fixed_list_row, flat_text_button,
    icon_button, paint_focus_ring, rtl_row, seg_control, show_modal, toggle_switch,
};
