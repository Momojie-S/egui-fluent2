# card / simple_card（卡片地基）

## 用途

通用卡片容器：可点击卡（`card`）与纯静态卡（`simple_card`）两档——设置卡
（settings_card）的地基组件。官方无 Card 控件，锚官方
CardBackground/CardStroke 色刷（palette card 系四槽）+ Geometry 页「页内
元素 4px」。

## 规格

- 几何：整行撑满、高 = 内容闭包自然高；圆角 `CORNER_CONTROL`(4)（官方
  Geometry 页页内元素档）；**内边距不做预设**——contents 闭包自管布局
  与内距（卡是纯容器；settings_card 的内距属其自身布局非卡地基）
- 双形态一函数：`clickable=true` 可点击态（hover/pressed 档 83ms 淡入 +
  Enter/Space 提交 + 焦点环，本体 Response 消费 `clicked()`）；`false`
  静态容器（`Sense::hover`、无状态档、不进 Tab 链）
- 色档（10-ui 权威表逐字）：

| 档 | 底 | 描边 | 出处 |
|---|---|---|---|
| Card rest | `card_bg`（dark `#282A2D` / light `#FFFFFF`） | `card_border`（dark `#1A1B1E` / light `#F0F0F0`） | CardBackgroundFillColorDefault + CardStrokeColorDefault 严格截断 |
| Card hover | `card_hover`（dark `#2F3134` / light `#ECEEF0`） | card_border 不随动 | dark：qfw 卡 hover 白 a21（`#15FFFFFF`）over panel_bg 截断实算；light：库内 Subtle 收敛档（= hover_bg light 值） |
| Card pressed | `card_pressed`（dark `#242629` / light `#E2E4E8`） | 同上 | dark：qfw 卡 pressed 白 a8（`#08FFFFFF`）——取历史口径 #242629 对齐同源槽（坑注③）；light：Subtle 收敛档（= pressed_bg light 值） |
| Card disabled | clickable=false 即静态（无 disabled 形态参数） | 同 rest | 官方无锚 |
| SimpleCard | `expander_content_bg`（dark `#242629` / light `#FAFAFA`） | card_border | CardBackgroundFillColorSecondary 同源同值 |

- 状态链方向（dark）：rest(40,42,45)→hover(47,49,52) **提亮** Δ+7 可辨
  →pressed(36,38,41) 比 hover 亮面更深 Δ−11、比 rest 深 Δ−4——**按压
  下沉，style.md 交互总则两型声明的卡系型**；light 白→#ECEEF0→#E2E4E8
  全程字面加深单调
- API 与名通道（CS-7）：`card(ui, clickable, name: impl Into<WidgetText>,
  contents) -> Response`——`name` 必填：可点击态产出
  `WidgetInfo::labeled(Role::Button, enabled, name)`（kittest 默认
  check_accessibility 对无名 input 必 panic，名通道是可点击卡硬前置）；
  静态态名照挂 Group 节点（有名无害——降级形态保名语义）。
  `simple_card(ui, contents)` 不收名——无名 Group（纯装饰容器）；两者
  有名/无名是**有意分叉**
- Response 语义：可点击态 = 本体交互 Response（`clicked()` 可查）；静态
  态 = 布局 Response（hover 态不存在——tristate 不启动）
- 命中隔离：本体注册序先于 contents 闭包控件（同 id 二次 interact 回填
  全卡矩形——settings_card r2-M6 先例），闭包内控件点击不触发本体

## 使用的 token 与常量

`card_bg`、`card_hover`、`card_pressed`、`card_border`、
`expander_content_bg`、`CORNER_CONTROL`、`ANIM_FADE_SECS`（卡 hover/
pressed 淡入，复用 `setting_card::tristate_fill`——CS-6 泛化三色显式
传入卡档）。零新增共享常量。

## 坑注

- **light `card_bg`=#FFFFFF 与 panel_bg 同值仍保留语义位**（形态由描边
  承担——expander_content_bg 先例）
- **dark `card_border` 是暗化描边**（比 panel 深），与 border_default
  （亮化）方向相反——两槽不可互用
- **官方 `#08FFFFFF` 系三槽（info_bg / expander_content_bg / card_pressed）
  统一历史口径 `#242629`**：严格截断应为 #242628（蓝道差 1）；本期
  card_pressed 入槽按同源同值红线取 #242629——三槽统一修正后置申报
  （牵 info_bar/expander 快照族，不在地基迭代夹带）
- **卡 hover/pressed 不取官方实色变体锚**：themeres 同段
  CardStrokeColorDefaultSolid（dark `#1C1C1C` / light `#EBEBEB`）只锚
  描边实色变体、无状态刷对应物——卡描边仍取半透明刷
  CardStrokeColorDefault 收敛（库内「半透明刷叠 panel_bg 收敛」惯例）
- **`card_hover` dark `#2F3134` 与 `divider` dark 同值异源恰合**（qfw
  hover 白 a21 = 官方 DividerStrokeColorDefault dark 同值）——语义槽
  独立保留（info_bg/expander_content_bg 同值恰合先例），不得互用
- **dark 快击中帧「先亮后沉」属预期形态**：快速点击（rest→pressed 不经
  hover 停留）动画值 0→2 扫过 hover 亮点段——段内单调、非闪烁（与
  settings_card 全程升的形态不同，**勿按 bug 修**；settings_card
  「偏上 ≈2px 勿按 bug 修」同型）
- kittest 消费方注意：Splitter/Button 等 input 角色的无名节点会让默认
  check_accessibility panic——card 的名通道是设计内解法；simple_card 是
  Group 非 input、无名不触发

## 验收标准

- **断言**：card_bg/card_border/card_hover/card_pressed 八值逐字
  （tests/palette.rs token 表）；圆角 4（角像素检验——角点与角内 2px
  不入卡底、4px 入卡底）；clickable `clicked()`；clickable 态 Button
  节点带名（`get_by_role_and_label(Role::Button, name)`）；静态态无
  Button 节点（Role::Group 名照挂）；simple_card 无名 Group
- **快照**：6 张（dark card-rest/hover/pressed/simple 4 + light
  simple/card-rest 2——r1-m8：light card_bg=#FFFFFF=panel 同值态白上白
  形态靠描边辨识，必须有基准）
- **agent 读图**：dark hover 态与 rest 可辨（提亮 Δ+7）；dark pressed
  比 hover 亮面更深（按压下沉——style.md 总则卡系型核对）；dark 卡与
  panel 提亮层可辨；card_border 暗化方向可辨（vs border_default 对照）；
  light 卡白上白描边辨识；hover 淡入中帧不闪烁（快击先亮后沉见坑注⑥
  ——非本项范畴）
- **人验收**：hover 淡入手感（settings_card 同款）
