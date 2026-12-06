//! check_box 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-16-check-box/）。
//!
//! 断言三载体（40-acceptance #1/#2）：点击切换 + AccessKit checked 同步翻转 +
//! 键盘 Space 切换 + 行高 INTERACT_HEIGHT；快照矩阵 14 张
//! （dark×10 + light×4，40-acceptance #3/#4）。
//!
//! 确定性来源与 snapshot.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
//!
//! 三态复选框增量（迭代规格 .temp/changes/2026-12-05-checkbox-three-state/，
//! 文件下半部分）：断言 28 条（循环行为 C1-C9 / 无障碍三值 A1-A2 / 像素探针
//! P1-P7 / 默认路径 D1-D2 / 新旧入口渲染等价 E1-E8）+ 不确定态快照 7 张
//! （dark×5 + light×2）。合计 52 个 `#[test]`：断言 3 + 28、快照 14 + 7；快照
//! 共 21 张。像素探针与渲染等价对照要读像素——这两类断言测试同样渲染、同样经
//! `RENDER_LOCK`（下方「断言测试不渲染」一句只指前三条行为断言）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
/// 家规升级（impl-r1 F3）：harness 构建时的设备创建锁不到——进程级串行由
/// `.cargo/config.toml` `RUST_TEST_THREADS=1` 全局强制，默认 `cargo test` 即串行
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn build(checked: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::check_box(ui, checked, "同步");
                });
            },
            checked,
        )
}

#[test]
fn toggles_on_click_and_reports_accesskit() {
    let mut harness = build(false);
    harness.get_by_label("同步").click();
    harness.run();
    assert!(*harness.state(), "点击后 state 应为选中");
    // 未选中也写 Toggled::False，必须 eq True 锁死「翻转」（r3 纠错）：
    let toggled = harness.get_by_label("同步").accesskit_node().toggled();
    assert_eq!(toggled, Some(Toggled::True), "AccessKit checked 须同步翻转");
}

#[test]
fn keyboard_space_toggles() {
    let mut harness = build(false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(*harness.state(), "键盘 Space 后应为选中");
}

#[test]
fn row_height_is_interact_height() {
    let harness = build(false);
    let rect = harness.get_by_label("同步").rect();
    assert_eq!(rect.height(), 28.0, "行高 = INTERACT_HEIGHT");
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #3/#4）：dark × 10 态 + light × 4 态，共 14 张。
//
// - pressed：raw 事件注入指针按下不释放（hover_at + drag_at，不补 drop_at）
// - focus：Tab 聚焦唯一交互控件（指针不入场，避免叠 hover）
// - disabled：`add_enabled_ui(false)` 包裹渲染
// ---------------------------------------------------------------------------

fn build_snap(
    theme: egui::Theme,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::check_box(ui, checked, "同步");
                    });
                });
            },
            checked,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, bool>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

fn hovered(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, checked, false);
    harness.get_by_label("同步").hover();
    harness
}

fn focused(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, checked, false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

fn pressed(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, checked, false);
    let center = harness.get_by_label("同步").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

// ---- dark 全 10 态 ----

#[test]
fn snapshot_dark_rest() {
    snap(
        build_snap(egui::Theme::Dark, false, false),
        "check-box-dark-rest",
    );
}

#[test]
fn snapshot_dark_checked() {
    snap(
        build_snap(egui::Theme::Dark, true, false),
        "check-box-dark-checked",
    );
}

#[test]
fn snapshot_dark_hover() {
    snap(hovered(egui::Theme::Dark, false), "check-box-dark-hover");
}

#[test]
fn snapshot_dark_checked_hover() {
    snap(
        hovered(egui::Theme::Dark, true),
        "check-box-dark-checked-hover",
    );
}

#[test]
fn snapshot_dark_focus() {
    snap(focused(egui::Theme::Dark, false), "check-box-dark-focus");
}

#[test]
fn snapshot_dark_checked_focus() {
    snap(
        focused(egui::Theme::Dark, true),
        "check-box-dark-checked-focus",
    );
}

#[test]
fn snapshot_dark_pressed() {
    snap(pressed(egui::Theme::Dark, false), "check-box-dark-pressed");
}

#[test]
fn snapshot_dark_checked_pressed() {
    snap(
        pressed(egui::Theme::Dark, true),
        "check-box-dark-checked-pressed",
    );
}

#[test]
fn snapshot_dark_disabled_checked() {
    snap(
        build_snap(egui::Theme::Dark, true, true),
        "check-box-dark-disabled-checked",
    );
}

#[test]
fn snapshot_dark_disabled_unchecked() {
    snap(
        build_snap(egui::Theme::Dark, false, true),
        "check-box-dark-disabled-unchecked",
    );
}

// ---- light 4 态 ----

#[test]
fn snapshot_light_rest() {
    snap(
        build_snap(egui::Theme::Light, false, false),
        "check-box-light-rest",
    );
}

#[test]
fn snapshot_light_checked() {
    snap(
        build_snap(egui::Theme::Light, true, false),
        "check-box-light-checked",
    );
}

#[test]
fn snapshot_light_hover() {
    snap(hovered(egui::Theme::Light, false), "check-box-light-hover");
}

#[test]
fn snapshot_light_focus() {
    snap(focused(egui::Theme::Light, false), "check-box-light-focus");
}

// ---------------------------------------------------------------------------
// 三态复选框增量（迭代规格 .temp/changes/2026-12-05-checkbox-three-state/）：
// 可空布尔入口 check_box_two_state（两态循环）/ check_box_three_state（三态循环）
// 的断言 28 条 + 不确定态快照 7 张。值与采样坐标逐字取自该迭代 50-plan §3 值
// 前置块。
//
// 载体另起 helper（现役 build / build_snap / snap / hovered / focused / pressed
// 六个与 14 张基线不动）：
// - 行为 harness `build_opt` / `build_opt_counted`：与现役 `build` 同构，state 换
//   `Option<bool>`；
// - 像素 harness `build_px` / `build_px_legacy`：显式主题 + 关合成光标（kittest
//   默认渲染白色箭头，落在行中心会盖采样点）——`run()` 后 `render()`，渲染全程持
//   `RENDER_LOCK`；
// - 快照 harness `build_snap_opt`：镜像现役 `build_snap`，不关合成光标（hover /
//   pressed 基线含光标，与同位两态张家族一致）。
//
// 驱动协议（单控件夹具，窗 280×80，标签「同步」；行 (16,16)-(264,44)、方框
// (16,20)-(36,40)、方框中心 (26,30)）：鼠标 = `click()` + `run()`；键盘 =
// `key_press` + `run()`；无障碍 = `click_accesskit()` + `run()`；hover = `hover()`；
// pressed = `hover_at` + `drag_at`（不释放）。像素坐标即像素索引（pixels_per_point
// 1）。
// ---------------------------------------------------------------------------

/// 可空入口的点击循环种类（两入口只差循环；显示不看入口）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cycle {
    TwoState,
    ThreeState,
}

/// 可空入口分派
fn add_opt(ui: &mut egui::Ui, checked: &mut Option<bool>, cycle: Cycle) -> egui::Response {
    match cycle {
        Cycle::TwoState => egui_fluent2::check_box_two_state(ui, checked, "同步"),
        Cycle::ThreeState => egui_fluent2::check_box_three_state(ui, checked, "同步"),
    }
}

/// 可空载体 · 行为 harness（dark；与现役 `build` 同构，state 换 `Option<bool>`）。
/// `disabled` 档按单控件夹具包 `add_enabled_ui(false)`，enabled 档不包
fn build_opt(
    cycle: Cycle,
    checked: Option<bool>,
    disabled: bool,
) -> egui_kittest::Harness<'static, Option<bool>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if disabled {
                        ui.add_enabled_ui(false, |ui| add_opt(ui, checked, cycle));
                    } else {
                        add_opt(ui, checked, cycle);
                    }
                });
            },
            checked,
        )
}

/// 可空载体 · `changed()` 计数 harness（两态循环）：state = (值, 累计 `changed()`
/// 为真的帧数)
fn build_opt_counted(checked: Option<bool>) -> egui_kittest::Harness<'static, (Option<bool>, u32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, (checked, changes)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if egui_fluent2::check_box_two_state(ui, checked, "同步").changed() {
                        *changes += 1;
                    }
                });
            },
            (checked, 0),
        )
}

/// 鼠标点一下并读值（`click()` + `run()` = 推进一次）
fn click_and_read(harness: &mut egui_kittest::Harness<'static, Option<bool>>) -> Option<bool> {
    harness.get_by_label("同步").click();
    harness.run();
    *harness.state()
}

/// 读复选框无障碍节点的 `toggled()`
fn toggled_of<S>(harness: &egui_kittest::Harness<'static, S>) -> Option<Toggled> {
    harness.get_by_label("同步").accesskit_node().toggled()
}

/// 像素 harness 公共骨架：280×80、显式主题、允许缺字形、`install_styles`、关合成
/// 光标
fn px_harness<S>(
    theme: egui::Theme,
    state: S,
    add: impl FnMut(&mut egui::Ui, &mut S) + 'static,
) -> egui_kittest::Harness<'static, S> {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(add, state);
    harness.set_render_cursor(false);
    harness
}

/// 可空载体 · 像素 harness（像素探针 P 组、对照载体乙侧；始终包
/// `add_enabled_ui(!disabled)`——像素读数与设计期探针同构）
fn build_px(
    cycle: Cycle,
    theme: egui::Theme,
    checked: Option<bool>,
    disabled: bool,
) -> egui_kittest::Harness<'static, Option<bool>> {
    px_harness(theme, checked, move |ui, checked| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_enabled_ui(!disabled, |ui| add_opt(ui, checked, cycle));
        });
    })
}

/// 现入口 `check_box` 的像素 harness（对照载体甲侧 + 回归锚 P3）：构造同
/// `build_px`，只换入口与 state 类型
fn build_px_legacy(
    theme: egui::Theme,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, bool> {
    px_harness(theme, checked, move |ui, checked| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_enabled_ui(!disabled, |ui| {
                egui_fluent2::check_box(ui, checked, "同步");
            });
        });
    })
}

/// 像素读数：`run()` 后 `render()`，渲染全程持 `RENDER_LOCK`；harness 留给调用方
/// 继续读无障碍节点
fn render_px<S>(harness: &mut egui_kittest::Harness<'static, S>) -> image::RgbaImage {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.render().expect("像素 harness 渲染失败")
}

/// 像素探针：RGB 三通道各自与期望差 ≤ `tol`（线行与底色 ±1、羽化行 ±2）；
/// `expect` 为 0xRRGGBB
fn assert_px(img: &image::RgbaImage, (x, y): (u32, u32), expect: u32, tol: u8) {
    let p = img.get_pixel(x, y);
    let want = [(expect >> 16) as u8, (expect >> 8) as u8, expect as u8];
    if (0..3).any(|i| p[i].abs_diff(want[i]) > tol) {
        panic!(
            "像素 ({x}, {y}) 读到 {:02X}{:02X}{:02X}，期望 {:06X}（逐通道容差 {tol}）",
            p[0], p[1], p[2], expect
        );
    }
}

/// 像素四通道十六进制串（RRGGBBAA）——对照失败信息用
fn rgba_hex(p: image::Rgba<u8>) -> String {
    format!("{:02X}{:02X}{:02X}{:02X}", p[0], p[1], p[2], p[3])
}

/// 两图逐像素比的差异像素数（四通道任一不同即计；尺寸相等由调用方先断言）
fn diff_pixels(a: &image::RgbaImage, b: &image::RgbaImage) -> u32 {
    a.pixels()
        .zip(b.pixels())
        .filter(|(pa, pb)| pa != pb)
        .count() as u32
}

/// 对照失败信息：首个差异像素的两图色值（不打印整图）
fn first_diff_note(old: &image::RgbaImage, new: &image::RgbaImage) -> String {
    old.enumerate_pixels()
        .zip(new.pixels())
        .find(|((_, _, po), pn)| po != pn)
        .map_or_else(
            || "无差异像素".to_string(),
            |((x, y, po), pn)| {
                format!(
                    "首个差异像素 ({x}, {y})：现入口 {}，新入口 {}",
                    rgba_hex(*po),
                    rgba_hex(*pn)
                )
            },
        )
}

/// 对照载体的交互档（rest / hover / pressed / focus / disabled；各格取哪档、哪个
/// 主题见 E 组测试）
#[derive(Clone, Copy, PartialEq, Eq)]
enum EState {
    Rest,
    Hover,
    Pressed,
    Focus,
    Disabled,
}

/// 对照载体的交互驱动：甲（现入口）乙（新入口）两侧给同样的事件
fn drive<S>(harness: &mut egui_kittest::Harness<'static, S>, state: EState) {
    match state {
        EState::Rest | EState::Disabled => {}
        EState::Hover => {
            harness.get_by_label("同步").hover();
        }
        EState::Focus => {
            harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件（指针不入场）
        }
        EState::Pressed => {
            let center = harness.get_by_label("同步").rect().center();
            harness.hover_at(center);
            harness.drag_at(center); // 按下不释放
        }
    }
}

/// 对照载体：同一构造建两个 harness——甲 = 现入口 `check_box`（`&mut bool`），
/// 乙 = 新入口（`&mut Option<bool>`）；同给交互档事件，各渲染一张 280×80 图
fn render_pair(
    cycle: Cycle,
    theme: egui::Theme,
    state: EState,
    checked: bool,
) -> (image::RgbaImage, image::RgbaImage) {
    let disabled = state == EState::Disabled;
    let mut legacy = build_px_legacy(theme, checked, disabled);
    let mut nullable = build_px(cycle, theme, Some(checked), disabled);
    drive(&mut legacy, state);
    drive(&mut nullable, state);
    (render_px(&mut legacy), render_px(&mut nullable))
}

/// E 组一格：值 `Some(false)` 对 `false`、值 `Some(true)` 对 `true` 两次整图逐像素
/// 相等（两图各 280×80；差异像素数 == 0）
fn assert_same_as_legacy(cycle: Cycle, theme: egui::Theme, state: EState, cell: &str) {
    for checked in [false, true] {
        let (img_old, img_new) = render_pair(cycle, theme, state, checked);
        assert_eq!(img_old.dimensions(), (280, 80), "{cell}：现入口图尺寸");
        assert_eq!(img_new.dimensions(), (280, 80), "{cell}：新入口图尺寸");
        assert_eq!(
            diff_pixels(&img_old, &img_new),
            0,
            "{cell} 值 Some({checked}) 对 {checked}：{}",
            first_diff_note(&img_old, &img_new)
        );
    }
}

/// 可空载体 · 快照 harness（镜像现役 `build_snap`；入口固定三态循环）
fn build_snap_opt(
    theme: egui::Theme,
    checked: Option<bool>,
    disabled: bool,
) -> egui_kittest::Harness<'static, Option<bool>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::check_box_three_state(ui, checked, "同步");
                    });
                });
            },
            checked,
        )
}

/// 可空载体的快照落盘（现役 `snap` 同法；state 类型不同故另起）
fn snap_opt(mut harness: egui_kittest::Harness<'static, Option<bool>>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// 不确定态 hover（现役 `hovered` 同法）
fn hovered_opt(theme: egui::Theme) -> egui_kittest::Harness<'static, Option<bool>> {
    let harness = build_snap_opt(theme, None, false);
    harness.get_by_label("同步").hover();
    harness
}

/// 不确定态 focus（现役 `focused` 同法：Tab 聚焦唯一交互控件）
fn focused_opt(theme: egui::Theme) -> egui_kittest::Harness<'static, Option<bool>> {
    let harness = build_snap_opt(theme, None, false);
    harness.key_press(egui::Key::Tab);
    harness
}

/// 不确定态 pressed（现役 `pressed` 同法：hover_at + drag_at 不释放）
fn pressed_opt(theme: egui::Theme) -> egui_kittest::Harness<'static, Option<bool>> {
    let harness = build_snap_opt(theme, None, false);
    let center = harness.get_by_label("同步").rect().center();
    harness.hover_at(center);
    harness.drag_at(center);
    harness
}

// ---- C 组：循环行为（行为 harness，dark）----

/// C1 三态循环鼠标四连点：起步 `Some(false)`，逐点读值与 `toggled()`
#[test]
fn c1_three_state_mouse_cycle() {
    let mut harness = build_opt(Cycle::ThreeState, Some(false), false);
    let mut seq = Vec::new();
    let mut toggled = Vec::new();
    for _ in 0..4 {
        seq.push(click_and_read(&mut harness));
        toggled.push(toggled_of(&harness));
    }
    assert_eq!(
        seq,
        [Some(true), None, Some(false), Some(true)],
        "C1 三态循环鼠标四连点，起步 Some(false)"
    );
    assert_eq!(
        toggled,
        [
            Some(Toggled::True),
            Some(Toggled::Mixed),
            Some(Toggled::False),
            Some(Toggled::True),
        ]
    );
}

/// C2 两态循环鼠标三连点：起步 `Some(false)`
#[test]
fn c2_two_state_mouse_cycle() {
    let mut harness = build_opt(Cycle::TwoState, Some(false), false);
    let mut seq = Vec::new();
    let mut toggled = Vec::new();
    for _ in 0..3 {
        seq.push(click_and_read(&mut harness));
        toggled.push(toggled_of(&harness));
    }
    assert_eq!(
        seq,
        [Some(true), Some(false), Some(true)],
        "C2 两态循环鼠标三连点"
    );
    assert_eq!(
        toggled,
        [
            Some(Toggled::True),
            Some(Toggled::False),
            Some(Toggled::True)
        ]
    );
}

/// C3 两态循环 None 起步一击：`None` → `Some(false)`；`toggled()` = Mixed → False
#[test]
fn c3_two_state_from_none_one_click() {
    let mut harness = build_opt(Cycle::TwoState, None, false);
    let before = toggled_of(&harness);
    let seq = [click_and_read(&mut harness)];
    assert_eq!(seq, [Some(false)], "C3 两态循环 None 起步一击");
    assert_eq!(
        [before, toggled_of(&harness)],
        [Some(Toggled::Mixed), Some(Toggled::False)]
    );
}

/// C4 三态循环 None 起步一击：`None` → `Some(false)`
#[test]
fn c4_three_state_from_none_one_click() {
    let mut harness = build_opt(Cycle::ThreeState, None, false);
    let seq = [click_and_read(&mut harness)];
    assert_eq!(seq, [Some(false)], "C4 三态循环 None 起步一击");
}

/// C5 三态循环键盘 Space 三连（Tab 聚焦后）：起步 `Some(false)`
#[test]
fn c5_three_state_space_cycle() {
    let mut harness = build_opt(Cycle::ThreeState, Some(false), false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness.run();
    assert!(
        harness.get_by_label("同步").is_focused(),
        "前提：Tab 聚焦到复选框"
    );
    let mut seq = Vec::new();
    for _ in 0..3 {
        harness.key_press(egui::Key::Space);
        harness.run();
        seq.push(*harness.state());
    }
    assert_eq!(
        seq,
        [Some(true), None, Some(false)],
        "C5 键盘 Space 三连（三态循环，起步 Some(false)）"
    );
}

/// C6 两态循环键盘 Enter 一击（Tab 聚焦后）：起步 `Some(false)`
#[test]
fn c6_two_state_enter_toggles() {
    let mut harness = build_opt(Cycle::TwoState, Some(false), false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness.run();
    assert!(
        harness.get_by_label("同步").is_focused(),
        "前提：Tab 聚焦到复选框"
    );
    harness.key_press(egui::Key::Enter);
    harness.run();
    let seq = [*harness.state()];
    assert_eq!(
        seq,
        [Some(true)],
        "C6 键盘 Enter 一击（两态循环，起步 Some(false)）"
    );
}

/// C7 三态循环无障碍 Click 三连：起步 `Some(false)`
#[test]
fn c7_three_state_accesskit_click_cycle() {
    let mut harness = build_opt(Cycle::ThreeState, Some(false), false);
    let mut seq = Vec::new();
    for _ in 0..3 {
        harness.get_by_label("同步").click_accesskit();
        harness.run();
        seq.push(*harness.state());
    }
    assert_eq!(
        seq,
        [Some(true), None, Some(false)],
        "C7 无障碍 Click 三连（三态循环，起步 Some(false)）"
    );
}

/// C8 两态循环 `changed()` 计数：两连点后 == 2，静置两帧仍 == 2
#[test]
fn c8_two_state_changed_count() {
    let mut harness = build_opt_counted(Some(false));
    for _ in 0..2 {
        harness.get_by_label("同步").click();
        harness.run();
    }
    let changed_count = harness.state().1;
    assert_eq!(changed_count, 2, "C8 两连点后的 changed() 计数");
    harness.run();
    harness.run(); // 静置两帧：无点击不误报
    assert_eq!(harness.state().1, 2, "C8 静置后 changed() 计数不变");
}

/// C9 两态循环整行命中：点行右端 (250, 30)（标签右侧空白）
#[test]
fn c9_two_state_row_right_end_hit() {
    let mut harness = build_opt(Cycle::TwoState, Some(false), false);
    let at = egui::pos2(250.0, 30.0);
    harness.hover_at(at);
    harness.drag_at(at);
    harness.drop_at(at);
    harness.run();
    let seq = [*harness.state()];
    assert_eq!(
        seq,
        [Some(true)],
        "C9 点行右端一击（两态循环，起步 Some(false)）"
    );
}

// ---- A 组：无障碍三值直通（行为 harness，dark）----

/// A1 三态循环入口初值三态：起步 `Some(false)` / `Some(true)` / `None` → 角色
/// CheckBox；`toggled()` 分别 False / True / Mixed
#[test]
fn a1_three_state_three_values_role_and_toggled() {
    let cases = [
        (Some(false), Toggled::False), // 值 Some(false)
        (Some(true), Toggled::True),   // 值 Some(true)
        (None, Toggled::Mixed),        // 值 None
    ];
    for (start, expect) in cases {
        let mut harness = build_opt(Cycle::ThreeState, start, false);
        harness.run();
        let node = harness.get_by_label("同步").accesskit_node();
        assert_eq!(node.role(), egui::Role::CheckBox, "A1 初值 {start:?}");
        assert_eq!(node.toggled(), Some(expect), "A1 初值 {start:?}");
    }
}

/// A2 两态循环入口 `None` 起步 → `toggled()` == Mixed
#[test]
fn a2_two_state_none_reports_mixed() {
    let mut harness = build_opt(Cycle::TwoState, None, false);
    harness.run();
    let node = harness.get_by_label("同步").accesskit_node();
    assert_eq!(
        node.toggled(),
        Some(Toggled::Mixed),
        "A2 两态循环入口 None 起步"
    );
}

// ---- P 组：像素探针（像素 harness；方框 (16,20)-(36,40)）----

/// P1 三态循环入口不确定态底色（dark rest，None）：accent 实底、横线区上下净
#[test]
fn p1_three_state_none_fill_dark() {
    let img = render_px(&mut build_px(
        Cycle::ThreeState,
        egui::Theme::Dark,
        None,
        false,
    ));
    assert_px(&img, (20, 23), 0x0078D4, 1); // P1 不确定态底色（dark rest）
    assert_px(&img, (24, 28), 0x0078D4, 1); // P1 线外净（横线上方 2 行）
    assert_px(&img, (24, 32), 0x0078D4, 1); // P1 线外净（横线下方 2 行）
}

/// P2 三态循环入口横线墨迹（dark rest，None）：线行八像素实白、上下羽化、两端净
#[test]
fn p2_three_state_dash_ink_dark() {
    let img = render_px(&mut build_px(
        Cycle::ThreeState,
        egui::Theme::Dark,
        None,
        false,
    ));
    for x in 22..=29 {
        assert_px(&img, (x, 30), 0xFFFFFF, 1); // P2 线行八像素实白（dark rest）
    }
    assert_px(&img, (24, 29), 0x1D87D9, 2); // P2 羽化行（上）
    assert_px(&img, (24, 31), 0x1D87D9, 2); // P2 羽化行（下）
    assert_px(&img, (21, 30), 0x0078D4, 1); // P2 线行左端外侧 = 纯底色
    assert_px(&img, (30, 30), 0x0078D4, 1); // P2 线行右端外侧 = 纯底色
}

/// P3 回归锚（不计入三态条目）：现入口 `check_box` 起步 `true`（dark rest）——
/// 现库对勾不墨染横线探针带（方框相对 x=7..10、y=10）。锚的是现役行为不变，
/// 给 P2 的探针像素保判别力；从最小桩阶段起即绿是它的预期语义
#[test]
fn p3_legacy_check_mark_keeps_probe_band_clear() {
    let img = render_px(&mut build_px_legacy(egui::Theme::Dark, true, false));
    for x in 23..=26 {
        assert_px(&img, (x, 30), 0x0078D4, 1); // 现役对勾不墨染探针带（方框相对 x=7..10）
    }
}

/// P4 三态循环入口 light rest（None）：底色、线行、羽化行
#[test]
fn p4_three_state_none_light() {
    let img = render_px(&mut build_px(
        Cycle::ThreeState,
        egui::Theme::Light,
        None,
        false,
    ));
    assert_px(&img, (20, 23), 0x005FB8, 1); // P4 入口 = check_box_three_state，值 None，light rest
    for x in 22..=29 {
        assert_px(&img, (x, 30), 0xFFFFFF, 1);
    }
    assert_px(&img, (24, 29), 0x1D71C0, 2);
    assert_px(&img, (24, 31), 0x1D71C0, 2);
}

/// P5 三态循环入口 hover / pressed（dark，None）：底色 = 选中域同值、横线在
#[test]
fn p5_three_state_none_hover_pressed_dark() {
    // hover：get_by_label("同步").hover()
    let mut harness = build_px(Cycle::ThreeState, egui::Theme::Dark, None, false);
    harness.get_by_label("同步").hover();
    let img = render_px(&mut harness);
    assert_px(&img, (20, 23), 0x026FC2, 1); // P5 hover 底
    assert_px(&img, (24, 30), 0xFFFFFF, 1); // P5 hover 线行
    assert_px(&img, (24, 29), 0x1F7FC9, 2); // P5 hover 羽化行

    // pressed：hover_at(行中心) + drag_at(行中心)（不释放）
    let mut harness = build_px(Cycle::ThreeState, egui::Theme::Dark, None, false);
    let center = harness.get_by_label("同步").rect().center();
    harness.hover_at(center);
    harness.drag_at(center);
    let img = render_px(&mut harness);
    assert_px(&img, (20, 23), 0x0566B0, 1); // P5 pressed 底
    assert_px(&img, (24, 30), 0xFFFFFF, 1); // P5 pressed 线行
    assert_px(&img, (24, 29), 0x2177B9, 2); // P5 pressed 羽化行
}

/// P6 三态循环入口禁用（dark，None）：灰底、横线弱化；节点报禁用、仍报 Mixed
#[test]
fn p6_three_state_none_disabled_dark() {
    let mut harness = build_px(Cycle::ThreeState, egui::Theme::Dark, None, true);
    let img = render_px(&mut harness);
    assert_px(&img, (20, 23), 0x2E3033, 1); // P6 禁用底
    assert_px(&img, (24, 30), 0x626466, 1); // P6 禁用线行
    assert_px(&img, (24, 29), 0x343639, 2); // P6 禁用羽化行
    let node = harness.get_by_label("同步").accesskit_node();
    assert!(node.is_disabled(), "P6 节点报禁用");
    assert_eq!(
        node.toggled(),
        Some(Toggled::Mixed),
        "P6 禁用 + None 仍报 Mixed"
    );
}

/// P7 两态循环入口 `None` 同画横线（dark rest）——显示不看循环开关
#[test]
fn p7_two_state_none_dash_dark() {
    let img = render_px(&mut build_px(
        Cycle::TwoState,
        egui::Theme::Dark,
        None,
        false,
    ));
    assert_px(&img, (24, 30), 0xFFFFFF, 1); // P7 入口 = check_box_two_state，值 None，dark rest
    assert_px(&img, (20, 23), 0x0078D4, 1);
}

// ---- E 组：渲染等价对照（新入口在 Some 两值下整图 = 现入口）----

/// E1 两态循环入口 dark × rest
#[test]
fn e1_two_state_dark_rest_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Dark,
        EState::Rest,
        "E1 dark × rest",
    );
}

/// E2 两态循环入口 dark × hover
#[test]
fn e2_two_state_dark_hover_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Dark,
        EState::Hover,
        "E2 dark × hover",
    );
}

/// E3 两态循环入口 dark × pressed
#[test]
fn e3_two_state_dark_pressed_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Dark,
        EState::Pressed,
        "E3 dark × pressed",
    );
}

/// E4 两态循环入口 dark × focus
#[test]
fn e4_two_state_dark_focus_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Dark,
        EState::Focus,
        "E4 dark × focus",
    );
}

/// E5 两态循环入口 dark × disabled
#[test]
fn e5_two_state_dark_disabled_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Dark,
        EState::Disabled,
        "E5 dark × disabled",
    );
}

/// E6 两态循环入口 light × rest
#[test]
fn e6_two_state_light_rest_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Light,
        EState::Rest,
        "E6 light × rest",
    );
}

/// E7 两态循环入口 light × hover
#[test]
fn e7_two_state_light_hover_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::TwoState,
        egui::Theme::Light,
        EState::Hover,
        "E7 light × hover",
    );
}

/// E8 三态循环入口 dark × rest（两薄入口显示一致）
#[test]
fn e8_three_state_dark_rest_same_as_legacy() {
    assert_same_as_legacy(
        Cycle::ThreeState,
        egui::Theme::Dark,
        EState::Rest,
        "E8 三态循环 dark × rest",
    );
}

// ---- D 组：默认路径（行为 harness，dark）----

/// D1 两可空入口在 `Some` 值下的默认路径与现两态入口同构：行高、角色、首击推进
#[test]
fn d1_nullable_entries_default_path() {
    for cycle in [Cycle::TwoState, Cycle::ThreeState] {
        let mut harness = build_opt(cycle, Some(false), false);
        let rect = harness.get_by_label("同步").rect();
        assert_eq!(rect.height(), 28.0, "D1 行 rect 高 = INTERACT_HEIGHT");
        let node = harness.get_by_label("同步").accesskit_node();
        assert_eq!(node.role(), egui::Role::CheckBox, "D1 角色");
        assert_eq!(node.toggled(), Some(Toggled::False), "D1 起步 Some(false)");
        assert_eq!(click_and_read(&mut harness), Some(true), "D1 各点一下");
        assert_eq!(
            toggled_of(&harness),
            Some(Toggled::True),
            "D1 点后 toggled()"
        );
        if cycle == Cycle::TwoState {
            assert_eq!(
                click_and_read(&mut harness),
                Some(false),
                "D1 两态循环入口再点一下"
            );
        }
    }
}

/// D2 三态循环入口禁用 + `None`：点击不推进、不可聚焦、节点报禁用、仍报 Mixed
#[test]
fn d2_three_state_disabled_none() {
    let mut harness = build_opt(Cycle::ThreeState, None, true);
    harness.get_by_label("同步").click();
    harness.run();
    assert_eq!(*harness.state(), None, "D2 禁用态点击后仍 None");
    harness.key_press(egui::Key::Tab);
    harness.run();
    let node = harness.get_by_label("同步");
    assert!(!node.is_focused(), "D2 禁用态 Tab 后不可聚焦");
    let node = node.accesskit_node();
    assert!(node.is_disabled(), "D2 节点报禁用");
    assert_eq!(
        node.toggled(),
        Some(Toggled::Mixed),
        "D2 禁用 + None 仍报 Mixed"
    );
}

// ---- 不确定态快照矩阵：7 张（dark × 5 + light × 2；入口 check_box_three_state、
// 值 None、标签「同步」）。函数名统一含 indeterminate——更新模式按名字过滤只跑到
// 这 7 个的依据（现役 14 个快照测试名不含该词）----

#[test]
fn snapshot_dark_indeterminate() {
    snap_opt(
        build_snap_opt(egui::Theme::Dark, None, false),
        "check-box-dark-indeterminate",
    );
}

#[test]
fn snapshot_dark_indeterminate_hover() {
    snap_opt(
        hovered_opt(egui::Theme::Dark),
        "check-box-dark-indeterminate-hover",
    );
}

#[test]
fn snapshot_dark_indeterminate_pressed() {
    snap_opt(
        pressed_opt(egui::Theme::Dark),
        "check-box-dark-indeterminate-pressed",
    );
}

#[test]
fn snapshot_dark_indeterminate_focus() {
    snap_opt(
        focused_opt(egui::Theme::Dark),
        "check-box-dark-indeterminate-focus",
    );
}

#[test]
fn snapshot_dark_disabled_indeterminate() {
    snap_opt(
        build_snap_opt(egui::Theme::Dark, None, true),
        "check-box-dark-disabled-indeterminate",
    );
}

#[test]
fn snapshot_light_indeterminate() {
    snap_opt(
        build_snap_opt(egui::Theme::Light, None, false),
        "check-box-light-indeterminate",
    );
}

#[test]
fn snapshot_light_indeterminate_hover() {
    snap_opt(
        hovered_opt(egui::Theme::Light),
        "check-box-light-indeterminate-hover",
    );
}
