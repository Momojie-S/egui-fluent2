//! 控件演示窗（库的实机验收台）：深浅主题下过一遍全部控件——
//! hover/pressed 状态档、Tab 键焦点环、Modal 双夹、RTL 行。
//!
//! 运行：`cargo run --example demo`
//!
//! egui 0.37 API 备忘：eframe::App 拆 `logic(ctx)`（副作用相）+ `ui(&mut Ui)`
//! （绘制相，直收根 Ui）；Panel `show` 收 `&mut Ui` 而非 `&Context`。

use egui::{Id, ThemePreference, ViewportBuilder};
use egui_fluent2::*;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("egui-fluent2 demo")
            .with_inner_size([920.0, 660.0]),
        ..Default::default()
    };
    eframe::run_native(
        "egui-fluent2 demo",
        options,
        Box::new(|cc| {
            // demo 不打包兜底字体：Segoe/MDL2 缺失时落回 egui 内置链（观感退化即可）
            install_fonts(&cc.egui_ctx, &FontFallback::default());
            install_styles(&cc.egui_ctx);
            apply_preference(&cc.egui_ctx, ThemePreference::Dark);
            Ok(Box::new(DemoApp::default()))
        }),
    )
}

struct DemoApp {
    toggle_on: bool,
    seg_glyph: usize,
    seg_text: usize,
    selected_row: usize,
    modal_open: bool,
    pref: ThemePreference,
}

impl Default for DemoApp {
    fn default() -> Self {
        Self {
            toggle_on: true,
            seg_glyph: 0,
            seg_text: 0,
            selected_row: 0,
            modal_open: false,
            pref: ThemePreference::Dark,
        }
    }
}

impl eframe::App for DemoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let p = palette(ui.ctx().theme());

        egui::Panel::top("demo-top").show(ui, |ui| {
            rtl_row(ui, |ui| {
                let label = if self.pref == ThemePreference::Dark {
                    "🌙 当前深色，点击切浅色"
                } else {
                    "☀ 当前浅色，点击切深色"
                };
                if filled_button(ui, label, p.accent, true).clicked() {
                    self.pref = if self.pref == ThemePreference::Dark {
                        ThemePreference::Light
                    } else {
                        ThemePreference::Dark
                    };
                    apply_preference(ui.ctx(), self.pref);
                }
                ui.label(
                    egui::RichText::new("egui-fluent2 控件演示 — Tab 看焦点环，悬停/按下看状态档")
                        .weak(),
                );
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            // -- 按钮族 -------------------------------------------------------
            card_frame(ui.ctx().theme()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.heading("按钮");
                ui.horizontal(|ui| {
                    if filled_button(ui, "保存（primary）", p.accent, true).clicked() {
                        log::info!("primary clicked");
                    }
                    if filled_button(ui, "删除（danger）", p.danger, true).clicked() {
                        log::info!("danger clicked");
                    }
                    filled_button(ui, "禁用态", p.accent, false);
                    if flat_text_button(ui, "扁平文本按钮").clicked() {
                        log::info!("flat clicked");
                    }
                });
                ui.horizontal(|ui| {
                    icon_button(ui, icon::EDIT, 13.0, "编辑");
                    icon_button(ui, icon::REFRESH, 13.0, "刷新");
                    icon_button(ui, icon::DELETE, 13.0, "删除");
                    // caption 按钮（绝对坐标命中，不推进光标——手动 add_space）
                    let base = ui.cursor().min;
                    let mut x = base.x;
                    for (glyph, is_close) in [
                        (icon::CAPTION_MIN, false),
                        (icon::CAPTION_MAX, false),
                        (icon::CAPTION_CLOSE, true),
                    ] {
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(x, base.y),
                            egui::Vec2::new(46.0, 36.0),
                        );
                        let fill = if is_close { p.danger_press } else { p.hover_bg };
                        caption_button_at(ui, rect, glyph, 10.0, fill, is_close);
                        x += 46.0;
                    }
                    ui.add_space(46.0 * 3.0);
                    ui.label(
                        egui::RichText::new("↑ caption 三连（close hover 红）")
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                });
            });

            // -- 开关 / 徽章 / 分段 --------------------------------------------
            card_frame(ui.ctx().theme()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.heading("开关 · 徽章 · 分段选择器");
                ui.horizontal(|ui| {
                    toggle_switch(ui, &mut self.toggle_on);
                    ui.label(if self.toggle_on { "开启" } else { "关闭" });
                    badge(ui, "只读");
                    badge(ui, "自定义徽章");
                });
                ui.horizontal(|ui| {
                    if let Some(i) = seg_control(
                        ui,
                        &[(Some(icon::PAGE), "local"), (Some(icon::GLOBE), "remote")],
                        self.seg_glyph,
                    ) {
                        self.seg_glyph = i;
                    }
                    if let Some(i) = seg_control(
                        ui,
                        &[(None, "深色"), (None, "浅色"), (None, "跟随系统")],
                        self.seg_text,
                    ) {
                        self.seg_text = i;
                    }
                });
            });

            // -- 列表行 --------------------------------------------------------
            card_frame(ui.ctx().theme()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.heading("固定列表行（点击选中）");
                for (i, (glyph, text)) in [
                    (icon::MONITOR, "系统 hosts"),
                    (icon::PAGE, "本地条目"),
                    (icon::SETTINGS, "设置"),
                ]
                .into_iter()
                .enumerate()
                {
                    if fixed_list_row(ui, glyph, text, self.selected_row == i).clicked() {
                        self.selected_row = i;
                    }
                }
            });

            // -- Modal ---------------------------------------------------------
            if filled_button(ui, "打开 Modal", p.accent, true).clicked() {
                self.modal_open = true;
            }
            if self.modal_open {
                let res = show_modal(ui.ctx(), Id::unique("demo-modal"), 380.0, |ui| {
                    ui.heading("确认操作？");
                    ui.label("Modal 内容宽度已 min/max 双夹（380px），不会溢出弹窗。");
                    rtl_row(ui, |ui| {
                        if filled_button(ui, "确认", p.accent, true).clicked() {
                            self.modal_open = false;
                        }
                        if flat_text_button(ui, "取消").clicked() {
                            self.modal_open = false;
                        }
                    });
                });
                if res.should_close() {
                    self.modal_open = false;
                }
            }
        });
    }
}
