//! Fluent AutoSuggestBox（自动建议框；规格：迭代 change 20-autosuggest.md
//! 权威表，正典回写归 docs/dev/components/auto-suggest-box.md 文档阶段）。
//!
//! WinUI AutoSuggestBox：文本框 + 建议列表弹层（官方 = dxaml 平台控件——
//! 内嵌 TextBox + SuggestionsPopup(ListView) + m_userTypedText 缓冲；本库
//! 对位 = text_edit 单行复用（hint / 清除钮案 B 白得）+ 自构造 Popup 弹层
//! （ASB-10，combo_box 决策 16 同构——popup.rs 零改动）+ combo_item 绘制
//! 子集（ASB-11——无 pill、`Sense::CLICK` 常量非 focusable、无首焦点）+
//! number_box last-seen 值模型（Reason 三值库内判））。
//!
//! 值模型（ASB-1/ASB-12）：调用方持权威文本（`&mut String`），建议调用方每帧
//! 给（防抖归调用方——官方 150ms 值进文档坑注）；缓冲（用户键入原文）库内
//! id 状态自持，还原三时序（Escape / Tab / 方向键边界回落）写回并发
//! `ProgrammaticChange`（官方 §1101/1109/1137 直译）；键入清键盘选中
//! （官方 §484-496）；清除钮清空归 UserInput 档（官方 DeleteButton 在
//! TextBox 模板内）；一切写回后 last-seen 同步防下帧重复上报。
//!
//! 坑注（迭代 review 裁定 + 官方源码实读，随实现留档）：
//!
//! - **150ms 防抖归调用方**（ASB-Q1/Q2）：官方
//!   s_textChangedEventTimerDuration = 1500000L（百纳秒，ASB.cpp §47，头文件
//!   注释明说「快打只报最后一次」）——纯即时模式 API 下归调用方职责，Learn
//!   指导页全文未提该值（勘误 12）。建议手法：调用方比对文本变化时间戳，
//!   150ms 内的重键入只刷定时器、到期才重过滤建议
//! - **UpdateTextOnSelect 恒 true**（ASB-4）：选中写回 = label 串直写 +
//!   光标移末尾（官方 §2689 put_SelectionStart 直译）；关档语义 = 调用方
//!   忽略 chosen 自行处置——不做参数（坑注留扩展位）；
//!   **TextMemberPath 消失**（label 即退化形态）——回调扩展位坑注留档
//! - **查询钮（QueryIcon）砍**（ASB-Q5）：官方默认 null 不显示；本库新增
//!   视觉面（右缘双钮列）砍入坑注，搜索框场景点名再立项；清除钮（官方
//!   DeleteButton E10A 对位）随 text_edit 白得
//! - **gap 只承载上间隙**（r2-M5 取舍）：官方 SuggestionsList Margin
//!   "0,2,0,2" 是列表上下各 2px（都在弹层内缘内）；本库 gap 2 只承载
//!   弹层与文本框之间的上间隙，**下间隙不搬运**——列表贴弹层底边。视觉
//!   差异趋零，防未来「对齐官方」时误当回归
//! - **翻屏偏差**（r1-M7）：egui Popup 默认 align_alternatives 在下方无空间
//!   时翻屏向上；官方 y 基准与 Below/Above 模式是控件自算（ASB.cpp
//!   §1329-1440）、「不可覆盖」语义——本库跟 egui 实效（自动翻转）
//! - **长文本裁剪**（r1-M4）：弹层宽钉死本体宽、无 combo 的撑宽预算通路
//!   ——item label 超宽即裁剪（弹层层级 clip 到内沿）；官方 XAML 同为
//!   裁剪对齐无碍。读图判「文字溢出弹层」时以此为准
//! - **item 视觉正源未核**（ASB-3 坑注）：官方 ASB 模板零覆写 item 容器
//!   （走 ListViewBase 默认模板）——官方默认 item 视觉正源不在本件模板内，
//!   本库以 combo_item 惯例对位（hover_bg 淡底 + 选中态、无 pill）
//! - **「No results」单行项不做特判**：官方指导页建议归数据层（调用方
//!   语义），库不做
//! - **m_ignoreTextChanges 对位**（r1-I7②）：官方只拦内层 TextBox 回环
//!   （防还原写回被误判 UserInput、再联动缓冲/选中/开层），app 面
//!   TextChanged 照发——本库对位 = 库内写回不走「键入」路径（缓冲/选中/
//!   开合联动不触发）+ last-seen 同步，Reason 如实上报（调用方可据
//!   ProgrammaticChange 跳过重过滤）
//! - **Escape 焦点语义**：官方 Escape 还原 + 关层 + Focus(Keyboard) 回
//!   TextBox（§1134-1147）；egui 全局 Esc 交焦点清在 begin_pass（number_box
//!   坑注同源）——控件内显式 refocus + `suppress_got_focus` 一帧抑制
//!   （官方 m_suppressSuggestionListVisibility 机制对位），否则 refocus 帧的
//!   gained_focus 会经 GotFocus 通路重开刚关的层
//! - **a11y**（ASB-8）：文本框保留 TextInput role（egui 载体直译）；官方
//!   Group（AutomationControlType）+ Invoke pattern + 受控 peer 机制
//!   （SetCurrentControlledPeer——读屏焦点跟随选择不跟真焦点）egui 无惯例
//!   通道——坑注留档；弹层项 role 跟 combo_box 先例（MenuItem + selected）
//! - **SIP / 横竖屏 / Gamepad / IME 遗产面砍留**：InputPane 挂接、
//!   Landscape/Portrait 视觉态、GamepadOrRemote 分支、IME 候选窗避让均为
//!   官方桌面无关面（research A.2.3），不搬运
//! - **LightDismissOverlayMode 跟实效不跟属性面**（勘误 5）：官方属性默认
//!   模板零绑定不可达——本库走 egui Popup light dismiss（CloseOnClickOutside）

use egui::text::{CCursor, CCursorRange};
use egui::widgets::text_edit::TextEditState;
use egui::{
    Align, CornerRadius, Frame, Key, Layout, Margin, Popup, PopupCloseBehavior, PopupKind,
    Response, Role, ScrollArea, Sense, Stroke, TextStyle, TextWrapMode, Ui, WidgetInfo, WidgetText,
    pos2, vec2,
};

use super::combo_box::{COMBO_ITEM_CORNER, COMBO_ITEM_MARGIN, COMBO_ITEM_PADDING};
use super::progress::corner_radius;
use crate::palette::palette;
use crate::spec::CORNER_WINDOW;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 建议列表高上限 374（官方 `AutoSuggestListMaxHeight`——g.xaml §28/§2810；
/// ScrollArea max_height 对位）
pub const SUGGEST_LIST_MAX_HEIGHT: f32 = 374.0;
/// 弹层与文本框间隙 2（官方 AutoSuggestListMargin "0,2,0,2" 承载——只取
/// 上间隙，下间隙不搬运；r2-M5 取舍坑注；与 combo 的 gap 0 不同的独立常量）
pub const SUGGEST_LIST_GAP: f32 = 2.0;

/// 库内状态子 id salt（由 text_edit 的 auto id 派生，禁全局常量 id——
/// number_box STATE_SALT 同纪律）
const STATE_SALT: &str = "fluent2_auto_suggest_state";

/// 建议项（`Suggestion<T>`）：`label` = 选中写回文本（UpdateTextOnSelect
/// 退化形态——TextMemberPath 消失，ASB-4）；`value` = 提交载荷（owned，
/// ASB-9）。
#[derive(Clone, Debug)]
pub struct Suggestion<T> {
    /// 选中写回文本（label 串直写）
    pub label: String,
    /// 提交载荷（chosen / submitted.chosen_suggestion 按值携带——Clone 只
    /// 发生在选中/提交帧）
    pub value: T,
}

/// 文本变化原因（官方 AutoSuggestionBoxTextChangeReason 三值直译；
/// last-seen 值模型库内判——number_box 同型）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextChangeReason {
    /// 用户键入 + 清除钮清空（官方 DeleteButton 在 TextBox 模板内——ASB-12）
    UserInput,
    /// 调用方帧间改 text + 库内还原写回（Escape/Tab/边界回落——官方
    /// §1101/1109/1137 直译）
    ProgrammaticChange,
    /// 导航写回 / 点击建议项写回（官方 §2380）
    SuggestionChosen,
}

/// 提交信号载荷（官方 QuerySubmitted 事件直译）。
#[derive(Clone, Debug)]
pub struct QuerySubmit<T> {
    /// 恒为文本框当前文本（官方 QueryText）
    pub query: String,
    /// 有选中提交携带项值；Enter 无选中 / 点击无项时 None
    pub chosen_suggestion: Option<T>,
}

/// AutoSuggestBox 返回面（owned 信号——ASB-9 定案）。
#[derive(Clone, Debug)]
pub struct AutoSuggestResponse<T> {
    /// 本帧文本变化及原因（含库内还原写回——ASB-12；last-seen 模型：
    /// 帧首值 ≠ 上帧末值 → ProgrammaticChange 优先，r1-M6）
    pub text_changed: Option<TextChangeReason>,
    /// 本帧选中的建议（导航/点击，owned——Clone 只发生在选中帧）
    pub chosen: Option<T>,
    /// Enter/点击提交（官方 QuerySubmitted 直译；关层同帧）
    pub submitted: Option<QuerySubmit<T>>,
    /// 帧末弹层开合态（库内自持只读；可见性门 = 建议非空——r2-M6）
    pub suggestion_list_open: bool,
    /// 内层 text_edit Response 逐字透传（r2-I1 定稿——多行 text_edit 先例
    /// 同构）：调用方由此获得 `lost_focus` / `has_focus` / `rect` 通道
    /// （blur 提交惯用法「失焦即查询」可达）
    pub edit: Response,
}

/// 库内 id 状态（缓冲自持 + last-seen + 键盘选中 + 开合命令；跨帧持久）。
#[derive(Clone, Default)]
struct AsbState {
    /// m_userTypedText 对位：用户键入原文（仅 UserInput 原因写入——官方
    /// §479）；还原三时序写回 text
    buffer: String,
    /// 上帧末文本（last-seen 比对判「调用方帧间写入」；一切写回后同步）
    last_seen: String,
    /// 键盘选中索引（None = 官方 SelectedIndex -1；不循环——官方 §1028-1125）
    selected: Option<usize>,
    /// 弹层开合命令（可见性门在渲染端：建议非空才呈现——r2-M6）
    open: bool,
    /// Escape refocus 帧的 gained_focus 抑制（官方
    /// m_suppressSuggestionListVisibility 机制对位——坑注）
    suppress_got_focus: bool,
}

/// Fluent AutoSuggestBox：文本框 + 建议列表弹层（键入过滤、Down/Up 键盘
/// 导航、Escape/Tab 还原缓冲、Enter 提交、点击建议项提交）。
///
/// - `text`：调用方持权威文本（`&mut String`）；程序化改值宜在无焦点时进行
///   （last-seen 模型帧间改值如实上报 ProgrammaticChange）
/// - `suggestions`：**调用方每帧供给**（按值迭代器即可——库内逐帧收集；
///   防抖归调用方，官方 150ms 值见模块坑注）；空迭代器 = 层不开（可见性门）
/// - `T: Clone`：选中/提交帧按值携带（逐帧供给零 Clone 开销）
///
/// # 同帧双 Some 指引（r2-M7）
///
/// 点击建议项 / Enter-有选中帧，`chosen` 与 `submitted.chosen_suggestion`
/// 同帧各持一份独立 Clone（官方 SuggestionChosen + QuerySubmitted 双事件
/// 直译，语义忠实非互斥）——调用方**以 `submitted` 为动作信号、`chosen` 为
/// 选择信号**，勿当互斥信号双执行。
pub fn auto_suggest_box<T: Clone>(
    ui: &mut Ui,
    text: &mut String,
    suggestions: impl Iterator<Item = Suggestion<T>>,
) -> AutoSuggestResponse<T> {
    let items: Vec<Suggestion<T>> = suggestions.collect();
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // id 预查（text_edit 单行版同法——peek 不消费；本函数在 text_edit 之前
    // 无其他分配，两处 next_auto_id 同值）
    let id = ui.next_auto_id();
    let state_id = id.with(STATE_SALT);
    let mut st = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<AsbState>(state_id))
        .unwrap_or_default();
    let prev_last_seen = st.last_seen.clone();

    let mut text_changed: Option<TextChangeReason> = None;
    let mut chosen: Option<T> = None;
    let mut submitted: Option<QuerySubmit<T>> = None;
    let mut restore_to: Option<String> = None; // 还原写回（Escape/Tab/边界回落）
    let mut nav_index: Option<usize> = None; // 导航写回（label 直写）
    let mut cursor_to_end = false;

    // ---- 帧间调用方写入（last-seen 模型；ProgrammaticChange 优先——r1-M6）----
    // 官方 ProgrammaticChange 不联动缓冲/选中/开层（m_userTypedText 仅
    // UserInput 写入）——只上报，如实忠实
    let frame_start = text.clone();
    if frame_start != prev_last_seen {
        text_changed = Some(TextChangeReason::ProgrammaticChange);
        st.last_seen = frame_start;
    }

    let list_visible = st.open && !items.is_empty();

    // ---- 键盘导航（官方 OnKeyDown §992-1170 直译；焦点恒在文本框——官方
    //      §573-575 注释直译，键盘通道走库内选中索引不借 egui 焦点）。
    //      帧首聚焦预读 gate：Escape 帧 egui begin_pass 已清焦（number_box
    //      坑注同源），Escape 处理走下方 lost_focus 通道 ----
    if enabled && list_visible && ui.ctx().memory(|mem| mem.has_focus(id)) {
        let down = ui
            .input_mut(|input| input.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowDown));
        let up =
            ui.input_mut(|input| input.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowUp));
        let last = items.len() - 1;
        if down > 0 {
            // Down：未选中 → 进 0；尾处 → 边界回落（还原缓冲 + 取消选中，
            // 层不关）；中间态 → +1（不循环）
            st.selected = match st.selected {
                None => {
                    nav_index = Some(0);
                    Some(0)
                }
                Some(i) if i >= last => {
                    restore_to = Some(st.buffer.clone());
                    None
                }
                Some(i) => {
                    nav_index = Some(i + 1);
                    Some(i + 1)
                }
            };
        } else if up > 0 {
            // Up：未选中 → 进尾；0 处 → 边界回落；中间态 → −1
            st.selected = match st.selected {
                None => {
                    nav_index = Some(last);
                    Some(last)
                }
                Some(0) => {
                    restore_to = Some(st.buffer.clone());
                    None
                }
                Some(i) => {
                    nav_index = Some(i - 1);
                    Some(i - 1)
                }
            };
        }
        // Tab（列表开）：还原 + 关层，**不拦**（官方 §1127-1146 不 Handled
        // ——焦点转移照走；与 Escape 共用还原段）
        if ui.input(|input| input.key_pressed(Key::Tab)) {
            restore_to = Some(st.buffer.clone());
            st.open = false;
        }
    }

    // ---- 库内写回（add 前完成——本帧即显示还原/导航文本；写回不走「键入」
    //      路径（缓冲/选中/开合联动不触发——m_ignoreTextChanges 对位坑注），
    //      last-seen 帧末统一同步防下帧重复上报）----
    if let Some(value) = restore_to.take() {
        if *text != value {
            *text = value;
            if text_changed.is_none() {
                text_changed = Some(TextChangeReason::ProgrammaticChange);
            }
        }
    } else if let Some(i) = nav_index.take() {
        let value = items[i].label.clone();
        if *text != value && text_changed.is_none() {
            *text = value;
            text_changed = Some(TextChangeReason::SuggestionChosen);
        }
        chosen = Some(items[i].value.clone());
        cursor_to_end = true; // 官方 §2689 put_SelectionStart(len)
    }

    // ---- 本体（text_edit 单行复用——官方 TextBox 模板收敛档；hint / 清除
    //      钮案 B 手势锁存白得）----
    let resp = crate::text_edit(ui, text);

    // ---- 用户输入判定（值比对主源；resp.changed() 佐证——egui changed 只
    //      来自输入事件（键入/粘贴/清除钮 mark_changed），库内 add 前写回与
    //      调用方帧间写入均不置位）----
    if resp.changed() && text_changed.is_none() {
        text_changed = Some(TextChangeReason::UserInput);
        st.buffer = text.clone(); // 缓冲更新（官方 §479——仅 UserInput 写入）
        st.selected = None; // 键入清选中（官方 §484-496 直译）
        st.open = true; // 开层命令（可见性门在渲染端——官方 §1284-1323 开条件）
    }

    // ---- GotFocus（官方 §933-978 直译）：有文本 → 开层命令；统一走可见性
    //      门（r2-M6——有文本但建议空 → 层不开）；Escape refocus 帧抑制
    //      （官方 m_suppressSuggestionListVisibility 对位）----
    if resp.gained_focus() {
        if st.suppress_got_focus {
            st.suppress_got_focus = false;
        } else if !text.is_empty() {
            st.open = true;
        }
    }

    // ---- 失焦/Enter/Escape 帧（lost_focus 同帧语义——number_box 先例）----
    // 「按在自家弹层上」探针：点击建议项的按下帧 egui SurrenderFocusOn::Clicks
    // 会使文本框失焦（number_box 双钮同源坑注）——此系「点击自家弹层」的
    // 失焦，不得走 LostFocus 关层分支（关早了 item 的 clicked() 永远落空
    // ——release 帧需要弹层在场），层由 clicked() 分支自关
    let popup_area_id = Popup::default_response_id(&resp);
    let popup_rect_last = ui.ctx().read_response(popup_area_id).map(|r| r.rect);
    let pressing_in_popup = ui.input(|input| {
        input.pointer.any_down()
            && input
                .pointer
                .press_origin()
                .zip(popup_rect_last)
                .is_some_and(|(pos, rect)| rect.contains(pos))
    });
    let esc_now = ui.input(|input| input.key_pressed(Key::Escape));
    let enter_now = ui.input(|input| input.key_pressed(Key::Enter));
    let mut blur_close = false;
    if resp.lost_focus() {
        if esc_now && list_visible {
            // Escape（列表开——官方 §1134-1147）：还原缓冲（§1137 直译，
            // ProgrammaticChange）+ 关层 + 焦点回文本框（Focus(Keyboard)——
            // egui begin_pass 已清焦，显式 refocus；gained_focus 经抑制位）
            if *text != st.buffer && text_changed.is_none() {
                *text = st.buffer.clone();
                text_changed = Some(TextChangeReason::ProgrammaticChange);
            }
            st.open = false;
            st.selected = None;
            st.suppress_got_focus = true;
            ui.ctx().memory_mut(|mem| mem.request_focus(resp.id));
        } else if enter_now {
            // Enter 提交（官方 §1149-1160 SubmitQuery；开合皆提交——无选中
            // → chosen_suggestion = None、query = 当前文本）+ 关层
            let chosen_val = st
                .selected
                .filter(|i| *i < items.len())
                .map(|i| items[i].value.clone());
            if let Some(v) = &chosen_val {
                chosen = Some(v.clone()); // 同帧双 Some 各持一份独立 Clone（r2-M7）
            }
            submitted = Some(QuerySubmit {
                query: text.clone(),
                chosen_suggestion: chosen_val,
            });
            st.open = false;
            st.selected = None;
        } else {
            // 其余失焦（点击外部/Tab 次帧）：关层（官方 §885-926 LostFocus）
            // ——应用点后移到弹层渲染后（pressing_in_popup 豁免，见上）
            blur_close = true;
        }
    }

    // ---- 弹层（ASB-10 自构造——combo 决策 16 同构，popup.rs 零改动）：
    //      gap 2 / padding 0 自绘 frame / 宽 = 本体宽（无最小宽概念——combo
    //      撑宽链不搬）/ max_height 374 / PopupKind::Popup（非 Menu——层内
    //      方向键接管与库内选中索引冲突，ASB-11①）/ light dismiss ----
    let mut popup_open = st.open && !items.is_empty() && enabled;
    if popup_open {
        let frame = Frame {
            inner_margin: Margin::ZERO, // 官方 "-1,0,-1,0" 抵消手法不搬运（勘误 9）
            fill: p.layer_bg,           // SystemControlTransientBackground 收敛先例
            stroke: Stroke::new(1.0, p.border_default),
            corner_radius: CornerRadius::same(CORNER_WINDOW),
            ..Frame::new()
        };
        let mut clicked_index: Option<usize> = None;
        Popup::from_response(&resp)
            .open_bool(&mut popup_open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside) // light dismiss 同语义
            .kind(PopupKind::Popup)
            .layout(Layout::top_down(Align::LEFT))
            .gap(SUGGEST_LIST_GAP) // 官方 Margin 0,2,0,2 承载——只上间隙（r2-M5）
            .frame(frame)
            .width(resp.rect.width()) // 官方 Width = ASB ActualWidth（§554-571）
            .show(|ui| {
                // 项距全由 item margin 上下 2+2 承担（menu/combo 同款）
                ui.spacing_mut().item_spacing.y = 0.0;
                ScrollArea::vertical()
                    .max_height(SUGGEST_LIST_MAX_HEIGHT)
                    .show(ui, |ui| {
                        for (i, item) in items.iter().enumerate() {
                            // 字段级捕获（edition 2021 disjoint capture——只读
                            // st.selected，与 show 之后的 st.open 写互不相交）
                            let is_selected = st.selected == Some(i);
                            let row = suggest_item(ui, &item.label, is_selected);
                            if row.clicked() {
                                clicked_index = Some(i);
                            }
                        }
                    });
            });
        // egui light dismiss 写回（Escape / 点击层外）同步回命令位
        st.open = popup_open;
        if let Some(i) = clicked_index {
            // 点击建议项（官方 OnListViewItemClick §2413-2434 → 异步
            // SubmitQuery 的即时模式等价）：写回 + chosen + submitted 同帧
            // 双 Some（r2-M7）+ 关层（官方 §874）
            let item = &items[i];
            if *text != item.label {
                *text = item.label.clone();
                if text_changed.is_none() {
                    text_changed = Some(TextChangeReason::SuggestionChosen);
                }
            }
            chosen = Some(item.value.clone());
            submitted = Some(QuerySubmit {
                query: item.label.clone(), // QueryText = TextBox 当前文本 = 写回后 label
                chosen_suggestion: Some(item.value.clone()),
            });
            st.selected = None;
            st.open = false;
            cursor_to_end = true; // 官方 §2689（选中写回路径同移末尾）
            // 焦点回文本框（官方 §573-575 焦点恒在 TextBox——点击项不夺焦；
            // egui SurrenderFocusOn 已在按下帧清焦，显式 refocus，抑制位防
            // gained_focus 帧经 GotFocus 通路重开刚关的层）
            st.suppress_got_focus = true;
            ui.ctx().memory_mut(|mem| mem.request_focus(resp.id));
        }
        // blur 关层后置应用（Escape/Enter/Tab 已前置内联；本处只兜「点击外部
        // 失焦/Tab 次帧」——点击自家弹层的按下帧豁免，见 pressing_in_popup）
        if blur_close && !pressing_in_popup {
            st.open = false;
        }
    }

    // ---- 光标移到文本末尾（官方 §2689 put_SelectionStart(len)——导航/点击
    //      写回共用；add 后写 TextEditState 下帧生效，number_box 手法）----
    if cursor_to_end {
        let mut tstate = TextEditState::load(ui.ctx(), resp.id).unwrap_or_default();
        tstate
            .cursor
            .set_char_range(Some(CCursorRange::one(CCursor::end_of_str(text))));
        tstate.store(ui.ctx(), resp.id);
    }

    // ---- last-seen 同步（帧末权威值——键入/写回/还原后统一，下帧比对不
    //      重复上报）+ 帧末开合态 + 状态回存 ----
    st.last_seen = text.clone();
    let suggestion_list_open = st.open && !items.is_empty();
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(state_id, st));

    AutoSuggestResponse {
        text_changed,
        chosen,
        submitted,
        suggestion_list_open,
        edit: resp,
    }
}

/// 建议项行（combo_item 绘制子集复用——ASB-11：无 pill；`Sense::CLICK`
/// **常量**纯 click 非 focusable，Tab 焦点链进不来（button.rs caption 陷阱
/// 坑注手法——`Sense::click()` 方法自带 FOCUSABLE 禁用）；hover/selected
/// 视觉档随 combo 档位表；超宽 label 裁剪——弹层层级 clip（r1-M4 坑注））。
/// 命中区 = item 本体；`clicked()` 为选择判定（层随 auto_suggest_box 编排
/// 关闭）。
fn suggest_item(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let text: WidgetText = label.into();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    // 自然高 = item padding 纵和（5+7=12）+ 文本行高（combo_item 决策 14 同式）
    let natural_height =
        COMBO_ITEM_PADDING.top as f32 + COMBO_ITEM_PADDING.bottom as f32 + galley.size().y;

    // 纵向前后各 2px（XAML margin 上下不折叠——项距全由这里承担）
    ui.add_space(COMBO_ITEM_MARGIN.top as f32);
    let response = ui
        .horizontal(|ui| {
            // 左沟（官方 gutter 5）：命中区不含沟
            ui.add_space(COMBO_ITEM_MARGIN.left as f32);
            let (rect, response) = ui.allocate_exact_size(
                vec2(
                    ui.available_width() - COMBO_ITEM_MARGIN.right as f32,
                    natural_height,
                ),
                Sense::CLICK, // 常量非 focusable——ASB-11②
            );
            // AccessKit：role=MenuItem + selected 态（combo_box 先例同款）
            response.widget_info(|| {
                WidgetInfo::selected(Role::MenuItem, enabled, selected, label.to_owned())
            });

            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                let pressed = enabled && response.is_pointer_button_down_on();
                let hovered = enabled && response.hovered();

                // 底色档序（combo_item 同表：hover/pressed 判定优先于 selected 底）
                let fill = if !enabled {
                    None
                } else if pressed {
                    Some(if selected { p.hover_bg } else { p.pressed_bg })
                } else if hovered {
                    Some(if selected { p.pressed_bg } else { p.hover_bg })
                } else if selected {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, corner_radius(COMBO_ITEM_CORNER), fill);
                }

                // 文本档（combo_item 同表：pressed 退 text_secondary）
                let text_color = if !enabled {
                    p.text_muted
                } else if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                painter.galley(
                    pos2(
                        rect.left() + COMBO_ITEM_PADDING.left as f32,
                        rect.top() + COMBO_ITEM_PADDING.top as f32,
                    ),
                    galley,
                    text_color,
                );

                // 无焦点环：项恒非 focusable（键盘选中态只走库内索引 + 视觉档
                // 表达，不借 egui 焦点——ASB-11③）
            }
            response
        })
        .inner;
    ui.add_space(COMBO_ITEM_MARGIN.bottom as f32);
    response
}
