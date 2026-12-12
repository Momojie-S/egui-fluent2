# tooltip / tooltip_bottom / tooltip_on_disabled /
tooltip_bottom_on_disabled

## 用途

悬停提示（WinUI 3 ToolTip 直译——弹层家族成员）：附着于控件的
Response，悬停或键盘聚焦时显示 Fluent 档弹层——工具条图标钮读法、
表单字段说明、状态缩写释义。`tooltip` 默认上方档，`tooltip_bottom`
下方档；`tooltip_on_disabled` / `tooltip_bottom_on_disabled` 为
disabled 控件的 opt-in 变体（非官方形态——见规格与坑注）。

## 规格

- 视觉：`layer_bg` 底（官方亚克力塌实——弹层家族口径）、1px
  `border_default`、圆角 `CORNER_CONTROL`(4)（官方 ToolTip 特例——
  弹层家族 Flyout/Menu 是 8，官方自身分叉两处各跟官方，坑注互见）、
  padding `TOOLTIP_PADDING`(9,6,9,8)、最大宽 `TOOLTIP_MAX_WIDTH`(320)
  （内容闭包 `ui.set_max_width` 上限）、文字 `FONT_SIZE_SMALL`(12)
  `text_primary` 自动换行、无阴影
- 开启淡入 0.083s（`TOOLTIP_FADE_SECS`——本库自实现的淡入，官方
  FadeInThemeAnimation 直译、时长家族精确档）；egui 弹层另自带一条淡入
  叠在上面（`style.animation_time`，egui 缺省 0.2 秒，`Popup` 没有关它
  的开关——弹层家族共性，见 popup.md 坑注）；关闭即移除无淡出（egui
  弹层是数据态，官方「等 FadeOut 完才真关」不可达）
- 定位：默认上方居中于锚件（`RectAlign::TOP`，放不下显式翻下方）；
  `tooltip_bottom` 下方居中（`RectAlign::BOTTOM`，放不上翻上方）；
  锚点是 widget 矩形非指针（egui 惯性——官方 Top 档居中于指针，小
  锚件观感一致）；间距 4.0（egui 内建）
- 时序：首显 0.8s（install_styles 钉 `tooltip_delay`——官方默认系统
  档 SPI 2×400ms 直译）；grace 0.2s 窗口内换锚立即显；触发/单例/
  层内互斥/点击/滚动关闭白得 egui；键盘聚焦显式并入开条件（egui 判定链
  enabled 路径强制指针悬停、无 focus 通道——`for_widget` + 组合开
  条件自实现：`should_show_tooltip(resp, true) || (resp.has_focus()
  && 无他属 tooltip 开)`，focus 分支让位已开的他属 tooltip 保单例，
  失焦自动关；交互边差异见坑注）；**无 Esc 关闭**（Popup 的 Esc 链
  不覆盖 Tooltip kind；官方 Esc 亦不关——两边一致）
- 无障碍：文本进 accesskit description+label（裸图标钮读法链不因
  切换断）；弹层不进 Tab 序、不吃指针

### disabled 变体（tooltip_on_disabled / tooltip_bottom_on_disabled）

- 现役 `tooltip` / `tooltip_bottom` 对 disabled 控件**默认不弹**
  （open 条件 `enabled` 门禁短路）；需 disabled 提示的场景用 opt-in
  变体——签名同现役（`resp: &Response, text: impl Into<String>`），
  方位档一一对应
- 行为：控件 disabled 时指针悬停弹（时序吃 `tooltip_delay`/grace 同
  现役档——上游判定链在 enabled/disabled 分支之后照常生效、变体白得）；
  控件 enabled 时行为与现役 `tooltip` / `tooltip_bottom` 完全一致
  （同一条 open 组合链，仅 disabled 分支分叉）
- 判定链（egui 上游 `Tooltip::for_disabled` 同源）：
  `open(!response.enabled() && should_show_tooltip(response, true))`，
  disabled 分支内部 = `ctx.rect_contains_pointer(layer_id, rect)`——
  控件不吃输入但指针在 rect 内可判
- 默认路径零扰动：现役两函数签名与行为零改动（disabled 照旧不弹）

## 使用的 token 与常量

token：`layer_bg`、`border_default`、`text_primary`。常量：
`CORNER_CONTROL`、`FONT_SIZE_SMALL`（spec.rs，pub(crate) 内部纪律）；
`TOOLTIP_PADDING`、`TOOLTIP_MAX_WIDTH`、`TOOLTIP_FADE_SECS`
（tooltip.rs 旁，pub + 两级 re-export）。

## 坑注

- **弹层家族圆角分叉**：官方 ToolTip 4（ControlCornerRadius）vs
  Flyout/Menu 8（OverlayCornerRadius）是官方自身分档——本库两处各跟
  官方，tooltip 勿「统一」改 8、flyout 勿改 4
- **官方「5 秒自动消失」是死代码**：SPI_GETMESSAGEDURATION 取值后
  零消费、close timer 零挂接（main 开源面）——egui 亦无自动关闭，
  两边实况一致，勿按 UWP 文档补做
- **无 Esc 关闭**：should_show_tooltip 全链无 Escape 判定；Popup 的
  Esc 关闭链只服务 open_popups 注册的 Menu/Flyout（Tooltip kind 不
  注册、OpenKind::Open/Closed 分支空操作——按 Esc 至多一帧闪烁即
  重开）；官方 Esc 亦不关 tooltip——两边 Esc 面恰好一致。键盘关闭
  唯一官方入口 Ctrl down→up 不复刻（egui 无该键序判定）；滚动/点击
  关闭是 egui 链语义
- **键盘聚焦触发是自实现 + focus 分支让位**：egui 判定链 enabled
  路径强制指针悬停、无 focus 通道——组合开条件对齐官方 GotFocus
  UIA 判定；open 条件逐帧重估、失焦自动关。**让位判据走自维护
  owner temp**（show 成功写 `(owner_id, pass_nr)`，focus 分支读
  `owner≠self && pass+1≥当前 pass`）——egui prev-pass claim 读写是
  pub(crate) 不可外读；**temp key 按 viewport 分桶**（ctx.data 是
  Context 级共享而 cumulative_pass_nr 按 viewport 计数，不分会主窗
  记账压制副窗键盘 tooltip）。多窗口推演（kittest 单窗口测不了多
  viewport，实机自测留待消费方）：主窗 show 记账写主窗 key、副窗
  focus 分支读副窗 key 得 None 不让位——副窗键盘 tooltip 正常开；
  pass 写读同 viewport 同桶可比。**key 求值须在 data 闭包外**（闭包
  持 Context 锁期间再调 viewport_id() 同线程重入死锁——tooltip 真显
  的帧必触发）。单窗口内跨层互斥（比 egui 每层
  口径严）、跨窗口互不压制（每窗口一枚）；只记本库 tooltip() 路径，
  消费方直接用 egui `on_hover_text` 残余链不进 owner 记账、focus
  分支对其不让位。
  **组合开条件交互边**（focus 分支绕过判定链内部的单例双判定与悬停
  强制——探针实测，跟实现、申报与官方差异）：悬停→Tab 交接让位
  （焦点分支被 owner 压住不开、指针撤离后至多一帧滞后顶上——纯
  `|| has_focus` 实测持续双开非 1 帧瞬态：判定链「own tooltip open
  + 指针在锚件 rect → 提前 true」短路在 prev-pass claim 检查之前，
  悬停侧每帧复活）；焦点驻留压倒悬停接管（聚焦控件的 tooltip 挡住
  指针悬停新开——单向优先，官方「新开优先」双向）；聚焦触发即时显
  （focus 分支不吃 delay，官方键盘档走 800ms）
- **首显 0.8s 是系统参数派生值**：官方 = SPI_GETMOUSEHOVERTIME×2
  （默认 400ms，用户系统可变）；本库钉 0.8 直译默认系统档，系统参数
  不可读。生效面 = 全部 tooltip 链（install_styles 槽位改动波及
  on_hover_text 残余调用点——本库已无，调用方可能有）
- **重显窗口语义比官方快**：grace 0.2s 与官方 BETWEEN_SHOW_DELAY
  200ms 数值恰合，但窗口内 egui 立即显（0ms）vs 官方 600ms——不调
- **安全区不复刻**：官方 owner∪tooltip 凸包内保持（静止也算）；
  egui 纯文本离锚即关（仅交互内容有射线保开）——宽 tooltip 场景
  egui 先关
- **锚点是 widget 矩形非指针**：官方 Top 档「上方居中于指针」在
  egui 语境对位为「上方居中于锚件」——大锚件（长按钮）时聚中不聚
  指针
- **翻面备选勿留 None**：`align_alternatives(None)` 默认回退 =
  rect_align.symmetries() + MENU_ALIGNS 共 15 档全参与——Left/
  Right/斜角档都可能出现（越出上下两档定位定义）；显式
  `&[对侧档]` 切片常量
- **MaxWidth 走 set_max_width**：`Popup::width` 是初始尺寸提示
  （Area::default_width——contents smaller shrink、overflow grow），
  非上限——320 上限走内容闭包 `ui.set_max_width`（egui on_hover_text
  同款）；外框宽 = 内容 + padding 18 + stroke 2（≤ 340）
- **淡入载体与 alpha 计时**：Fluent frame 经
  `.frame(fluent.multiply_with_opacity(alpha))` 注入 + 内容闭包
  `ui.set_opacity(alpha)` 同 α 全覆盖——frame 原样注入实测撕裂（底由
  Area 层 Ui 画、内容 set_opacity 管不到）；egui
  `animate_value_with_time` 新 id 首帧直达目标值不能驱动从 0 起的
  淡入——出生时间戳手法（temp 存首次显帧 `ctx.time`，α=((t-birth)/
  FADE).clamp(0,1)，α<1 时 request_repaint 推进）；set_opacity 是
  赋值非乘法（`multiply_opacity` 才是继承 × 自身）——本件内容 ui
  是弹层全新 ui、无继承弱化因子，赋值与乘法等价；子 ui 内淡入/
  弱化一律走乘法，赋值会覆盖继承的容器 disabled 因子、破父链弱化
  （pivot 坑注先例同域）
- **a11y 显式保全**：describe_for_accessibility 私有、on_hover_text
  会双弹层——accesskit_node_builder + has_accesskit_node 写链逐条件
  复刻（description 空则置；role≠Label 且 labelled_by 空且 label
  空/空白才 set_label）；弹层内容节点 Label 以值具名（accesskit
  Role::Label 语义 value 即名字）
- **icon_button tip 通道已切换**：签名不变、弹层换 Fluent 档（行为
  变化申报）；tip 兼 a11y label 链不变；聚焦亦显（交互边 c）——
  button 聚焦快照随切换重生成（`button-icon-dark-focus`）
- **关闭等待动画不可达**：官方 IsOpen=false 等 FadeOut 完才真关；
  egui 弹层存在性是数据态、关闭即移除——无淡出是有意为之非缺失
- **Mouse/Left/Right 档不做**：官方 PlacementMode 五成员（Top 默认/
  Bottom/Left/Right/Mouse 显式 opt-in 且键盘回落 Top）；系统默认
  偏移 Keyboard 12·Mouse 20·Touch 44、Mouse 档纵移 11、双轴 2px
  容差、PlacementRect 避让矩形——全部留档不复刻
- **富内容闭包不做**：`Tooltip.popup` 字段 pub——整体替换或 builder
  方法链（align/align_alternatives/frame/width）调用方可自覆写组合
  富内容——本库只提供纯文本两函数
- **disabled 默认不弹；opt-in 变体见 `tooltip_on_disabled`**
  （迭代㉙改写）：官方 ToolTips Guidelines 无 disabled 条目、WinUI
  实机默认不弹（2026-11-19-tooltip 档案裁定「首期不做」）——默认路径
  维持不弹；使用方点名触发、按非官方形态处理方法论（2026-11-20 登记）
  以可选项提供、默认不启用。变体判定链与上游 `Tooltip::for_disabled`
  同源（disabled 分支 = `ctx.rect_contains_pointer`），delay/grace 链
  分支之后照常生效、时序同现役档；**本件为非官方形态 opt-in 申报**：
  官方无正源、WinUI 默认不弹、qfw 无直接对应物
- **官方两代模板差异**：老链 OuterBorderEdge/无圆角/Padding
  8,5,8,7/实色底 vs v2 InnerBorderEdge/圆角 4/Padding 9,6,9,8/
  亚克力——本库锚 v2；官方两套背景键并存（ToolTipBackground 兼容键
  vs ToolTipBackgroundBrush 样式用键）引错键拿旧值
- **自动化事件不模拟**：官方 ToolTipOpened/Closed 广播——egui 无
  自动化事件通道
- **多 tooltip 堆叠语义不引入**：egui 多次 on_hover_text 竖排堆叠
  是内建行为；本函数路径单 tooltip（官方全局单例同构）
- **换行测试串长按替换字形宽钉**：内置字体链无 CJK、缺失字形拍替换
  形（≈6px/字）——换行/320 上限类测试的钉长串要按 6px/字估算总宽
  （首版 46 字串单行仅 ~296px 未触发换行假象；A2 用连字 X 逐字断行
  钉满上限则稳）

## 验收标准

- **断言**（9 面）：tooltip() 悬停达时弹层在场（delay=0 scope 手法——hover →
  run 收敛即显）；长文本换行生效（弹层外框宽 ∈ (320, 340] **双侧钉**——漏写
  上限时 Label 按可用宽换行必炸；harness 宽 ≥500 + 锚件置左半区消「可用宽不足
  假换行」）；Top 档在锚件上方且水平居中（几何关系断言）；Bottom 档在下方；
  icon_button tip 通道切换后仍显 + a11y label 链不断（弹层 Label 与锚件 Button
  同名——query_all/role 过滤防双匹配 panic）；`TOOLTIP_FADE_SECS == 0.083`；
  install_styles 后 `tooltip_delay == 0.8`；delay=0 手法自证；键盘聚焦显 /
  失焦关（Tab 聚焦无 hover 即显——交互边申报口径；再 Tab 失焦下帧不在场）
- **快照**：6 张（open 短文本 / wrap 长文本 / bottom × dark/light）裸跑绿；
  家规：RENDER_LOCK 串行、`set_render_cursor(false)`、淡入终态收敛
  （with_step_dt + with_max_steps）、delay=0 手法
- **agent 读图**（4 条）：Fluent 弹层档观感（layer_bg 底 + 4 圆角 + 9,6,9,8
  内距——**对照 flyout/menu 既有基准图辨 4 vs 8 档差**，读图任务附基准图作
  对照物）；12 号字观感不突兀；长文本顶满内容层 320 换行自然不截断（外框含
  padding+stroke 到 340）；深浅双主题对比度
- **人验收**（3 条）：demo 悬停实测（0.8s 首显手感、grace 换锚快速重显、上下
  两档、键盘聚焦显/失焦关 + 悬停→Tab 交接帧观感）；icon_button 换肤对照；
  消费方表单字段接入实机——留消费方批次
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）

disabled 变体（迭代㉙）：

- **断言**（tests/tooltip.rs B 组四条）：disabled 控件 +
  `tooltip_on_disabled` → hover 后弹层节点出现（label 文本可寻）；
  disabled 控件 + 现役 `tooltip()` → 不弹（**现状回归锁定**——默认路径
  零扰动负对照）；enabled 控件 + 两变体 → 行为同现役（弹）；`tooltip_bottom_on_disabled`
  方位档同现役 `tooltip_bottom`（disabled 锚下弹层顶 ≥ 锚底）；全套
  绿门槛 + tooltip 快照波及面 = 空（现役演示位与样式零改动）
- **agent 读图**：disabled tooltip 弹出形态样式与现役 tooltip 同面
  （layer_bg 底 + 4 圆角 + 同 padding——对照 tooltip-open-dark 基准）
- **人验收**：gallery tooltip_section disabled 行——禁用钮悬停 0.8s 弹、
  enabled 档行为不变（交互手感）
- 权威转写源：迭代㉙ `10-feedback.md` 测试面表
