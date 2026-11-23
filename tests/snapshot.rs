//! 快照冒烟测试：gallery UI 的像素回归锚。
//!
//! 确定性来源：
//! - egui 内置字体（同版本字节恒定，不装系统字体）
//! - 中文文案无内置字形，显式 `.allow_missing_glyphs()` 渲染为替换形（确定，不 panic）
//! - Style 走 `with_context_setup` 安装（kittest 指定路径，不晚于首帧布局）
//! - kittest 钉死 pixels_per_point / 主题 / OS 因素；基准图入库，改动即红灯
mod common;

use egui_kittest::kittest::Queryable;

use egui_fluent2::gallery::{self, GalleryState};

/// 宿主可用宽守卫（整体级 r2-M4-O 防回归位）：gallery 演示行不得污染宿主
/// Ui 尺寸——InfoBar 选择器行曾把整行命中件（radio_value allocate
/// available_width）直接横排，首个 radio 被撑到剩余全宽（640 窗实测
/// 558px）、宿主 min_rect 右界推出窗缘 → 该行之后 available_width 608→678
/// → 后续全宽卡右缘超窗、右贴锚内件整体裁出 clip 界（存量缺陷沉睡 ≈9 个
/// 迭代——全宽卡像素缺失不进任何断言面，预装档行入 gallery 后爆雷，
/// overall-r2 C1）。本断言 = gallery_ui 跑完后宿主 available_width 恒
/// 608（640 − CentralPanel margin 16×2）——任何演示行溢出立即红灯。
#[test]
fn gallery_layout_no_overflow() {
    // 窗与守卫预算走 smoke_budget 表（决策 D10；迭代㉟兜底窗高 4600→5010
    // ——NavigationBar 节入 gallery 窗高随批上调，依据见 smoke 长注）：
    // 系统模式窗高 S5 实测回填后本测守卫随之推导（内容底 h - 16、
    // nav 末项 h）——守卫窗口与快照窗口同源（608 可用宽守卫字体无关，不随
    // 表走）
    let (w, h) = common::smoke_budget();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(w, h))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut GalleryState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    gallery::gallery_ui(ui, state);
                    let avail = ui.available_width();
                    assert!(
                        (avail - 608.0).abs() < 0.5,
                        "gallery 演示行污染宿主可用宽：{avail} ≠ 608 \
                         （min_rect 右界 {}）",
                        ui.min_rect().right()
                    );
                    // 窗底守卫（迭代㉙ M-3 零容忍的防回归位——nav 末项行
                    // 矩形贴窗底）：内容底越界（窗高 h − CentralPanel margin
                    // 16 = h - 16）即红——gallery 加节超出窗高预算立即拦截，
                    // 不待快照裁片事后核对
                    // 实测打印（--nocapture 可见；加节预算评估用——迭代㉜
                    // TeachingTip/StateToolTip 两节实测 4382；迭代㉞ Pivot
                    // 节入 gallery 曾实测 4628 > 4584 触发本守卫——根因 =
                    // pivot 内容面板 fill-height 吸掉 nav 剩余高、尾部溢出
                    // 形态失真，pivot_section 钉高 84 宿主后恢复贴底形态，
                    // 窗高维持 4600 不上调）；迭代㉟ NavigationBar 节（钉高
                    // 378 宿主——栏内容自然高恰值）入 gallery 实测 nav 末项
                    // 4392.25→4802.25（加节消耗恰 410）触发本守卫——窗高
                    // 4600→5010 上调后恢复贴底形态
                    println!(
                        "gallery 内容底实测：{}（预算 {}）",
                        ui.min_rect().bottom(),
                        h - 16.0
                    );
                    assert!(
                        ui.min_rect().bottom() <= h - 16.0,
                        "gallery 内容底越界窗底预算：{} > {}（窗高 {h} 需上调）",
                        ui.min_rect().bottom(),
                        h - 16.0
                    );
                });
            },
            GalleryState::default(),
        );
    // step 单帧（与 smoke 同款——gallery 有 indeterminate progress 常驻
    // repaint 请求，run() 的收敛等待永不满足；布局首帧即完成，可用宽断言
    // 不依赖动画收敛）
    harness.step();
    // nav 末项窗内守卫（迭代㉝追加——fill-height 尾屏容器吸满剩余高，
    // min_rect().bottom() 恒等预算线 h - 16，上方 bottom 守卫对「加节溢出」
    // 判别失灵；以 nav footer 末项 rect 窗内性承载零容忍——迭代㉙「nav
    // 末项行矩形贴窗底零容忍」的家规化，T4 实测加 Segmented 三组后末项
    // bottom 4276.25 / 窗 4600，余量 ≈324；迭代㉞加 Pivot 节后末项实测
    // 4392.25 / 窗 4600，余量 ≈208；迭代㉟加 NavigationBar 节后末项实测
    // 4802.25 / 窗 5010，余量 ≈208——窗高上调恰补加节消耗 410，与加节前
    // 余量一致、NavigationView pane 形态恢复）
    let nav_last = harness
        .get_all_by_label("账户")
        .map(|node| node.rect())
        .max_by(|a, b| a.bottom().total_cmp(&b.bottom()))
        .expect("nav footer 末项在档");
    println!("nav 末项 bottom 实测：{}（窗 {h}）", nav_last.bottom());
    assert!(
        nav_last.bottom() <= h,
        "nav 末项裁出窗底：{} > {h}（窗高 {h} 需上调）",
        nav_last.bottom()
    );
}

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
        // 3100 留余量（实测新增 ≈990，tooltip 与 nav 再需 ≈420），nav content
        // 区底色直填到窗底不留死空间；迭代㉖预装档五件行（6 卡 ≈440）+
        // expander items 内嵌例（≈76）→ 自然高 ≈3690，3100 窗实测把尾部
        // caption / number_box / tooltip / NavigationView 整段裁出（底部裁片
        // 核对：图内最后内容止于 PasswordLineEdit 演示行——r1-I1 修复）→
        // 上调 3800（含 nav fill-height 主体 ≈360 + 余量）；宽 640 =
        // nav pane 320 + content 区 288（InfoBar 选择器行的 radio_value
        // 已由整体级 r2-C1 改固定宽 cell 排布——原「整行占满可用宽」的
        // 横排行为会把宿主可用宽推宽 70px，见 gallery.rs 该行坑注）；
        // 迭代㉚ CommandBar 两节（bar 内嵌含溢出 + view 浮层）预估增量
        // ≈700px + 余量 → 4600（㉙ review-code r1 M-3——gallery 加节前
        // 窗高先行上调，nav 末项行矩形已贴窗底零容忍）；迭代㉞ Pivot 节
        // （钉高 84 宿主）入 gallery 后窗高维持 4600——钉高前 pivot 内容
        // 面板 fill-height 曾把尾部推出窗底（实测内容底 4628 > 4584），
        // pivot_section 钉高后恢复贴底形态，nav 末项 4392.25 完整入图；
        // 迭代㉟ NavigationBar 节（钉高 378 宿主）入 gallery 实测 nav 末项
        // 4392.25→4802.25（加节消耗恰 410）触发守卫 → 窗高 4600→5010
        // （恰补加节消耗，末项余量 ≈208 与加节前一致，NavigationView
        // pane 形态恢复），nav 演示组与 NavigationView 尾部完整入图。
        // 窗几何现走 smoke_budget 表（决策 D10：兜底 (640, 5010)——迭代㉟
        // 随 NavigationBar 节上调；系统模式 (640, 5170)——S5 实测回填：nav
        // 末项 4963.1875（窗无关恒值）+ 余量 206.8125 对齐内置哨兵，依据见
        // common::smoke_budget 注与 10-mechanics §7——快照窗与守卫测窗同源）
        .with_size({
            let (w, h) = common::smoke_budget();
            egui::vec2(w, h)
        })
        .allow_missing_glyphs()
        // slider 无文本参数（name 由调用方外部标注），kittest 可访问性名检查
        // 对 input 类角色必触发——gallery 收编滑块后随组件加豁免（同
        // tests/slider.rs 注）
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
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
