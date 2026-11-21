//! egui-fluent2：自用 Fluent 2（Windows 11 / WinUI 3）主题与控件子集，实现于 egui 0.37。
//!
//! 从 rust-switchhosts R3–R5 三轮实机打磨的手绘控件提炼而来；不追求覆盖 Fluent 2
//! 全集，只沉淀自己用得上的部分（`docs/dev/` 是唯一规格依据，token 表即验收
//! 标准）。非 Windows 平台可编译运行，但字体安装（Segoe/MDL2）与图标码位是
//! Windows 语义——缺失时退化到兜底字体链，观感降级但可用。
//!
//! # 两条铁律（违反即 bug）
//!
//! 1. 手绘位取色一律**每帧** `palette(ctx.theme())`，禁止启动时缓存 `Theme`——
//!    `System` 偏好下 OS 深浅切换后，缓存的手绘色会与 egui Style 脱钩
//! 2. 字体安装**只用 `add_font`**（按名幂等追加），禁止 `set_fonts`（整体替换
//!    语义，会抹掉生态已装字体——包括图标字体）
//!
//! # 接入三连（setup 阶段完成，避免首帧闪烁）
//!
//! ```text
//! install_fonts(ctx, &FontFallback { regular: Some(INTER_REGULAR), bold: Some(INTER_SEMIBOLD) });
//! install_styles(ctx);                               // 深浅各装一份完整 Style
//! apply_preference(ctx, ThemePreference::Dark);      // 按偏好生效
//! ```
//!
//! 之后每帧手绘位：`let p = palette(ctx.theme());`；主题切换用
//! `apply_preference(ctx, pref)`（egui 在 `System` 偏好下自动跟随 OS 深浅）。

pub mod fonts;
#[doc(hidden)]
pub mod gallery;
pub mod icons;
pub mod palette;
pub(crate) mod spec;
pub mod style;
pub mod widgets;

pub use fonts::{BOLD_FAMILY, FontFallback, install_fonts};
pub use icons::{icon, icon_label, icon_text};
pub use palette::{DARK, LIGHT, Palette, mix_colors, palette};
pub use spec::{
    BUTTON_PADDING, FONT_SIZE_BODY_LARGE, FONT_SIZE_DISPLAY, FONT_SIZE_SUBTITLE, FONT_SIZE_TITLE,
    FONT_SIZE_TITLE_LARGE,
};
pub use style::{apply_preference, install_styles};
pub use widgets::{
    ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY, BADGE_DOT, BADGE_ICON_HEIGHT, BADGE_ICON_MARGIN,
    BADGE_ICON_PADDING, BADGE_ICON_WIDTH, BADGE_MAX_HEIGHT, BADGE_MIN, BADGE_VALUE_FONT,
    BADGE_VALUE_MARGIN, BUBBLE_MAX_HEIGHT, BUBBLE_MAX_WIDTH, BUBBLE_MIN_WIDTH, BUTTON_HEIGHT,
    BUTTON_HOVER_ANIM_SECS, BUTTON_ROW_GAP, CAPTION_PRESSED_MIX, CHECKMARK_POS, CHECKMARK_SIZE,
    CLOSE_BUTTON_SIZE, CLOSE_GLYPH_SIZE, CLOSE_RIGHT_MARGIN, CLOSE_SIZE, COMBO_ARROW_COLUMN_WIDTH,
    COMBO_ARROW_GLYPH_SIZE, COMBO_ARROW_MARGIN_RIGHT, COMBO_CONTENT_MARGIN, COMBO_HEIGHT,
    COMBO_ITEM_CORNER, COMBO_ITEM_MARGIN, COMBO_ITEM_PADDING, COMBO_MAX_DROPDOWN_HEIGHT,
    COMBO_MIN_WIDTH, COMBO_PADDING, COMBO_PILL_CORNER, COMBO_PILL_HEIGHT, COMBO_PILL_PRESSED_SCALE,
    COMBO_PILL_SCALE_ANIM_SECS, COMBO_PILL_WIDTH, COMBO_POPUP_MIN_WIDTH, COMPACT_HEIGHT,
    CONTENT_DIALOG_BUTTON_SPACING, CONTENT_DIALOG_CLOSE_SCALE_SECS, CONTENT_DIALOG_FADE_SECS,
    CONTENT_DIALOG_MAX_HEIGHT, CONTENT_DIALOG_MAX_WIDTH, CONTENT_DIALOG_MIN_HEIGHT,
    CONTENT_DIALOG_MIN_WIDTH, CONTENT_DIALOG_OPEN_SCALE_SECS, CONTENT_DIALOG_PADDING,
    CONTENT_DIALOG_SMOKE, CONTENT_DIALOG_TITLE_SPACE_BELOW, CONTENT_MARGIN, CONTENT_POS,
    DONE_DWELL_SECS, EXPANDED_MIN_HEIGHT, FADE_OUT_SECS, FLAT_BUTTON_PADDING, HYPERLINK_PADDING,
    ICON_BUTTON_SIZE, ICON_RIGHT_MARGIN, ICON_SIZE, INFOBAR_ACTION_WIDTH_BUDGET,
    INFOBAR_CLOSE_BUTTON_LABEL, INFOBAR_CLOSE_BUTTON_MARGIN, INFOBAR_CLOSE_BUTTON_SIZE,
    INFOBAR_CLOSE_GLYPH_SIZE, INFOBAR_CONTENT_LEFT_PADDING, INFOBAR_ICON_MARGIN, INFOBAR_ICON_SIZE,
    INFOBAR_LABEL, INFOBAR_MESSAGE_ACTION_MARGIN, INFOBAR_MIN_HEIGHT, INFOBAR_PANEL_RIGHT_MARGIN,
    INFOBAR_TITLE_MESSAGE_GAP, INFOBAR_VERTICAL_ACTION_GAP, INFOBAR_VERTICAL_MARGIN_BOTTOM,
    INFOBAR_VERTICAL_MESSAGE_GAP, INFOBAR_VERTICAL_PADDING_TOP, INFOBAR_VERTICAL_TITLE_GAP,
    INLINE_MIN_WIDTH, INNER_BORDER_COMPACT_MARGIN, INNER_BORDER_MARGIN, LABEL_FONT_SIZE,
    MORE_BUTTON_COLUMN_MIN_WIDTH, MORE_BUTTON_GLYPH_SIZE, NAV_CHEVRON_FONT_SIZE,
    NAV_CHEVRON_HIT_WIDTH, NAV_CHEVRON_SIZE, NAV_CONTENT_CORNER_RADIUS, NAV_HAMBURGER_MIN_HEIGHT,
    NAV_HAMBURGER_MIN_WIDTH, NAV_INDICATOR_HEIGHT, NAV_INDICATOR_RADIUS, NAV_INDICATOR_WIDTH,
    NAV_ITEM_CORNER_RADIUS, NAV_ITEM_ICON_SIZE, NAV_ITEM_INDENT, NAV_ITEM_MARGIN_HORIZONTAL,
    NAV_ITEM_MARGIN_VERTICAL, NAV_ITEM_MIN_HEIGHT, NAV_ITEM_NO_ICON_COLUMN, NAV_PANE_COMPACT_WIDTH,
    NAV_PANE_OPEN_WIDTH, RANGE_VALUE_LABEL_SPACING, SECONDARY_CHEVRON_RIGHT_MARGIN,
    SEPARATOR_MAIN_MARGIN, SEPARATOR_WIDTH, SETTINGS_CARD_ACTION_ICON_MARGIN,
    SETTINGS_CARD_ACTION_ICON_MAX_SIZE, SETTINGS_CARD_CONTENT_MIN_WIDTH,
    SETTINGS_CARD_HEADER_ICON_MARGIN, SETTINGS_CARD_HEADER_ICON_MAX_SIZE, SETTINGS_CARD_MIN_HEIGHT,
    SETTINGS_CARD_MIN_WIDTH, SETTINGS_CARD_PADDING, SETTINGS_CARD_TEXT_RIGHT_GAP,
    SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD, SETTINGS_CARD_WRAP_SPACING, SETTINGS_CARD_WRAP_THRESHOLD,
    SETTINGS_EXPANDER_ANIM_SECS_EXPAND, SETTINGS_EXPANDER_CHEVRON_ICON_SIZE,
    SETTINGS_EXPANDER_CHEVRON_MARGIN_RIGHT, SETTINGS_EXPANDER_CHEVRON_SIZE,
    SETTINGS_EXPANDER_CONTENT_LIFT, SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT,
    SETTINGS_EXPANDER_HEADER_MIN_HEIGHT, SETTINGS_EXPANDER_ITEM_MIN_HEIGHT,
    SETTINGS_EXPANDER_ITEM_PADDING_CLICKABLE_RIGHT, SETTINGS_EXPANDER_ITEM_PADDING_LEFT,
    SETTINGS_EXPANDER_ITEM_PADDING_RIGHT, SETTINGS_EXPANDER_ITEM_PADDING_VERTICAL,
    SETTINGS_EXPANDER_KEY_SPLINE_EXPAND, SHORT_SIDE_BAND, SPIN_BUTTON_GLYPH_SIZE,
    SPIN_BUTTON_MARGIN, SPIN_BUTTON_MIN_WIDTH, SPIN_REPEAT_DELAY, SPIN_REPEAT_RATE, SPINNER_CENTER,
    SPINNER_CYCLE_SECS, SPINNER_SIZE, SPINNER_STEP_DEG, SPINNER_STEP_SECS,
    SPLIT_BUTTON_CHEVRON_SIZE, SPLIT_BUTTON_CORNER_PRIMARY, SPLIT_BUTTON_CORNER_SECONDARY,
    SPLIT_BUTTON_DIVIDER_WIDTH, SPLIT_BUTTON_PADDING, SPLIT_BUTTON_PRIMARY_MIN_WIDTH,
    SPLIT_BUTTON_SECONDARY_WIDTH, STATE_TIP_CONTENT_MIN_WIDTH, STATE_TIP_HEIGHT,
    STATE_TIP_WIDTH_EXTRA, SUGGEST_LIST_GAP, SUGGEST_LIST_MAX_HEIGHT, TAB_ADD_HEIGHT,
    TAB_ADD_PADDING_BOTTOM, TAB_ADD_PADDING_LEFT, TAB_ADD_WIDTH, TAB_BOTTOM_LINE_INSET,
    TAB_BUTTON_FONT_SIZE, TAB_CLOSE_HEIGHT, TAB_CLOSE_MARGIN_LEFT, TAB_CLOSE_WIDTH,
    TAB_ICON_MARGIN_RIGHT, TAB_ICON_SIZE, TAB_ITEM_CORNER_RADIUS, TAB_ITEM_FONT_SIZE,
    TAB_ITEM_MAX_WIDTH, TAB_ITEM_MIN_HEIGHT, TAB_ITEM_MIN_WIDTH, TAB_ITEM_PADDING_LEFT,
    TAB_ITEM_PADDING_RIGHT_CLOSE, TAB_ITEM_PADDING_RIGHT_PLAIN, TAB_ITEM_PADDING_VERTICAL,
    TAB_SELECTED_OVERLAP, TAB_SEPARATOR_MARGIN_VERTICAL, TAB_WING_SIZE, TAIL_BODY_LONG_SIDE,
    TAIL_BODY_SHORT_SIDE, TAIL_MARGIN, TAIL_OCCLUSION, TAIL_VISIBLE_LONG_SIDE,
    TAIL_VISIBLE_SHORT_SIDE, TITLE_POS, TITLE_RIGHT_MARGIN, TOAST_ENTER_SECS, TOAST_FADE_SECS,
    TOAST_MARGIN, TOAST_MAX_WIDTH, TOAST_SLIDE_DISTANCE, TOAST_SPACING, TOGGLE_SWITCH_ANIM_SECS,
    TOGGLE_SWITCH_CORNER_RADIUS, TOGGLE_SWITCH_HEIGHT, TOGGLE_SWITCH_HIT_HEIGHT,
    TOGGLE_SWITCH_KEY_SPLINE, TOGGLE_SWITCH_KNOB_PRESSED_WIDTH, TOGGLE_SWITCH_KNOB_SIZE,
    TOGGLE_SWITCH_KNOB_SIZE_HOVER, TOGGLE_SWITCH_TEXT_GAP, TOGGLE_SWITCH_TRAVEL,
    TOGGLE_SWITCH_WIDTH, TOOLTIP_FADE_SECS, TOOLTIP_MAX_WIDTH, TOOLTIP_PADDING, TOP_HIGHLIGHT_DARK,
    TOP_HIGHLIGHT_HEIGHT, TOP_HIGHLIGHT_LIGHT, UNTARGETED_WINDOW_MARGIN, VIEW_BUTTON_HEIGHT,
    VIEW_BUTTON_WIDTH, VIEW_ICON_SIZE, VIEW_MARGIN, VIEW_MORE_BUTTON_WIDTH,
};
pub use widgets::{
    AutoSuggestResponse, BadgeLevel, BadgePosition, BadgeSpec, ClosedDisplayMode,
    CommandBarResponse, CommandBarUi, CommandButton, CommandButtonId, ContentDialog,
    ContentDialogButton, ContentDialogResult, EditAction, EditMenuState, HeroContentPlacement,
    InfoBarSeverity, LabelPosition, MenuItem, NavigationItem, NumberBox,
    NumberBoxSpinButtonPlacement, QuerySubmit, SearchLineEditResponse, SplitButtonResponse,
    StateTipState, Suggestion, TabItem, TabWidthMode, TailVisibility, TeachingTip,
    TeachingTipResponse, TextChangeReason, TipPlacement, ToastPosition, auto_suggest_box,
    caption_button_at, card, check_box, combo_box, combo_box_setting_card, combo_item, command_bar,
    command_bar_view, command_button, content_dialog, drop_down_button, edit_menu_flyout,
    filled_button, flat_text_button, flyout, hyperlink_button, hyperlink_setting_card, icon_button,
    info_badge_at, info_badge_dot, info_badge_icon, info_badge_value, info_bar, info_bar_toast,
    info_bar_toast_layer, label_body, label_body_large, label_body_large_strong, label_body_strong,
    label_caption, label_display, label_subtitle, label_title, label_title_large, menu_flyout,
    menu_item, menu_item_accelerator, menu_separator, multiline_text_edit,
    multiline_text_edit_with_width, navigation_view, number_box, paint_focus_ring, password_edit,
    password_edit_with_width, primary_push_setting_card, progress_bar, progress_ring,
    push_setting_card, radio_selected, radio_value, range_setting_card, search_line_edit,
    search_line_edit_with_width, separator, separator_vertical, settings_card, settings_expander,
    settings_expander_item, simple_card, slider, slider_stepped, split_button, standard_button,
    state_tool_tip, switch_setting_card, tab_view, text_edit, text_edit_with_hint,
    text_edit_with_width, toggle_switch, toggle_switch_labeled, tooltip, tooltip_bottom,
    tooltip_bottom_on_disabled, tooltip_on_disabled,
};
