# edit_menu_flyout（EditMenu 编辑动作菜单预设）

## 用途

文本编辑器的右键菜单预设：剪切/复制/粘贴/撤销/重做/全选六动作，条件
矩阵库内判、动作信号面返回、**执行权全归调用方**。**不是新控件**——
menu_item 家族（图标位 + accelerator 能力）上的动作预设封装（qfw
EditMenu = RoundMenu 子类预设的同一架构位置），住 popup.rs menu 家族。
官方对位 = TextCommandBarFlyout 按钮集状态机（按目标控件类型/选区/
只读/剪贴板裁剪动作集）；形态走 qfw 菜单形态直译（官方 Win11 实机是
CommandBar 图标条形态——形态重译裁定，CommandBar 形态视觉链照录存档
不作正源）。

挂接（EM-6——调用方在锚件上自探右键后调本函数）：

```text
let resp = text_edit(ui, &mut text);
if resp.secondary_clicked() { *open = true; }
if *open {
    if let Some(action) = edit_menu_flyout(ui, &resp, open, &state) {
        match action { /* 调用方执行：Copy→ctx.copy_text(sel)；Cut=复制+删除；… */ }
    }
}
```

## 规格

- **动作集与条件矩阵**（官方 GetTextBoxButtonsToAdd 与 qfw 矩阵两源
  一致面）：

  | 动作 | 图标 | accelerator | 出现条件 |
  |---|---|---|---|
  | Cut | `icon::CUT`（E8C6） | Ctrl+X | 非只读 ∧ 有选区 |
  | Copy | `icon::COPY`（E8C8） | Ctrl+C | 有选区（只读也出） |
  | Paste | `icon::PASTE`（E77F） | Ctrl+V | 非只读 ∧ can_paste |
  | Undo | `icon::UNDO`（E7A7） | Ctrl+Z | 非只读 ∧ can_undo |
  | Redo | `icon::REDO`（E7A6） | Ctrl+Y | 非只读 ∧ can_redo |
  | SelectAll | **无图标**（官方 IconSource(nullptr) 特例；SELECTALL=E8B3 禁加） | Ctrl+A | 文本非空 |

  状态入参 `EditMenuState { read_only, has_selection, text_non_empty,
  can_undo, can_redo, can_paste }` 调用方合成；默认 = 空编辑态（非只读、
  无选区、文本空、不可撤销重做、**可粘贴**）
- 条目顺序照官方预设序 Cut/Copy/Paste/Undo/Redo/Select All
  （PrimaryCommands 桌面档序）；无分隔线（两源直排）
- **零可用项不弹层**（官方 Opened 自关语义直译）：矩阵裁剪后空集时
  函数返回 None 且顺带关 `open`
- 点击动作后层关（`menu_flyout` 现役 CloseOnClick 契约；预设无子菜单
  行）；菜单项视觉/键盘导航/Escape 全继承 menu_item 家族现役档
  （行几何窄档、图标位 16×16、accelerator 右列 Caption 档、层内方向键
  循环）——零新增视觉面
- **锚定（光标点锚探针优先）**：open false→true 边沿帧捕获 pointer
  悬停位、经 `PopupAnchor::Position` 锚光标点（弹层左上角贴光标——
  官方右键 BottomEdgeAlignedLeft 于光标处的对位）；指针不可达（键盘
  触发等）退锚控件贴底（from_response 默认 BOTTOM_START）
- **容器宽库内自适应**（消费 menu_flyout 动态宽度模型——popup.md
  宽度模型节：基宽 96 + 占位档增量 + Δ = max(0, 54 + max_i(text_i +
  accel_i) − 96)）：六预设项全带 accelerator 串 → 非空集恒 accelerator
  档；占位档两可：含任一图标行（28）/ SelectAll 独行（0）；调用方无
  宽度参数、无独立常量（宽度模型真源在 popup.md Q11）
- 返回 `Option<EditAction>`：None = open=false / 空集（顺带关 open）/
  本帧未点击动作

## 使用的 token 与常量

零新增 token（菜单层色档/几何全由 menu_item 家族现役档覆盖）。
图标：`icon::CUT` / `icon::COPY` / `icon::PASTE` / `icon::UNDO` /
`icon::REDO`（icons.rs 五常量；SELECTALL=E8B3 禁加——官方特例显式抹
图标，无消费位）。accelerator 五串（Ctrl+X/C/V/Z/Y/A——Redo 照官方
预设 Ctrl+Y，不跟 qfw 的 Ctrl+Shift+Z 变体）。

## 坑注

- **egui 内建 undo 栈不可外触发**：text_edit 的 undo/redo 是 egui 内建
  光标状态栈、无外部触发通道——can_undo/can_redo 默认 false 时两项恒隐
  （内建栈场景实得四项 Cut/Copy/Paste/SelectAll）；调用方自持历史栈时
  置位出项、动作自执行
- **can_paste 调用方供**：egui 无剪贴板内容直查通道（`Context` 无
  hasText 探针），库内不可代判——默认 true（恒显）
- **本库 text_edit 不透出选区通道**：egui `TextEditOutput.cursor_range`
  被 text_edit 封装吞掉（返回 Response）——消费方需真实选区合成
  `has_selection` / 取选区文本执行 Copy 时，用 egui 裸 `TextEdit::show`
  的 `TextEditOutput` 或扩展本库封装
- **右键与选区交互**：egui 内建 TextEdit 右键无内建菜单，`secondary_clicked()`
  探针通道干净；qfw 的「菜单弹出夺焦清选区」复原手法（LineEditMenu
  选区快照）在 egui 侧未观察到需要——如遇选区丢失场景再评估
- **egui 0.38 的光标锚通道**：`PopupAnchor::PointerFixed`（egui
  context_menu 同款）只对 `open_memory` 开放（`open_bool` 路径不触发
  open 时刻位置捕获）——本预设用「边沿帧自捕获 pointer 悬停位 +
  `PopupAnchor::Position`」等效实现，open 持态契约与 menu_flyout 一致
- **边沿判定读上帧弹层层态，不用 open 布尔桩**（impl-r1 I1）：捕获条件 =
  `*open && 上帧弹层无 response`（`read_response`——menu_flyout 的
  was_open_last_frame 同通道，地面真值）。open 布尔桩方案在**门控调用
  形态**（调用方 `if *open { flyout(...) }`——设计示例形态）下关闭后
  函数不再被调用、桩永久残留 true（egui temp 跨帧持久无 GC），重开
  永不满足边沿条件、锚回首次点击位；层态判定对门控/无门控两种调用
  形态同语义（回归测试 reopens_at_new_pointer_position 系列双形态各跑）。
  边界：`read_response` 上帧层态恰好一帧深——关闭当帧的紧邻帧重开不触
  发重捕获（prev_pass 仍持关闭帧 rect），物理上人手两次点击不可能落
  在一帧内，不构成可达缺陷
- **条目标签语言裁定（库侧首批内建可见文本）**：预设 label 用英文
  （Cut/Copy/Paste/Undo/Redo/**Select All**，casing 照官方 en-US 资源
  "Select All"——不从 qfw 的 "Select all"）。裁定依据：设计未钉标签
  字面量（EM-2 只钉枚举与 accelerator 串）；本库无本地化基建；
  快照字形保真（内置字体链无 CJK，中文标签快照为替换形，快照/读图
  判读力下降——4.1 家规同源）；qfw 同源 EditMenu 亦英文。与
  text_edit 清除钮「清除」先例不构成同面冲突——那是 a11y label
  （读屏通道、非可见文本），本预设 label 是可见文本（未来本地化议题
  以本条为锚）
- **SelectAll 无图标是控件级特例**：StandardUICommand 的 SelectAll kind
  有预设 Symbol（E8B3），是官方 GetButton 里 `IconSource(nullptr)` 显式
  抹掉——勿把 SELECTALL 加进 icons.rs（无消费位）
- **qfw cancelAct 怪癖不跟**（勘误 6）：qfw 的 Undo 项标签 "Cancel"、
  图标 ✕、触发 undo 三者矛盾（疑翻译资源错位）——本预设照官方 Undo
  语义（Ctrl+Z + Undo 标签）
- **a11y**：条目 role MenuItem（menu_item 家族现役）；动作预设无新增
  语义面；官方 CommandBar 形态的 Custom ControlType 不适用（形态重译）
- **Bold/Italic/Underline 不立项**：RichEdit 专属（官方 RichEditBox
  才出）——本库无富文本编辑器，砍留；proofing 拼写校对、触摸选择浮出
  同砍留
- **CommandBar 图标条形态照录存档**：官方 Win11 实机（图标条 + ⋯ 溢出）
  需新建 icon-only 命令条容器——消费场景出现再立项（非目标）

## 验收标准

- **断言**（tests/edit_menu.rs）：五图标码位逐字（E8C6/E8C8/E77F/
  E7A7/E7A6——icons pub const 直取；SELECTALL 编译期不存在即验证）；
  EM-10 五基准态逐格（满配六项 / 内建栈默认四项 / 无选区四项 / 只读
  两项 / 空文本单 Paste——EditMenuState 六字段字面量逐个钉、条目数唯一）
  + `EditMenuState::default()` 对照（实得 [Paste] 单项）；全空态（显式
  全 false 六字段字面量）→ 返回 None + open 顺带关；点 Cut →
  Some(EditAction::Cut) + 层关（双帧推进）；光标点锚（指针入场置 open →
  弹层贴光标点）+ 重开锚新位回归（impl-r1 I1——门控/无门控两调用形态
  各跑）；容器宽三档区间断言（⑳ 公式消费）：含 SelectAll 行档
  170.4..=176.4（实测 ≈173.4）、SelectAll 独行档 142.4..=148.4
  （≈145.4——与 Full 档差恰占位 28）、空文本档 149.1..=155.1（≈152.1，
  review-design r3-M1 处置 (a) 补第三区间；端点随实测漂移校正）；全套
  绿门槛。**accelerator 五串命中（设计测试面标 1 断言）归快照 + 读图**：
  加速键列是手绘 galley（painter 直画），不进 accesskit 树、kittest 不可
  按 label 查询——1 断言通道不可达，串内容由快照（menu-dark-edit-full
  五串可见）+ 读图覆盖；宽度区间断言已机器钉定 Δ 加宽依赖（accelerator
  列缺失则宽度跌回基宽档、区间红）
- **快照**：3 张 dark 菜单开态——满配六项 / 内建栈默认四项 / 只读两项
  （图标+accelerator 双列形态 = 迭代⑳能力复用面验证）裸跑绿
- **agent 读图**：图标字形替换形判位置不判字形（快照内置字体链家规）；
  accelerator 右列对齐；SelectAll 行无图标位且文本与有图标项对齐
  （有图标档占位 28 联动）；accelerator 行标签完整不裁剪（宽度轴 Δ
  生效核对——最宽行 SelectAll + Ctrl+A）
- **人验收**：右键弹层手感（光标点锚 or 控件锚——demo text_edit 右键
  实机走查）、矩阵裁剪实机（选中/无选区/只读切换）
