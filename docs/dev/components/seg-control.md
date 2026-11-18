# seg_control

分段选择器。连体容器：1px 描边 + hover_bg 底座，段间 2px，active=accent 丸
（内缩 2px），段内距 8×2，容器总高 28；命中=容器一次 allocate 手动分段
`ui.interact`（id `.with(i)`）；无图标段 glyph=None。
