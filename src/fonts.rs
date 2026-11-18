//! 字体安装（docs/dev/foundations/fonts.md）：系统 Segoe UI（正文/标题）+ Segoe MDL2 Assets（图标）
//! 运行时加载，打包字体仅作缺失兜底（兜底字节由调用方传入，库不内嵌资产）。
//!
//! # 字体栈安装顺序（钉死，实测教训随迁，勿改）
//!
//! 1. 正文 `segoeui.ttf` → Proportional **Highest**
//! 2. 标题 `segoeuib.ttf` → 命名族 [`BOLD_FAMILY`] Highest（`style::build_style`
//!    的 Heading 绑定此族）；缺失回落 [`FontFallback::bold`]，族名不变
//! 3. 图标 `segmdl2.ttf` → Proportional **Lowest**（链尾）——兜底字体（如 Inter）
//!    与 egui 内置兜底字体在 E700–E8FF 区间均 0 字形（本机 cmap 实测），MDL2 仍是
//!    图标码位第一命中；Inter 含 E145（Material 码位）但不在该区间，放链尾不会抢先
//!
//! **只用 `add_font`**（crate 级铁律 2）：按名幂等追加；`set_fonts` 是整体替换
//! 语义，会抹掉生态已装字体（包括图标字体）。中文继续走 eframe `system_fonts`
//! 的系统兜底（默认开启）。图标字体缺失 → 图标位显示 tofu，调用方按钮位应提供
//! 文字降级路径。

use egui::{Context, FontData, FontFamily, FontInsert, FontPriority, InsertFontFamily};
use log::{info, warn};
use std::sync::OnceLock;

/// Heading 命名字体族名；`style::build_style` 的 `TextStyle::Heading` 绑定此族。
/// segoeuib.ttf 缺失时回落 [`FontFallback::bold`]，族名不变
pub const BOLD_FAMILY: &str = "ui-bold";

/// 兜底字体（调用方打包，通常为 Inter Regular/SemiBold 的 `include_bytes!`）。
/// 系统 Segoe 缺失时使用；两项均 `None` 且系统字体缺失 → 落回 egui 内置字体链
/// （观感退化但可用）。`Copy`，可在 `const`/`static` 上下文构造
#[derive(Clone, Copy, Default)]
pub struct FontFallback {
    pub regular: Option<&'static [u8]>,
    pub bold: Option<&'static [u8]>,
}

/// 读系统字体（Windows 路径 `C:\Windows\Fonts`；非 Windows 平台读取失败，
/// 自然走兜底字节路径）
fn read_system_font(name: &str) -> Option<Vec<u8>> {
    let path = std::path::PathBuf::from(r"C:\Windows\Fonts").join(name);
    match std::fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(e) => {
            warn!("系统字体 {name} 读取失败（{e}）：回落打包兜底字体");
            None
        }
    }
}

/// 字体安装（幂等：进程内只装一次，重复调用安全忽略）。setup 阶段调用一次。
///
/// 正文/标题缺失时的回落取 [`FontFallback`]（regular/bold 任一缺失即整体回落，
/// 避免 Segoe 正文 + Inter 标题的混搭观感）；图标字体独立判断，缺失只降级图标位。
pub fn install_fonts(ctx: &Context, fallback: &FontFallback) {
    static DONE: OnceLock<()> = OnceLock::new();
    if DONE.set(()).is_err() {
        return;
    }
    let (body, bold) = match (
        read_system_font("segoeui.ttf"),
        read_system_font("segoeuib.ttf"),
    ) {
        (Some(b), Some(bold)) => (b, bold),
        (b, bold) => {
            warn!(
                "Segoe UI 系统字体不全（body={} bold={}），回落打包兜底字体",
                b.is_some(),
                bold.is_some()
            );
            match (fallback.regular, fallback.bold) {
                (Some(r), Some(bl)) => (r.to_vec(), bl.to_vec()),
                _ => {
                    warn!("FontFallback 不完整：正文/标题落回 egui 内置字体链");
                    let icons = install_icons(ctx);
                    info!("字体安装完成（正文/标题未装）{icons}");
                    return;
                }
            }
        }
    };
    ctx.add_font(FontInsert::new(
        "ui-body",
        FontData::from_owned(body),
        vec![InsertFontFamily {
            family: FontFamily::Proportional,
            priority: FontPriority::Highest,
        }],
    ));
    ctx.add_font(FontInsert::new(
        BOLD_FAMILY,
        FontData::from_owned(bold),
        vec![InsertFontFamily {
            family: FontFamily::Name(BOLD_FAMILY.into()),
            priority: FontPriority::Highest,
        }],
    ));
    let icons = install_icons(ctx);
    info!("字体安装完成：Segoe UI（正文/{BOLD_FAMILY}）{icons}");
}

/// 图标字体安装：segmdl2.ttf → Proportional **Lowest**（链尾，见模块文档）。
/// 返回安装结果描述（成功/缺失），缺失时图标位退化 tofu（调用方按钮位应提供
/// 文字降级路径）
fn install_icons(ctx: &Context) -> &'static str {
    match read_system_font("segmdl2.ttf") {
        Some(icons) => {
            ctx.add_font(FontInsert::new(
                "mdl2-icons",
                FontData::from_owned(icons),
                vec![InsertFontFamily {
                    family: FontFamily::Proportional,
                    priority: FontPriority::Lowest,
                }],
            ));
            "+ MDL2 图标（Proportional 链尾）"
        }
        None => {
            warn!("segmdl2.ttf 缺失：图标将显示为 tofu，按钮位建议文字降级");
            "，图标字体缺失"
        }
    }
}
