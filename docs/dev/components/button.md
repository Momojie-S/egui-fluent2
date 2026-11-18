# 按钮

## filled_button

实底按钮（primary/danger 等 accent/danger 填充钮）。复刻 Button 尺寸
（button_padding + Button 字阶）；hover 提亮 10%、pressed 压暗 12%+下移 1px、
disabled 混底压暗 45%。

## icon_button

26×26 行内图标钮。hover 0.08s 淡入底（官方 Bare-Minimum Fade 83ms 取整，
官方参考-3）、pressed 下移 1px；tooltip 必填。

## flat_text_button

扁平文本钮（设置行/次级动作）。文字 + pad(6,4)；整块命中；hover 淡入 +
pressed 下移。

## caption_button_at

标题栏 caption 钮（绝对坐标命中，close hover 红）。绝对坐标 `allocate_rect`
（不推进光标，调用方补 add_space）；按下档优先判定；close 位 hover 反白文字。
