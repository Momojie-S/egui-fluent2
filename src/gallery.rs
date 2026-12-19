//! demo 窗口与快照测试共用的 UI 渲染入口（demo 材质，非公共 API）。
//!
//! 组件随迭代逐个往 [`gallery_ui`] 里填充，状态统一收在 [`GalleryState`]；
//! demo 窗口与 `tests/snapshot.rs` 都只走这一个函数，保证两者看到的是同一份 UI。
//!
//! 布局纪律：尾部恰好一个「占满剩余高」的容器组件（现役 =
//! NavigationView）。TabView 与 NavigationView 的内容区都是 fill-height
//! 容器（tab_view 连内容区封装 / nav 内容区直填窗底）——纵向 demo 流里
//! 紧随其后的组件会被推出窗底（smoke 钉窗后必裁），TabView demo 因此
//! 各自宿主在钉高子区呈现完整形态。

use egui::{Align, Layout, Pos2, Rect, Ui, UiBuilder, pos2, vec2};

use crate::InfoBarSeverity;
use crate::TabItem;
use crate::ToastPosition;

/// combo 演示的选项值（gallery 本地类型——20-api「gallery 连带（非破坏）」）
#[derive(PartialEq, Clone)]
pub enum ComboChoice {
    Red,
    Green,
    Blue,
}

/// gallery 各控件共享的状态袋（demo 与快照测试各持一份）
pub struct GalleryState {
    pub checkbox: bool,
    /// ToggleSwitch 演示当前开关态
    pub toggle_on: bool,
    /// SettingCard Content 槽右缘纯开关持态（紧凑迭代装配演示①——与顶部
    /// 开关演示分开持态）
    pub card_switch_on: bool,
    /// 行内并排纯开关持态（紧凑迭代装配演示②）
    pub inline_switch_on: bool,
    /// radio_value 组当前选中项（0/1/2 = 选项 A/B/C）
    pub radio: i32,
    /// combo 演示当前选中项
    pub combo_choice: Option<ComboChoice>,
    /// SettingCard 静态卡 Content 槽 combo 的选中值（与顶部 combo 演示分开
    /// 持态——两个下拉互不同步）
    pub card_combo_choice: Option<ComboChoice>,
    /// 文本框内容
    pub text: String,
    /// 多行文本框内容（无封顶演示行——高度动画键入流载体）
    pub ml_text: String,
    /// slider 当前值
    pub slider_value: f32,
    /// flyout 演示层开关（调用方持态）
    pub flyout_open: bool,
    /// flyout 演示当前档位（带方位入口的五档演示——调用方持态；默认下方左缘
    /// 对齐，与现役 flyout 的落位对照）
    pub flyout_placement: crate::FlyoutPlacement,
    /// menu_flyout 演示层开关（调用方持态）
    pub menu_open: bool,
    /// menu 勾选项演示持态（迭代⑳——MenuItem .checked 翻转态实机）
    pub menu_checked: bool,
    /// DropDownButton 演示层开关（迭代㉓——调用方持态，DD-3 编排契约）
    pub drop_down_open: bool,
    /// EditMenu 演示层开关（迭代㉓——调用方持态，EM-6 右键探针置位）
    pub edit_menu_open: bool,
    /// EditMenu 演示最近动作显示（迭代㉓——信号面实机载体；执行权归调用方，
    /// demo 以显示行代执行通道）
    pub edit_menu_last_action: Option<crate::EditAction>,
    /// InfoBar 演示层开关（调用方持态——官方 IsOpen 直译；默认 false 与官方
    /// IsOpen 默认一致）
    pub infobar_open: bool,
    /// InfoBar 演示当前严重级别（四档切换）
    pub infobar_severity: InfoBarSeverity,
    /// SettingsExpander 演示展开态（调用方持——官方 IsExpanded DP 直译）
    pub expander_open: bool,
    /// SettingsExpander header Content 槽开关持态（与顶部开关演示分开持态）
    pub expander_toggle_on: bool,
    /// expander items 闭包内 InfoBar 演示行 open（官方 ItemsHeader 槽的
    /// 闭包等效写法演示；默认 true 使演示行首帧可见、点 ✕ 可关）
    pub expander_infobar_open: bool,
    /// TabView 演示的动态页签集（on_close 删项 / on_add 追加项闭环演示
    /// ——官方恒有选中语义的钳制实感载体）
    pub tab_tabs: Vec<TabItem>,
    /// TabView 演示当前选中项（调用方持——官方 SelectedIndex DP 直译）
    pub tab_selected: usize,
    /// TabView on_close 回调暂存槽（回调闭包与 `tab_tabs` 借用不能共存
    /// ——demo 用暂存槽在 `tab_view` 返回后删项）
    pub tab_close_pending: Option<usize>,
    /// TabView on_add 回调暂存计数（同上——返回后追加页签）
    pub tab_add_pending: usize,
    /// TabView SizeToContent 对比组的选中项（静态项集、无增删）
    pub tab_static_selected: usize,
    /// NavigationView 演示 pane 开合态（调用方持——官方 IsPaneOpen DP 直译；
    /// 默认 true 与官方默认一致）
    pub nav_pane_open: bool,
    /// NavigationView 演示当前选中路径（调用方持——官方 indexPath 直译；
    /// 越界路径控件每帧清空写回，勿缓存副本）
    pub nav_selected: Vec<usize>,
    /// ContentDialog 演示开合态（调用方持——官方 ShowAsync 每帧立即式化）
    pub dialog_open: bool,
    /// ContentDialog 演示结果显示（官方 Closed 回调直译暂存槽）
    pub dialog_result: Option<crate::ContentDialogResult>,
    /// number_box Hidden 演示行当前值（None 联动/清除/非法回退演示载体）
    pub number_box_value: Option<f64>,
    /// number_box Inline 演示行当前值（range+wrap+步进演示载体）
    pub number_box_inline_value: Option<f64>,
    /// number_box Compact 演示行当前值（迭代㊶——聚焦弹层演示载体：value 5
    /// 起步，步到上端 10 见弹层上钮端点禁用）
    pub number_box_compact_value: Option<f64>,
    /// radio_selected 演示行持态（bool 入口演示载体）
    pub radio_bool: bool,
    /// 裸 text_edit 演示行内容（无 hint 形态演示载体）
    pub text_plain: String,
    /// slider_stepped 演示行当前值（步进吸附演示载体）
    pub slider_stepped_value: f32,
    /// SplitButton 演示层开关（迭代㉒——调用方持态，SB-1/SB-10 编排契约）
    pub split_open: bool,
    /// AutoSuggestBox 演示文本（迭代㉒——调用方持权威文本，ASB-1）
    pub asb_text: String,
    /// 密码框演示文本（迭代㉕——调用方持权威文本，PW-1 家族惯例）
    pub password: String,
    /// 密码框显隐持久档（迭代㉕——调用方持权威态，PW-1 释放写回契约载体）
    pub password_reveal_visible: bool,
    /// 搜索框演示文本（迭代㉗——调用方持权威文本）
    pub search_text: String,
    /// 搜索框最近提交回显（迭代㉗——search/cleared 信号演示载体：search
    /// 置 Some(trim 文本)、cleared 置 None）
    pub search_echo: Option<String>,
    /// 预装档开关卡持态（迭代㉖——立即式写回载体）
    pub preset_switch_on: bool,
    /// 预装档滑杆卡当前值（迭代㉖——值标签实时刷新载体）
    pub preset_range_value: f32,
    /// 预装档下拉卡选中值（迭代㉖——立即式每帧读载体）
    pub preset_combo_choice: Option<ComboChoice>,
    /// CommandBar 内嵌档开合（迭代㉚——MoreButton 点击翻转载体，消费方持态）
    pub command_bar_open: bool,
    /// CommandBar 内嵌档最近动作显示（迭代㉚——令牌动作通道实机载体）
    pub command_bar_last: Option<&'static str>,
    /// CommandBarView 浮层开合（迭代㉚——入口钮点击翻转载体，消费方持态）
    pub command_bar_view_open: bool,
    /// CommandBarView 浮层最近动作显示（迭代㉚——令牌动作通道实机载体）
    pub command_bar_view_last: Option<&'static str>,
    /// TeachingTip 演示开合态（迭代㉜——Target 锚定钮翻转载体，调用方持）
    pub teaching_tip_open: bool,
    /// TeachingTip 方位抽验档位（迭代㉜——抽验入口切换载体，调用方持）
    pub teaching_tip_placement: crate::TipPlacement,
    /// TeachingTip 非目标模式演示开合态（迭代㉜——调用方持）
    pub teaching_tip_untargeted_open: bool,
    /// StateToolTip 演示状态（迭代㉜——构造即加载态；None = 未开始；
    /// finished 后置 None 闭环）
    pub state_tip: Option<crate::StateTipState>,
    /// Segmented Default 档演示选中态（迭代㉝——调用方持 `Option<usize>`
    /// 官方初始直译；「无选中」切换钮写 None 演示 none-selected 态）
    pub seg_selected: Option<usize>,
    /// Segmented Button 档演示选中态（迭代㉝——与 Default 组分开持态）
    pub seg_button_selected: Option<usize>,
    /// Segmented 等宽档演示选中态（迭代㉝——equal_width(true) 拉伸组独立
    /// 持态；50-plan T4 字段面最小扩展——第三演示组独立交互的必要）
    pub seg_eq_selected: Option<usize>,
    /// Pivot 演示当前选中项（迭代㉞——调用方持，官方 SelectedIndex DP
    /// 直译；初始 0 = 官方初始第 0 项直译）
    pub pivot_selected: usize,
    /// NavigationBar 演示当前选中项（迭代㉟——调用方持，跨两区连续索引
    /// `Option<usize>` 直译；初始 None = qfw `_currentRouteKey=None` 直译）
    pub nav_bar_selected: Option<usize>,
    /// NavigationBar 演示最近回调索引（迭代㉟——`on_invoke` 恒发回显槽，
    /// command_bar_last 先例同款：selectable=false 项只回调不换选 / footer
    /// 项跨区回调 / 已选再点恒发三类回调通道的实机载体）
    pub nav_bar_last_invoke: Option<usize>,
    /// BreadcrumbBar 演示路径（迭代㊱——调用方持路径数据，官方
    /// ItemsSource 模式直译；初始五层路径，点击截断示范的数据载体：
    /// 全显载体回调 `truncate(i + 1)` 截断、溢出载体与全显载体每帧
    /// 同源重读 = 数据变更即时生效）
    pub breadcrumb_items: Vec<String>,
    /// ToggleButton 演示当前选中态（迭代㊲——调用方持 `&mut bool`
    /// 家族统一口径；默认 false = 官方 IsChecked 默认直译）
    pub toggle_button_on: bool,
    /// PillButton 演示当前选中态（迭代㊲——调用方持 `&mut bool` 家族
    /// 统一口径；默认 true = 与 toggle_button_on 异值，两件初始态演示
    /// 面互补——rest 未选中与选中两观感开机即见）
    pub pill_button_on: bool,
    /// ToggleButton 节图标档混排钮持态（迭代㊸——交互行内联的图标 + 文字
    /// 钮；默认 false = 未选中观感开机即见）
    pub tb_icon_on: bool,
    /// ToggleButton 节图标档纯图标钮持态（迭代㊸——默认 true = 与
    /// tb_icon_on 异值，未选中 / 选中两观感开机即见）
    pub tb_icon_only_on: bool,
    /// PillButton 节图标档混排钮持态（迭代㊸——默认 false）
    pub pb_icon_on: bool,
    /// PillButton 节图标档纯图标钮持态（迭代㊸——默认 true = 与
    /// pb_icon_on 异值，未选中 / 选中两观感开机即见）
    pub pb_icon_only_on: bool,
    /// EditableComboBox 演示选中值（迭代㊳——双轨值模型之选中轨，调用
    /// 方持权威值；默认 None = placeholder hint 形态开机即见）
    pub editable_combo_choice: Option<ComboChoice>,
    /// EditableComboBox 演示文本（迭代㊳——双轨值模型之文本轨，调用方
    /// 持权威文本；默认空串，与 `editable_combo_choice: None` 同刻各给
    /// = 双轨初始一致契约）
    pub editable_combo_text: String,
    /// PipsPager 演示当前选中页（迭代㊴——调用方持权威值，官方
    /// SelectedPageIndex 直译；三载体共用一份——水平溢出/竖直/VOnPO
    /// 单状态多视图联动 = 演示语义本体，越界每帧 clamp 到 pages−1 即
    /// 官方 clamp 实机；默认 0 = 官方初始第 0 项直译）
    pub pager_selected: usize,
    /// PipsPager 演示页数（迭代㊴——三载体共用页数驱动，加减钮可调
    /// 1..=12；默认 5 与官方 MaxVisiblePips 默认值同值——开机
    /// 水平/VOnPO 载体无溢出（可见数 = 页数），调到 >5 才现溢出滚动）
    pub pager_pages: usize,
    /// 三态循环复选框演示当前值（迭代㊷——调用方持 `Option<bool>`，官方
    /// IsChecked 可空直译；默认 None = 不确定态开机即见）
    pub checkbox_three_state: Option<bool>,
    /// 「全选」父框演示当前值（迭代㊷——每帧由两个子项回算：全选 →
    /// Some(true) / 全不选 → Some(false) / 其余 → None；父框走两态循环
    /// 入口，用户点击只在 Some(true) / Some(false) 间切换，None 只由回算产生）
    pub select_all: Option<bool>,
    /// 「全选」的两个子项复选框持态（迭代㊷——「选项甲」「选项乙」）
    pub select_children: [bool; 2],
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            checkbox: false,
            toggle_on: false,
            card_switch_on: false,
            inline_switch_on: false,
            radio: 0,
            combo_choice: None,
            card_combo_choice: None,
            text: String::new(),
            ml_text: String::new(),
            slider_value: 0.0,
            flyout_open: false,
            flyout_placement: crate::FlyoutPlacement::BottomEdgeAlignedLeft,
            menu_open: false,
            menu_checked: false,
            drop_down_open: false,
            edit_menu_open: false,
            edit_menu_last_action: None,
            infobar_open: false,
            infobar_severity: InfoBarSeverity::default(),
            expander_open: false,
            expander_toggle_on: false,
            expander_infobar_open: true,
            tab_tabs: vec![
                TabItem::new("文档").icon(crate::icon::PAGE),
                TabItem::new("编辑"),
                TabItem::new("预览").closable(false),
            ],
            tab_selected: 0,
            tab_close_pending: None,
            tab_add_pending: 0,
            tab_static_selected: 0,
            nav_pane_open: true,
            nav_selected: vec![0],
            dialog_open: false,
            dialog_result: None,
            number_box_value: Some(8080.0),
            number_box_inline_value: Some(1.0),
            number_box_compact_value: Some(5.0),
            radio_bool: false,
            text_plain: String::new(),
            slider_stepped_value: 50.0,
            split_open: false,
            asb_text: String::new(),
            password: String::new(),
            password_reveal_visible: false,
            search_text: String::new(),
            search_echo: None,
            preset_switch_on: false,
            preset_range_value: 50.0,
            preset_combo_choice: None,
            command_bar_open: false,
            command_bar_last: None,
            command_bar_view_open: false,
            command_bar_view_last: None,
            teaching_tip_open: false,
            teaching_tip_placement: crate::TipPlacement::Top,
            teaching_tip_untargeted_open: false,
            state_tip: None,
            seg_selected: Some(0),
            seg_button_selected: Some(0),
            seg_eq_selected: Some(0),
            pivot_selected: 0,
            nav_bar_selected: None,
            nav_bar_last_invoke: None,
            breadcrumb_items: vec![
                "此电脑".to_owned(),
                "文档".to_owned(),
                "egui-fluent2".to_owned(),
                "src".to_owned(),
                "widgets".to_owned(),
            ],
            toggle_button_on: false,
            pill_button_on: true,
            tb_icon_on: false,
            tb_icon_only_on: true,
            pb_icon_on: false,
            pb_icon_only_on: true,
            editable_combo_choice: None,
            editable_combo_text: String::new(),
            pager_selected: 0,
            pager_pages: 5,
            checkbox_three_state: None,
            select_all: Some(false),
            select_children: [false; 2],
        }
    }
}

/// number_box 三档演示行（stage2 装配；Compact 行迭代㊶ 追加）。人验收载体
/// （40-acceptance H1/H2）：Hidden 键入/清空/非法回退 + None 联动；Inline
/// 步进钮点击与长按重复手感 / wrap 环绕 / 深浅对比；Compact 聚焦弹层开合
/// （迭代㊶ 40 §四 P1-P5：点弹层钮不关 / 长按重复 / 端点禁用 / 弹层盖住
/// 上一行）。
fn number_box_section(ui: &mut Ui, state: &mut GalleryState) {
    // Hidden 行：端口数值字段场景（value Some 起步——清空见 None 联动）
    ui.horizontal(|ui: &mut Ui| {
        ui.label("端口：");
        let _ = crate::NumberBox::new().range(0.0..=65535.0).show(
            ui,
            &mut state.number_box_value,
            "0–65535",
        );
        ui.label(format!("value：{:?}", state.number_box_value));
    });
    // Inline 行：步进演示（wrap 开——上端环绕；长按重复 0.4s/0.06s 实机手感）
    ui.horizontal(|ui: &mut Ui| {
        ui.label("步进（wrap）：");
        let _ = crate::NumberBox::new()
            .range(0.0..=10.0)
            .spin_button_placement(crate::NumberBoxSpinButtonPlacement::Inline)
            .wrap(true)
            .show(ui, &mut state.number_box_inline_value, "0–10");
        ui.label(format!("value：{:?}", state.number_box_inline_value));
    });
    // Compact 行：聚焦弹层演示（range 0–10 不环绕——value 5 起步，步到上端
    // 10 见弹层上钮端点禁用；未聚焦见右缘指示符）。置于 Inline 行之后：
    // 聚焦时弹层上伸盖住上一行（官方同构浮层），该节在 gallery 中部不贴窗顶
    ui.horizontal(|ui: &mut Ui| {
        ui.label("紧凑：");
        let _ = crate::NumberBox::new()
            .range(0.0..=10.0)
            .spin_button_placement(crate::NumberBoxSpinButtonPlacement::Compact)
            .show(ui, &mut state.number_box_compact_value, "0–10");
        ui.label(format!("value：{:?}", state.number_box_compact_value));
    });
}

/// tooltip 三档演示行（迭代⑱ 装配）。人验收载体（40-acceptance H1/H2）：
/// 短文本 Top 档 / 长文本 320 换行 / Bottom 档翻面；0.8s 首显与 grace
/// 快速重显手感；icon_button 行换肤核对（tip 走 Fluent 弹层档——聚焦
/// 亦显，键盘 Tab 到钮上即弹）；disabled 行 opt-in 变体核对（迭代㉙——
/// disabled 控件悬停弹，0.8s 首显手感与现役档同源）。
fn tooltip_section(ui: &mut Ui) {
    ui.horizontal(|ui: &mut Ui| {
        ui.label("悬停我：");
        let resp = ui.button("短文本（上方档）");
        crate::tooltip(&resp, "这是一个悬停提示");
        let resp_long = ui.button("长文本（320 换行）");
        crate::tooltip(
            &resp_long,
            "两步验证开启后，登录时除密码外还需要输入手机上生成的动态验证码；\
             丢失手机或更换号码时，可以使用预先保存的恢复代码登录账户",
        );
        let resp_bottom = ui.button("下方档");
        crate::tooltip_bottom(&resp_bottom, "弹层显示在锚件下方");
    });
    ui.horizontal(|ui: &mut Ui| {
        ui.label("图标钮 tip（Fluent 弹层档）：");
        let _ = crate::icon_button(ui, crate::icon::REFRESH, 13.0, "刷新列表");
        ui.label("（悬停或 Tab 聚焦即显）");
    });
    // disabled 行（迭代㉙ opt-in 变体演示位——人验收载体）：disabled 钮
    // 悬停 0.8s 弹（`tooltip_on_disabled` Top 档）+ `tooltip_bottom_on_disabled`
    // bottom 档对照；现役 tooltip 三档演示行不动（默认路径零扰动对照）
    ui.horizontal(|ui: &mut Ui| {
        ui.label("disabled 悬停（opt-in 变体）：");
        ui.add_enabled_ui(false, |ui| {
            let resp = ui.button("禁用钮（上方档）");
            crate::tooltip_on_disabled(&resp, "禁用控件的悬停提示");
            let resp_bottom = ui.button("禁用钮（下方档）");
            crate::tooltip_bottom_on_disabled(&resp_bottom, "弹层显示在锚件下方");
        });
        ui.label("（0.8s 首显）");
    });
}

/// CommandBar 内嵌档演示行（迭代㉚装配）。人验收载体（40-acceptance）：
/// Compact 闭合 48（MoreButton 点按翻转显标签 48→64 的动画节奏与手感）/
/// 溢出菜单开合（secondary 两项 + 主区右对齐形态）/ 令牌动作通道（最近
/// 动作显示行回显）/ 深浅切换对照。
fn command_bar_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("CommandBar（内嵌档）:");
    ui.horizontal(|ui: &mut Ui| {
        ui.label("最近动作：");
        ui.label(state.command_bar_last.unwrap_or("—"));
    });
    let mut ids: Vec<crate::CommandButtonId> = Vec::new();
    let resp = crate::command_bar(
        ui,
        &mut state.command_bar_open,
        crate::LabelPosition::Bottom,
        crate::ClosedDisplayMode::Compact,
        |bar: &mut crate::CommandBarUi<'_>| {
            ids.push(bar.button(crate::CommandButton::new(crate::icon::ADD, "新建")));
            ids.push(bar.button(crate::CommandButton::new(crate::icon::EDIT, "编辑")));
            ids.push(bar.button(crate::CommandButton::new(crate::icon::COPY, "复制")));
            bar.separator();
            bar.content(|ui: &mut Ui| {
                ui.label("内容区");
            });
            ids.push(bar.secondary(crate::CommandButton::new(crate::icon::DELETE, "删除")));
            ids.push(bar.secondary(crate::CommandButton::new(crate::icon::SETTINGS, "设置")));
        },
    );
    // 令牌动作通道（CB-12）：主区态与溢出态同轨——最近动作显示行回显
    let names = ["新建", "编辑", "复制", "删除", "设置"];
    for (id, name) in ids.iter().zip(names) {
        if resp.clicked(*id) {
            state.command_bar_last = Some(name);
        }
    }
}

/// CommandBarView 浮层档演示行（迭代㉚装配）。人验收载体（40-acceptance）：
/// 入口钮开合（light dismiss 写回持态手感）/ 恒紧凑档形态（36×34 图标 14
/// 与内嵌档 Compact 的形态差异可辨）/ 溢出菜单双层编排（菜单选完浮层留、
/// Escape 逐层）/ 令牌动作通道回显。
fn command_bar_view_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("CommandBarView（浮层档）:");
    ui.horizontal(|ui: &mut Ui| {
        let anchor = ui.button("工具");
        if anchor.clicked() {
            state.command_bar_view_open = !state.command_bar_view_open;
        }
        ui.label("最近动作：");
        ui.label(state.command_bar_view_last.unwrap_or("—"));
        let mut ids: Vec<crate::CommandButtonId> = Vec::new();
        let resp = crate::command_bar_view(
            ui,
            &anchor,
            &mut state.command_bar_view_open,
            |bar: &mut crate::CommandBarUi<'_>| {
                ids.push(bar.button(crate::CommandButton::new(crate::icon::SEARCH, "搜索")));
                ids.push(bar.button(crate::CommandButton::new(crate::icon::EDIT, "编辑")));
                ids.push(bar.secondary(crate::CommandButton::new(crate::icon::DELETE, "删除")));
                ids.push(bar.secondary(crate::CommandButton::new(crate::icon::SETTINGS, "设置")));
            },
        );
        let names = ["搜索", "编辑", "删除", "设置"];
        if let Some(resp) = resp {
            for (id, name) in ids.iter().zip(names) {
                if resp.clicked(*id) {
                    state.command_bar_view_last = Some(name);
                }
            }
        }
    });
}

/// TeachingTip 两模式演示行（迭代㉜装配）。人验收载体（40-acceptance）：
/// Target 锚定开层（尾指目标、贴缘落位）/ 方位抽验（四主档循环切换、
/// 落位随手改）/ 非目标模式（无锚挂窗底居中）/ ✕ 与点外关闭 / action 钮
/// 留存。快照默认闭合态——开态由组件快照驱动（50-plan T5 口径）。
fn teaching_tip_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("TeachingTip:");
    ui.horizontal(|ui: &mut Ui| {
        // 方位抽验入口：四主档循环（点击切档，教学气泡随手改锚）
        let next = match state.teaching_tip_placement {
            crate::TipPlacement::Top => crate::TipPlacement::Bottom,
            crate::TipPlacement::Bottom => crate::TipPlacement::Left,
            crate::TipPlacement::Left => crate::TipPlacement::Right,
            _ => crate::TipPlacement::Top,
        };
        let label = match state.teaching_tip_placement {
            crate::TipPlacement::Top => "上",
            crate::TipPlacement::Bottom => "下",
            crate::TipPlacement::Left => "左",
            _ => "右",
        };
        if ui.button(format!("方位（{label}）")).clicked() {
            state.teaching_tip_placement = next;
        }
        let anchor = ui.button("开 TeachingTip");
        if anchor.clicked() {
            state.teaching_tip_open = !state.teaching_tip_open;
        }
        let tip = crate::TeachingTip::new("教学气泡")
            .placement(state.teaching_tip_placement)
            .content("教学内容——气泡随方位抽验档位改锚落位")
            .action("知道了");
        let _ = tip.show(ui, Some(&anchor), &mut state.teaching_tip_open);
    });
    // 非目标模式行：无锚件挂窗。与 preferred 无关的是**生效择位**（判据
    // 只有装不下、生效档恒 Bottom——r4 M-25）；落位恰按 preferred 直取
    // 公式（Auto≡Bottom ⇒ 窗底居中——cpp PositionUntargetedPopup 同构）
    ui.horizontal(|ui: &mut Ui| {
        if ui.button("非目标模式").clicked() {
            state.teaching_tip_untargeted_open = !state.teaching_tip_untargeted_open;
        }
        let tip = crate::TeachingTip::new("非目标教学气泡")
            .content("无锚件挂窗——恒窗底居中，✕ 或点外关闭");
        let _ = tip.show(ui, None, &mut state.teaching_tip_untargeted_open);
    });
}

/// StateToolTip 全周期演示行（迭代㉜装配）。人验收载体（40-acceptance）：
/// 加载 spinner 步进旋转 → 完成对勾驻留 1s → 淡出自毁闭环 / ✕ 手动关
/// 直隐 / 右上常驻浮层观感（演示位右上）。快照默认未开始（None）——
/// 状态由组件快照钉 time 驱动（50-plan T5 口径）。
fn state_tool_tip_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("StateToolTip（加载 → 完成 → 消失全周期）:");
    ui.horizontal(|ui: &mut Ui| {
        let now = ui.ctx().input(|i| i.time);
        if ui.button("开始任务").clicked() && state.state_tip.is_none() {
            state.state_tip = Some(crate::StateTipState::new(now));
        }
        if ui.button("完成").clicked()
            && let Some(s) = state.state_tip.as_mut()
        {
            s.set_done(now);
        }
        ui.label("（spinner 步进旋转 → 对勾驻留 1s → 淡出自毁）");
    });
    if let Some(s) = state.state_tip.as_mut() {
        // 浮层不占布局流——演示位右上（屏幕坐标直给，qfw 右上角常驻对位）
        let win = ui.ctx().content_rect();
        crate::state_tool_tip(
            ui,
            pos2(win.right() - 280.0, win.top() + 8.0),
            s,
            "正在同步",
            "云端保存中…",
        );
        // 自毁闭环：终态后清袋（finished 契约的调用方用法演示）
        if s.finished() {
            state.state_tip = None;
        }
    }
}

/// Segmented 三组演示行（迭代㉝装配）。人验收载体（40-acceptance）：Default
/// 档切选（pill 伸缩随选 + 83ms 淡变手感）/ none-selected 切换钮（官方初始
/// 态——全项 rest 实感）/ Button 档（filled accent 切换）/ 等宽档拉伸
/// （equal_width(true) 占满可用宽均分——窗口拖窄见均分压缩）/ 深浅切换。
/// 三组共用不等长标签三件（与断言/快照同源）；图标项仅 Default 档组
/// ——Button 档与等宽档为纯文本项。
fn segmented_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("Segmented:");
    // Default 档：pill 伸缩三层选中指示实机 + none-selected 切换钮
    ui.horizontal(|ui: &mut Ui| {
        let mut selected = state.seg_selected;
        let _ = crate::Segmented::new([
            crate::SegmentedItem::new("日").icon(crate::icon::PAGE),
            crate::SegmentedItem::new("周视图"),
            crate::SegmentedItem::new("月视图长标签"),
        ])
        .show(ui, &mut selected);
        state.seg_selected = selected;
        if ui.button("无选中").clicked() {
            state.seg_selected = None;
        }
    });
    // Button 档：filled accent 底块即选中指示（无 pill 无描边）
    ui.horizontal(|ui: &mut Ui| {
        let mut selected = state.seg_button_selected;
        let _ = crate::Segmented::new([
            crate::SegmentedItem::new("日"),
            crate::SegmentedItem::new("周视图"),
            crate::SegmentedItem::new("月视图长标签"),
        ])
        .style(crate::SegmentedStyle::Button)
        .show(ui, &mut selected);
        state.seg_button_selected = selected;
    });
    // 等宽档：占满可用宽均分（EqualPanel Stretch 直译——窗口拖窄压缩演示）
    let mut seg_eq_selected = state.seg_eq_selected;
    let _ = crate::Segmented::new([
        crate::SegmentedItem::new("日"),
        crate::SegmentedItem::new("周视图"),
        crate::SegmentedItem::new("月视图长标签"),
    ])
    .equal_width(true)
    .show(ui, &mut seg_eq_selected);
    state.seg_eq_selected = seg_eq_selected;
}

/// Pivot 演示节（迭代㉞）。四段不等长标题（官方 EMAIL 样例域自定中文段
/// ——非逐字对照：vendored 官方样例四段 All/Unread/Flagged/Urgent 直译
/// 「未读/紧急」同 2 字，与「不等长」钉定冲突，仅 Flagged≈星标邮件 语义
/// 对应；s4-r1 M-s4-1 勘正，24px 标题自然宽逐项伸展）+ 内容页按段短文本
/// （内容面板 12px 侧距判据载体）。人验收载体（40-acceptance #13）：
/// 点击换选 FlyIn（767ms 滑入 + 333ms 淡入、方向随换选）、键盘 ←/→
/// 换选 + 焦点随迁、Ctrl+PageUp/Down 换页、深浅切换。
fn pivot_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("Pivot:");
    // 钉高子区（84 = 标题条 48 + 内容面板展示位 36；模块文档「布局纪律」
    // ——pivot 内容面板是 fill-height 容器（max_rect 吸到可用底），纵向
    // 流里不钉高会把后继组件推出窗底——tab demo host 同款手法）
    let host = Rect::from_min_max(
        pos2(ui.cursor().left(), ui.cursor().top()),
        Pos2::new(ui.max_rect().right(), ui.cursor().top() + 84.0),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(host)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            let headers = [
                crate::PivotItem::new("收件箱"),
                crate::PivotItem::new("星标邮件"),
                crate::PivotItem::new("草稿"),
                crate::PivotItem::new("群组会议记录"),
            ];
            let pages = [
                "收件箱：三封未读",
                "星标邮件：一封置顶",
                "草稿：两份待发",
                "会议记录：上周纪要归档",
            ];
            let mut selected = state.pivot_selected;
            crate::pivot(ui, &mut selected, &headers, |ui, idx| {
                ui.label(pages[idx]);
            });
            state.pivot_selected = selected;
        },
    );
}

/// NavigationBar 演示节（迭代㉟）。栏（主区四项 + footer 两项——一
/// selectable=false）+ 右侧选中态与回调回显联动（调用方消费示范——
/// `selected` 写回与 `on_invoke` 恒发双通道，qfw demo 自配 QStackedWidget
/// 同构：内容切换归调用方）。人验收载体（40-acceptance #12）：点击换选
/// 弹性滑动动画（600ms squash-stretch 两段式——首次选中直落）、
/// selectable=false 项（帮助）点击只回调不换选、footer 项（媒体库）跨区
/// 连续索引选中、键盘 ↑/↓ 移焦 + Space 选择、深浅切换。
fn navigation_bar_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("NavigationBar:");
    // 钉高子区（378 = 主区列 249（垂直 padding 5 + 4 项×58 + 3×项间距 4）
    // + 区间距 4 + footer 列 120 + 垂直 padding 5 = 栏内容自然高恰值——
    // 两区完整形态的下限临界（区间距实距恰 4 的贴底临界形态；低于 378 进
    // 紧张 regime：footer 被下限托起、底部溢出裁剪，形态失真）。模块文档
    // 「布局纪律」——nav 栏 fill-height 吸满可用高，纵向流里不钉高会把
    // 尾部 NavigationView 推出窗底——tab_demo_host / pivot_section 同款
    // 手法）
    let host = Rect::from_min_max(
        pos2(ui.cursor().left(), ui.cursor().top()),
        Pos2::new(ui.max_rect().right(), ui.cursor().top() + 378.0),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(host)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            // horizontal_centered 而非 horizontal：后者走
            // allocate_ui_with_layout 高度预设 interact_size.y（≈18px）——
            // fill-height 栏会被钉进 18px 高的行里塌没（首版实测栏不可见，
            // 坑注）；前者分配剩余全高（initial_size = 全可用空间）——栏
            // 吸满钉定 host 高，联动 label 垂直居中于栏侧
            ui.horizontal_centered(|ui| {
                let items = [
                    crate::NavBarItem::new(crate::icon::PAGE, "主页"),
                    crate::NavBarItem::new(crate::icon::SEARCH, "搜索"),
                    crate::NavBarItem::new(crate::icon::MONITOR, "视频"),
                    crate::NavBarItem::new(crate::icon::SETTINGS, "设置"),
                ];
                let footer = [
                    crate::NavBarItem::new(crate::icon::IMPORT, "媒体库"),
                    crate::NavBarItem::new(crate::icon::INFO, "帮助").selectable(false),
                ];
                let last_invoke = &mut state.nav_bar_last_invoke;
                let _ = crate::NavBar::new(items).footer_items(footer).show(
                    ui,
                    &mut state.nav_bar_selected,
                    Some(move |k: usize| {
                        *last_invoke = Some(k);
                    }),
                );
                // 右侧联动（调用方消费示范双通道）：selected 索引读回 +
                // on_invoke 最近回调回显（恒发语义实机——含 selectable=false
                // 项与已选再点）
                ui.label(format!("selected：{:?}", state.nav_bar_selected));
                ui.label(format!(
                    "on_invoke 最近回调：{}",
                    state
                        .nav_bar_last_invoke
                        .map(|k| k.to_string())
                        .unwrap_or_else(|| "—".to_owned()),
                ));
            });
        },
    );
}

/// BreadcrumbBar 演示节（迭代㊱）。全显载体（五层路径 + 点击截断示范
/// ——回调 `truncate(i + 1)` 截断 `breadcrumb_items`、标题行路径 label
/// 联动）+ 钉宽 200 溢出载体（恒紧张 regime——ellipsis 折叠 + 下拉实机
/// ，钉宽值与 40-acceptance 溢出夹具 200 同值申报）。人验收载体
/// （40-acceptance #12）：点击回跳截断（路径缩短下帧生效）、溢出载体
/// ellipsis 开下拉 + 行点击回跳 + Escape/点外关、窗口拖窄拖宽溢出逐帧
/// 收敛/展开、键盘 ←/→/Tab/Enter、深浅切换。
///
/// **两载体各自包互异 salt 子 Ui 隔离**（`UiBuilder::id_salt`——BB-19
/// 同 id scope 单实例约束的短期规避通道，r5-I-F 库内第一手实证落点）：
/// gallery 现役手法（无 salt 子 Ui）下两载体必同 scope，全显载体每帧
/// 走 ellipsis 缺席清锚（`Popup::close_id`）会压制溢出载体的弹层（失效
/// 模式 A——下拉即开即关）；salt 互异 scope 才分叉。溢出载体共享
/// `breadcrumb_items`（截断后路径变短、溢出随之解除——BB-10 每帧重算
/// 的数据驱动实机）。本件横排自然高——无 fill-height 钉高坑
/// （navigation_bar/tab_view 对照），纵向直排。
fn breadcrumb_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.horizontal(|ui| {
        ui.label("BreadcrumbBar:");
        // 联动路径显示行（点击截断示范的消费面——每帧重读 items）
        ui.label(format!("当前路径：{}", state.breadcrumb_items.join(" / ")));
    });
    // 全显载体（salt 隔离子 Ui——与溢出载体互异，见本函数 doc）
    ui.scope_builder(
        UiBuilder::new()
            .id_salt("gallery-breadcrumb-full")
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            // 每帧从状态袋重构展示切片（官方 ItemsSource 数据驱动直译
            // ——展示切片与回调闭包各持独立借用，避免同源可变冲突）
            let display: Vec<crate::BreadcrumbItem> = state
                .breadcrumb_items
                .iter()
                .map(|s| crate::BreadcrumbItem::new(s.clone()))
                .collect();
            let items = &mut state.breadcrumb_items;
            let _ =
                crate::breadcrumb_bar(ui, &display, Some(move |i: usize| items.truncate(i + 1)));
        },
    );
    ui.label("窄容器（钉宽 200）——溢出折叠 + ellipsis 下拉：");
    // 溢出载体（钉宽 200 child Ui + 互异 salt——40 夹具同值；点击截断
    // 后 items 变短、溢出随之解除的实机载体）
    ui.scope_builder(
        UiBuilder::new()
            .id_salt("gallery-breadcrumb-overflow")
            .max_rect(Rect::from_min_size(ui.cursor().min, vec2(200.0, 30.0)))
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            let display: Vec<crate::BreadcrumbItem> = state
                .breadcrumb_items
                .iter()
                .map(|s| crate::BreadcrumbItem::new(s.clone()))
                .collect();
            let _ = crate::breadcrumb_bar(ui, &display, None::<fn(usize)>);
        },
    );
}

/// PipsPager 演示节（迭代㊴装配）。三载体共用 `pager_selected` +
/// `pager_pages` 两字段（调用方单状态多视图——一份选中值/页数喂三载体，
/// 换选联动即官方 SelectedPageIndex 写回语义的实机；页数越界每帧
/// clamp 到 pages−1 亦官方 T11 实机）。人验收载体（40-acceptance）：
/// P1 滚动动画节奏（0.25s——连续点击 pip / 首页↔末页程序跳页，中途
/// 快速换选平滑续走；页数调到 >5 现溢出滚动，9 页 = 验收文案值）/
/// P2 VOnPO 载体指针进出容器钮显隐瞬切利落 / P4 竖直载体上下钮与
/// 纵向滚动（max_visible 3 < 页数 5——开机即溢出，滚动常驻可验）。
fn pips_pager_section(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("PipsPager:");
    // 页数控制行（页数可调——加减钮钳 1..=12：下限 1 不入空态演示位
    // （空态归断言面 A6，40-acceptance），上限 12 覆盖 P1 验收文案 9 页
    // 含余量）+ 程序跳页两钮（直写 selected——官方程序置
    // SelectedPageIndex 对位，下帧 clamp + 滚动动画播放）
    ui.horizontal(|ui: &mut Ui| {
        ui.label(format!("页数：{}（三载体共用）", state.pager_pages));
        if ui.button("+").clicked() && state.pager_pages < 12 {
            state.pager_pages += 1;
        }
        if ui.button("−").clicked() && state.pager_pages > 1 {
            state.pager_pages -= 1;
        }
        if ui.button("跳首页").clicked() {
            state.pager_selected = 0;
        }
        if ui.button("跳末页").clicked() {
            state.pager_selected = state.pager_pages - 1;
        }
    });
    // 水平溢出载体（P1）：薄函数官方默认形态（水平 + max_visible 5 +
    // 双钮 Collapsed）——页数 >5 时视口溢出、选中迁移走 0.25s 滚动动画
    crate::pips_pager(ui, &mut state.pager_selected, Some(state.pager_pages));
    // 竖直载体（P4）：页数随 `pager_pages`、max_visible 3 < 页数默认
    // 5——纵向滚动开机即有；双钮 Visible 恒显（上下 chevron
    // EDDB/EDDC 竖直基准字形直绘）
    ui.horizontal(|ui: &mut Ui| {
        ui.label("竖直（双钮恒显，可见 3）：");
        let mut selected = state.pager_selected;
        let _ = crate::PipsPager::new(Some(state.pager_pages))
            .max_visible_pips(3)
            .orientation(crate::PipsPagerOrientation::Vertical)
            .previous_button_visibility(crate::PipsPagerButtonVisibility::Visible)
            .next_button_visibility(crate::PipsPagerButtonVisibility::Visible)
            .show(ui, &mut selected);
        state.pager_selected = selected;
    });
    // VOnPO 载体（P2）：双钮 VisibleOnPointerOver——指针或键盘焦点入
    // 容器钮显、出容器即隐（瞬切无渐变；占布局、显隐不抖）
    ui.horizontal(|ui: &mut Ui| {
        ui.label("双钮 VOnPO（悬停显）：");
        let mut selected = state.pager_selected;
        let _ = crate::PipsPager::new(Some(state.pager_pages))
            .previous_button_visibility(crate::PipsPagerButtonVisibility::VisibleOnPointerOver)
            .next_button_visibility(crate::PipsPagerButtonVisibility::VisibleOnPointerOver)
            .show(ui, &mut selected);
        state.pager_selected = selected;
    });
}

/// ScrollViewer 演示节（迭代㊵装配）。三载体零 GalleryState 增量——滚动
/// 状态 egui 自持不进状态袋（50-plan T8：纯展示无程序置值通道，与 pips
/// 批 pager_selected/pager_pages 两字段不同）。人验收载体（40-acceptance
/// §四）：P1 三延迟手感（纵向长列表——wheel 滚动停 2s 全隐 + 条带入带
/// 0.4s 展开 / 离带 0.5s 收回）/ P2 拖动跟手度（同载体 thumb 拖动 1:1 +
/// grab 偏移按下保形）/ P4 横向与双向排布（横向宽条带端部箭头点击通道 +
/// 双向小载体角部形态）。三载体互异 id_salt（scroll_viewer 同 ui 多实例
/// 须显式给——scroll_viewer.rs `id_salt` doc）。
fn scroll_viewer_section(ui: &mut Ui) {
    // 纵向长列表载体（P1/P2）：钉高 150 视口 + 30 行内容（自然高 ≈750，
    // 溢出比 ≈5:1——thumb 行程充分，拖动跟手与三延迟手感演示载体）；
    // auto_shrink 横轴 false——视口横轴拉满可用宽（列表形态，egui
    // auto_shrink 语义：非滚动轴随内容收缩会窄条化，横向扩满即常规列表）
    ui.label("ScrollViewer（纵向·长列表）——滚轮 / 条带悬停·拖动：");
    crate::ScrollViewer::new()
        .id_salt(egui::Id::unique("gallery-sv-vertical"))
        .auto_shrink([false, true])
        .max_height(150.0)
        .show(ui, |ui| {
            for i in 1..=30 {
                ui.label(format!("列表项 {i}"));
            }
        });
    // 横向宽条带载体（P4）：钉宽 340 视口 + 24 钮单行（自然宽 ≈1700，
    // 溢出比 ≈5:1）；默认 auto_shrink——纵轴随内容自然高（条带形态），
    // 端部箭头点击通道与条带拖动人验收载体。钮行以下留边 16（命中带宽
    // SCROLL_BAR_HIT_BAND——条浮于视口下缘内侧，消费方留边建议见
    // scroll_viewer.rs 模块 doc）：视口随内容高收缩，缺此留边时命中带
    // 盖住钮行下半 16px，点按钮下半会变成翻页而非点按钮。add_space 从
    // 游标起算——钮行后的项距已在游标内，补足至带宽须扣去
    ui.label("横向（宽条带）——端部箭头点击 / 拖动：");
    crate::ScrollViewer::new()
        .horizontal()
        .id_salt(egui::Id::unique("gallery-sv-horizontal"))
        .max_width(340.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for i in 1..=24 {
                    let _ = ui.button(format!("条目 {i}"));
                }
            });
            ui.add_space(crate::SCROLL_BAR_HIT_BAND - ui.spacing().item_spacing.y);
        });
    // 双向小载体（P4）：钉 260×130 视口 + 12 行 × 8 列网格（自然尺寸双轴
    // 溢出）；双条在角部互相让位、角格悬停两条都不展开（scroll_viewer.rs
    // 模块 doc 坑注「双向条角部让位」）实机。载体自身未留边——横向 thumb
    // 压第 4 行标签、右带压行尾（留边建议见同模块 doc）
    ui.label("双向（小窗）——双条角部：");
    crate::ScrollViewer::new()
        .both()
        .id_salt(egui::Id::unique("gallery-sv-both"))
        .max_width(260.0)
        .max_height(130.0)
        .show(ui, |ui| {
            for row in 1..=12 {
                ui.horizontal(|ui| {
                    for col in 1..=8 {
                        ui.label(format!("{row}×{col}"));
                    }
                });
            }
        });
}

/// FlowLayout / AdaptiveFlowLayout 演示节（迭代㊾装配）。零 GalleryState
/// 增量——两布局均为纯布局、无状态（无调用方持态通道）。Flow 载体（P1）：
/// 默认 10/10 间距下混合排标准钮 / label / 固定宽子 Ui（两行内容），展示
/// 换行与行高差；Adaptive 载体（P2/P3）：min150 下六张 simple_card（可用宽
/// 608 → 3 列等宽），展示等宽多列。容器零绘制、子项色随主题（P4 深浅切换
/// 无残留）。
fn flow_layout_section(ui: &mut Ui) {
    ui.label("FlowLayout（默认 10/10）——标签 / 按钮 / 固定宽子 Ui 混合换行：");
    let _ = crate::flow_layout(ui, |ui| {
        let _ = crate::standard_button(ui, "流式钮甲");
        ui.label("流式标签 1");
        // 固定宽子 Ui 120：Flow 容器 wrap_mode = Extend 会继承到子 Ui，
        // 显式重置 None 令内容按子 Ui 宽换行（flow_layout.rs 坑注 3——不
        // 重置时，长文本单行撑破固定宽）
        ui.allocate_ui_with_layout(vec2(120.0, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_min_width(120.0);
            ui.set_max_width(120.0);
            ui.style_mut().wrap_mode = None;
            ui.label("复合项 · 两行");
            ui.label("固定宽 120");
        });
        let _ = crate::standard_button(ui, "流式钮乙");
        ui.label("流式标签 2");
        ui.label("流式标签 3");
        ui.label("流式标签 4");
        ui.label("流式标签 5");
        ui.label("流式标签 6");
        ui.label("流式标签 7");
        let _ = crate::standard_button(ui, "流式钮丙");
        ui.label("流式标签 8");
    });
    ui.label("AdaptiveFlowLayout（min150）——卡片等宽分列，随可用宽自动增减列数：");
    let _ = crate::AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .show(ui, |flow| {
            for i in 1..=6 {
                flow.item(|ui| {
                    let _ = crate::simple_card(ui, |ui| {
                        ui.label(format!("流式卡片 {i}"));
                    });
                });
            }
        });
}

/// 固定宽格子（复选框行五格共用）：给整行命中件一个钉宽子 Ui——整行命中件
/// 直接横排会把首个撑到剩余全宽、把宿主可用宽推宽（下方 InfoBar 选择器行
/// 坑注同一失效模式，修法同法：`allocate_ui_with_layout` 钉 宽 × 行高 28）。
/// 返回格内控件的返回值（复选框的 Response——`changed()` 由此读）
fn gallery_cell<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(width, 28.0), Layout::left_to_right(Align::Center), add)
        .inner
}

/// flyout 方位演示的五档循环：下方左缘对齐 → 下方居中 → 上方居中 → 左侧居中
/// → 右侧居中 → 回首档。八个缘对齐档里只有「下方左缘对齐」进演示；落在其余
/// 七个上时回首档。
fn flyout_placement_next(placement: crate::FlyoutPlacement) -> crate::FlyoutPlacement {
    match placement {
        crate::FlyoutPlacement::BottomEdgeAlignedLeft => crate::FlyoutPlacement::Bottom,
        crate::FlyoutPlacement::Bottom => crate::FlyoutPlacement::Top,
        crate::FlyoutPlacement::Top => crate::FlyoutPlacement::Left,
        crate::FlyoutPlacement::Left => crate::FlyoutPlacement::Right,
        _ => crate::FlyoutPlacement::BottomEdgeAlignedLeft,
    }
}

/// flyout 方位演示的切档钮标签里的档位名（五档；其余缘对齐档不在演示里，
/// 如实报「缘对齐」）。切档钮文本带「Flyout 」前缀——教学气泡行已占用
/// 「方位（上 / 下 / 左 / 右）」四个按钮文本，前缀让两者不重名。
fn flyout_placement_label(placement: crate::FlyoutPlacement) -> &'static str {
    match placement {
        crate::FlyoutPlacement::BottomEdgeAlignedLeft => "下方左对齐",
        crate::FlyoutPlacement::Bottom => "下方居中",
        crate::FlyoutPlacement::Top => "上方居中",
        crate::FlyoutPlacement::Left => "左侧居中",
        crate::FlyoutPlacement::Right => "右侧居中",
        _ => "缘对齐",
    }
}

/// 渲染 gallery 全部内容；demo 与测试的唯一 UI 入口。
pub fn gallery_ui(ui: &mut Ui, state: &mut GalleryState) {
    ui.label("egui-fluent2 — 控件随迭代恢复");
    // 复选框行（迭代㊷ 三态复选框）：整行「同步」改横排五格——①「同步」现
    // 两态 ②「三态循环」三态循环入口（开机即不确定态）③「全选」两态循环
    // 入口的父框 ④⑤「选项甲」「选项乙」现两态子项；格宽 64 / 96 / 64 / 80 /
    // 80。横排而非加行：行高仍 28、其后内容零位移——smoke 窗高不调（余量已
    // 不足再加一行 36）；首格与原整行形态同位（方框、标签像素不变），代价是
    // 「同步」命中区由整行 608 宽收窄到首格 64 宽。
    //
    // 全选接线（官方 SelectAll 示例直译；demo 材质，非库 API）：父框值每帧由
    // 两个子项回算——全选 → Some(true) / 全不选 → Some(false) / 其余 →
    // None；父框点击当帧把新值下发两个子项。父框走两态循环入口——从不确定态
    // 一击到未选并清空子项，用户永远点不出不确定态（官方设计指导）。回算放
    // 在横排之后：父框先于子项绘制，子项点击当帧父框已按旧值画过——回算
    // 保证帧末状态一致，子项有变化时请求重绘让父框像素次帧补齐。
    let mut child_changed = false;
    ui.horizontal(|ui| {
        gallery_cell(ui, 64.0, |ui| {
            crate::check_box(ui, &mut state.checkbox, "同步");
        });
        gallery_cell(ui, 96.0, |ui| {
            crate::check_box_three_state(ui, &mut state.checkbox_three_state, "三态循环");
        });
        let parent = gallery_cell(ui, 64.0, |ui| {
            crate::check_box_two_state(ui, &mut state.select_all, "全选")
        });
        if parent.changed() {
            let checked = state.select_all == Some(true);
            state.select_children = [checked; 2];
        }
        for (i, label) in ["选项甲", "选项乙"].into_iter().enumerate() {
            let child = gallery_cell(ui, 80.0, |ui| {
                crate::check_box(ui, &mut state.select_children[i], label)
            });
            if child.changed() {
                child_changed = true;
            }
        }
    });
    state.select_all = match state.select_children {
        [true, true] => Some(true),
        [false, false] => Some(false),
        _ => None,
    };
    if child_changed {
        ui.request_repaint();
    }
    // ToggleSwitch 行：双态切换 + text 示例（人验收载体：knob 位移动画 /
    // 悬停按下反馈 / 键盘 Space 切换 / 深浅对比——决策 13）
    crate::toggle_switch_labeled(ui, &mut state.toggle_on, "示例开关");
    // 纯开关件装配演示②：行内并排（纯开关 + label 同行——消费方自行布局，
    // 命中区 40×30 精确占位不拉满整行）
    ui.horizontal(|ui| {
        crate::toggle_switch(ui, &mut state.inline_switch_on);
        ui.label("并排纯开关");
    });
    crate::radio_value(ui, &mut state.radio, 0, "选项 A");
    crate::radio_value(ui, &mut state.radio, 1, "选项 B");
    crate::radio_value(ui, &mut state.radio, 2, "选项 C");
    // radio_selected 行：bool 入口（与上行 radio_value 枚举入口两形态对照）
    crate::radio_selected(ui, &mut state.radio_bool, "布尔单选");
    // combo 行：开合/选择/键盘导航/互斥的人验收载体（GalleryState 持选中值）
    crate::combo_box(
        ui,
        &mut state.combo_choice,
        "选择一个颜色",
        [
            (ComboChoice::Red, "红色"),
            (ComboChoice::Green, "绿色"),
            (ComboChoice::Blue, "蓝色"),
        ],
    );
    // EditableComboBox 行（迭代㊳）：交互件持字段态（双轨——selected +
    // text 调用方持权威值，GalleryState 两字段）+ disabled 两档行（节内
    // 局部旗标逐帧常值——零字段增员，㊲ TB/PB 节组成先例同法）。置于
    // combo 行紧后——40-acceptance P4「与 combo / text_edit 同框观感
    // 协调（同族输入控件语言判读）」的载体位（combo → editable combo →
    // text_edit 同屏直读）。人验收载体（40-acceptance P1–P4）：键入前缀
    // 补全 + 续键入整段替换手感 / Escape 还原双档（层关退编辑、层开回
    // 编辑面）/ overlay 带开合 + F4/方向键开层 / 自定义值提交与信号面 /
    // 深浅对比。响应信号（selected_changed / submitted）为可选消费面
    // ——demo 无动作宿主，丢弃即语义（combo 行同款口径）
    ui.label("EditableComboBox:");
    let _ = crate::editable_combo_box(
        ui,
        &mut state.editable_combo_choice,
        &mut state.editable_combo_text,
        "选择或输入颜色",
        [
            (ComboChoice::Red, "红色"),
            (ComboChoice::Green, "绿色"),
            (ComboChoice::Blue, "蓝色"),
        ],
    );
    ui.horizontal(|ui: &mut Ui| {
        ui.label("disabled 两档：");
        ui.add_enabled_ui(false, |ui| {
            // 节内局部旗标（㊲ TB/PB 节组成先例同法）：disabled 档无编辑
            // 无交互、局部量逐帧常值零漂移——零字段增员申报。两档初始
            // 各自双轨一致（placeholder 形态 None + 空串 / 选中形态
            // Some(Green) + 呈现值——20-api 值模型「双轨同刻各给」契约）
            let mut none_choice: Option<ComboChoice> = None;
            let mut none_text = String::new();
            let _ = crate::editable_combo_box(
                ui,
                &mut none_choice,
                &mut none_text,
                "选择或输入颜色",
                [
                    (ComboChoice::Red, "红色"),
                    (ComboChoice::Green, "绿色"),
                    (ComboChoice::Blue, "蓝色"),
                ],
            );
            let mut sel_choice: Option<ComboChoice> = Some(ComboChoice::Green);
            let mut sel_text = String::from("绿色");
            let _ = crate::editable_combo_box(
                ui,
                &mut sel_choice,
                &mut sel_text,
                "选择或输入颜色",
                [
                    (ComboChoice::Red, "红色"),
                    (ComboChoice::Green, "绿色"),
                    (ComboChoice::Blue, "蓝色"),
                ],
            );
        });
    });
    crate::text_edit_with_hint(ui, &mut state.text, "搜索…");
    // 裸 text_edit 行：无 hint 形态（与上行 with_hint 变体对照）
    crate::text_edit(ui, &mut state.text_plain);
    // 多行行：无封顶（高度动画键入流）+ Some 封顶（滚动体验）双形态——
    // 人验收 #16 载体（键入流手感 / 封顶滚动 / 与单行并排观感一致性）
    crate::multiline_text_edit(ui, &mut state.ml_text, "多行备注…", None);
    crate::multiline_text_edit(ui, &mut state.ml_text, "封顶 120", Some(120.0));
    crate::slider(ui, &mut state.slider_value, 0.0..=100.0);
    // slider_stepped 行：步进吸附形态（step=10，点击/拖动/键盘落步点网格）
    crate::slider_stepped(ui, &mut state.slider_stepped_value, 0.0..=100.0, 10.0);
    // progress 行用字面量进度（gallery 是展示材质，无状态需求——GalleryState
    // 零改动）；indeterminate 行常驻重绘（demo 实机验收胶囊/弧动感的载体）
    crate::progress_bar(ui, Some(0.5));
    crate::progress_bar(ui, None);
    crate::progress_ring(ui, Some(0.25), 32.0);
    crate::progress_ring(ui, None, 32.0);
    // InfoBar 行：四档 severity 切换 + 开关 + 动作钮示例（人验收载体：四档
    // 色面/关闭塌回/窄窗换向/深浅对比）。
    //
    // 坑注（整体级 r2-C1 存量缺陷修复）：radio_value 是**整行命中件**
    // （allocate available_width——check_box 决策 2 同款 API 语义），横排
    // 直接放会把首个 radio 撑到剩余全宽（640 窗实测 558px）、把宿主顶层
    // Ui 的 min_rect 右界推出窗缘 → 该行之后 available_width 从 608 变
    // 678 → 后续全宽卡（settings_card/预装档六卡）右缘超窗、右贴锚内件
    // 整体裁出 clip 界（switch/push/primary/hyperlink 零像素、range/combo
    // 半截——存量缺陷沉睡 ≈9 个迭代，预装档行入 gallery 后爆雷）。修复
    // = 每档 radio 套固定宽 cell scope（allocate_ui_with_layout 钉 64×28）
    // ——radio 在 cell 内整行命中、四档切换/互斥演示语义完整保留，行宽
    // 固定不随窗变。
    ui.horizontal(|ui| {
        ui.label("InfoBar:");
        let infobar_severity = &mut state.infobar_severity;
        let mut sev_cell = |ui: &mut Ui, severity: InfoBarSeverity, text: &str| {
            ui.allocate_ui_with_layout(
                egui::vec2(64.0, 28.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    crate::radio_value(ui, infobar_severity, severity, text);
                },
            );
        };
        sev_cell(ui, InfoBarSeverity::Informational, "信息");
        sev_cell(ui, InfoBarSeverity::Success, "成功");
        sev_cell(ui, InfoBarSeverity::Warning, "警告");
        sev_cell(ui, InfoBarSeverity::Error, "错误");
        if ui.button("开关").clicked() {
            state.infobar_open = !state.infobar_open;
        }
    });
    let _ = crate::info_bar(
        ui,
        &mut state.infobar_open,
        state.infobar_severity,
        Some("保存失败"),
        "无法写入配置文件，请检查磁盘空间。",
        Some(|ui: &mut Ui| {
            if ui.button("重试").clicked() {
                // 动作示例：行为调用方自掌（官方 ActionButton 点击不自动关层）
            }
        }),
    );
    // 弹层基建行：flyout 方位切档钮 + flyout 锚钮（带方位入口的五档演示——
    // 切档钮在前、锚件在后：锚件离窗口左缘足够远，四个方向都真落位；
    // 左侧居中档的弹层会盖住切档钮：内置字体下整盖、点不动（先按 Esc 或
    // 点弹层外面关层再切档）；真字形下只盖大部分、左侧约 52 逻辑点露出，
    // 点那一小条一次完成关层和切档）+ menu 锚钮（menu
    // 演示含一项 disabled 菜单项——人验收 disabled 呈现的载体）
    ui.horizontal(|ui| {
        let placement = state.flyout_placement;
        if ui
            .button(format!(
                "Flyout 方位（{}）",
                flyout_placement_label(placement)
            ))
            .clicked()
        {
            state.flyout_placement = flyout_placement_next(placement);
        }
        let flyout_anchor = ui.button("Flyout 锚件");
        if flyout_anchor.clicked() {
            state.flyout_open = !state.flyout_open;
        }
        let _ = crate::flyout_with_placement(
            ui,
            &flyout_anchor,
            &mut state.flyout_open,
            placement,
            |ui| {
                ui.label("flyout 内容");
                if ui.button("层内按钮").clicked() {
                    state.checkbox = !state.checkbox;
                }
            },
        );
    });
    let menu_anchor = ui.button("Menu 锚件");
    if menu_anchor.clicked() {
        state.menu_open = !state.menu_open;
    }
    // menu 演示行（迭代⑳ 扩写）：既有全件 + 三新能力演示 + 组合态。人验收
    // 载体（40-acceptance）：图标项/勾选翻转实机（点击翻转后照常关层）/子菜单
    // hover 400ms 开与移出延迟关手感/键盘链 Right-Left-Escape/组合态双槽对齐
    // 与容器宽自适应（勾选档 126 / accelerator Δ 加宽）
    let _ = crate::menu_flyout(ui, &menu_anchor, &mut state.menu_open, |ui| {
        crate::menu_item(ui, "动作甲");
        crate::menu_item_accelerator(ui, "动作乙", "Ctrl+P");
        let _ = crate::MenuItem::new("图标项")
            .icon(crate::icon::PAGE)
            .show(ui);
        let _ = crate::MenuItem::new("勾选项")
            .checked(&mut state.menu_checked)
            .show(ui);
        // 组合态：子菜单行带图标（官方 SubItem 也支持图标）；子层含普通项与
        // accelerator 项（子层行无子菜单 → 子层 Δ 按自身 accelerator 扫描）
        let _ = crate::MenuItem::new("子菜单")
            .icon(crate::icon::SEARCH)
            .submenu(|ui| {
                crate::menu_item(ui, "子动作甲");
                let _ = crate::MenuItem::new("子动作乙").accelerator("Del").show(ui);
            })
            .show(ui);
        crate::menu_separator(ui);
        ui.add_enabled_ui(false, |ui| {
            crate::menu_item(ui, "动作丁（禁用）");
        });
    });
    // DropDownButton 行（迭代㉓）：本体 + 菜单编排调用方拼（DD-3——clicked()
    // 语义照传、open 调用方持、menu_flyout 现役契约）。人验收载体：Default
    // 档四态形态（rest/hover/pressed/disabled 底色档差、chevron 弱一档、
    // 1px 描边）、总高 32、开层手感（菜单贴底）
    let ddb_resp = crate::drop_down_button(ui, "更多操作");
    if ddb_resp.clicked() {
        state.drop_down_open = !state.drop_down_open;
    }
    let _ = crate::menu_flyout(ui, &ddb_resp, &mut state.drop_down_open, |ui| {
        crate::menu_item_accelerator(ui, "重命名", "F2");
        crate::menu_item(ui, "删除");
        crate::menu_separator(ui);
        crate::menu_item_accelerator(ui, "属性", "Alt+Enter");
    });
    // EditMenu 行（迭代㉓）：text_edit 右键探针 + 编辑动作预设（EM-6 挂接
    // 通道——官方 ContextFlyout 默认装配对位；执行权全归调用方，demo 以
    // 显示行代执行通道）。人验收载体：右键弹层手感（光标点锚）、矩阵裁剪
    // 实机（演示态 = 内建栈默认四项：Undo/Redo egui 内建栈不可外触发恒隐）
    let edit_anchor = crate::text_edit(ui, &mut state.text);
    if edit_anchor.secondary_clicked() {
        state.edit_menu_open = true;
    }
    // 真实调用方应从编辑器状态合成（选区/剪贴板可粘性——本库 text_edit 不
    // 透出选区通道，坑注随组件页）；demo 用演示态展示裁剪行为
    let edit_demo_state = crate::EditMenuState {
        read_only: false,
        has_selection: true,
        text_non_empty: !state.text.is_empty(),
        ..crate::EditMenuState::default()
    };
    if let Some(action) = crate::edit_menu_flyout(
        ui,
        &edit_anchor,
        &mut state.edit_menu_open,
        &edit_demo_state,
    ) {
        state.edit_menu_last_action = Some(action);
    }
    if let Some(action) = state.edit_menu_last_action {
        ui.label(format!(
            "EditMenu 最近动作：{action:?}（执行权归调用方示例）"
        ));
    }
    // SplitButton 行（迭代㉒）：主半执行 / 次半开层（SB-1 编排口径——弹层
    // 调用方拼，flyout **锚 primary** 契约 SB-10；Alt+Down 键盘开层与次半
    // 点击并行独立 SB-11）。人验收载体：主次两半分离（hover/pressed 各自
    // 独立换档）、分隔线、chevron、flyoutOpen 两半同 pressed 档、弹层贴底
    let sb = crate::split_button(ui, "保存");
    if sb.primary.clicked() {
        // 主半 Click 信号（SB-6 单路径——示例：行为调用方自掌）
    }
    if sb.secondary.clicked() || sb.open_requested {
        state.split_open = true;
    }
    let _ = crate::flyout(ui, &sb.primary, &mut state.split_open, |ui| {
        // 锚 primary（SB-10 契约——左缘 = 整钮左缘、底缘共享）
        crate::menu_item(ui, "另存为");
        crate::menu_item(ui, "导出为 PDF");
    });
    // AutoSuggestBox 行（迭代㉒）：键入过滤 / Down-Up 导航 / Escape-Tab 还原
    // / Enter-点击提交。人验收载体：弹层 2px 上间隙、列表贴本体裁宽、导航
    // 写文本节奏（150ms 防抖归调用方——demo 直通演示）
    let asb_suggestions = [
        crate::Suggestion {
            label: "红色".to_owned(),
            value: "红色".to_owned(),
        },
        crate::Suggestion {
            label: "绿色".to_owned(),
            value: "绿色".to_owned(),
        },
        crate::Suggestion {
            label: "蓝色".to_owned(),
            value: "蓝色".to_owned(),
        },
    ];
    let asb = crate::auto_suggest_box(ui, &mut state.asb_text, asb_suggestions.into_iter());
    if let Some(submit) = asb.submitted {
        // 提交信号示例：以 submitted 为动作信号（r2-M7 指引——chosen 为选择
        // 信号，勿双执行）
        ui.label(format!("查询：{}", submit.query));
    }
    // SettingCard 行：四构造（决策 16——静态卡/可点击卡/无 desc 卡/可点击无
    // Content 卡）+ 卡片组间距 4（官方样例 StackPanel Spacing 直译——数值归
    // 组件页规格记录，不进常量）。人验收载体：四构造形态/悬停按下反馈/点击
    // 本体与 Content 控件互不串扰/窄窗缩放换向（窗口拖窄即见）/深浅切换
    let saved_spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 4.0;
    let _ = crate::settings_card(
        ui,
        false,
        "网络设置",
        Some("连接、代理与 VPN"),
        Some(crate::icon::GLOBE),
        Some(|ui: &mut Ui| {
            crate::combo_box(
                ui,
                &mut state.card_combo_choice,
                "选择一个网络",
                [
                    (ComboChoice::Red, "红色"),
                    (ComboChoice::Green, "绿色"),
                    (ComboChoice::Blue, "蓝色"),
                ],
            );
        }),
    );
    let _ = crate::settings_card(
        ui,
        true,
        "个性化",
        Some("背景、颜色与主题"),
        Some(crate::icon::BRIGHTNESS),
        Some(|ui: &mut Ui| {
            if ui.button("切换").clicked() {
                // Content 控件行为示例：点击与卡片本体互不串扰（命中隔离）
                state.checkbox = !state.checkbox;
            }
        }),
    );
    let _ = crate::settings_card(
        ui,
        true,
        "声音",
        Some("系统提示音与通知"),
        Some(crate::icon::SETTINGS),
        Some(|ui: &mut Ui| {
            // 纯开关件装配演示①：Content 槽右缘纯开关（卡片×开关独立命中
            // 装配——消费方场景实机位；点卡片走卡片交互、点开关切自身态）
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                crate::toggle_switch(ui, &mut state.card_switch_on);
            });
        }),
    );
    let _ = crate::settings_card(
        ui,
        false,
        "显示设置",
        None::<&str>, // 无 desc 单行文本列形态
        Some(crate::icon::MONITOR),
        Some(|ui: &mut Ui| {
            if ui.button("调整").clicked() {
                // 行为调用方自掌（官方 Content 任意控件语义）
            }
        }),
    );
    let _ = crate::settings_card(
        ui,
        true,
        "账户信息",
        Some("登录选项与安全"),
        Some(crate::icon::PAGE),
        None::<fn(&mut Ui)>, // 可点击无 Content——右缘箭头（E974）形态
    );
    ui.spacing_mut().item_spacing.y = saved_spacing;
    // 预装档设置卡五件行（迭代㉖）：六个组装函数 = 官方 SettingsCard 静态
    // 形态 + Content 槽装现役内件的便捷封装（qfw 五件对位）。人验收载体：
    // 五件卡面与官方 SettingsCard 一致（高/圆角/图标位）、右槽内件辨识
    // （开关无文本紧凑形态 / range 值标签+滑块排布（标签在滑块左侧）、
    // 拖滑块实时值 / 两档按钮色可辨 / hyperlink 下划线 / combo 关闭态与
    // 弹层手感）/ expander items 内嵌范例（见下方 SettingsExpander 行）/
    // 深浅切换。push 件点击无动作（clicked 归调用方——demo 即语义）
    let _ = crate::switch_setting_card(
        ui,
        "开关卡",
        Some("连接、代理与 VPN"),
        Some(crate::icon::SETTINGS),
        &mut state.preset_switch_on,
    );
    let _ = crate::range_setting_card(
        ui,
        "亮度",
        Some("拖动调节屏幕亮度"),
        Some(crate::icon::BRIGHTNESS),
        &mut state.preset_range_value,
        0.0..=100.0,
        1.0,
    );
    let _ = crate::push_setting_card(
        ui,
        "账户",
        Some("管理登录选项"),
        Some(crate::icon::PAGE),
        "管理",
    );
    let _ = crate::primary_push_setting_card(
        ui,
        "订阅",
        Some("选择适合你的方案"),
        Some(crate::icon::ADD),
        "升级",
    );
    let _ = crate::hyperlink_setting_card(
        ui,
        "帮助",
        Some("文档与支持"),
        Some(crate::icon::GLOBE),
        "打开帮助文档",
    );
    let _ = crate::combo_box_setting_card(
        ui,
        "语言",
        Some("界面显示语言"),
        Some(crate::icon::GLOBE),
        &mut state.preset_combo_choice,
        "选择一个语言",
        [
            (ComboChoice::Red, "红色"),
            (ComboChoice::Green, "绿色"),
            (ComboChoice::Blue, "蓝色"),
        ],
    );
    // 卡片地基行（迭代㉔）：card 可点击 + simple_card 静态 + 横竖分隔线 +
    // 字阶九档并排。人验收载体（40-acceptance）：dark 卡 hover 提亮态与
    // rest 可辨、pressed 比 hover 亮面更深（按压下沉）、卡与 panel 提亮层
    // 可辨；light 白上白描边辨识；hover 淡入手感（settings_card 同款）；
    // 分隔线可见不抢眼；字阶层级排布可辨、粗体映射形态；Display 68 不出界
    let _ = crate::card(ui, true, "可点击卡片", |ui| {
        ui.add_space(8.0);
        ui.label("卡片内容（闭包自管布局）——点击本体出 clicked 信号");
        ui.add_space(8.0);
    });
    let _ = crate::simple_card(ui, |ui| {
        ui.add_space(8.0);
        ui.label("简单卡（静态容器）——底 expander_content_bg 槽");
        ui.add_space(8.0);
    });
    ui.label("分隔线（横）：");
    crate::separator(ui);
    ui.horizontal(|ui| {
        ui.label("分隔线（竖）：");
        crate::separator_vertical(ui, 20.0);
        ui.label("线高参数不含间隙，总占宽恒 3");
    });
    // 字阶九档并排（Caption→Display 递进；粗体档 ui-bold 映射形态）
    ui.label("字阶九档（官方 Typography ramp）：");
    crate::label_caption(ui, "Caption 12 Regular —— 注解/时间戳");
    crate::label_body(ui, "Body 14 Regular —— 正文默认档");
    crate::label_body_strong(ui, "Body 14 Semibold —— 正文强调");
    crate::label_body_large(ui, "Body Large 18 Regular —— 大正文");
    crate::label_body_large_strong(ui, "Body Large 18 Semibold —— 大正文强调");
    crate::label_subtitle(ui, "Subtitle 20 Semibold —— 区块标题");
    crate::label_title(ui, "Title 28 Semibold —— 页面标题");
    crate::label_title_large(ui, "Title Large 40 Semibold —— 大页标题");
    crate::label_display(ui, "Display 68 Semibold");
    // SettingsExpander 行：容器（header icon+desc + content 槽 toggle）+
    // items 闭包内子项两枚（一静一可点）+ InfoBar 演示行。人验收载体：
    // 展开收起（含 333ms 滑入动画——探针可行实现）/点击 header 行与子项、
    // Content 槽控件互不串扰/子项分隔线与缩进/深浅切换
    let _ = crate::settings_expander(
        ui,
        &mut state.expander_open,
        "分组设置",
        Some("展开查看组内设置项"),
        Some(crate::icon::SETTINGS),
        Some(|ui: &mut Ui| {
            crate::toggle_switch_labeled(ui, &mut state.expander_toggle_on, "组内开关");
        }),
        |ui: &mut Ui| {
            // 官方 ItemsHeader 槽的闭包等效写法：任意内容（此处 InfoBar）
            // 在 items 闭包内直放——官方 ItemsHeader 是单元素槽（research
            // A3），egui 侧无具名槽、闭包内直放即等效（决策 1/14 演示）
            let _ = crate::info_bar(
                ui,
                &mut state.expander_infobar_open,
                InfoBarSeverity::Success,
                None::<&str>,
                "官方 ItemsHeader 槽的闭包等效写法演示行",
                None::<fn(&mut Ui)>,
            );
            let _ = crate::settings_expander_item(
                ui,
                false,
                "静态子项",
                None::<&str>,
                Some(crate::icon::PAGE),
                None::<fn(&mut Ui)>,
            );
            let _ = crate::settings_expander_item(
                ui,
                true,
                "可点击子项",
                Some("点击查看详情"),
                None::<char>,
                None::<fn(&mut Ui)>,
            );
            // PC-8 范例：items 闭包内自然组合预装档组装卡（官方 ItemsRepeater
            // 子项 = SettingsCard 档形态对位——组装函数产出完整 settings_card）
            let _ = crate::switch_setting_card(
                ui,
                "组内开关卡",
                Some("预装档组装卡内嵌范例"),
                Some(crate::icon::SETTINGS),
                &mut state.preset_switch_on,
            );
        },
    );
    // TabView 行：动态闭环（点 ✕ 删页 + Add 加页 + 删选中页后的恒有选中
    // 钳制实感）+ SizeToContent 对比组。人验收载体：切页/关页/加页、
    // Equal 等分与自然宽对比、选中底翼片形状观感（凸 quarter-disc 近似——首例路径形状）、深浅
    // 切换。两个 tab demo 各自宿主在钉高子区（80 = strip 41 + 内容面板
    // 展示位；模块文档「布局纪律」）——tab_view 内容面板是 fill-height
    // 容器，纵向流里不钉高会把后继组件推出窗底
    let tab_demo_host = |ui: &mut Ui, show: &mut dyn FnMut(&mut Ui)| {
        let host = Rect::from_min_max(
            pos2(ui.cursor().left(), ui.cursor().top()),
            Pos2::new(ui.max_rect().right(), ui.cursor().top() + 80.0),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(host)
                .layout(Layout::top_down(Align::Min)),
            |ui| show(ui),
        );
    };
    tab_demo_host(ui, &mut |ui: &mut Ui| {
        let tabs = state.tab_tabs.clone();
        let mut on_close = |idx: usize| state.tab_close_pending = Some(idx);
        let mut on_add = || state.tab_add_pending += 1;
        let _ = crate::tab_view(
            ui,
            &mut state.tab_selected,
            crate::TabWidthMode::Equal,
            &tabs,
            Some(&mut on_close),
            Some(&mut on_add),
            |ui, sel| {
                ui.label(format!("内容区：第 {sel} 页（点 ✕ 删页、+ 加页）"));
            },
        );
    });
    // 回调后处理（官方恒有选中语义：删选中项后下一帧 clamp 补选后邻/
    // 末位——钳制归控件，删项归调用方）
    if let Some(idx) = state.tab_close_pending.take() {
        state.tab_tabs.remove(idx);
    }
    while state.tab_add_pending > 0 {
        state
            .tab_tabs
            .push(TabItem::new(format!("新页签 {}", state.tab_tabs.len())));
        state.tab_add_pending -= 1;
    }
    let static_tabs = [
        TabItem::new("短"),
        TabItem::new("较长标题的页签项"),
        TabItem::new("更长的标签标题示例文本"),
    ];
    tab_demo_host(ui, &mut |ui: &mut Ui| {
        let _ = crate::tab_view(
            ui,
            &mut state.tab_static_selected,
            crate::TabWidthMode::SizeToContent,
            &static_tabs,
            None::<fn(usize)>,
            None::<fn()>,
            |ui, sel| {
                ui.label(format!("SizeToContent 内容区：第 {sel} 页"));
            },
        );
    });
    // ContentDialog 行：打开钮 + result 显示（对话框是模态浮层，不占纵向
    // 流空间——演示行照常置流，浮层覆盖呈现）。人验收载体：出入场动画
    // （250/167/83ms 缩放淡入）、模态烟层深度、Esc 关钮链 / Enter 默认钮、
    // 点烟层不关、Result 双面（钮行显示暂存结果）、深浅对比。
    ui.horizontal(|ui: &mut Ui| {
        ui.label("ContentDialog:");
        if ui.button("打开对话框").clicked() {
            state.dialog_open = true;
        }
        ui.label(format!("result：{:?}", state.dialog_result));
    });
    let demo_dialog = crate::ContentDialog::new("示例对话框")
        .primary("确定")
        .secondary("取消")
        .close("关闭")
        .default_button(crate::ContentDialogButton::Primary);
    let mut dialog_open = state.dialog_open;
    let dialog_result = &mut state.dialog_result;
    let _ = crate::content_dialog(
        ui.ctx(),
        ui.make_persistent_id("gallery_content_dialog"),
        &mut dialog_open,
        &demo_dialog,
        |ui| {
            ui.label("这是一只示例对话框——模态浮层，出入场带缩放淡入动画。");
        },
        Some(move |result| {
            *dialog_result = Some(result);
        }),
    );
    state.dialog_open = dialog_open;
    // 按钮区（button 家族 P1-1）：五钮 rest 排 + disabled 排 + caption
    // 独立小节。人验收载体（40-acceptance H1/H2）：五钮形态 / hover 淡入
    // 0.083s 手感 / disabled 弱化 / caption 三钮贴边排布与 close 红底反
    // 白。gallery 展示材质——六钮无状态需求，响应丢弃（progress 行同款
    // 口径）。standard_button（迭代㉖）：标准钮档与 filled 同框可辨
    // （control_fill 灰系底 + 描边 vs accent 实底——读图核对点）
    // primary_icon_button（迭代㊹）：主色图标钮排两排末位（26 矮于实底
    // 钮 32、行高不变、窗高不调；tip「确认」避开已占用名）——与同排
    // 图标钮同壳只差色档；与实底钮并排只为对照，实际布局一个布局只放
    // 一枚主色钮（组件页选型指引）
    ui.horizontal(|ui| {
        let p = crate::palette(ui.ctx().theme());
        let _ = crate::filled_button(ui, "保存", p.accent, true);
        let _ = crate::standard_button(ui, "标准钮");
        let _ = crate::icon_button(ui, crate::icon::ADD, 13.0, "新增");
        let _ = crate::flat_text_button(ui, "取消");
        let _ = crate::primary_icon_button(ui, crate::icon::CHECKMARK, 13.0, "确认");
    });
    ui.horizontal(|ui| {
        let p = crate::palette(ui.ctx().theme());
        let _ = crate::filled_button(ui, "保存", p.accent, false);
        ui.add_enabled_ui(false, |ui| {
            let _ = crate::standard_button(ui, "标准钮");
            let _ = crate::icon_button(ui, crate::icon::ADD, 13.0, "新增");
            let _ = crate::flat_text_button(ui, "取消");
            let _ = crate::primary_icon_button(ui, crate::icon::CHECKMARK, 13.0, "确认");
        });
    });
    // ToggleButton 行（迭代㊲）：交互件持字段态 + disabled 两档行。
    // 置于按钮区紧后——P4 人验收「与既有钮家族同框观感协调」的直接
    // 载体位（accent 底选中与 filled_button 同语言判读，同屏直读）。
    // 人验收载体（40-acceptance P1–P4）：实机点击切换（checked 直切
    // ——无过渡是有意口径）/ hover 淡入 0.083s / Space/Enter 键盘切换
    // / disabled 两域弱化（未选中灰底 + 选中 accent_disabled_bg 灰档）
    ui.label("ToggleButton:");
    // 交互行（迭代㊸ 图标档内联）：原钮 + 混排钮 + 纯图标钮横排一行。
    // 内联而非加行——行高 = max(32, 32, 32) = 32、行 advance 不变，其后
    // 内容零位移，smoke 窗高不调（tests/snapshot.rs
    // `gallery_layout_no_overflow` 的窗底守卫余量已不足再加一行，加行
    // 必触发）。原钮像素位不动的双锁：tests/toggle_button.rs 的 G5 同位
    // 断言（裸放钮与横排包裹钮 left / width / height 相等）+ smoke 行带
    // 审计（差异只落在两行带内、原钮区零差）。横排手法沿上方 InfoBar
    // 选择器行（同款 ui.horizontal 行）；那行坑注的失效模式（整行命中件
    // 撑满剩余宽 → 推宽宿主可用宽）是本行要避开的——本行三钮按内容宽
    // 排布、均非整行命中件，无需固定宽 cell（往行内加件先核此条）。
    // 持态 tb_icon_on / tb_icon_only_on 异值开机即见两观感。
    ui.horizontal(|ui| {
        crate::toggle_button(ui, &mut state.toggle_button_on, "双态开关钮");
        crate::toggle_button_icon(ui, &mut state.tb_icon_on, crate::icon::DOWNLOAD, "下载");
        crate::toggle_button_icon_only(
            ui,
            &mut state.tb_icon_only_on,
            crate::icon::REFRESH,
            "刷新",
        );
    });
    ui.horizontal(|ui: &mut Ui| {
        ui.label("disabled 两档：");
        ui.add_enabled_ui(false, |ui| {
            // 节内局部旗标（r1-M4 组成裁定）：disabled 不翻转、局部量
            // 逐帧常值零漂移——零字段增员申报
            let mut unchecked = false;
            let mut checked = true;
            let _ = crate::toggle_button(ui, &mut unchecked, "未选中");
            let _ = crate::toggle_button(ui, &mut checked, "已选中");
        });
    });
    // PillButton 行（迭代㊲）：toggle_button 的胶囊变体（圆角 = 高/2
    // 半高满圆、焦点环角随形——色面/键盘/无障碍全同表，唯形异）。
    // 置于 ToggleButton 节紧后——两件同框「唯形异」读图判据与人验收
    // 同屏直读位。组成与 ToggleButton 节统一：交互件持字段态（初始
    // true 与 toggle_button_on 异值——rest 未选中/选中两观感开机即见）
    // + disabled 两档行（节内局部旗标逐帧常值——零字段增员）。
    // 人验收载体（40-acceptance P1–P4）：胶囊圆端实机观感 / 两件同框
    // 色面一致唯形异 / disabled 两档弱化 / 深浅对比
    ui.label("PillButton:");
    // 交互行（迭代㊸ 图标档内联）与 ToggleButton 节同构：原钮 + 混排钮
    // + 纯图标钮横排一行——内联避窗高的理由与可用宽口径见 ToggleButton
    // 节交互行注。两行同内容对（下载 / 刷新）——tb / pb「唯形异」读图
    // 判据同屏直读。持态 pb_icon_on / pb_icon_only_on 异值开机即见。
    ui.horizontal(|ui| {
        crate::pill_button(ui, &mut state.pill_button_on, "胶囊开关钮");
        crate::pill_button_icon(ui, &mut state.pb_icon_on, crate::icon::DOWNLOAD, "下载");
        crate::pill_button_icon_only(ui, &mut state.pb_icon_only_on, crate::icon::REFRESH, "刷新");
    });
    ui.horizontal(|ui: &mut Ui| {
        ui.label("disabled 两档：");
        ui.add_enabled_ui(false, |ui| {
            let mut unchecked = false;
            let mut checked = true;
            let _ = crate::pill_button(ui, &mut unchecked, "未选中");
            let _ = crate::pill_button(ui, &mut checked, "已选中");
        });
    });
    // InfoBadge 行（迭代㉕）：三形态排（圆点/数字/图标 × 五档抽样）+ 贴附
    // 实例（右上骑缝）。人验收载体（40-acceptance）：胶囊 vs 正圆保形、
    // attention（accent 底）与 informational（中性灰底）可辨、两位数不溢出
    // MaxHeight、贴附骑缝位置手感（徽标半嵌目标角）、深浅切换
    ui.label("InfoBadge（三形态 + 骑缝贴附）:");
    ui.horizontal(|ui| {
        crate::info_badge_dot(ui, crate::BadgeLevel::Attention);
        crate::info_badge_value(ui, 3, crate::BadgeLevel::Attention);
        crate::info_badge_value(ui, 12, crate::BadgeLevel::Informational);
        crate::info_badge_value(ui, 1, crate::BadgeLevel::Success);
        crate::info_badge_icon(ui, crate::icon::ATTENTION, crate::BadgeLevel::Attention);
        crate::info_badge_icon(ui, crate::icon::CLOSE, crate::BadgeLevel::Critical);
        let anchor = ui.button("通知");
        crate::info_badge_at(
            ui,
            anchor.rect,
            crate::BadgePosition::TopRight,
            crate::BadgeSpec::Dot(crate::BadgeLevel::Critical),
        );
    });
    // HyperlinkButton 行（迭代㉕）：rest accent 恒下划线 + hover/pressed 两级
    // 灰化（官方反直觉语义——灰化非禁用，读图核对点）。人验收载体：四态
    // 换前景不换底、下划线恒显、disabled 弱化、clicked 归调用方（demo 无
    // url 宿主，点击无动作即语义）
    ui.label("HyperlinkButton:");
    ui.horizontal(|ui| {
        let _ = crate::hyperlink_button(ui, "打开帮助文档");
        ui.add_enabled_ui(false, |ui| {
            let _ = crate::hyperlink_button(ui, "禁用链接");
        });
    });
    // PasswordLineEdit 行（迭代㉕）：egui 原生圆点掩码 + 键入后显隐钮（按住
    // 临时显明文、释放写回 reveal_visible=false——契约演示载体）。人验收
    // 载体：掩码圆点形态、按住显隐手感（截图截不出的部分）、聚焦后键入才
    // 出钮 / 失焦后重新聚焦不出钮、深浅对比
    ui.label("PasswordLineEdit:");
    crate::password_edit(
        ui,
        &mut state.password,
        "输入密码",
        &mut state.password_reveal_visible,
    );
    ui.label(format!(
        "reveal_visible（调用方持）：{}",
        state.password_reveal_visible
    ));
    // SearchLineEdit 行（迭代㉗）：右缘双钮并列（清除居左 + 搜索恒显）+
    // 信号面演示（search=回显提交文本 / cleared=清空回显；空文本搜索只发
    // 信号不清文本）。人验收载体：双钮点击手感（zone 判定准确——清除/搜索
    // 不串档）、恒显形态、回车不触发（SL-3）、深浅对比
    ui.label("SearchLineEdit:");
    let search = crate::search_line_edit(ui, &mut state.search_text, "搜索…");
    if search.search {
        state.search_echo = Some(state.search_text.trim().to_string());
    }
    if search.cleared {
        state.search_echo = None;
    }
    ui.label(format!(
        "最近提交：{}",
        state.search_echo.as_deref().unwrap_or("—")
    ));
    // caption 独立小节：官方 40×28（dxaml WindowCaptionButton 正源），
    // 三钮贴边排布（allocate_rect 不推进布局光标——x 步进 + 尾部
    // add_space 调用方自推，v0.1.0 坑注口径）；min/max hover 示例值
    // #E9E9E9/#2F2F2F 系本库自定（坑注留档），close 红底库定顶替传入
    ui.label("标题栏钮（40×28 官方）:");
    let caption_hover = if ui.ctx().theme() == egui::Theme::Dark {
        egui::Color32::from_rgb(0x2F, 0x2F, 0x2F)
    } else {
        egui::Color32::from_rgb(0xE9, 0xE9, 0xE9)
    };
    let row_origin = ui.cursor().min;
    for (i, (glyph, is_close)) in [
        (crate::icon::CAPTION_MIN, false),
        (crate::icon::CAPTION_MAX, false),
        (crate::icon::CAPTION_CLOSE, true),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = egui::Rect::from_min_size(
            row_origin + egui::vec2(40.0 * i as f32, 0.0),
            egui::vec2(40.0, 28.0),
        );
        let _ = crate::caption_button_at(ui, rect, glyph, 10.0, caption_hover, is_close);
    }
    ui.add_space(28.0);
    // number_box 行（stage2）：三档演示——Hidden 端口字段（键入/清空/非法
    // 回退/None 联动）+ Inline 步进（点击/长按重复/wrap 环绕）+ Compact
    // 聚焦弹层（迭代㊶）；详见 number_box_section doc
    number_box_section(ui, state);
    // tooltip 行（迭代⑱）：三档演示 + icon_button 换肤核对；详见
    // tooltip_section doc
    tooltip_section(ui);
    // InfoBar toast 行（迭代㉘）：四档 severity + 常驻档触发钮（命令式
    // 入队——无持态需求，点击即入 ctx Memory 队列，最迟下帧 TopRight
    // 显示）。人验收载体：四档色可辨、多例同角堆叠（连点几枚）、自动
    // 消失（3s 计时）、常驻档手动关、入场滑移淡入与退场淡出手感（167ms
    // Direct Entrance 档）、深浅切换
    ui.label("InfoBarToast:");
    ui.horizontal(|ui: &mut Ui| {
        let slot = ToastPosition::TopRight;
        let ctx = ui.ctx().clone();
        let fire = |ui: &mut Ui,
                    text: &str,
                    severity: InfoBarSeverity,
                    title: &str,
                    message: &str,
                    duration: f32| {
            if ui.button(text).clicked() {
                crate::info_bar_toast(&ctx, severity, title, message, duration, slot);
            }
        };
        fire(
            ui,
            "信息",
            InfoBarSeverity::Informational,
            "提示",
            "这是一条信息提示，将在 3 秒后自动消失。",
            3.0,
        );
        fire(
            ui,
            "成功",
            InfoBarSeverity::Success,
            "已保存",
            "文件已写入磁盘。",
            3.0,
        );
        fire(
            ui,
            "警告",
            InfoBarSeverity::Warning,
            "磁盘空间不足",
            "剩余空间少于 1 GB，请及时清理。",
            3.0,
        );
        fire(
            ui,
            "错误",
            InfoBarSeverity::Error,
            "保存失败",
            "无法写入配置文件，请检查磁盘权限。",
            3.0,
        );
        fire(
            ui,
            "常驻",
            InfoBarSeverity::Error,
            "常驻通知",
            "不会自动消失，点关闭钮退出。",
            0.0,
        );
    });
    // CommandBar 两节（迭代㉚）：内嵌档（Compact 闭合 → MoreButton 翻转
    // 显标签 → 溢出菜单）+ view 浮层档（入口钮锚定弹层）。详见
    // command_bar_section / command_bar_view_section doc
    command_bar_section(ui, state);
    command_bar_view_section(ui, state);
    // TeachingTip / StateToolTip 两节（迭代㉜）：Target 锚定 + 方位抽验 +
    // 非目标模式 / 全周期状态气泡（快照默认闭合/未开始——开态由组件快照
    // 驱动）。详见 teaching_tip_section / state_tool_tip_section doc
    teaching_tip_section(ui, state);
    state_tool_tip_section(ui, state);
    // Segmented 三组（迭代㉝）：Default 档单选（含图标项 + none-selected
    // 切换钮）+ Button 档 + 等宽档拉伸。详见 segmented_section doc
    segmented_section(ui, state);
    // Pivot 演示节（迭代㉞）：四段不等长标题 + 内容页按段文本联动（FlyIn
    // 换选动画人验收载体）。详见 pivot_section doc
    pivot_section(ui, state);
    // NavigationBar 演示节（迭代㉟）：堆叠项竖栏（主区四项 + footer 两项
    // ——一 selectable=false）+ 右侧选中态与回调回显联动（栏级滑动动画
    // 人验收载体）。详见 navigation_bar_section doc
    navigation_bar_section(ui, state);
    // BreadcrumbBar 演示节（迭代㊱）：全显载体（五层路径 + 点击截断示范
    // ——路径 label 联动）+ 钉宽 200 溢出载体（两载体互异 salt 子 Ui
    // 隔离——BB-19 规避通道库内实证）。详见 breadcrumb_section doc
    breadcrumb_section(ui, state);
    // PipsPager 演示节（迭代㊴）：三载体共用两字段（水平溢出 + 页数可调
    // 与程序跳页——滚动动画人验收载体 / 竖直 Visible 双钮——纵向滚动 /
    // VOnPO 双钮——显隐节奏）。详见 pips_pager_section doc
    pips_pager_section(ui, state);
    // ScrollViewer 演示节（迭代㊵）：三载体零状态袋增量（纵向长列表——
    // wheel 与条带交互 / 横向宽条带——箭头点击通道 / 双向小窗——角部形态
    // ）。详见 scroll_viewer_section doc
    scroll_viewer_section(ui);
    // FlowLayout / AdaptiveFlowLayout 演示节（迭代㊾）：Flow 混合尺寸换行 +
    // Adaptive 等宽卡列；零状态袋增量。详见 flow_layout_section doc
    flow_layout_section(ui);
    // NavigationView 行：pane 开合钮联动 + 动态项集（一项带两子项）+
    // footer 两项 + content 区显示选中路径。人验收载体：切页（指示器随
    // 选）、开合 pane（320↔48）、子项展开收起（内联缩进 31）、footer 项
    // 只发回调不选中、深浅切换与全瞬时切档手感。
    // NavigationView 是 fill-height 尾屏容器（pane 直填窗底）——置于
    // gallery 最末（模块文档「布局纪律」）
    ui.horizontal(|ui: &mut Ui| {
        ui.label("NavigationView:");
        if ui.button("开合 pane").clicked() {
            state.nav_pane_open = !state.nav_pane_open;
        }
        ui.label(format!("选中路径：{:?}", state.nav_selected));
    });
    let nav_items = [
        crate::NavigationItem::new("主页").icon(crate::icon::PAGE),
        crate::NavigationItem::new("收藏")
            .icon(crate::icon::SEARCH)
            .push_child(crate::NavigationItem::new("子项甲"))
            .push_child(crate::NavigationItem::new("子项乙")),
        crate::NavigationItem::new("关于"),
    ];
    let nav_footer = [
        crate::NavigationItem::new("设置").icon(crate::icon::SETTINGS),
        crate::NavigationItem::new("账户").icon(crate::icon::EDIT),
    ];
    let nav_selected_display = format!("{:?}", state.nav_selected);
    let _ = crate::navigation_view(
        ui,
        &mut state.nav_pane_open,
        &mut state.nav_selected,
        &nav_items,
        &nav_footer,
        None::<fn(&[usize])>,
        |ui| {
            ui.label(format!("内容区：选中路径 {nav_selected_display}"));
        },
    );
    // InfoBar toast layer（迭代㉘）：渲染入口——根 ui 每帧挂一次（浮层
    // 不占布局，置于 gallery 最末；触发钮行在上方 tooltip 段后）。demo
    // 无自动入队 → smoke 快照无 toast，gallery 可用宽守卫不受影响
    crate::info_bar_toast_layer(ui);
}
