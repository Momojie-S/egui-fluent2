# egui-fluent2

自用 Fluent 2（Windows 11 / WinUI 3 原生设计语言）主题与控件子集，实现于 egui 0.38。

从 rust-switchhosts R3–R5 三轮实机打磨的手绘控件提炼而来，逐步向 Fluent 2 官方规范
全集补齐。目标：应用一眼可辨「Win11 原生应用」。

## 定位

- **通用完整的 Fluent 2 组件库**：以官方规范全集为目标逐件实现；API 稳定性只对自己项目负责；消费方提出的需求优先排期
- **自绘优先**：egui 原生 `Button` 显式 `.fill()` 会覆盖全局状态档（hover/pressed
  永远无反馈），`Button::frame(false)` 零反馈——本库控件统一实现 Fluent 交互
  状态档：hover 必须可见、pressed 相对 hover 更进一档（Subtle 系随主题升档 /
  卡系按压下沉——style.md 总则两型声明）、键盘焦点画 accent 焦点环
- **accent 钉值语义**：accent 系钉官方默认盘观察值，不随用户系统强调色
  （运行时读系统强调色超 egui 能力边界，不立项）
- **Windows 语义**：字体（Segoe UI / Segoe MDL2 Assets）与图标码位是 Windows 专属；
  缺失时退化到兜底字体链，观感降级但可编译可用

## 接入

```toml
[dependencies]
egui-fluent2 = { git = "https://github.com/Momojie-S/egui-fluent2", branch = "main" }
```

```rust
use egui_fluent2::*;

// setup 阶段（eframe AppCreator 内）三连，避免首帧闪烁：
install_fonts(&cc.egui_ctx, &FontFallback {
    regular: Some(include_bytes!("assets/Inter-Regular.ttf")),
    bold: Some(include_bytes!("assets/Inter-SemiBold.ttf")),
});
install_styles(&cc.egui_ctx);
apply_preference(&cc.egui_ctx, ThemePreference::Dark);

// 每帧手绘位取色（铁律：每帧取，禁止缓存 Theme）：
let p = palette(ctx.theme());
```

两条铁律（详见 crate 文档）：手绘色每帧经 `palette(ctx.theme())` 取；字体安装只
用 `add_font`，禁止 `set_fonts`。

## 控件清单

| 函数 | 说明 |
|---|---|
| `filled_button` / `standard_button` / `icon_button` / `primary_icon_button` / `flat_text_button` / `caption_button_at` / `drop_down_button` | 按钮家族七件：主操作实底钮（色档公式吃传入 fill）、标准钮（DefaultButtonStyle 档：半透明 control_fill 底 + 1px 描边 + text_primary 文字，官方标准钮形态）、26×26 图标钮（tooltip 兼 a11y label）、主色图标钮（accent 实底四态同 filled_button，与 icon_button 同壳同签名只换色档，tip 必填、兼无障碍名与 tooltip；一个布局只放一枚；AccentButtonStyle × 图标内容的组合用法——官方无专属件）、扁平文字钮、标题栏钮（绝对坐标、close 红底反白）、下拉按钮（DefaultButtonStyle 档 + chevron，点击开菜单调用方编排）（Fluent 状态档） |
| `split_button`（+ `SplitButtonResponse`） | 拆分按钮：主半执行 + 次半开层的双命中区按钮（35/35/1 三段、主次 hover·pressed 独立换档、flyoutOpen 两半同 pressed 档）、Alt+Down 键盘开层独立信号、弹层调用方编排锚 primary（Fluent 规格） |
| `toggle_button` / `toggle_button_icon` / `toggle_button_icon_only` / `pill_button` / `pill_button_icon` / `pill_button_icon_only` | 双态开关钮六入口：形态是按钮、语义是开关——未选中域 = standard_button 色面（control_fill 底 + 1px 描边）、选中域 = filled_button 色面（accent 实底 + opacity 阶梯 + 无描边）、Space/Enter 切换（官方双键接受语义）、`Role::Button` + Toggled 双态通道；图标档 = 16 号图标与文字横排（间距 8、图标与文字逐状态同色）、纯图标档 38×32（tip 必填、兼无障碍名与 tooltip；混排档无障碍名 = 纯文字不含码位）；`pill_button` 系为胶囊变体（圆角=高/2、色面键盘无障碍全同表；**qfw 自有形态件——官方无对位控件，非官方形态收录**，图标 pill 为非官方形态上的扩展，选型指引见组件页坑注）（ToggleButton 官方规范） |
| `check_box` / `check_box_two_state` / `check_box_three_state` | 复选框三入口：bool 两态 / 可空布尔两态循环 / 可空布尔三态循环（`None` = 不确定态：accent 实底 + 短横线，官方 IsChecked 可空直译；三态点击序 未选 → 选中 → 不确定态 → 未选；无障碍 Toggled 三值直通；「全选」父框用两态循环入口）、整行命中、键盘可切、矢量对勾（Fluent 状态档，WinUI CheckBox 规范） |
| `radio_selected` / `radio_value` | 单选钮：bool 与枚举两入口，互斥语义（Fluent 状态档） |
| `text_edit` / `text_edit_with_hint` / `text_edit_with_width` / `multiline_text_edit` / `multiline_text_edit_with_width` | 文本框：单行（32px 高、聚焦下划线、清除按钮——框宽大于 5 倍字号才显示）与多行（默认撑满可用宽、高度自适应+封顶滚动、高度动画、Enter 换行）两形态 + `_with_width` 宽度变体（主函数全参 + width 尾追，desired_width 单点覆盖）（Fluent 状态档） |
| `password_edit` / `password_edit_with_width` | 密码框（text_edit 家族）：egui 原生圆点掩码 + 显隐钮（按住临时显明文、释放写回 `reveal_visible=false` 契约——调用方持权威态）、聚焦后键入内容才出钮、预填密码聚焦不出钮，框宽须大于 5 倍字号（PasswordBox 直译）；`_with_width` 宽度变体同家族口径 |
| `search_line_edit` / `search_line_edit_with_width`（+ `SearchLineEditResponse`） | 搜索框（text_edit 家族，TextBox + QueryIcon 直译）：右缘双钮并列（清除居左现役全套 + 搜索钮恒显 34px）、点搜索钮提交（非空发 `search`、空文本发 `cleared` 且不清文本、同帧互斥）、回车不触发（调用方可自接 lost_focus+Enter 一行）；`_with_width` 宽度变体（width = 框总宽，双钮 zone 从右缘推导零耦合）；需要建议弹层用 `auto_suggest_box` |
| `hyperlink_button` | 超链接钮：accent 文字恒下划线、hover/pressed 两级灰化（官方反直觉语义——灰化非禁用）、四态只换前景、`Role::Link`、url 打开归调用方消费 `clicked()`（HyperlinkButton 直译） |
| `info_badge_dot` / `info_badge_value` / `info_badge_icon` / `info_badge_at`（+ `BadgeLevel` / `BadgeSpec` / `BadgePosition`） | 徽标族：圆点/数字/图标三形态五档色（attention=accent、informational 中性灰、success/caution/critical 语义盘色）、胶囊保形（宽<高拉正方）、六方位骑缝贴附（目标角/边半嵌、同容器直画）、零 a11y 节点（InfoBadge 直译） |
| `auto_suggest_box`（+ `Suggestion` / `TextChangeReason` / `AutoSuggestResponse` / `QuerySubmit`） | 自动建议框：文本框 + 建议列表弹层、键入过滤（防抖归调用方）、Down/Up 导航写文本、Escape/Tab 还原键入缓冲、Enter/点击提交（owned 信号）、Reason 三值库内判（Fluent 规格） |
| `slider` / `slider_stepped` | 滑块：4px 轨 + 双层 thumb、点轨跳转、键盘含 Home/End（Fluent 状态档） |
| `number_box`（+ `NumberBox` builder） | 数字输入框：`Option<f64>` 无值语义（清空/步进无效/清除即 None）、范围 clamp + 环绕开关、↑↓/PageUp/PageDown 步进、步进钮三档（Hidden / Inline 双钮常驻 / Compact 聚焦弹层双钮——qfw CompactSpinBox / CompactDoubleSpinBox 对位，官方 NumberBox SpinButtonPlacementMode 直译）长按重复 + 到端点禁用、清除钮（Fluent 规格） |
| `progress_bar` / `progress_ring` | 进度指示：3px 条 + 1px 背轨、32px 环、确定性/不确定动画（Fluent 规格） |
| `flyout` / `menu_flyout` / `flyout_with_placement` / `menu_flyout_with_placement`（+ `FlyoutPlacement` / `MenuItem` builder / `menu_item` 族） | 弹层基建：flyout 容器与菜单弹层、light dismiss、Fluent 预设；菜单项四能力（图标位 / 勾选标记 / 快捷键 / 子菜单 400ms 编排）builder 全参数化组合、占位对齐与容器宽自适应；带方位变体（`FlyoutPlacement` 十二档，官方 FlyoutPlacementMode 直译——四序回退 + 沿缘滑动 + 与锚件之间留间距，取官方 FlyoutMargin） |
| `edit_menu_flyout`（+ `EditAction` / `EditMenuState`） | 编辑动作菜单预设：剪切/复制/粘贴/撤销/重做/全选右键菜单、条件矩阵库内判（只读/选区/文本/撤销栈）、动作信号面返回、执行权归调用方、光标点锚（Fluent EditMenu 语义直译） |
| `command_bar` / `command_bar_view`（+ `command_button` / `CommandButton` / `CommandBarUi` / `CommandBarResponse` / `CommandButtonId` / `LabelPosition` / `ClosedDisplayMode`） | 命令条双形态：内嵌件四区命令条（Content 左闭包槽 + 主命令右对齐横排 + MoreButton 三点按计算链显隐 + 溢出菜单装次命令、闭合 48/展开 64、标签档与闭合显示档各三档、动态溢出恒开、light dismiss 三通道 + Escape 逐层）与浮层件（入口钮锚定弹层装恒紧凑 bar 36×34、双层编排菜单选完浮层留）；组成件图标+标签命令钮（68 标准宽、tooltip 兼 a11y）、收集序令牌动作通道主区/溢出同轨（Fluent CommandBar 官方直译；浮层档 qfw 对应物） |
| `tooltip` / `tooltip_bottom` / `tooltip_on_disabled` / `tooltip_bottom_on_disabled` | 悬停/键盘聚焦提示：Fluent 弹层档（4 圆角 + 320 最大宽 + 0.083s 淡入）、上下两方向档自动翻面、时序/单例白得 egui 链、无障碍显式保全、无 Esc 关闭（Fluent 规格）；`_on_disabled` 变体为 disabled 控件 opt-in 悬停提示（非官方形态——默认不启用，enabled 时行为同现役） |
| `combo_box`（+ `combo_item`） | 下拉选择：32px 按钮 + 菜单弹层、淡底选中档 + accent pill、键盘导航（Fluent 规格） |
| `editable_combo_box`（+ `EditableComboBoxResponse` / `TextSubmit`） | 可编辑下拉选择（ComboBox 编辑档）：关闭态文本框形态 + 右缘箭头带开全量项弹层（键入不过滤）、文本框内前缀补全（补全后缀成选区、续键入替换、Backspace 精确匹配防卡住）、Enter/失焦提交（命中选中 / 未命中自定义值 `submitted`）、Escape 还原登记锚（尾段回写呈现值——提交后新键入不受回退保护）、`selected`+`text` 双轨值模型（程序改选中联动文本）；纯选择用 `combo_box`、键入过滤建议用 `auto_suggest_box`（ComboBox IsEditable 官方规范） |
| `info_bar`（+ `InfoBarSeverity`） | 信息条：四档严重级别横幅、彩色图标盘 + 反色字形、可选动作钮、关闭钮（Fluent 规格） |
| `info_bar_toast`（+ `info_bar_toast_layer` / `ToastPosition`） | 信息条 toast 形态：命令式入队 + 根 ui 挂层两段式、屏幕六方位浮层、多例同角堆叠（边距 24/间距 16）、duration 自动消失（<=0 常驻）、入场滑移淡入/退场淡出，四档 severity 视觉复用 info_bar（qfw InfoBarManager 规范） |
| `settings_card`（+ `switch_setting_card` / `range_setting_card` / `push_setting_card` / `primary_push_setting_card` / `hyperlink_setting_card` / `combo_box_setting_card` 预装组装六函数） | 设置卡：图标 + Header/Description 双行 + 动作区闭包槽、双形态（静态/可点击）、476/286 双阈值换向（WCT SettingsCard 规范）；预装档组装函数 = 静态卡 + 现役内件（开关/滑杆+值标签/标准钮/主色钮/超链接/下拉）的便捷封装，卡本体恒静态交互归内件（qfw 五件对位） |
| `card` / `simple_card` | 卡片地基：通用卡容器两档——可点击卡（卡系三态底色档 + 焦点环 + 必填 a11y 名通道 + `clicked()`）与纯静态卡（`expander_content_bg` 底），内容闭包自管布局（官方 CardBackground/CardStroke 色刷锚） |
| `separator` / `separator_vertical` | 分隔线：横/竖 1px hairline（`divider` 专槽）、交叉方向前后间隙各 1（总占高/宽恒 3 与参数无关）、`Role::Splitter` a11y 节点 |
| `flow_layout` / `FlowLayout`、`adaptive_flow_layout` / `AdaptiveFlowLayout`（+ `AdaptiveFlowLayoutUi`） | 流式布局两入口：FlowLayout 左到右排项、放不下（严格 `>`）换行、行高取行内最高项、项左上对齐保持自然尺寸（默认间距 10/10，固定宽子 Ui 内须重置 wrap_mode 才换行）；AdaptiveFlowLayout 按最小项宽（默认 200）算每行列数、均分可用宽为等宽卡（可最大宽封顶不重算列数）、每 cell 固定宽内容自然高（间距 10/10，默认无封顶）；零绘制纯布局、无动画（qfw FlowLayout / AdaptiveFlowLayout 直译——非官方形态，opt-in） |
| `label_caption` ~ `label_display` | 字阶九档薄函数族：官方 Typography ramp 全档（Caption 12 / Body 14 / Body Strong / Body Large 18 / Body Large Strong / Subtitle 20 / Title 28 / Title Large 40 / Display 68），Semibold 档 ui-bold 映射、色不预设 |
| `toggle_switch` / `toggle_switch_labeled` | 开关：纯开关件（40×30 独立命中，卡片/行内装配）与整行带 label 两形态、40×20 胶囊轨道 + 圆 knob 双态、On accent 底 + 位移动画（Fluent 规格） |
| `settings_expander`（+ `settings_expander_item`） | 设置卡展开器：header 行 + 可展开子项区、平移+裁切展开动画、子项档卡（WCT SettingsExpander 规范） |
| `tab_view`（+ `TabItem` / `TabWidthMode`） | 标签视图：tab 条区（图标+标题+关闭钮、可选 Add 钮）+ 内容区一体、选中底翼片形状、Equal/SizeToContent 两宽度档；页签放不下时两端滚动钮 + 横向滚动（WinUI TabView 规范） |
| `segmented`（+ `Segmented` builder / `SegmentedItem` / `SegmentedStyle`） | 分段控件：2-5 项互斥单选全可见钮组（选中态 `Option<usize>` 调用方持、None=官方初始无选态）、Default 档（底块+描边+accent pill 伸缩三层选中指示、hover 三档 margin、167ms 伸缩+83ms 淡变+按下 0.96、恒等宽两布局）与 Button 档（filled accent 按钮组、uniform padding 11）两样式、方向键移焦不选中（官方 SingleSelectionFollowsFocus 语义）、滑动指示 opt-in（Toolkit Segmented 规范；滑动档 qfw 形态 opt-in） |
| `pivot`（+ `PivotItem`） | 页顶分区切换容器（WinUI Pivot 规范；**官方 Win11 指南层不推荐**——选型指引见组件页坑注）：标题头（48px 行高/24px 大字/前景灰化四阶 + 2px accent 下划线横贯项全宽瞬切）+ 内容面板（12px 侧距、FlyIn 滑入 767ms 单页方案）、恒有选中（初始第 0 项）、键盘标题区方向键直接换选 + Home/End、Ctrl+PageUp/Down 换页（与 segmented 的「方向键移焦不选中」语义相反，各随正源） |
| `pips_pager` / `PipsPager` | 分页圆点指示器（选中页大圆点 + 溢出居中滚动 + 三档显隐导航钮；无限模式） |
| `navigation_view`（+ `NavigationItem`） | 导航视图：侧边 pane（汉堡钮开合 320↔48、导航项+选中指示器+子项内联展开）+ 内容区分栏（WinUI NavigationView 规范） |
| `nav_bar`（+ `NavBar` builder / `NavBarItem`） | 静态图标导航栏（**qfw 自有形态件——官方无对位控件**，非官方形态收录，选型指引见组件页坑注）：竖排两区堆叠项（64×58 格、图标上文字下、11px 字、圆角 5）+ 左缘 4×24 accent 竖胶囊指示器（按下收缩形变、弹性滑动动画 200+400ms、瞬切开关）、跨两区连续索引单选（初始无选中、footer 项参与选中）、selectable=false 纯回调项、官方色面语言（Subtle 系选中底/accent 指示器/恒主色前景）；键盘 ↑/↓ 移焦不换选 + Home/End（navigation_view 口径）；需要树形层级/开合 pane/内容区一体容器用 `navigation_view` |
| `breadcrumb_bar`（+ `BreadcrumbItem`） | 路径显示 + 回跳轻导航（WinUI 3 BreadcrumbBar 直译）：横排层级路径、末位当前项静态文本不可交互、其余项点击回调（路径数据调用方持、截断回跳自行拼）；inline 前景三档递减（hover/pressed 变淡无底块——dark 变暗 / light 变浅）、尾挂 E974 chevron 恒主色；溢出折叠 ellipsis（keep-from-end 末项恒可见首项可隐）+ 逆序下拉（layer_bg 底 + Subtle 底块行）；键盘 ←/→ 移焦跳隐藏段 + Tab + Enter（Home/End 官方无）；a11y Navigation + Button/TextRun 分流 |
| `content_dialog`（+ `ContentDialog` builder / `ContentDialogButton` / `ContentDialogResult`） | 内容对话框：模态浮层（烟层+居中框、标题+内容闭包+三钮命令行、默认钮 accent 档、出入场动画、Esc/Enter/焦点链）（WinUI ContentDialog 规范） |
| `teaching_tip`（+ `TeachingTip` builder / `TeachingTipResponse` / `TipPlacement` / `TailVisibility` / `HeroContentPlacement`） | 教学气泡：半持久内容丰富指导气泡、显式 open 开合、Target 尾巴锚定 + 14 方位档择位矩阵自动回退、非目标挂窗缘、hero 通栏图 full-bleed 贴边（逐角圆角承接）、头部 ✕ + 底部 action 钮（点击留存）、light dismiss 档 opt-in（WinUI 3 TeachingTip 直译） |
| `state_tool_tip`（+ `StateTipState`） | 状态浮层：加载（spinner 步进 50ms/20°）→ 完成（对勾驻留 1s）→ 200ms 淡出自毁全周期状态机、✕ 手动关直隐、屏幕坐标定位直给、多实例 Id 内建不撞（qfw StateToolTip 直译——非官方形态 opt-in） |
| `scroll_viewer` / `ScrollViewer`（+ `ScrollViewerOutput` / `ScrollViewerScrollBarVisibility`） | 滚动样式基建：Fluent 滚动视图容器（egui ScrollArea 封装 + 自绘滚动条三段——shy 细条/展开双形态、三计时器显隐编排、箭头步进/轨道翻页/拖动直动、全浮零占位；规格真源 foundations/scroll-viewer.md）（官方 ScrollViewer 滚动条形态直译） |
| `paint_focus_ring` | 键盘焦点环原语（Outside accent 环，自绘控件收尾必调） |
| `palette` / `Palette` / `DARK` / `LIGHT` / `mix_colors` | 深浅色板与插值（accent 系钉官方默认盘观察值，不随用户系统强调色） |
| `install_styles` / `apply_preference` | 深浅双 Style 装配与偏好生效 |
| `install_fonts` / `FontFallback` / `BOLD_FAMILY` | Segoe/MDL2 运行时加载 + 打包兜底（含 ui-bold 命名字族名） |
| `icon::*` / `icon_text` / `icon_label` | MDL2 码位常量与图标文本 |
| `BUTTON_PADDING` / `FONT_SIZE_SUBTITLE` / `FONT_SIZE_TITLE` / `FONT_SIZE_BODY_LARGE` / `FONT_SIZE_TITLE_LARGE` / `FONT_SIZE_DISPLAY` / `SCROLL_*`（17 枚滚动样式常量） | 共享规格常量公开档：按钮内距 11,5（官方 ButtonPadding 收敛）/ 字阶九档封装常量（Subtitle 20 / Title 28 / Body Large 18 / Title Large 40 / Display 68）/ 滚动样式常量（条带几何 / 显隐延迟 / 动效——清单见 tokens.md「滚动样式常量」节） |
| `ACCENT_HOVER_OPACITY` / `ACCENT_PRESSED_OPACITY` | 交互档透明度常量（官方 AccentFillColorSecondary/Tertiary 画刷 Opacity 0.9/0.8 直译——toggle/slider/button 五家混色公式单源） |

## 破坏性变更申报

- **v0.x 破坏性（egui 0.38 适配批）**：依赖升级到 `egui` / `eframe` /
  `egui_kittest` 0.38（与消费项目同版 unify 铁律不变；消费项目锁 0.37 时
  须同批升级）。库的公开签名、re-export、颜色 token 零变化。行为修正：
  `multiline_text_edit` 两个实例并排时各自持有独立滚动状态（滚一个框另
  一个不动），gallery 与测试画面无 egui ID 冲突警告；升级后既有多行框
  在运行态记下的滚动偏移会重置一次（重启等价）。申报同时见
  docs/dev/components/text-edit.md 与 docs/dev/foundations/style.md
- **v0.x 破坏性（迭代㊼）**：`password_edit` 的显隐钮出现条件收口
  到官方——聚焦后键入内容才出现；预填密码后聚焦不再出钮；聚焦后在已有
  内容上继续键入也不出钮；聚焦期间由调用方填入内容（包括填入与键入同
  帧）也不出钮；失焦后重新聚焦也不再出钮（除非清空重输）。这是官方差
  距的收口，收口后这些场景与官方 PasswordBox 一致。同批单行文本框、搜
  索框、自动建议框的清除钮与密码框显隐钮加了宽度门槛：框宽不大于 5 倍
  字号（默认 70px）时不显示。签名不变。依赖「回填密码后能按住看明文」
  的调用方升级后做不到——官方 PasswordBox 同样如此。相邻的已知差异（与
  官方不一致，本版不收窄）：窗口切到后台再切回时，本库的钮不消失。申报
  同时见 docs/dev/components/password-edit.md 与 text-edit.md 规格（仓库
  无 CHANGELOG 文件，申报落本行——库惯例）
- **v0.x 破坏性（迭代㊻）**：`icon::SCROLL_ARROW_LEFT` 值 EDDA→EDD9、
  `icon::SCROLL_ARROW_RIGHT` 值 EDD9→EDDA（与官方 ScrollBar / TabView
  两套模板对齐——此前两个常量的码位与官方对调，横向滚动条展开态的
  左右箭头方向相反）。名字不变、无签名变化；直接引用这两个常量的调用
  方画出的箭头方向会反过来（变对）。同批另有两处：`tab_view` 之后的
  控件与 `tab_view` 内容闭包里的控件自动 id 后移一格（条区两条路径的
  自动 id 对齐——滚动路径多一个载体子界面，直排路径推进一格补齐），
  排在 `tab_view` 之后或在它的内容闭包里、靠自动 id 把状态存进 egui
  内存的控件升级后会重置一次（egui 自带的勾选框、数值拖拽框、按钮都
  算），显式给 id 的不受影响；
  关页签时指针还在条区内，页签宽度等指针离开才重算（放得下、放不下
  都一样；旧版放得下时当帧变宽）——官方 TabView 行为。申报同时见
  docs/dev/components/tab-view.md、docs/dev/foundations/scroll-viewer.md
  （仓库无 CHANGELOG 文件，申报落本行——库惯例）
- **v0.x 破坏性（迭代㊶）**：`NumberBoxSpinButtonPlacement` 枚举新增
  `Compact` 成员（NumberBox 步进钮第三档——聚焦时弹出双钮，官方
  SpinButtonPlacementMode 直译）；无删除、无改名、无签名变化，新值经既有
  re-export 自动可达。迁移：下游若对该枚举做穷尽 `match`（无通配分支）
  需补 `Compact` 分支，比较式用法不变。申报同时见
  docs/dev/components/number-box.md 规格（仓库无 CHANGELOG 文件，申报落
  本行——库惯例）
- **v0.x 破坏性（迭代㉙）**：`multiline_text_edit` 默认宽 280 → 撑满可用宽
  （egui builder 的 desired_width 缺省无多行分支、缺省同单行一样吃 `text_edit_width`=280
  ——多行编辑器撑满是场景预期，本库有意偏离载体缺省）。签名不变零迁移；
  需要定宽的调用方改用 `multiline_text_edit_with_width`。申报同时见
  docs/dev/components/text-edit.md 规格（仓库无 CHANGELOG 文件，申报落
  本行——库惯例）
- **v0.x 破坏性（迭代㉔）**：`FONT_SIZE_TITLE` 值 20→28（官方 Title 档正名
  重立）；原 20 档改引 `FONT_SIZE_SUBTITLE`（历史误译正名——20 实为官方
  Subtitle 档）。迁移：`FONT_SIZE_TITLE` → `FONT_SIZE_SUBTITLE`（消费 20 的
  一行改名）；用 28 的维持 `FONT_SIZE_TITLE` 引用不变。申报同时见
  docs/dev/components/typography.md 规格（仓库无 CHANGELOG 文件，申报落
  本行——库惯例）

其余 Fluent 控件按官方规范全集逐件补齐（消费方需求优先排期），规格见
docs/dev/components/。

跑 `cargo run --example demo` 看全部控件的实机渲染（demo 固定深色主题，不带主题切换）。

## 规格文档

[docs/dev/](docs/dev/) 是唯一规格依据：token 表（深/浅 hex）、Style 槽位
映射要点、控件规格、字体栈安装规则。**token 表即实现验收标准**；改规格先改文档留痕。

## 迭代工作流（消费方视角）

- 改库 → 新仓 commit + push → 消费项目 `cargo update -p egui-fluent2`
- 消费项目活跃开发期可临时把依赖切到 `path = "../egui-fluent2"` 加速迭代，
  **该临时改动不提交**
- 版本发布走 tag（`v0.1.0` 起）；消费项目 Cargo.lock 锁定 rev 保证可复现
