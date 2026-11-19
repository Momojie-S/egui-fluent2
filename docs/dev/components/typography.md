# label_caption ~ label_display（字阶九档封装）

## 用途

官方「Typography in Windows」Type ramp 九档的薄函数封装——文本按档渲染
（字号 + 字重档位一次到位），正文 / 标题 / 大展示字场景按档取用。

## 规格

九档全对齐官方 ramp（TR-1，值前置——常量断言逐字）：

| 档（封装函数名） | 常量 | 字号 | 字重映射 |
|---|---|---|---|
| `label_caption` | `FONT_SIZE_SMALL`（现役 12） | 12 | Regular |
| `label_body` | `FONT_SIZE_BODY`（现役 14） | 14 | Regular |
| `label_body_strong` | 同 body | 14 | **Semibold→ui-bold** |
| `label_body_large` | `FONT_SIZE_BODY_LARGE` = 18 | 18 | Regular |
| `label_body_large_strong` | 同 body_large | 18 | Semibold→ui-bold |
| `label_subtitle` | `FONT_SIZE_SUBTITLE` = 20（原 `FONT_SIZE_TITLE` 改名） | 20 | Semibold→ui-bold |
| `label_title` | `FONT_SIZE_TITLE` = 28（正名重立） | 28 | Semibold→ui-bold |
| `label_title_large` | `FONT_SIZE_TITLE_LARGE` = 40 | 40 | Semibold→ui-bold |
| `label_display` | `FONT_SIZE_DISPLAY` = 68 | 68 | Semibold→ui-bold |

- API 形态（TR-3）：薄函数族——egui Label + 字号直设（`WidgetText::size`
  ——全变体保样式，调用方 RichText 变体透传），非新控件非枚举；
  `label_*(ui, text: impl Into<WidgetText>) -> Response`
- 字重（TR-4）：Semibold(600) → **ui-bold 命名族**（style.md
  「SemiBold→Bold 槽映射」先例直引；`FontFamily::Name(BOLD_FAMILY.into())`）
- 色不预设（默认 text_primary 随 egui Label；调用方 RichText::color
  自定**生效**——`WidgetText::size`/bold 档 family 注入均保变体透传，
  色透传断言 tests/typography.rs `label_functions_forward_caller_color`
  双通道钉定）——字阶封装只管字号+字重
- **破坏性变更（TR-2）**：`FONT_SIZE_TITLE` 值 20→28（官方 Title 正名）；
  原 20 档改引 `FONT_SIZE_SUBTITLE`（历史误译正名）。迁移一行：
  `FONT_SIZE_TITLE` → `FONT_SIZE_SUBTITLE`。申报落 README（仓库无
  CHANGELOG 惯例，不新增）

## 使用的 token 与常量

`FONT_SIZE_SMALL` / `FONT_SIZE_BODY`（两现役引用名，`pub(crate)`）/
`FONT_SIZE_BODY_LARGE` / `FONT_SIZE_SUBTITLE` / `FONT_SIZE_TITLE` /
`FONT_SIZE_TITLE_LARGE` / `FONT_SIZE_DISPLAY`（五公开 re-export，lib.rs）；
`BOLD_FAMILY`（fonts.rs 命名族）。行高 ramp 不进常量面（坑注①）。

## 坑注

- **行高 ramp 不进常量面**：官方行高对（12/16、14/20、18/24、20/28、
  28/36、40/52、68/92）egui 无 per-widget 行高直控（FontId 只承载字号，
  行高随字体 metrics）——官方值留档本条，勿在消费方硬凑行高
- **官方 ramp 无 16 档**：`FONT_SIZE_HEADING`（16）是本库既有消费面
  （`ui-bold` 命名族标题档），非官方 ramp 档——九档封装不收编、两者
  并存各管各的语义
- **Semibold→Bold 是槽映射非字形直译**：官方 Semibold(600) 由 ui-bold
  命名族（装 Segoe Semibold / 打包 SemiBold 兜底）承担；未装字体的
  机器走内置字体链粗化算法（快照中粗体替换形）——判层级感不判字形
- **bold 档对 LayoutJob/Galley 入参不注入 ui-bold 族**：该两类入参样式
  内嵌（LayoutJob section 自带 font_id/color、Galley 已布局），family
  无注入通道——字体族调用方自管；字号不受影响（`WidgetText::size`
  对 LayoutJob 走逐 section 的 font_id.size 通道、Galley 已布局 no-op）；
  RichText/Text 两入参（常态通道）bold 档正常注入且保 color 透传
- **Heading role v1 不挂**（零噪声）——扩展位留档（accesskit
  `Role::Heading` + level 属性，消费场景出现再挂）
- Display 68 在流式布局占高 ≈90+（行高随字号生长）——消费方布局预算
  按实际行高留，demo/gallery 窗口预算同理

## 验收标准

- **断言**：五公开常量值逐字（18/20/28/40/68，tests/typography.rs）；
  破坏性面双断言（FONT_SIZE_SUBTITLE=20 且 FONT_SIZE_TITLE=28——防改名
  回归）；Caption 12 / Body 14 值断言归 src/spec.rs 内部测试
  （`pub(crate)` 不出公开面）；九函数渲染行为（九档文本节点可查）；
  色透传（`label_functions_forward_caller_color`——非 bold 与 bold 双
  通道传 colored RichText）；存量断言迁移（tests/content_dialog.rs
  改引 FONT_SIZE_SUBTITLE==20.0——守护「原 20 档」归宿）
- **快照**：九档并排一张（dark）
- **agent 读图**：层级排布可辨（Caption→Display 递进）；粗体档与
  Regular 同字号对照可辨（14/14-strong、18/18-strong 两对）
- **人验收**：Display 68 在 demo 布局不出界
