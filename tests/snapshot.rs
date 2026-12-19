//! 快照冒烟测试：gallery UI 的像素回归锚。
//!
//! 确定性来源：
//! - egui 内置字体（同版本字节恒定，不装系统字体）
//! - 中文文案无内置字形，显式 `.allow_missing_glyphs()` 渲染为替换形（确定，不 panic）
//! - Style 走 `with_context_setup` 安装（kittest 指定路径，不晚于首帧布局）
//! - kittest 钉死 pixels_per_point / 主题 / OS 因素；基准图入库，改动即红灯
mod common;

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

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
                    // 4600→5010 上调后恢复贴底形态；迭代㊱ BreadcrumbBar 节
                    // （横排自然高——无钉高无 fill-height 形态）入 gallery
                    // 实测 nav 末项 4802.25→4922.25（加节消耗恰 120）守卫
                    // 未触发——窗高 5010 维持、余量 87.75；迭代㊲
                    // ToggleButton 节（按钮区紧后交互行 + disabled 两档行
                    // ——自然高）入 gallery 实测 nav 末项 4922.25→5026.25
                    // （加节消耗恰 104，两模式消耗逐值相同）触发本守卫——
                    // 窗高 5010→5114 上调后恢复贴底形态（两窗同调 +104，
                    // 余量各自还原加节前水平 87.75 / 247.75，主控批准）；
                    // 迭代㊲ PillButton 节（ToggleButton 节紧后同构节——
                    // 自然高）入 gallery 实测 nav 末项 5026.25→5130.25
                    // （加节消耗恰 104 与 TB 节同值，两模式 nav 末项同值）
                    // 触发本守卫——窗高 5114→5218 上调后恢复贴底形态
                    // （两窗同调 +104，余量各自还原加节前水平 87.75 /
                    // 247.75，主控批准）；迭代㊳ EditableComboBox 节（combo
                    // 行紧后交互行 + disabled 两档行——自然高）入 gallery
                    // 实测 nav 末项 5130.25→5234.25（加节消耗恰 104 与
                    // TB/PB 节同值，两模式 nav 末项同值）触发本守卫——
                    // 窗高 5218→5322 上调后恢复贴底形态（两窗同调 +104，
                    // 余量各自还原加节前水平 87.75 / 247.75，主控批准）；
                    // 迭代㊴ PipsPager 节（breadcrumb 节紧后三载体）入
                    // gallery 实测 nav 末项 5234.25→5454.25（加节消耗
                    // 恰 220，两模式同值）触发本守卫——窗高 5322→5542
                    // 上调后恢复贴底形态（两窗同调 +220，余量各自还原
                    // 加节前水平 87.75 / 247.75，主控批准）；迭代㊵
                    // ScrollViewer 节（pips 节紧后三载体）入 gallery
                    // 实测 nav 末项 5454.25→5858.25（加节消耗恰 404，
                    // 两模式同值）触发本守卫——窗高 5542→5946 上调后
                    // 恢复贴底形态（两窗同调 +404，余量各自还原加节前
                    // 水平 87.75 / 247.75，主控批准）；同批 t8 修复批 M2
                    // 横向载体留边 +16——nav 末项 5858.25→5874.25、余量
                    // 87.75 / 247.75→71.75 / 231.75，守卫全过窗高不调
                    // （主控裁定）；迭代㊶ NumberBox Compact 演示行再
                    // +40、窗高未调；迭代㊾ FlowLayout 节（scroll_viewer
                    // 节紧后标题 + Flow 混合演示 + Adaptive 卡片演示——
                    // 自然高）入 gallery 实测 nav 末项 5914.25→6104.25
                    // （内置模式加节消耗恰 190）触发本守卫——窗高
                    // 5946→6136 上调后恢复贴底形态（两窗同调 +190，余量
                    // 各自还原加节前水平 31.75 / 存量超窗 5.19 维持挂账，
                    // 主控批准）——内置模式 nav 末项现值 6104.25、余量
                    // 现值 31.75；系统模式沿用迭代㊷ t3-r1 存档读数
                    // 6111.19（旧窗 6106 时超 5.19），本批两窗同调 +190 至
                    // 6296，按同差口径存量 6301.19 超 6296 共 5.19 维持挂账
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

/// BreadcrumbBar gallery 两载体 salt 隔离实测（迭代㊱ BB-19/r5-I-F 承接
/// ——50-plan T3「隔离实测确认」/ M-6-3）。gallery 两载体并存是库内多
/// 实例场景（40-acceptance 夹具钉定节：测试夹具全单实例、gallery 演示
/// 面按 BB-19 短期规避通道各自互异 salt 子 Ui 隔离）——本测以 kittest
/// 驱动 gallery 实机确认隔离生效：
/// 1. 溢出载体点击 ellipsis → 下拉开层且**跨帧持续在场**（失效模式 A
///    = 无隔离时全显载体逐帧缺席清锚 `Popup::close_id` 压制溢出载体
///    弹层——下拉即开即关，本锚必红）；
/// 2. 全显载体点击首项 → 截断示范照常（回调 `truncate(i + 1)` 写回
///    `GalleryState::breadcrumb_items` 下帧生效——BB-12 数据驱动），溢
///    出随之解除（items 变短后钉宽 200 容得下——More 与下拉行双双缺席
///    ）。
///
/// 空间区隔：两载体 a11y 节点同名（同消费 `breadcrumb_items`）——溢出
/// bar 以「Navigation rect 宽 ≈ 200」识别（全显载体 = 拉伸满可用宽
/// 608）；下拉行以「Button rect 在溢出 bar 底之下」识别（弹层贴锚件
/// 下方展开——breadcrumb_bar.rs 下拉链 gap 0）；其余 gallery Button
/// （tab 页签等）全在本演示节上方，同名即含空间排除。
#[test]
fn gallery_breadcrumb_carriers_salted_isolated() {
    const PATH_ITEMS: [&str; 5] = ["此电脑", "文档", "egui-fluent2", "src", "widgets"];
    let (w, h) = common::smoke_budget();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(w, h))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut GalleryState| {
                egui::CentralPanel::default().show(ui, |ui| gallery::gallery_ui(ui, state));
            },
            GalleryState::default(),
        );
    harness.step();
    // 溢出载体 bar（钉宽 200——宽度精确匹配；gallery 另有 NavigationBar
    // 演示的窄 Navigation（宽 72）与 NavigationView pane（宽 320），不能
    // 用「宽 < 300」宽松过滤——首跑实测踩坑）
    let overflow_bar = harness
        .get_all_by_role(Role::Navigation)
        .map(|node| node.rect())
        .find(|rect| (rect.width() - 200.0).abs() < 1.0)
        .expect("溢出载体 Navigation 在档（钉宽 200）");
    // 隔离锚①：点击 ellipsis → 下拉开层且跨帧持续在场。
    // "More" 需空间区隔：CommandBar 演示的溢出钮（MoreButton）a11y
    // label 同为 "More"（首跑实测踩坑）——取 rect 中心落在溢出 bar 内者
    let more = harness
        .get_all_by_role(Role::Button)
        .find(|node| {
            node.accesskit_node().label().as_deref() == Some("More")
                && overflow_bar.contains(node.rect().center())
        })
        .expect("溢出载体 ellipsis 在场（五项路径在 200 宽下必溢出——前提）");
    more.click();
    // gallery 有 indeterminate progress 常驻 repaint——run() 收敛等待永
    // 不满足（gallery_layout_no_overflow 同款），统一 step 单帧推进；
    // 开层两帧（popup 首帧 sizing pass 不可见——popup.md「开 → run 收敛
    // → 断言」时序的 step 等价）
    harness.step();
    harness.step();
    let dropdown_rows = |harness: &egui_kittest::Harness<'_, GalleryState>| {
        harness
            .get_all_by_role(Role::Button)
            .filter(|node| {
                let label = node.accesskit_node().label().unwrap_or_default();
                PATH_ITEMS.contains(&label.as_str()) && node.rect().top() > overflow_bar.bottom()
            })
            .count()
    };
    assert!(
        dropdown_rows(&harness) > 0,
        "下拉开层（salt 隔离生效——失效模式 A 下全显载体逐帧清锚即开即关必空）"
    );
    harness.step();
    assert!(
        dropdown_rows(&harness) > 0,
        "下拉跨帧持续在场（不即关——BB-19 隔离验证点）"
    );
    // 隔离锚②：全显载体点击首项（「此电脑」Button 中 rect 在全显 bar
    // 内者——层开帧下拉行同名、以空间排除；全显载体拉伸满可用宽 608，
    // 宽度阈值取 500 与 NavigationView pane 320 区隔）
    let full_bar = harness
        .get_all_by_role(Role::Navigation)
        .map(|node| node.rect())
        .find(|rect| rect.width() > 500.0)
        .expect("全显载体 Navigation 在档（拉伸满可用宽）");
    let first = harness
        .get_all_by_role(Role::Button)
        .find(|node| {
            node.accesskit_node().label().as_deref() == Some("此电脑")
                && full_bar.contains(node.rect().center())
        })
        .expect("全显载体首项在档");
    first.click();
    harness.step();
    harness.step();
    // 截断示范照常：回调写回 items（原始索引 0 → truncate(1)）
    assert_eq!(
        harness.state().breadcrumb_items,
        vec!["此电脑".to_owned()],
        "点击首项 → items 截断为 [此电脑]（调用方截断示范——官方 ItemsSource 模式）"
    );
    // 溢出随之解除（BB-10 每帧重算的数据驱动实机）：溢出 bar 内 More 与
    // 下拉行双双缺席（"More" 空间区隔——CommandBar 演示的 MoreButton 同
    // 名恒在场，与溢出载体无关）
    let more_gone = !harness.get_all_by_role(Role::Button).any(|node| {
        node.accesskit_node().label().as_deref() == Some("More")
            && overflow_bar.contains(node.rect().center())
    });
    assert!(
        more_gone,
        "截断后溢出解除（items 变短后 200 宽容得下——溢出 bar 内 More 缺席）"
    );
    for name in ["文档", "egui-fluent2", "src", "widgets"] {
        assert!(
            harness
                .query_by_role_and_label(Role::Button, name)
                .is_none(),
            "截断后 {name} 节点全部消失（两载体单 items + 弹层关）"
        );
    }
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
        // pane 形态恢复）；迭代㊲ ToggleButton 节（按钮区紧后两行自然高）
        // 入 gallery 实测 nav 末项 4922.25→5026.25（加节消耗恰 104，两模式
        // 逐值相同）触发守卫 → 窗高 5010→5114（两窗同调 +104，余量各自
        // 还原加节前水平，主控批准）；迭代㊲ PillButton 节（ToggleButton
        // 节紧后同构节）入 gallery 实测 nav 末项 5026.25→5130.25（加节
        // 消耗恰 104 与 TB 节同值，两模式同值）触发守卫 → 窗高
        // 5114→5218（两窗同调 +104，余量各自还原加节前水平，主控批准）。
        // 窗几何现走 smoke_budget 表（决策 D10：兜底 (640, 6136)——迭代㉟
        // 随 NavigationBar 节上调 4600→5010、迭代㊲ 随 ToggleButton 节再调
        // 5010→5114、迭代㊲ 随 PillButton 节三调 5114→5218、迭代㊳ 随
        // EditableComboBox 节四调 5218→5322、迭代㊴ 随 PipsPager 节五调
        // 5322→5542、迭代㊵ 随 ScrollViewer 节六调 5542→5946、迭代㊾ 随
        // FlowLayout 节七调 5946→6136（内置模式加节消耗实测恰 190、nav
        // 末项 5914.25→6104.25、余量 31.75，两窗同调，主控批准）；系统模式
        // (640, 6296)——S5 实测回填基准 5170（nav 末项窗无关恒值 + 余量
        // 对齐内置哨兵），迭代㊲ 两批两窗同调 +104×2、迭代㊳ 两窗同调再
        // +104（5378→5482）、迭代㊴ 两窗同调再 +220（5482→5702）、
        // 迭代㊵ 两窗同调再 +404（5702→6106）、迭代㊾ 两窗同调再 +190
        // （6106→6296），依据见
        // common::smoke_budget 注与 10-mechanics §7——快照窗与守卫测窗同源；
        // S5 时代「系统 nav 末项比内置低 160.94」档差至迭代㊲ 实测已收敛为
        // 零（迭代㊲ 当时两模式 nav 末项同值——迭代累计漂移，非本批面，仅申报）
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

/// W1 gallery 复选框行接线（迭代㊷ CheckBox 三态复选框）：首个控件行由整行
/// 「同步」改横排五格（同步 / 三态循环 / 全选 / 选项甲 / 选项乙）后的三态接线
/// 实测。载体 = smoke 同款窗与构造（不拍快照）；gallery 有常驻重绘
/// （indeterminate progress），`run()` 不收敛——`step()` 单步推进，点一次 =
/// `click()` + `step()`（一次 step 逐事件各跑一帧、消费完全部排队事件，抬键
/// 帧内状态即到位——行后回算）。
///
/// - ⓪ 存在性：四个新标签节点在档。用 `query_by_label(..).is_some()`——红落在
///   断言失败，不落在查无节点的 panic。
/// - ①-⑤ 全选接线：子项回算父框（全选 → Some(true) / 全不选 → Some(false) /
///   其余 → None）；父框点击把新值下发两个子项；父框走两态循环入口——从
///   不确定态一击到未选、子项一步清空。父框的无障碍状态在子项点击帧仍是
///   旧值（节点按绘制时的值注册），本测只读 state。
/// - ⑥-⑦ 三态循环格：连点三次 未选 → 选中 → 不确定态，末态节点报 Mixed。
#[test]
fn gallery_checkbox_row_three_state_wiring() {
    let (w, h) = common::smoke_budget();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(w, h))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state| {
                egui::CentralPanel::default().show(ui, |ui| gallery::gallery_ui(ui, state));
            },
            GalleryState::default(),
        );
    // 首帧：布局完成、节点在档
    harness.step();

    // ⓪ 存在性
    for label in ["三态循环", "全选", "选项甲", "选项乙"] {
        assert!(
            harness.query_by_label(label).is_some(),
            "W1 ⓪ 复选框行新标签「{label}」节点应在档"
        );
    }
    // ① 开机态
    let s = harness.state();
    assert_eq!(
        s.checkbox_three_state, None,
        "W1 ① 三态循环格开机 = 不确定态"
    );
    assert_eq!(s.select_all, Some(false), "W1 ① 全选父框开机 = 未选");
    assert_eq!(
        s.select_children,
        [false, false],
        "W1 ① 两个子项开机 = 未选"
    );

    // 点一次 = click() + step()
    let click = |harness: &mut egui_kittest::Harness<'static, GalleryState>, label: &str| {
        harness.get_by_label(label).click();
        harness.step();
    };
    // ② 点「选项甲」→ 部分选中 → 父框回算 None
    click(&mut harness, "选项甲");
    let s = harness.state();
    assert_eq!(s.select_children, [true, false], "W1 ② 点「选项甲」");
    assert_eq!(s.select_all, None, "W1 ② 部分选中 → 父框 = 不确定态");
    // ③ 点「选项乙」→ 全选 → 父框 Some(true)
    click(&mut harness, "选项乙");
    let s = harness.state();
    assert_eq!(s.select_children, [true, true], "W1 ③ 点「选项乙」");
    assert_eq!(s.select_all, Some(true), "W1 ③ 全选 → 父框 = 选中");
    // ④ 点「全选」→ 父框两态循环 Some(true) → Some(false)，新值下发两个子项
    click(&mut harness, "全选");
    let s = harness.state();
    assert_eq!(s.select_all, Some(false), "W1 ④ 点「全选」→ 父框 = 未选");
    assert_eq!(
        s.select_children,
        [false, false],
        "W1 ④ 父框新值下发两个子项"
    );
    // ⑤ 再勾「选项甲」→ 父框 None；点「全选」→ 不确定态一击到未选、子项清空
    click(&mut harness, "选项甲");
    assert_eq!(
        harness.state().select_all,
        None,
        "W1 ⑤ 点「选项甲」→ 父框 = 不确定态"
    );
    click(&mut harness, "全选");
    let s = harness.state();
    assert_eq!(s.select_all, Some(false), "W1 ⑤ 点「全选」→ 父框 = 未选");
    assert_eq!(
        s.select_children,
        [false, false],
        "W1 ⑤ 不确定态一步清空子项"
    );

    // ⑥ 点「三态循环」三次：未选 → 选中 → 不确定态
    click(&mut harness, "三态循环");
    assert_eq!(
        harness.state().checkbox_three_state,
        Some(false),
        "W1 ⑥ 三态循环格第 1 次"
    );
    click(&mut harness, "三态循环");
    assert_eq!(
        harness.state().checkbox_three_state,
        Some(true),
        "W1 ⑥ 三态循环格第 2 次"
    );
    click(&mut harness, "三态循环");
    assert_eq!(
        harness.state().checkbox_three_state,
        None,
        "W1 ⑥ 三态循环格第 3 次"
    );
    // ⑦ 末态「三态循环」节点报 Mixed
    let toggled = harness.get_by_label("三态循环").accesskit_node().toggled();
    assert_eq!(
        toggled,
        Some(egui::accesskit::Toggled::Mixed),
        "W1 ⑦ 末态「三态循环」节点 toggled()"
    );
}

/// C2 gallery 全图无 egui ID 冲突警告形状（两多行框缺省 ScrollArea id
/// 撞号的语义面锚点——不依赖字体像素，不写死坐标）。
#[test]
fn gallery_emits_no_scroll_area_id_clash_warning() {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            egui::Shape::Vec(inner) => {
                for s in inner {
                    walk(s, out);
                }
            }
            _ => {}
        }
    }
    let (w, h) = common::smoke_budget();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(w, h))
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state| {
                egui::CentralPanel::default().show(ui, |ui| gallery::gallery_ui(ui, state));
            },
            GalleryState::default(),
        );
    harness.input_mut().time = Some(1.0);
    harness.step();
    let mut texts = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut texts);
    }
    let warnings: Vec<String> = texts
        .into_iter()
        .filter(|text| text.contains("use of ") || text.starts_with('\u{1F525}'))
        .collect();
    assert!(
        warnings.is_empty(),
        "gallery 不应出现 egui ID 冲突警告形状：{warnings:?}"
    );
}
