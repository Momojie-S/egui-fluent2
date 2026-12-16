# separator / separator_vertical（分隔线）

## 用途

横 / 竖装饰分隔线。官方无 Separator 控件，锚 DividerStrokeColorDefault
刷（palette `divider` 槽）+ menu_separator 现役手法。

## 规格

- 色 `divider`（dark `#2F3134` / light `#F0F0F0`）；线高 1px 全宽通边
  （`separator(ui)`）；纵向前后间隙各 1px——总占高 3（menu_separator
  口径同型，`add_space` 承担）
- 竖线 `separator_vertical(ui, height)`：**height = 线高不含间隙**；
  宽 1px 全高 + 横向前后各 1px 间隙——**总占宽恒 3、与 height 无关**
  （线宽 1 + 间隙在交叉方向固定各 1；r2-N2 勘误钉死：~~总占宽 =
  height+2~~ 是 height=1 的巧合同值，height≥2 起分叉，实现不得按参数
  生长占宽）
- 圆角无（hairline 装饰线非 bar——Geometry 页 bar 4px 不适用）
- a11y：`Sense::hover` + **`Role::Splitter`**（accesskit 0.25.2 无
  Separator 变体——Splitter 是实名，r1-I4 勘正）+ 无名形态（分隔线
  无名语义；`WidgetInfo::new(Role::Splitter)` 零成本节点）
- menu_separator 同轨（SE-4）：menu 分隔线色源已换轨 `divider` +
  同批挂 `Role::Splitter`——同视觉元素同 a11y 语义无分叉

## 使用的 token 与常量

`divider`；线高/间隙 = `SEPARATOR_LINE`(1.0) 组件旁具名常量
（src/widgets/separator.rs 旁，两函数共用；与 popup 侧
`MENU_SEPARATOR_HEIGHT` 同值不共享——不设共享常量）。

## 坑注

- **kittest 消费方注意**：egui 0.38 的 `accessibility::is_input` 把
  `Role::Splitter` 判为 input——kittest 默认 check_accessibility 对
  无名 Splitter 节点必 panic（slider 同型）。消费方测试含分隔线时需
  `with_accessibility_check(false)` 豁免或给名通道（本库测试面 popup.rs /
  separator.rs 均豁免；gallery smoke 现役豁免不受影响）
- 分隔线间隙挂在**布局方向**（`add_space` 推进当前布局轴）：横线放
  vertical 流承担纵向间隙、竖线放 horizontal 行承担横向间隙——交叉
  用法（竖线放 vertical 流）间隙变纵向、无意义，勿用
- 与 `border_strong` 不同源不同值（dark 通道差 11/12/14、light 差
  32/29/24——r1-m3 修数）：menu_separator 之外的分隔线场景一律用
  `divider`，勿回 border_strong（旧分隔线语义槽保留：indicator 未选中
  边框 / progress 背轨 / slider 背轨 / toggle 描边仍消费 border_strong
  ——那些是控件描边非分隔线）

## 验收标准

- **断言**：divider 六值逐字（tests/palette.rs token 表）；线高 1；
  横线总占高 3（item_spacing=0 下前 label.bottom→后 label.top 距离）；
  竖线总占宽恒 3 与 height 无关（height=5 档 + height=1 档对照——
  把巧合钉死成设计）；横/竖/menu 三节点 `Role::Splitter`（SE-4 同轨）；
  menu_separator 渲染色 == `palette(theme).divider` 槽值（r1-m6 可转写
  化——像素采样；「色源引用名」代码级核对挂 3.4 代码 review 项）
- **快照**：横/竖各一张（双主题抽 dark）
- **agent 读图**：可见不抢眼（vs border_default/menu 分隔线旧值辨识度）
- **人验收**：—（无交互语义）
