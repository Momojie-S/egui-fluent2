//! Fluent 2 手绘控件集（规格见 docs/dev/components/）。
//!
//! 旧实现已随清场移除；控件按「一个组件一个迭代」逐个经 change 流程重建
//! （迭代设计 → 设计 review → 代码实现 → 代码 review → 文档更新），
//! 重建时随组件落地规格测试与坑注。一组件一文件；公共原语（焦点环）与
//! 控件共享层（选中指示器状态档）各独占一文件。

mod auto_suggest_box;
mod breadcrumb_bar;
mod button;
mod card;
mod check_box;
mod combo_box;
mod command_bar;
mod content_dialog;
mod drop_down_button;
mod editable_combo_box;
mod focus_ring;
mod hyperlink_button;
pub(crate) mod indicator;
mod info_badge;
mod info_bar;
mod info_bar_toast;
mod navigation_bar;
mod navigation_view;
mod number_box;
mod pips_pager;
mod pivot;
mod popup;
mod progress;
mod radio_button;
mod scroll_viewer;
mod segmented;
mod separator;
mod setting_card;
mod setting_expander;
mod slider;
mod split_button;
mod state_tool_tip;
mod tab_view;
mod teaching_tip;
mod text_edit;
mod toggle_button;
mod toggle_switch;
mod tooltip;
mod typography;

pub use auto_suggest_box::{
    AutoSuggestResponse, QuerySubmit, SUGGEST_LIST_GAP, SUGGEST_LIST_MAX_HEIGHT, Suggestion,
    TextChangeReason, auto_suggest_box,
};
pub use breadcrumb_bar::{
    BREADCRUMB_CHEVRON_PADDING, BREADCRUMB_DROPDOWN_ITEM_MARGIN, BREADCRUMB_DROPDOWN_ITEM_PADDING,
    BREADCRUMB_DROPDOWN_MAX_HEIGHT, BREADCRUMB_DROPDOWN_MAX_WIDTH, BREADCRUMB_DROPDOWN_MIN_HEIGHT,
    BREADCRUMB_DROPDOWN_PRESENTER_PADDING, BREADCRUMB_ELLIPSIS_PADDING, BREADCRUMB_ITEM_PADDING,
    BreadcrumbItem, breadcrumb_bar,
};
pub use button::{
    BUTTON_HEIGHT, BUTTON_HOVER_ANIM_SECS, CAPTION_PRESSED_MIX, FLAT_BUTTON_PADDING,
    ICON_BUTTON_SIZE, caption_button_at, filled_button, flat_text_button, icon_button,
    primary_icon_button, standard_button,
};
pub use card::{card, simple_card};
pub use check_box::{check_box, check_box_three_state, check_box_two_state};
pub use combo_box::{
    COMBO_ARROW_COLUMN_WIDTH, COMBO_ARROW_GLYPH_SIZE, COMBO_ARROW_MARGIN_RIGHT,
    COMBO_CONTENT_MARGIN, COMBO_HEIGHT, COMBO_ITEM_CORNER, COMBO_ITEM_MARGIN, COMBO_ITEM_PADDING,
    COMBO_MAX_DROPDOWN_HEIGHT, COMBO_MIN_WIDTH, COMBO_PADDING, COMBO_PILL_CORNER,
    COMBO_PILL_HEIGHT, COMBO_PILL_PRESSED_SCALE, COMBO_PILL_SCALE_ANIM_SECS, COMBO_PILL_WIDTH,
    COMBO_POPUP_MIN_WIDTH,
};
pub use combo_box::{combo_box, combo_item};
pub use command_bar::{
    COMPACT_HEIGHT, ClosedDisplayMode, CommandBarResponse, CommandBarUi, CommandButton,
    CommandButtonId, EXPANDED_MIN_HEIGHT, ICON_SIZE, INNER_BORDER_COMPACT_MARGIN,
    INNER_BORDER_MARGIN, LABEL_FONT_SIZE, LabelPosition, MORE_BUTTON_COLUMN_MIN_WIDTH,
    MORE_BUTTON_GLYPH_SIZE, SEPARATOR_MAIN_MARGIN, SEPARATOR_WIDTH, VIEW_BUTTON_HEIGHT,
    VIEW_BUTTON_WIDTH, VIEW_ICON_SIZE, VIEW_MARGIN, VIEW_MORE_BUTTON_WIDTH, command_bar,
    command_bar_view, command_button,
};
pub use content_dialog::{
    CONTENT_DIALOG_BUTTON_SPACING, CONTENT_DIALOG_CLOSE_SCALE_SECS, CONTENT_DIALOG_FADE_SECS,
    CONTENT_DIALOG_MAX_HEIGHT, CONTENT_DIALOG_MAX_WIDTH, CONTENT_DIALOG_MIN_HEIGHT,
    CONTENT_DIALOG_MIN_WIDTH, CONTENT_DIALOG_OPEN_SCALE_SECS, CONTENT_DIALOG_PADDING,
    CONTENT_DIALOG_SMOKE, CONTENT_DIALOG_TITLE_SPACE_BELOW, ContentDialog, ContentDialogButton,
    ContentDialogResult, content_dialog,
};
pub use drop_down_button::drop_down_button;
pub use editable_combo_box::{
    EDITABLE_COMBO_OVERLAY_CORNER, EDITABLE_COMBO_OVERLAY_MARGIN, EDITABLE_COMBO_OVERLAY_WIDTH,
    EDITABLE_COMBO_TEXT_MARGIN, EditableComboBoxResponse, TextSubmit, editable_combo_box,
};
pub use focus_ring::paint_focus_ring;
pub use hyperlink_button::{HYPERLINK_PADDING, hyperlink_button};
pub use indicator::{ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY};
pub use info_badge::{
    BADGE_DOT, BADGE_ICON_HEIGHT, BADGE_ICON_MARGIN, BADGE_ICON_PADDING, BADGE_ICON_WIDTH,
    BADGE_MAX_HEIGHT, BADGE_MIN, BADGE_VALUE_FONT, BADGE_VALUE_MARGIN, BadgeLevel, BadgePosition,
    BadgeSpec, info_badge_at, info_badge_dot, info_badge_icon, info_badge_value,
};
pub use info_bar::{
    INFOBAR_ACTION_WIDTH_BUDGET, INFOBAR_CLOSE_BUTTON_LABEL, INFOBAR_CLOSE_BUTTON_MARGIN,
    INFOBAR_CLOSE_BUTTON_SIZE, INFOBAR_CLOSE_GLYPH_SIZE, INFOBAR_CONTENT_LEFT_PADDING,
    INFOBAR_ICON_MARGIN, INFOBAR_ICON_SIZE, INFOBAR_LABEL, INFOBAR_MESSAGE_ACTION_MARGIN,
    INFOBAR_MIN_HEIGHT, INFOBAR_PANEL_RIGHT_MARGIN, INFOBAR_TITLE_MESSAGE_GAP,
    INFOBAR_VERTICAL_ACTION_GAP, INFOBAR_VERTICAL_MARGIN_BOTTOM, INFOBAR_VERTICAL_MESSAGE_GAP,
    INFOBAR_VERTICAL_PADDING_TOP, INFOBAR_VERTICAL_TITLE_GAP, InfoBarSeverity, info_bar,
};
pub use info_bar_toast::{
    TOAST_ENTER_SECS, TOAST_FADE_SECS, TOAST_MARGIN, TOAST_MAX_WIDTH, TOAST_SLIDE_DISTANCE,
    TOAST_SPACING, ToastPosition, info_bar_toast, info_bar_toast_layer,
};
pub use navigation_bar::{
    NAV_BAR_ICON_DISABLED_OPACITY, NAV_BAR_ICON_REST_OPACITY, NAV_BAR_ICON_SIZE, NAV_BAR_ICON_TOP,
    NAV_BAR_INDICATOR_HEIGHT, NAV_BAR_INDICATOR_PRESSED_HEIGHT, NAV_BAR_INDICATOR_PRESSED_TOP,
    NAV_BAR_INDICATOR_RADIUS, NAV_BAR_INDICATOR_TOP, NAV_BAR_INDICATOR_WIDTH,
    NAV_BAR_ITEM_CORNER_RADIUS, NAV_BAR_ITEM_FONT_SIZE, NAV_BAR_ITEM_HEIGHT, NAV_BAR_ITEM_SPACING,
    NAV_BAR_ITEM_WIDTH, NAV_BAR_MARGIN_HORIZONTAL, NAV_BAR_PADDING_VERTICAL,
    NAV_BAR_SECTION_SPACING, NAV_BAR_SLIDE_IN_SECS, NAV_BAR_SLIDE_OUT_SECS, NAV_BAR_TEXT_HEIGHT,
    NAV_BAR_TEXT_TOP, NavBar, NavBarItem, nav_bar,
};
pub use navigation_view::{
    NAV_CHEVRON_FONT_SIZE, NAV_CHEVRON_HIT_WIDTH, NAV_CHEVRON_SIZE, NAV_CONTENT_CORNER_RADIUS,
    NAV_HAMBURGER_MIN_HEIGHT, NAV_HAMBURGER_MIN_WIDTH, NAV_INDICATOR_HEIGHT, NAV_INDICATOR_RADIUS,
    NAV_INDICATOR_WIDTH, NAV_ITEM_CORNER_RADIUS, NAV_ITEM_ICON_SIZE, NAV_ITEM_INDENT,
    NAV_ITEM_MARGIN_HORIZONTAL, NAV_ITEM_MARGIN_VERTICAL, NAV_ITEM_MIN_HEIGHT,
    NAV_ITEM_NO_ICON_COLUMN, NAV_PANE_COMPACT_WIDTH, NAV_PANE_OPEN_WIDTH, NavigationItem,
    navigation_view,
};
pub use number_box::{
    COMPACT_INDICATOR_MARGIN, COMPACT_INDICATOR_SIZE, COMPACT_POPUP_OFFSET_X,
    COMPACT_POPUP_OFFSET_Y, COMPACT_POPUP_PADDING, COMPACT_SPIN_BUTTON_GAP,
    COMPACT_SPIN_BUTTON_GLYPH_SIZE, COMPACT_SPIN_BUTTON_SIZE, INLINE_MIN_WIDTH, NumberBox,
    NumberBoxSpinButtonPlacement, SPIN_BUTTON_GLYPH_SIZE, SPIN_BUTTON_MARGIN,
    SPIN_BUTTON_MIN_WIDTH, SPIN_REPEAT_DELAY, SPIN_REPEAT_RATE, number_box,
};
pub use pips_pager::{
    PIPS_PAGER_NAV_BUTTON_SIZE, PIPS_PAGER_NAV_GLYPH_SIZE, PIPS_PAGER_NAV_PRESSED_SCALE,
    PIPS_PAGER_PIP_CROSS_SIZE, PIPS_PAGER_PIP_DIAMETER, PIPS_PAGER_PIP_DIAMETER_SELECTED,
    PIPS_PAGER_PIP_HIT_SIZE, PIPS_PAGER_SCROLL_ANIM_SECS, PipsPager, PipsPagerButtonVisibility,
    PipsPagerOrientation, pips_pager,
};
pub use pivot::{
    PIVOT_FADE_IN_SECS, PIVOT_FLY_IN_DISTANCE, PIVOT_FLY_IN_SECS, PIVOT_HEADER_FONT_SIZE,
    PIVOT_HEADER_HEIGHT, PIVOT_HEADER_PADDING_HORIZONTAL, PIVOT_ITEM_PADDING_HORIZONTAL,
    PIVOT_PIPE_BOTTOM_MARGIN, PIVOT_PIPE_HEIGHT, PivotItem, pivot,
};
pub use popup::{
    EditAction, EditMenuState, FlyoutPlacement, MenuItem, edit_menu_flyout, flyout,
    flyout_with_placement, menu_flyout, menu_flyout_with_placement, menu_item,
    menu_item_accelerator, menu_separator,
};
pub use progress::{progress_bar, progress_ring};
pub use radio_button::{radio_selected, radio_value};
pub use scroll_viewer::{
    ScrollViewer, ScrollViewerOutput, ScrollViewerScrollBarVisibility, scroll_viewer,
};
pub use segmented::{
    SEGMENTED_BUTTON_ITEM_SPACING, SEGMENTED_DISABLED_OPACITY, SEGMENTED_HOVER_MARGIN_EDGE,
    SEGMENTED_HOVER_MARGIN_INNER, SEGMENTED_HOVER_MARGIN_V, SEGMENTED_ITEM_CONTENT_MARGIN,
    SEGMENTED_ITEM_ICON_MARGIN, SEGMENTED_ITEM_ICON_SIZE, SEGMENTED_ITEM_PADDING,
    SEGMENTED_ITEM_SPACING, SEGMENTED_PILL_CORNER, SEGMENTED_PILL_HEIGHT,
    SEGMENTED_PILL_SCALE_ANIM_SECS, SEGMENTED_PILL_WIDTH_PRESSED, SEGMENTED_PILL_WIDTH_REST,
    SEGMENTED_PILL_WIDTH_SELECTED, SEGMENTED_PRESSED_SCALE, SEGMENTED_SLIDE_ANIM_SECS,
    SEGMENTED_SLIDE_BLOCK_CORNER, Segmented, SegmentedItem, SegmentedStyle, segmented,
};
pub use separator::{separator, separator_vertical};
pub use setting_card::{
    RANGE_VALUE_LABEL_SPACING, SETTINGS_CARD_ACTION_ICON_MARGIN,
    SETTINGS_CARD_ACTION_ICON_MAX_SIZE, SETTINGS_CARD_CONTENT_MIN_WIDTH,
    SETTINGS_CARD_HEADER_ICON_MARGIN, SETTINGS_CARD_HEADER_ICON_MAX_SIZE, SETTINGS_CARD_MIN_HEIGHT,
    SETTINGS_CARD_MIN_WIDTH, SETTINGS_CARD_PADDING, SETTINGS_CARD_TEXT_RIGHT_GAP,
    SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD, SETTINGS_CARD_WRAP_SPACING, SETTINGS_CARD_WRAP_THRESHOLD,
    combo_box_setting_card, hyperlink_setting_card, primary_push_setting_card, push_setting_card,
    range_setting_card, settings_card, switch_setting_card,
};
pub use setting_expander::{
    SETTINGS_EXPANDER_ANIM_SECS_EXPAND, SETTINGS_EXPANDER_CHEVRON_ICON_SIZE,
    SETTINGS_EXPANDER_CHEVRON_MARGIN_RIGHT, SETTINGS_EXPANDER_CHEVRON_SIZE,
    SETTINGS_EXPANDER_CONTENT_LIFT, SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT,
    SETTINGS_EXPANDER_HEADER_MIN_HEIGHT, SETTINGS_EXPANDER_ITEM_MIN_HEIGHT,
    SETTINGS_EXPANDER_ITEM_PADDING_CLICKABLE_RIGHT, SETTINGS_EXPANDER_ITEM_PADDING_LEFT,
    SETTINGS_EXPANDER_ITEM_PADDING_RIGHT, SETTINGS_EXPANDER_ITEM_PADDING_VERTICAL,
    SETTINGS_EXPANDER_KEY_SPLINE_EXPAND, settings_expander, settings_expander_item,
};
pub use slider::{slider, slider_stepped};
pub use split_button::{
    SECONDARY_CHEVRON_RIGHT_MARGIN, SPLIT_BUTTON_CHEVRON_SIZE, SPLIT_BUTTON_CORNER_PRIMARY,
    SPLIT_BUTTON_CORNER_SECONDARY, SPLIT_BUTTON_DIVIDER_WIDTH, SPLIT_BUTTON_PADDING,
    SPLIT_BUTTON_PRIMARY_MIN_WIDTH, SPLIT_BUTTON_SECONDARY_WIDTH, SplitButtonResponse,
    split_button,
};
pub use state_tool_tip::{
    CHECKMARK_POS, CHECKMARK_SIZE, CLOSE_RIGHT_MARGIN, CLOSE_SIZE, CONTENT_POS, DONE_DWELL_SECS,
    FADE_OUT_SECS, SPINNER_CENTER, SPINNER_CYCLE_SECS, SPINNER_SIZE, SPINNER_STEP_DEG,
    SPINNER_STEP_SECS, STATE_TIP_CONTENT_MIN_WIDTH, STATE_TIP_HEIGHT, STATE_TIP_WIDTH_EXTRA,
    StateTipState, TITLE_POS, state_tool_tip,
};
pub use tab_view::{
    TAB_ADD_HEIGHT, TAB_ADD_PADDING_BOTTOM, TAB_ADD_PADDING_LEFT, TAB_ADD_WIDTH,
    TAB_BOTTOM_LINE_INSET, TAB_BUTTON_FONT_SIZE, TAB_CLOSE_HEIGHT, TAB_CLOSE_MARGIN_LEFT,
    TAB_CLOSE_WIDTH, TAB_ICON_MARGIN_RIGHT, TAB_ICON_SIZE, TAB_ITEM_CORNER_RADIUS,
    TAB_ITEM_FONT_SIZE, TAB_ITEM_MAX_WIDTH, TAB_ITEM_MIN_HEIGHT, TAB_ITEM_MIN_WIDTH,
    TAB_ITEM_PADDING_LEFT, TAB_ITEM_PADDING_RIGHT_CLOSE, TAB_ITEM_PADDING_RIGHT_PLAIN,
    TAB_ITEM_PADDING_VERTICAL, TAB_SELECTED_OVERLAP, TAB_SEPARATOR_MARGIN_VERTICAL, TAB_WING_SIZE,
    TabItem, TabWidthMode, tab_view,
};
pub use teaching_tip::{
    BUBBLE_MAX_HEIGHT, BUBBLE_MAX_WIDTH, BUBBLE_MIN_WIDTH, BUTTON_ROW_GAP, CLOSE_BUTTON_SIZE,
    CLOSE_GLYPH_SIZE, CONTENT_MARGIN, HeroContentPlacement, ICON_RIGHT_MARGIN, SHORT_SIDE_BAND,
    TAIL_BODY_LONG_SIDE, TAIL_BODY_SHORT_SIDE, TAIL_MARGIN, TAIL_OCCLUSION, TAIL_VISIBLE_LONG_SIDE,
    TAIL_VISIBLE_SHORT_SIDE, TITLE_RIGHT_MARGIN, TOP_HIGHLIGHT_DARK, TOP_HIGHLIGHT_HEIGHT,
    TOP_HIGHLIGHT_LIGHT, TailVisibility, TeachingTip, TeachingTipResponse, TipPlacement,
    UNTARGETED_WINDOW_MARGIN,
};
pub use text_edit::{
    SearchLineEditResponse, multiline_text_edit, multiline_text_edit_with_width, password_edit,
    password_edit_with_width, search_line_edit, search_line_edit_with_width, text_edit,
    text_edit_with_hint, text_edit_with_width,
};
pub use toggle_button::{
    pill_button, pill_button_icon, pill_button_icon_only, toggle_button, toggle_button_icon,
    toggle_button_icon_only,
};
pub use toggle_switch::{
    TOGGLE_SWITCH_ANIM_SECS, TOGGLE_SWITCH_CORNER_RADIUS, TOGGLE_SWITCH_HEIGHT,
    TOGGLE_SWITCH_HIT_HEIGHT, TOGGLE_SWITCH_KEY_SPLINE, TOGGLE_SWITCH_KNOB_PRESSED_WIDTH,
    TOGGLE_SWITCH_KNOB_SIZE, TOGGLE_SWITCH_KNOB_SIZE_HOVER, TOGGLE_SWITCH_TEXT_GAP,
    TOGGLE_SWITCH_TRAVEL, TOGGLE_SWITCH_WIDTH, toggle_switch, toggle_switch_labeled,
};
pub use tooltip::{
    TOOLTIP_FADE_SECS, TOOLTIP_MAX_WIDTH, TOOLTIP_PADDING, tooltip, tooltip_bottom,
    tooltip_bottom_on_disabled, tooltip_on_disabled,
};
pub use typography::{
    label_body, label_body_large, label_body_large_strong, label_body_strong, label_caption,
    label_display, label_subtitle, label_title, label_title_large,
};
