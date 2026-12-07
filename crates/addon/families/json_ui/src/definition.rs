//! The control factory's key set declared as one struct: its rows are the factory's tables.

// The derives build a table of every field: 286 keys and the members no component reads.
#![allow(
    clippy::large_stack_arrays,
    reason = "the derives' tables of a struct of 287 fields"
)]

use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::Value;

/// A definition as the control factory reads it: every key one of its components reads, each
/// with the components that read it (`read_by`, by the names of `props::COMPONENTS`)
/// and the getter they read it with (`getter`, by the names of `props::kind`). The rows
/// of its descriptor are the factory's tables; nothing is read into it, because a
/// definition is held as the JSON it was written as: the merge, the base chain and the write
/// work on that, and a value is judged by its getter only when a control is built from it.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub(crate) struct Definition {
    #[schema(read_by = "common", getter = "any")]
    r#type: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    controls: Option<Value>,
    #[schema(read_by = "common", getter = "any")]
    ignored: Option<Value>,
    #[schema(read_by = "common", getter = "any")]
    variables: Option<Value>,
    #[schema(read_by = "common", getter = "any")]
    bindings: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    anims: Option<Value>,
    #[schema(read_by = "common", getter = "bool")]
    disable_anim_fast_forward: Option<Value>,
    #[schema(read_by = "common", getter = "string")]
    animation_reset_name: Option<Value>,
    #[schema(read_by = "common", getter = "any")]
    modifications: Option<Value>,
    #[schema(read_by = "common", getter = "object")]
    factory: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    grid_position: Option<Value>,
    #[schema(read_by = "common", getter = "number")]
    collection_index: Option<Value>,
    #[schema(rename = "ignoreCollectionItem", read_by = "common", getter = "bool")]
    ignore_collection_item: Option<Value>,
    #[schema(read_by = "common", getter = "toggle_manager")]
    toggle_manager_behavior: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    toggle_manage_groups: Option<Value>,
    #[schema(read_by = "common", getter = "slider_manager")]
    slider_manager_behavior: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    slider_manage_groups: Option<Value>,
    #[schema(read_by = "common", getter = "bool")]
    use_anchored_offset: Option<Value>,
    #[schema(read_by = "common", getter = "bool")]
    focus_container: Option<Value>,
    #[schema(read_by = "common", getter = "bool")]
    use_last_focus: Option<Value>,
    #[schema(read_by = "common focus", getter = "bool")]
    focus_wrap_enabled: Option<Value>,
    #[schema(read_by = "common", getter = "focus_navigation")]
    focus_navigation_mode_up: Option<Value>,
    #[schema(read_by = "common", getter = "focus_navigation")]
    focus_navigation_mode_down: Option<Value>,
    #[schema(read_by = "common", getter = "focus_navigation")]
    focus_navigation_mode_left: Option<Value>,
    #[schema(read_by = "common", getter = "focus_navigation")]
    focus_navigation_mode_right: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    focus_container_custom_up: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    focus_container_custom_down: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    focus_container_custom_left: Option<Value>,
    #[schema(read_by = "common", getter = "array")]
    focus_container_custom_right: Option<Value>,
    #[schema(read_by = "common", getter = "debug_color")]
    debug: Option<Value>,
    // Text-to-speech reads it with the any getter; every type has common, whose string getter
    // is the one a lookup gives.
    #[schema(read_by = "common text_to_speech", getter = "string")]
    tts_section_header: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    visible: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    enabled: Option<Value>,
    #[schema(read_by = "control", getter = "number")]
    layer: Option<Value>,
    #[schema(read_by = "control", getter = "number")]
    alpha: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    propagate_alpha: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    clips_children: Option<Value>,
    #[schema(read_by = "control", getter = "array")]
    clip_offset: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    allow_clipping: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    enable_scissor_test: Option<Value>,
    #[schema(read_by = "control", getter = "object")]
    property_bag: Option<Value>,
    #[schema(read_by = "control", getter = "object")]
    property_bag_for_children: Option<Value>,
    #[schema(read_by = "control", getter = "string")]
    clip_state_change_event: Option<Value>,
    #[schema(read_by = "control", getter = "bool")]
    selected: Option<Value>,
    #[schema(read_by = "layout", getter = "axes")]
    size: Option<Value>,
    #[schema(read_by = "layout", getter = "axes")]
    offset: Option<Value>,
    #[schema(read_by = "layout", getter = "axes")]
    min_size: Option<Value>,
    #[schema(read_by = "layout", getter = "axes")]
    max_size: Option<Value>,
    #[schema(read_by = "layout", getter = "anchor")]
    anchor_from: Option<Value>,
    #[schema(read_by = "layout", getter = "anchor")]
    anchor_to: Option<Value>,
    #[schema(read_by = "layout", getter = "bool")]
    contained: Option<Value>,
    #[schema(read_by = "layout", getter = "draggable")]
    draggable: Option<Value>,
    #[schema(read_by = "layout", getter = "bool")]
    follows_cursor: Option<Value>,
    #[schema(read_by = "layout", getter = "bool")]
    follows_cursor_inside_parent: Option<Value>,
    #[schema(read_by = "layout", getter = "bool")]
    inherit_max_sibling_width: Option<Value>,
    #[schema(read_by = "layout", getter = "bool")]
    inherit_max_sibling_height: Option<Value>,
    #[schema(read_by = "layout", getter = "number")]
    priority: Option<Value>,
    #[schema(read_by = "layout", getter = "priority_rule")]
    priority_rule: Option<Value>,
    #[schema(rename = "ttsSectionContainer", read_by = "layout", getter = "bool")]
    tts_section_container: Option<Value>,
    #[schema(read_by = "sprite", getter = "string")]
    texture: Option<Value>,
    #[schema(read_by = "sprite", getter = "string")]
    texture_file_system: Option<Value>,
    #[schema(read_by = "sprite", getter = "array")]
    uv: Option<Value>,
    #[schema(read_by = "sprite", getter = "array")]
    uv_size: Option<Value>,
    #[schema(read_by = "sprite text", getter = "array_or_string")]
    color: Option<Value>,
    #[schema(read_by = "sprite", getter = "array_or_number")]
    nineslice_size: Option<Value>,
    #[schema(read_by = "sprite", getter = "any")]
    tiled: Option<Value>,
    #[schema(read_by = "sprite", getter = "array")]
    tiled_scale: Option<Value>,
    #[schema(read_by = "sprite", getter = "clip_direction")]
    clip_direction: Option<Value>,
    #[schema(read_by = "sprite", getter = "number")]
    clip_ratio: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    clip_pixelperfect: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    pixel_perfect: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    keep_ratio: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    fill: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    default_size_scales_to_ratio: Option<Value>,
    #[schema(read_by = "sprite", getter = "string")]
    zip_folder: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    grayscale: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    bilinear: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    force_texture_reload: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    allow_debug_missing_texture: Option<Value>,
    #[schema(read_by = "sprite", getter = "bool")]
    color_corrected: Option<Value>,
    #[schema(read_by = "text", getter = "string")]
    text: Option<Value>,
    #[schema(read_by = "text", getter = "string")]
    text_tts: Option<Value>,
    #[schema(read_by = "text", getter = "array_or_string")]
    locked_color: Option<Value>,
    #[schema(read_by = "text", getter = "bool")]
    shadow: Option<Value>,
    #[schema(read_by = "text", getter = "bool")]
    hide_hyphen: Option<Value>,
    #[schema(read_by = "text", getter = "number")]
    locked_alpha: Option<Value>,
    #[schema(read_by = "text", getter = "font_size")]
    font_size: Option<Value>,
    #[schema(read_by = "text", getter = "number")]
    font_scale_factor: Option<Value>,
    #[schema(read_by = "text", getter = "bool")]
    localize: Option<Value>,
    #[schema(read_by = "text", getter = "number")]
    line_padding: Option<Value>,
    #[schema(read_by = "text", getter = "bool")]
    enable_profanity_filter: Option<Value>,
    #[schema(read_by = "text", getter = "array")]
    notify_on_ellipses: Option<Value>,
    #[schema(read_by = "text", getter = "bool")]
    notify_ellipses_sibling: Option<Value>,
    #[schema(read_by = "text", getter = "any")]
    font_type: Option<Value>,
    #[schema(read_by = "text", getter = "any")]
    backup_font_type: Option<Value>,
    #[schema(read_by = "text", getter = "text_alignment")]
    text_alignment: Option<Value>,
    #[schema(read_by = "button slider slider_box", getter = "string")]
    default_control: Option<Value>,
    #[schema(read_by = "button slider slider_box", getter = "string")]
    hover_control: Option<Value>,
    #[schema(read_by = "button", getter = "string")]
    pressed_control: Option<Value>,
    #[schema(read_by = "button slider_box", getter = "string")]
    locked_control: Option<Value>,
    #[schema(read_by = "button selection_wheel", getter = "bool")]
    consume_event: Option<Value>,
    #[schema(read_by = "toggle", getter = "bool")]
    radio_toggle_group: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    toggle_name: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    descriptive_text: Option<Value>,
    #[schema(read_by = "toggle", getter = "bool")]
    toggle_default_state: Option<Value>,
    #[schema(read_by = "toggle", getter = "number")]
    toggle_group_forced_index: Option<Value>,
    #[schema(read_by = "toggle", getter = "number")]
    toggle_group_default_selected: Option<Value>,
    #[schema(read_by = "toggle", getter = "bool")]
    toggle_on_hover: Option<Value>,
    #[schema(read_by = "toggle", getter = "bool")]
    enable_directional_toggling: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    toggle_on_button: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    toggle_off_button: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    toggle_grid_collection_name: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    tts_toggle_on: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    tts_toggle_off: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    checked_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    unchecked_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    checked_hover_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    unchecked_hover_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    checked_locked_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    unchecked_locked_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    checked_locked_hover_control: Option<Value>,
    #[schema(read_by = "toggle", getter = "string")]
    unchecked_locked_hover_control: Option<Value>,
    #[schema(read_by = "input", getter = "array")]
    button_mappings: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    modal: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    inline_modal: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    gamepad_deflection_mode: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    always_listen_to_input: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    always_handle_pointer: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    always_handle_controller_direction: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    hover_enabled: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    consume_hover_events: Option<Value>,
    #[schema(read_by = "input", getter = "bool")]
    prevent_touch_input: Option<Value>,
    #[schema(read_by = "focus", getter = "number")]
    default_focus_precedence: Option<Value>,
    #[schema(read_by = "focus", getter = "bool")]
    focus_enabled: Option<Value>,
    #[schema(read_by = "focus", getter = "bool")]
    focus_magnet_enabled: Option<Value>,
    #[schema(read_by = "focus", getter = "string")]
    focus_identifier: Option<Value>,
    #[schema(read_by = "focus", getter = "bool")]
    reset_on_focus_lost: Option<Value>,
    #[schema(read_by = "focus", getter = "string")]
    focus_change_up: Option<Value>,
    #[schema(read_by = "focus", getter = "string")]
    focus_change_down: Option<Value>,
    #[schema(read_by = "focus", getter = "string")]
    focus_change_left: Option<Value>,
    #[schema(read_by = "focus", getter = "string")]
    focus_change_right: Option<Value>,
    #[schema(read_by = "focus", getter = "any")]
    focus_mapping: Option<Value>,
    #[schema(read_by = "sound", getter = "string")]
    sound_name: Option<Value>,
    #[schema(read_by = "sound", getter = "number")]
    sound_volume: Option<Value>,
    #[schema(read_by = "sound", getter = "number")]
    sound_pitch: Option<Value>,
    #[schema(read_by = "sound", getter = "array")]
    sounds: Option<Value>,
    #[schema(read_by = "grid", getter = "array")]
    grid_dimensions: Option<Value>,
    #[schema(read_by = "grid", getter = "number")]
    maximum_grid_items: Option<Value>,
    #[schema(read_by = "grid", getter = "string")]
    grid_dimension_binding: Option<Value>,
    #[schema(read_by = "grid collection", getter = "string")]
    collection_name: Option<Value>,
    #[schema(read_by = "grid", getter = "orientation")]
    grid_rescaling_type: Option<Value>,
    #[schema(read_by = "grid", getter = "orientation")]
    grid_fill_direction: Option<Value>,
    #[schema(read_by = "grid", getter = "string")]
    grid_item_template: Option<Value>,
    #[schema(read_by = "stack_panel", getter = "orientation")]
    orientation: Option<Value>,
    #[schema(read_by = "stack_panel", getter = "bool")]
    use_child_anchors: Option<Value>,
    #[schema(read_by = "stack_panel", getter = "bool")]
    use_priority: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    screen_not_flushable: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    always_accepts_input: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    render_game_behind: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    absorbs_input: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    is_showing_menu: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    is_modal: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    should_steal_mouse: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    low_frequency_rendering: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    screen_draws_last: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    force_render_below: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    send_telemetry: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    close_on_player_hurt: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    use_custom_pocket_toast: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    cache_screen: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    gamepad_cursor: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    gamepad_cursor_deflection_mode: Option<Value>,
    #[schema(read_by = "screen", getter = "number")]
    vertical_scroll_delta: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    load_screen_immediately: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    render_only_when_topmost: Option<Value>,
    #[schema(read_by = "screen", getter = "bool")]
    should_be_skipped_during_automation: Option<Value>,
    #[schema(read_by = "custom", getter = "string")]
    renderer: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    text_color: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    background_color: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    primary_color: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    secondary_color: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    full_storage_color: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    foreground_color: Option<Value>,
    #[schema(read_by = "custom", getter = "gradient_direction")]
    gradient_direction: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    color1: Option<Value>,
    #[schema(read_by = "custom", getter = "array_or_string")]
    color2: Option<Value>,
    #[schema(read_by = "custom", getter = "bool")]
    use_selected_skin: Option<Value>,
    #[schema(read_by = "custom", getter = "bool")]
    use_uuid: Option<Value>,
    #[schema(read_by = "custom", getter = "bool")]
    use_player_paperdoll: Option<Value>,
    #[schema(read_by = "custom", getter = "bool")]
    use_skin_gui_scale: Option<Value>,
    #[schema(read_by = "custom", getter = "string")]
    coco_presentation: Option<Value>,
    #[schema(read_by = "custom", getter = "bool")]
    use_live_player: Option<Value>,
    #[schema(read_by = "custom", getter = "number")]
    camera_tilt_degrees: Option<Value>,
    #[schema(read_by = "custom", getter = "rotation")]
    rotation: Option<Value>,
    #[schema(read_by = "custom", getter = "number")]
    starting_rotation: Option<Value>,
    #[schema(read_by = "custom", getter = "number")]
    rotation_x: Option<Value>,
    #[schema(read_by = "custom", getter = "number")]
    rotation_y: Option<Value>,
    #[schema(read_by = "custom", getter = "number")]
    hover_text_max_width: Option<Value>,
    #[schema(read_by = "custom", getter = "bool")]
    replaced_while_inactive: Option<Value>,
    #[schema(read_by = "custom", getter = "string")]
    end_event: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scrollbar_track_button: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scrollbar_touch_button: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "number")]
    scroll_speed: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "bool")]
    gesture_control_enabled: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "bool")]
    always_handle_scrolling: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "bool")]
    touch_mode: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "bool")]
    allow_scroll_even_when_content_fits: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "bool")]
    scrollbar_always_visible: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scrollbar_box: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scrollbar_track: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scroll_view_port: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scroll_content: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    scroll_box_and_track_panel: Option<Value>,
    #[schema(read_by = "scroll_view", getter = "any")]
    jump_to_bottom_on_update: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_track_button: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_small_decrease_button: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_small_increase_button: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_selected_button: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_deselected_button: Option<Value>,
    #[schema(read_by = "slider", getter = "number")]
    slider_steps: Option<Value>,
    #[schema(read_by = "slider", getter = "orientation")]
    slider_direction: Option<Value>,
    #[schema(read_by = "slider", getter = "bool")]
    slider_inverted: Option<Value>,
    #[schema(read_by = "slider", getter = "number")]
    slider_speed: Option<Value>,
    #[schema(read_by = "slider", getter = "number")]
    slider_timeout: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_collection_name: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_name: Option<Value>,
    #[schema(read_by = "slider", getter = "bool")]
    slider_select_on_hover: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    slider_box_control: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    tts_value_changed: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    background_control: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    background_hover_control: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    progress_control: Option<Value>,
    #[schema(read_by = "slider", getter = "any")]
    progress_hover_control: Option<Value>,
    #[schema(read_by = "slider_box", getter = "any")]
    indent_control: Option<Value>,
    #[schema(read_by = "text_edit", getter = "any")]
    text_box_name: Option<Value>,
    #[schema(read_by = "text_edit", getter = "any")]
    text_edit_box_grid_collection_name: Option<Value>,
    #[schema(read_by = "text_edit", getter = "bool")]
    constrain_to_rect: Option<Value>,
    #[schema(read_by = "text_edit", getter = "bool")]
    enabled_newline: Option<Value>,
    #[schema(read_by = "text_edit", getter = "any")]
    text_type: Option<Value>,
    #[schema(read_by = "text_edit", getter = "number")]
    max_length: Option<Value>,
    #[schema(read_by = "text_edit", getter = "any")]
    virtual_keyboard_buffer_control: Option<Value>,
    #[schema(read_by = "text_edit", getter = "any")]
    text_control: Option<Value>,
    #[schema(read_by = "text_edit", getter = "any")]
    place_holder_control: Option<Value>,
    #[schema(read_by = "text_edit", getter = "bool")]
    can_be_deselected: Option<Value>,
    #[schema(read_by = "text_edit", getter = "bool")]
    always_listening: Option<Value>,
    #[schema(read_by = "text_edit", getter = "array_or_string")]
    place_holder_text_hover_color: Option<Value>,
    #[schema(read_by = "dropdown", getter = "any")]
    dropdown_name: Option<Value>,
    #[schema(read_by = "dropdown", getter = "any")]
    dropdown_content_control: Option<Value>,
    #[schema(read_by = "dropdown", getter = "any")]
    dropdown_area: Option<Value>,
    #[schema(read_by = "gesture", getter = "any")]
    gesture_tracking_button: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_name: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_control_header: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_override_control_value: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_inherit_siblings: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "bool")]
    tts_message_interruptible: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_message_interruptible_id: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_index_order: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "number")]
    tts_index_priority: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_ignore_subsections: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_ignore_count: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_skip_message: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_skip_children: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "any")]
    tts_play_on_unchanged_focus_control: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "number")]
    tts_control_type_order_priority: Option<Value>,
    #[schema(read_by = "text_to_speech", getter = "number")]
    tts_value_order_priority: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "number")]
    slice_count: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "number")]
    inner_radius: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "number")]
    outer_radius: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "any")]
    state_controls: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "any")]
    analog_button_name: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "any")]
    hover_button_name: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "any")]
    select_button_name: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "any")]
    iterate_left_button_name: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "any")]
    iterate_right_button_name: Option<Value>,
    #[schema(read_by = "selection_wheel", getter = "number")]
    initial_button_slice: Option<Value>,
    // With the PageIndicatorManager both cyclers also get.
    #[schema(read_by = "image_cycling", getter = "any")]
    images: Option<Value>,
    #[schema(read_by = "image_cycling text_cycling", getter = "any")]
    next_sub_page_button_name: Option<Value>,
    #[schema(read_by = "image_cycling text_cycling", getter = "any")]
    prev_sub_page_button_name: Option<Value>,
    #[schema(read_by = "image_cycling text_cycling", getter = "any")]
    target_cycler_to_compare: Option<Value>,
    #[schema(read_by = "text_cycling", getter = "array")]
    text_labels: Option<Value>,
    #[schema(read_by = "page_indicator_grid", getter = "any")]
    cycler_manager_size_control_target: Option<Value>,
    #[schema(read_by = "page_indicator_grid", getter = "any")]
    grid_item_when_current: Option<Value>,
    #[schema(read_by = "page_indicator_grid", getter = "any")]
    grid_item_when_not_current: Option<Value>,
    #[schema(read_by = "tooltip_trigger", getter = "any")]
    tooltip_name: Option<Value>,
    #[schema(read_by = "tooltip_trigger", getter = "any")]
    tooltip_tts_value: Option<Value>,
    #[schema(read_by = "tooltip_trigger", getter = "any")]
    tooltip_top_content_control: Option<Value>,
    #[schema(read_by = "tooltip_trigger", getter = "any")]
    tooltip_bottom_content_control: Option<Value>,
    #[schema(read_by = "tooltip_trigger", getter = "any")]
    tooltip_area: Option<Value>,
    /// The members no component reads: variables, their defaults, the merge's `texture:<n>`.
    extra: UnknownMembers,
}
