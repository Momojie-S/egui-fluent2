# 字体栈安装（顺序钉死，勿改）

1. 正文 `segoeui.ttf` → Proportional **Highest**
2. 标题 `segoeuib.ttf` → 命名族 `ui-bold` **Highest**（Heading 字阶绑定此族）；
   缺失回落 `FontFallback.bold`，族名不变（正文/标题成对整体回落，防混搭观感）
3. 图标 `segmdl2.ttf` → Proportional **Lowest**（链尾）——回退字体（如 Inter）与
   egui 内置回退字体在 E700–E8FF 区间均 0 字形（本机 cmap 实测），MDL2 仍是图标
   码位第一命中；Inter 含 E145（Material 码位）但不在该区间，链尾不会抢先

- 图标字符一律以 Proportional 族渲染（`icon_text`/`icon_label`），**禁止**放进
  `ui-bold` 等命名字体族——命名族不含 MDL2，会走系统字体 discover 路径重演污染
- 图标字体缺失 → 图标位 tofu，调用方按钮位应提供文字降级路径
- 中文由 eframe `system_fonts`（fontique）系统回退（消费方开启该 feature）
- 常用码位见 `src/icons.rs`（依据 Microsoft Learn 图标码位表，官方参考-4——
  MDL2 专页已下架，现指 Segoe Fluent Icons 表，E700–E8FF 码位兼容——+ 本机
  cmap 实测；月亮 = E708 QuietHours，E971 是 ChevronUpMed 上箭头）
- **码位声明段外条目口径注（迭代㉕）**：`ATTENTION`(EA38) /
  `INFORMATIONAL_ICON`(F13F) / `REVEAL`(E052) 三码位超出现役声明段
  E700–E9FF（E052 = U+E052 在段**之前**，EA38/F13F 在段**之后**）——均
  Segoe Fluent Icons 表实条目（RedEye / Attention / Informational 官方
  直译），本机 segmdl2.ttf cmap 三码位实测在案（2026-11-20）；快照内置
  字体链无该字形恒替换形（判位置不判字形，生产侧真字形）
