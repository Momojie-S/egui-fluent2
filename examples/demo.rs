//! 控件演示窗（库的实机验收台）。控件随迭代逐个恢复，规格见 docs/dev/components/。
//!
//! 运行：`cargo run --example demo`

use egui::{ThemePreference, ViewportBuilder};
use egui_fluent2::*;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("egui-fluent2 demo")
            .with_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "egui-fluent2 demo",
        options,
        Box::new(|cc| {
            // demo 不打包字体：Segoe/MDL2 缺失时落回 egui 内置链（观感退化即可）
            install_fonts(&cc.egui_ctx, &FontFallback::default());
            install_styles(&cc.egui_ctx);
            apply_preference(&cc.egui_ctx, ThemePreference::Dark);
            Ok(Box::new(DemoApp {
                state: egui_fluent2::gallery::GalleryState::default(),
            }))
        }),
    )
}

struct DemoApp {
    state: egui_fluent2::gallery::GalleryState,
}

impl eframe::App for DemoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let state = &mut self.state;
        egui::CentralPanel::default().show(ui, |ui| {
            egui_fluent2::gallery::gallery_ui(ui, state);
        });
    }
}
