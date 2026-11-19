//! 快照冒烟测试：gallery UI 的像素回归锚。
//!
//! 确定性来源：
//! - egui 内置字体（同版本字节恒定，不装系统字体）
//! - 中文文案无内置字形，显式 `.allow_missing_glyphs()` 渲染为替换形（确定，不 panic）
//! - Style 走 `with_context_setup` 安装（kittest 指定路径，不晚于首帧布局）
//! - kittest 钉死 pixels_per_point / 主题 / OS 因素；基准图入库，改动即红灯

use egui_fluent2::gallery::{self, GalleryState};

#[test]
fn smoke_snapshot_matches_baseline() {
    let mut harness = egui_kittest::Harness::builder()
        // 窗口钉死且不走 fit_contents（NavigationView 收编后 gallery 尾部
        // 是占满剩余高的容器——fit_contents 按「内容自然高」定窗，而
        // fill-height 容器不可见时不画、不画则测不出需求，反馈环收敛到
        // pane 零高（探针实测：窗高被压到内容高、pane 1530..1530 零高、
        // 项画在窗底之外全被裁）——窗口必须显式给足并跳过 fit_contents。
        // 高度预算：gallery 自然高 ≈2380（TabView demo 钉高宿主后；迭代㉔
        // 卡片两档 + 分隔线 + 字阶九档演示增 ≈890——Display 68 档行高按字号
        // 生长，实测占高远超估算）+ nav 演示（汉堡 40 + 五项×40 = 280）→
        // 3100 留余量（实测新增 ≈990，tooltip 与 nav 再需 ≈420），nav content 区底色直填到窗底不留死空间；宽 640 =
        // nav pane 320 + content 区 288，且容纳 InfoBar 演示行全宽
        // （radio_value 整行占满可用宽的行为下横向行会被挤溢出窗右缘——
        // 560 宽实测溢出 54px，640 容纳）
        .with_size(egui::vec2(640.0, 3100.0))
        .allow_missing_glyphs()
        // slider 无文本参数（name 由调用方外部标注），kittest 可访问性名检查
        // 对 input 类角色必触发——gallery 收编滑块后随组件加豁免（同
        // tests/slider.rs 注）
        .with_accessibility_check(false)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state| {
                egui::CentralPanel::default().show(ui, |ui| gallery::gallery_ui(ui, state));
            },
            GalleryState::default(),
        );
    // 钉 time 快照（r1-M7 升级：gallery 含 indeterminate progress 行——不钉
    // 的话快照相位是 kittest 内部循环步数的副产品，kittest 升版会静默移位；
    // 显式重钉 t=1.0s（与 tests/progress.rs 同值）把「碰巧确定」升级为
    // 「设计确定」。一次设置对后续帧持续生效，step 一帧渲染即快照帧）
    harness.input_mut().time = Some(1.0);
    harness.step();
    harness.snapshot("smoke");
}
