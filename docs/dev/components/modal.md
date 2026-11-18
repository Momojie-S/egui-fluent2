# show_modal

居中 Modal。`egui::Modal` + 内容 `set_min_width`/`set_max_width` 双夹——Modal
是 Area，只设 min 会被首帧默认 600 宽锁死；id 必须逐帧稳定（`Id::unique`
确定性哈希）。
