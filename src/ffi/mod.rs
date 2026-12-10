#![cfg_attr(not(feature = "raw-ffi"), allow(dead_code))]
#![allow(missing_docs)]

use core::ffi::{c_char, c_void};

#[cfg(target_os = "macos")]
pub use apple_cf::raw::CVDisplayLinkOutputCallback;
pub use apple_cf::raw::{CVSMPTETime, CVTime, CVTimeStamp};

#[allow(clippy::upper_case_acronyms)]
pub type TransactionCompletionCallback = Option<unsafe extern "C" fn(context: *mut c_void)>;

pub type ContextReleaseCallback = Option<unsafe extern "C" fn(context: *mut c_void)>;
#[cfg(not(all(target_os = "ios", target_abi = "sim")))]
pub type DrawablePresentedCallback =
    Option<unsafe extern "C" fn(context: *mut c_void, presented_time: f64)>;

#[allow(clippy::upper_case_acronyms)]
pub type AnimationDidStartCallback =
    Option<unsafe extern "C" fn(context: *mut c_void, animation_handle: *mut c_void)>;

#[allow(clippy::upper_case_acronyms)]
pub type AnimationDidStopCallback = Option<
    unsafe extern "C" fn(context: *mut c_void, animation_handle: *mut c_void, finished: bool),
>;

#[allow(clippy::upper_case_acronyms)]
pub type LayerDisplayCallback =
    Option<unsafe extern "C" fn(context: *mut c_void, layer_handle: *mut c_void)>;

#[allow(clippy::upper_case_acronyms)]
pub type LayerLayoutCallback =
    Option<unsafe extern "C" fn(context: *mut c_void, layer_handle: *mut c_void)>;

#[allow(clippy::upper_case_acronyms)]
pub type LayerActionCallback = Option<
    unsafe extern "C" fn(
        context: *mut c_void,
        layer_handle: *mut c_void,
        key: *const c_char,
    ) -> *mut c_void,
>;

#[allow(clippy::upper_case_acronyms)]
pub type MetalDisplayLinkUpdateCallback =
    Option<unsafe extern "C" fn(context: *mut c_void, update_handle: *mut c_void)>;

unsafe extern "C" {
    pub fn ca_retain(handle: *mut c_void) -> *mut c_void;
    pub fn ca_release(handle: *mut c_void);
    pub fn CACurrentMediaTime() -> f64;

    /// Cross-language ABI check implemented in the Swift bridge.
    ///
    /// Returns `true` only if the Swift `MemoryLayout` (size, stride and
    /// alignment) of `CATransform3D` and `CAFrameRateRange` matches the values
    /// pinned on the Rust side for [`crate::transform::Transform3D`] and
    /// [`crate::ca_frame_rate_range::FrameRateRange`]. Verified by
    /// `tests/ffi_layout_tests.rs`.
    pub fn ca_verify_ffi_layout() -> bool;

    pub fn ca_color_new_rgba(red: f64, green: f64, blue: f64, alpha: f64) -> *mut c_void;
    pub fn ca_color_get_components(handle: *mut c_void, out_components: *mut c_void) -> bool;

    pub fn ca_path_new_mutable() -> *mut c_void;
    pub fn ca_path_move_to(handle: *mut c_void, x: f64, y: f64);
    pub fn ca_path_add_line_to(handle: *mut c_void, x: f64, y: f64);
    pub fn ca_path_add_rect(handle: *mut c_void, x: f64, y: f64, width: f64, height: f64);
    pub fn ca_path_add_ellipse(handle: *mut c_void, x: f64, y: f64, width: f64, height: f64);
    pub fn ca_path_close_subpath(handle: *mut c_void);
    pub fn ca_path_get_bounding_box(handle: *mut c_void, out_rect: *mut c_void) -> bool;

    pub fn ca_layer_new() -> *mut c_void;
    pub fn ca_layer_get_frame(handle: *mut c_void, out_rect: *mut c_void) -> bool;
    pub fn ca_layer_set_frame(
        handle: *mut c_void,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        out_error: *mut *mut c_char,
    ) -> bool;
    pub fn ca_layer_get_bounds(handle: *mut c_void, out_rect: *mut c_void) -> bool;
    pub fn ca_layer_set_bounds(
        handle: *mut c_void,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        out_error: *mut *mut c_char,
    ) -> bool;
    pub fn ca_layer_get_position(handle: *mut c_void, out_point: *mut c_void) -> bool;
    pub fn ca_layer_set_position(
        handle: *mut c_void,
        x: f64,
        y: f64,
        out_error: *mut *mut c_char,
    ) -> bool;
    pub fn ca_layer_get_anchor_point(handle: *mut c_void, out_point: *mut c_void) -> bool;
    pub fn ca_layer_set_anchor_point(handle: *mut c_void, x: f64, y: f64);
    pub fn ca_layer_get_transform(handle: *mut c_void, out_transform: *mut c_void) -> bool;
    pub fn ca_layer_set_transform(handle: *mut c_void, transform: *const c_void);
    pub fn ca_layer_sublayer_count(handle: *mut c_void) -> usize;
    pub fn ca_layer_sublayer_at(handle: *mut c_void, index: usize) -> *mut c_void;
    pub fn ca_layer_add_sublayer(handle: *mut c_void, child: *mut c_void) -> bool;
    pub fn ca_layer_remove_from_superlayer(handle: *mut c_void);
    pub fn ca_layer_set_contents(handle: *mut c_void, image_handle: *mut c_void);
    pub fn ca_layer_get_contents(handle: *mut c_void) -> *mut c_void;
    pub fn ca_layer_get_contents_scale(handle: *mut c_void) -> f64;
    pub fn ca_layer_set_contents_scale(handle: *mut c_void, scale: f64);
    pub fn ca_layer_is_opaque(handle: *mut c_void) -> bool;
    pub fn ca_layer_set_opaque(handle: *mut c_void, opaque: bool);
    pub fn ca_layer_set_background_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_layer_get_background_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_layer_set_border_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_layer_get_border_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_layer_get_border_width(handle: *mut c_void) -> f64;
    pub fn ca_layer_set_border_width(handle: *mut c_void, value: f64);
    pub fn ca_layer_get_corner_radius(handle: *mut c_void) -> f64;
    pub fn ca_layer_set_corner_radius(handle: *mut c_void, value: f64);
    pub fn ca_layer_get_opacity(handle: *mut c_void) -> f32;
    pub fn ca_layer_set_opacity(handle: *mut c_void, value: f32);
    pub fn ca_layer_is_hidden(handle: *mut c_void) -> bool;
    pub fn ca_layer_set_hidden(handle: *mut c_void, hidden: bool);
    pub fn ca_layer_set_mask(handle: *mut c_void, mask_handle: *mut c_void) -> bool;
    pub fn ca_layer_get_mask(handle: *mut c_void) -> *mut c_void;
    pub fn ca_layer_get_masks_to_bounds(handle: *mut c_void) -> bool;
    pub fn ca_layer_set_masks_to_bounds(handle: *mut c_void, value: bool);
    pub fn ca_layer_get_shadow_offset(handle: *mut c_void, out_size: *mut c_void) -> bool;
    pub fn ca_layer_set_shadow_offset(handle: *mut c_void, width: f64, height: f64);
    pub fn ca_layer_get_shadow_radius(handle: *mut c_void) -> f64;
    pub fn ca_layer_set_shadow_radius(handle: *mut c_void, value: f64);
    pub fn ca_layer_get_shadow_opacity(handle: *mut c_void) -> f32;
    pub fn ca_layer_set_shadow_opacity(handle: *mut c_void, value: f32);
    pub fn ca_layer_set_shadow_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_layer_get_shadow_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_layer_get_contents_gravity(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_contents_gravity(handle: *mut c_void, gravity: i32);
    pub fn ca_layer_add_animation(
        handle: *mut c_void,
        animation_handle: *mut c_void,
        key: *const c_char,
    );
    pub fn ca_layer_remove_animation(handle: *mut c_void, key: *const c_char);

    pub fn ca_shape_layer_new() -> *mut c_void;
    pub fn ca_shape_layer_set_path(handle: *mut c_void, path_handle: *mut c_void);
    pub fn ca_shape_layer_get_path(handle: *mut c_void) -> *mut c_void;
    pub fn ca_shape_layer_set_fill_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_shape_layer_get_fill_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_shape_layer_set_stroke_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_shape_layer_get_stroke_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_shape_layer_get_line_width(handle: *mut c_void) -> f64;
    pub fn ca_shape_layer_set_line_width(handle: *mut c_void, value: f64);
    pub fn ca_shape_layer_get_line_cap(handle: *mut c_void) -> i32;
    pub fn ca_shape_layer_set_line_cap(handle: *mut c_void, value: i32);
    pub fn ca_shape_layer_get_line_join(handle: *mut c_void) -> i32;
    pub fn ca_shape_layer_set_line_join(handle: *mut c_void, value: i32);
    pub fn ca_shape_layer_set_line_dash_pattern(
        handle: *mut c_void,
        pattern: *const f64,
        length: usize,
    );
    pub fn ca_shape_layer_line_dash_pattern_count(handle: *mut c_void) -> usize;
    pub fn ca_shape_layer_line_dash_pattern_at(handle: *mut c_void, index: usize) -> f64;
    pub fn ca_shape_layer_get_miter_limit(handle: *mut c_void) -> f64;
    pub fn ca_shape_layer_set_miter_limit(handle: *mut c_void, value: f64);

    pub fn ca_text_layer_new() -> *mut c_void;
    pub fn ca_text_layer_set_string(handle: *mut c_void, value: *const c_char);
    pub fn ca_text_layer_get_string(handle: *mut c_void) -> *mut c_char;
    pub fn ca_text_layer_set_font_name(handle: *mut c_void, value: *const c_char);
    pub fn ca_text_layer_get_font_name(handle: *mut c_void) -> *mut c_char;
    pub fn ca_text_layer_get_font_size(handle: *mut c_void) -> f64;
    pub fn ca_text_layer_set_font_size(handle: *mut c_void, value: f64);
    pub fn ca_text_layer_set_foreground_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_text_layer_get_foreground_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_text_layer_get_alignment_mode(handle: *mut c_void) -> i32;
    pub fn ca_text_layer_set_alignment_mode(handle: *mut c_void, value: i32);
    pub fn ca_text_layer_get_truncation_mode(handle: *mut c_void) -> i32;
    pub fn ca_text_layer_set_truncation_mode(handle: *mut c_void, value: i32);

    pub fn ca_gradient_layer_new() -> *mut c_void;
    pub fn ca_gradient_layer_set_colors(
        handle: *mut c_void,
        colors: *const *mut c_void,
        count: usize,
    );
    pub fn ca_gradient_layer_color_count(handle: *mut c_void) -> usize;
    pub fn ca_gradient_layer_color_at(handle: *mut c_void, index: usize) -> *mut c_void;
    pub fn ca_gradient_layer_set_locations(handle: *mut c_void, values: *const f64, count: usize);
    pub fn ca_gradient_layer_location_count(handle: *mut c_void) -> usize;
    pub fn ca_gradient_layer_location_at(handle: *mut c_void, index: usize) -> f64;
    pub fn ca_gradient_layer_get_start_point(handle: *mut c_void, out_point: *mut c_void) -> bool;
    pub fn ca_gradient_layer_set_start_point(handle: *mut c_void, x: f64, y: f64);
    pub fn ca_gradient_layer_get_end_point(handle: *mut c_void, out_point: *mut c_void) -> bool;
    pub fn ca_gradient_layer_set_end_point(handle: *mut c_void, x: f64, y: f64);
    pub fn ca_gradient_layer_get_type(handle: *mut c_void) -> i32;
    pub fn ca_gradient_layer_set_type(handle: *mut c_void, value: i32);

    pub fn ca_emitter_layer_new() -> *mut c_void;
    pub fn ca_emitter_layer_set_emitter_cells(
        handle: *mut c_void,
        cells: *const *mut c_void,
        count: usize,
    );
    pub fn ca_emitter_layer_emitter_cell_count(handle: *mut c_void) -> usize;
    pub fn ca_emitter_layer_emitter_cell_at(handle: *mut c_void, index: usize) -> *mut c_void;
    pub fn ca_emitter_layer_get_birth_rate(handle: *mut c_void) -> f32;
    pub fn ca_emitter_layer_set_birth_rate(handle: *mut c_void, value: f32);
    pub fn ca_emitter_layer_get_lifetime(handle: *mut c_void) -> f32;
    pub fn ca_emitter_layer_set_lifetime(handle: *mut c_void, value: f32);
    pub fn ca_emitter_layer_get_emitter_position(
        handle: *mut c_void,
        out_point: *mut c_void,
    ) -> bool;
    pub fn ca_emitter_layer_set_emitter_position(handle: *mut c_void, x: f64, y: f64);
    pub fn ca_emitter_layer_get_emitter_size(handle: *mut c_void, out_size: *mut c_void) -> bool;
    pub fn ca_emitter_layer_set_emitter_size(handle: *mut c_void, width: f64, height: f64);
    pub fn ca_emitter_layer_get_emitter_shape(handle: *mut c_void) -> i32;
    pub fn ca_emitter_layer_set_emitter_shape(handle: *mut c_void, value: i32);
    pub fn ca_emitter_layer_get_emitter_mode(handle: *mut c_void) -> i32;
    pub fn ca_emitter_layer_set_emitter_mode(handle: *mut c_void, value: i32);
    pub fn ca_emitter_layer_get_render_mode(handle: *mut c_void) -> i32;
    pub fn ca_emitter_layer_set_render_mode(handle: *mut c_void, value: i32);
    pub fn ca_emitter_layer_get_velocity(handle: *mut c_void) -> f32;
    pub fn ca_emitter_layer_set_velocity(handle: *mut c_void, value: f32);
    pub fn ca_emitter_layer_get_scale(handle: *mut c_void) -> f32;
    pub fn ca_emitter_layer_set_scale(handle: *mut c_void, value: f32);

    pub fn ca_emitter_cell_new() -> *mut c_void;
    pub fn ca_emitter_cell_set_name(handle: *mut c_void, value: *const c_char);
    pub fn ca_emitter_cell_get_name(handle: *mut c_void) -> *mut c_char;
    pub fn ca_emitter_cell_get_enabled(handle: *mut c_void) -> bool;
    pub fn ca_emitter_cell_set_enabled(handle: *mut c_void, value: bool);
    pub fn ca_emitter_cell_get_birth_rate(handle: *mut c_void) -> f32;
    pub fn ca_emitter_cell_set_birth_rate(handle: *mut c_void, value: f32);
    pub fn ca_emitter_cell_get_lifetime(handle: *mut c_void) -> f32;
    pub fn ca_emitter_cell_set_lifetime(handle: *mut c_void, value: f32);
    pub fn ca_emitter_cell_get_velocity(handle: *mut c_void) -> f64;
    pub fn ca_emitter_cell_set_velocity(handle: *mut c_void, value: f64);
    pub fn ca_emitter_cell_get_scale(handle: *mut c_void) -> f64;
    pub fn ca_emitter_cell_set_scale(handle: *mut c_void, value: f64);
    pub fn ca_emitter_cell_get_emission_range(handle: *mut c_void) -> f64;
    pub fn ca_emitter_cell_set_emission_range(handle: *mut c_void, value: f64);
    pub fn ca_emitter_cell_get_emission_longitude(handle: *mut c_void) -> f64;
    pub fn ca_emitter_cell_set_emission_longitude(handle: *mut c_void, value: f64);
    pub fn ca_emitter_cell_set_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_emitter_cell_get_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_emitter_cell_set_contents(handle: *mut c_void, image_handle: *mut c_void);
    pub fn ca_emitter_cell_get_contents(handle: *mut c_void) -> *mut c_void;
    pub fn ca_emitter_cell_get_alpha_speed(handle: *mut c_void) -> f32;
    pub fn ca_emitter_cell_set_alpha_speed(handle: *mut c_void, value: f32);

    pub fn ca_metal_layer_new() -> *mut c_void;
    pub fn ca_metal_layer_set_device(handle: *mut c_void, device_handle: *mut c_void);
    pub fn ca_metal_layer_get_pixel_format(handle: *mut c_void) -> usize;
    pub fn ca_metal_layer_set_pixel_format(
        handle: *mut c_void,
        pixel_format: usize,
        out_error: *mut *mut c_char,
    ) -> bool;
    pub fn ca_metal_layer_get_drawable_size(handle: *mut c_void, out_size: *mut c_void) -> bool;
    pub fn ca_metal_layer_set_drawable_size(handle: *mut c_void, width: f64, height: f64);
    pub fn ca_metal_layer_next_drawable(handle: *mut c_void) -> *mut c_void;
    pub fn ca_metal_drawable_get_texture(handle: *mut c_void) -> *mut c_void;
    pub fn ca_metal_drawable_present(handle: *mut c_void);
    pub fn ca_metal_drawable_present_in_command_buffer(
        handle: *mut c_void,
        command_buffer: *mut c_void,
        has_time: bool,
        time: f64,
    );
    pub fn ca_metal_drawable_presented_time(handle: *mut c_void) -> f64;
    #[cfg(not(all(target_os = "ios", target_abi = "sim")))]
    pub fn ca_metal_drawable_add_presented_handler(
        handle: *mut c_void,
        callback: DrawablePresentedCallback,
        context: *mut c_void,
        release: ContextReleaseCallback,
    );

    pub fn ca_animation_new() -> *mut c_void;
    pub fn ca_animation_get_duration(handle: *mut c_void) -> f64;
    pub fn ca_animation_set_duration(handle: *mut c_void, value: f64);
    pub fn ca_animation_get_repeat_count(handle: *mut c_void) -> f32;
    pub fn ca_animation_set_repeat_count(handle: *mut c_void, value: f32);
    pub fn ca_animation_get_autoreverses(handle: *mut c_void) -> bool;
    pub fn ca_animation_set_autoreverses(handle: *mut c_void, value: bool);
    pub fn ca_animation_get_removed_on_completion(handle: *mut c_void) -> bool;
    pub fn ca_animation_set_removed_on_completion(handle: *mut c_void, value: bool);

    pub fn ca_property_animation_new(key_path: *const c_char) -> *mut c_void;
    pub fn ca_basic_animation_new(key_path: *const c_char) -> *mut c_void;
    pub fn ca_property_animation_get_key_path(handle: *mut c_void) -> *mut c_char;
    pub fn ca_property_animation_set_key_path(handle: *mut c_void, value: *const c_char);
    pub fn ca_property_animation_get_value_function(handle: *mut c_void) -> *mut c_void;
    pub fn ca_property_animation_set_value_function(handle: *mut c_void, value_handle: *mut c_void);
    pub fn ca_basic_animation_set_from_number(handle: *mut c_void, value: f64);
    pub fn ca_basic_animation_set_to_number(handle: *mut c_void, value: f64);
    pub fn ca_basic_animation_set_by_number(handle: *mut c_void, value: f64);

    pub fn ca_keyframe_animation_new(key_path: *const c_char) -> *mut c_void;
    pub fn ca_keyframe_animation_set_values(handle: *mut c_void, values: *const f64, count: usize);
    pub fn ca_keyframe_animation_value_count(handle: *mut c_void) -> usize;
    pub fn ca_keyframe_animation_value_at(handle: *mut c_void, index: usize) -> f64;
    pub fn ca_keyframe_animation_set_path(handle: *mut c_void, path_handle: *mut c_void);
    pub fn ca_keyframe_animation_get_path(handle: *mut c_void) -> *mut c_void;
    pub fn ca_keyframe_animation_set_key_times(
        handle: *mut c_void,
        values: *const f64,
        count: usize,
    );
    pub fn ca_keyframe_animation_key_time_count(handle: *mut c_void) -> usize;
    pub fn ca_keyframe_animation_key_time_at(handle: *mut c_void, index: usize) -> f64;
    pub fn ca_keyframe_animation_get_calculation_mode(handle: *mut c_void) -> i32;
    pub fn ca_keyframe_animation_set_calculation_mode(handle: *mut c_void, value: i32);
    pub fn ca_keyframe_animation_get_rotation_mode(handle: *mut c_void) -> i32;
    pub fn ca_keyframe_animation_set_rotation_mode(handle: *mut c_void, value: i32);

    pub fn ca_spring_animation_new(key_path: *const c_char) -> *mut c_void;
    pub fn ca_spring_animation_get_mass(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_set_mass(handle: *mut c_void, value: f64);
    pub fn ca_spring_animation_get_stiffness(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_set_stiffness(handle: *mut c_void, value: f64);
    pub fn ca_spring_animation_get_damping(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_set_damping(handle: *mut c_void, value: f64);
    pub fn ca_spring_animation_get_initial_velocity(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_set_initial_velocity(handle: *mut c_void, value: f64);
    pub fn ca_spring_animation_get_settling_duration(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_new_perceptual(
        key_path: *const c_char,
        perceptual_duration: f64,
        bounce: f64,
    ) -> *mut c_void;
    pub fn ca_spring_animation_supports_perceptual_parameters() -> bool;
    pub fn ca_spring_animation_get_perceptual_duration(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_get_bounce(handle: *mut c_void) -> f64;
    pub fn ca_spring_animation_get_allows_overdamping(handle: *mut c_void) -> bool;
    pub fn ca_spring_animation_set_allows_overdamping(handle: *mut c_void, value: bool) -> bool;

    pub fn ca_animation_group_new() -> *mut c_void;
    pub fn ca_animation_group_set_animations(
        handle: *mut c_void,
        animations: *const *mut c_void,
        count: usize,
    );
    pub fn ca_animation_group_animation_count(handle: *mut c_void) -> usize;
    pub fn ca_animation_group_animation_at(handle: *mut c_void, index: usize) -> *mut c_void;

    pub fn ca_transition_new() -> *mut c_void;
    pub fn ca_transition_get_type(handle: *mut c_void) -> i32;
    pub fn ca_transition_set_type(handle: *mut c_void, value: i32);
    pub fn ca_transition_get_subtype(handle: *mut c_void) -> i32;
    pub fn ca_transition_set_subtype(handle: *mut c_void, value: i32);
    pub fn ca_transition_get_start_progress(handle: *mut c_void) -> f32;
    pub fn ca_transition_set_start_progress(handle: *mut c_void, value: f32);
    pub fn ca_transition_get_end_progress(handle: *mut c_void) -> f32;
    pub fn ca_transition_set_end_progress(handle: *mut c_void, value: f32);

    pub fn ca_renderer_new(texture_handle: *mut c_void, queue_handle: *mut c_void) -> *mut c_void;
    pub fn ca_renderer_new_with_options(
        texture_handle: *mut c_void,
        queue_handle: *mut c_void,
        color_space_handle: *mut c_void,
    ) -> *mut c_void;
    pub fn ca_renderer_set_layer(handle: *mut c_void, layer_handle: *mut c_void);
    pub fn ca_renderer_get_bounds(handle: *mut c_void, out_rect: *mut c_void) -> bool;
    pub fn ca_renderer_set_bounds(handle: *mut c_void, x: f64, y: f64, width: f64, height: f64);
    pub fn ca_renderer_begin_frame(handle: *mut c_void, time: f64, timestamp: *mut c_void);
    pub fn ca_renderer_add_update_rect(
        handle: *mut c_void,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    );
    pub fn ca_renderer_update_bounds(handle: *mut c_void, out_rect: *mut c_void) -> bool;
    pub fn ca_renderer_render(handle: *mut c_void);
    pub fn ca_renderer_end_frame(handle: *mut c_void);
    pub fn ca_renderer_next_frame_time(handle: *mut c_void) -> f64;
    pub fn ca_renderer_set_destination(handle: *mut c_void, texture_handle: *mut c_void);
    pub fn ca_renderer_render_at_time(handle: *mut c_void, time: f64);
    pub fn ca_texture_read_status(texture_handle: *mut c_void) -> i32;
    pub fn ca_texture_copy_bytes(
        texture_handle: *mut c_void,
        out_bytes: *mut c_void,
        out_length: usize,
        bytes_per_row: usize,
        bytes_per_pixel: usize,
    ) -> i32;

    pub fn ca_transaction_begin();
    pub fn ca_transaction_commit();
    pub fn ca_transaction_flush();
    pub fn ca_transaction_get_animation_duration() -> f64;
    pub fn ca_transaction_set_animation_duration(value: f64);
    pub fn ca_transaction_get_disable_actions() -> bool;
    pub fn ca_transaction_set_disable_actions(value: bool);
    pub fn ca_transaction_set_completion_block(
        callback: TransactionCompletionCallback,
        context: *mut c_void,
    );
    pub fn ca_transaction_set_completion_handler(
        callback: TransactionCompletionCallback,
        context: *mut c_void,
        release: ContextReleaseCallback,
    );
    pub fn ca_run_current_run_loop(seconds: f64);

    pub fn ca_layer_get_z_position(handle: *mut c_void) -> f64;
    pub fn ca_layer_set_z_position(handle: *mut c_void, value: f64);
    pub fn ca_layer_get_anchor_point_z(handle: *mut c_void) -> f64;
    pub fn ca_layer_set_anchor_point_z(handle: *mut c_void, value: f64);
    pub fn ca_layer_get_sublayer_transform(handle: *mut c_void, out_transform: *mut c_void)
        -> bool;
    pub fn ca_layer_set_sublayer_transform(handle: *mut c_void, transform: *const c_void);
    pub fn ca_layer_get_double_sided(handle: *mut c_void) -> bool;
    pub fn ca_layer_set_double_sided(handle: *mut c_void, value: bool);
    pub fn ca_layer_get_geometry_flipped(handle: *mut c_void) -> bool;
    pub fn ca_layer_set_geometry_flipped(handle: *mut c_void, value: bool);
    pub fn ca_layer_supports_tone_map_mode() -> bool;
    pub fn ca_layer_get_tone_map_mode(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_tone_map_mode(handle: *mut c_void, value: i32);
    pub fn ca_layer_supports_preferred_dynamic_range() -> bool;
    pub fn ca_layer_get_preferred_dynamic_range(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_preferred_dynamic_range(handle: *mut c_void, value: i32);
    pub fn ca_layer_get_contents_format(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_contents_format(handle: *mut c_void, value: i32);
    pub fn ca_layer_get_minification_filter(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_minification_filter(handle: *mut c_void, value: i32);
    pub fn ca_layer_get_magnification_filter(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_magnification_filter(handle: *mut c_void, value: i32);
    pub fn ca_layer_get_edge_antialiasing_mask(handle: *mut c_void) -> u32;
    pub fn ca_layer_set_edge_antialiasing_mask(handle: *mut c_void, value: u32);
    pub fn ca_layer_get_masked_corners(handle: *mut c_void) -> u64;
    pub fn ca_layer_set_masked_corners(handle: *mut c_void, value: u64);
    pub fn ca_layer_get_corner_curve(handle: *mut c_void) -> i32;
    pub fn ca_layer_set_corner_curve(handle: *mut c_void, value: i32);
    pub fn ca_layer_corner_curve_expansion_factor(value: i32) -> f64;
    #[cfg(target_os = "macos")]
    pub fn ca_layer_get_autoresizing_mask(handle: *mut c_void) -> u32;
    #[cfg(target_os = "macos")]
    pub fn ca_layer_set_autoresizing_mask(handle: *mut c_void, value: u32);
    pub fn ca_layer_get_name(handle: *mut c_void) -> *mut c_char;
    pub fn ca_layer_set_name(handle: *mut c_void, value: *const c_char);
    pub fn ca_layer_display(handle: *mut c_void);
    pub fn ca_layer_set_needs_display(handle: *mut c_void);
    pub fn ca_layer_get_needs_display_on_bounds_change(handle: *mut c_void) -> bool;
    pub fn ca_layer_set_needs_display_on_bounds_change(handle: *mut c_void, value: bool);
    pub fn ca_layer_display_if_needed(handle: *mut c_void);
    pub fn ca_layer_set_needs_layout(handle: *mut c_void);
    pub fn ca_layer_layout_if_needed(handle: *mut c_void);
    pub fn ca_layer_layout_sublayers(handle: *mut c_void);
    pub fn ca_layer_default_action_for_key(key: *const c_char) -> *mut c_void;
    pub fn ca_layer_default_action_handle_for_key(key: *const c_char) -> *mut c_void;
    pub fn ca_layer_action_for_key(handle: *mut c_void, key: *const c_char) -> *mut c_void;
    pub fn ca_layer_action_handle_for_key(handle: *mut c_void, key: *const c_char) -> *mut c_void;
    pub fn ca_layer_set_action_for_key(
        handle: *mut c_void,
        key: *const c_char,
        action_handle: *mut c_void,
    );
    pub fn ca_layer_delegate_new() -> *mut c_void;
    pub fn ca_layer_delegate_set_display_callback(
        handle: *mut c_void,
        callback: LayerDisplayCallback,
        context: *mut c_void,
    );
    pub fn ca_layer_delegate_set_layout_callback(
        handle: *mut c_void,
        callback: LayerLayoutCallback,
        context: *mut c_void,
    );
    pub fn ca_layer_delegate_set_action_callback(
        handle: *mut c_void,
        callback: LayerActionCallback,
        context: *mut c_void,
    );
    pub fn ca_action_null() -> *mut c_void;
    pub fn ca_action_run_for_key(
        handle: *mut c_void,
        event: *const c_char,
        object_handle: *mut c_void,
    );
    pub fn ca_layer_set_delegate(handle: *mut c_void, delegate_handle: *mut c_void);
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    pub fn ca_layer_get_layout_manager(handle: *mut c_void) -> *mut c_void;
    pub fn ca_layer_set_layout_manager(handle: *mut c_void, manager_handle: *mut c_void);
    pub fn ca_layer_constraint_count(handle: *mut c_void) -> usize;
    pub fn ca_layer_constraint_at(handle: *mut c_void, index: usize) -> *mut c_void;
    pub fn ca_layer_set_constraints(
        handle: *mut c_void,
        constraints: *const *mut c_void,
        count: usize,
    );
    pub fn ca_layer_add_constraint(handle: *mut c_void, constraint_handle: *mut c_void);
    pub fn ca_constraint_layout_manager_new() -> *mut c_void;
    pub fn ca_constraint_new(
        attribute: i32,
        source_name: *const c_char,
        source_attribute: i32,
        scale: f64,
        offset: f64,
    ) -> *mut c_void;
    pub fn ca_constraint_get_attribute(handle: *mut c_void) -> i32;
    pub fn ca_constraint_get_source_name(handle: *mut c_void) -> *mut c_char;
    pub fn ca_constraint_get_source_attribute(handle: *mut c_void) -> i32;
    pub fn ca_constraint_get_scale(handle: *mut c_void) -> f64;
    pub fn ca_constraint_get_offset(handle: *mut c_void) -> f64;
}

unsafe extern "C" {
    pub fn ca_animation_get_timing_function(handle: *mut c_void) -> *mut c_void;
    pub fn ca_animation_set_timing_function(handle: *mut c_void, value_handle: *mut c_void);
    pub fn ca_animation_get_timing_function_name(handle: *mut c_void) -> i32;
    pub fn ca_animation_set_timing_function_name(handle: *mut c_void, value: i32);
    pub fn ca_animation_get_begin_time(handle: *mut c_void) -> f64;
    pub fn ca_animation_set_begin_time(handle: *mut c_void, value: f64);
    pub fn ca_animation_get_speed(handle: *mut c_void) -> f32;
    pub fn ca_animation_set_speed(handle: *mut c_void, value: f32);
    pub fn ca_animation_get_time_offset(handle: *mut c_void) -> f64;
    pub fn ca_animation_set_time_offset(handle: *mut c_void, value: f64);
    pub fn ca_animation_get_repeat_duration(handle: *mut c_void) -> f64;
    pub fn ca_animation_set_repeat_duration(handle: *mut c_void, value: f64);
    pub fn ca_animation_get_fill_mode(handle: *mut c_void) -> i32;
    pub fn ca_animation_set_fill_mode(handle: *mut c_void, value: i32);
    pub fn ca_animation_delegate_new(
        did_start: AnimationDidStartCallback,
        did_stop: AnimationDidStopCallback,
        context: *mut c_void,
        release: ContextReleaseCallback,
    ) -> *mut c_void;
    pub fn ca_animation_set_delegate(handle: *mut c_void, delegate_handle: *mut c_void);
    pub fn ca_animation_supports_preferred_frame_rate_range() -> bool;
    pub fn ca_animation_get_preferred_frame_rate_range(handle: *mut c_void, out_range: *mut c_void);
    pub fn ca_animation_set_preferred_frame_rate_range(handle: *mut c_void, range: *const c_void);
    pub fn ca_animation_invoke_delegate_did_start(handle: *mut c_void);
    pub fn ca_animation_invoke_delegate_did_stop(handle: *mut c_void, finished: bool);

    pub fn ca_basic_animation_get_from_number(handle: *mut c_void, out_value: *mut c_void) -> bool;
    pub fn ca_basic_animation_get_to_number(handle: *mut c_void, out_value: *mut c_void) -> bool;
    pub fn ca_basic_animation_get_by_number(handle: *mut c_void, out_value: *mut c_void) -> bool;
    pub fn ca_property_animation_get_additive(handle: *mut c_void) -> bool;
    pub fn ca_property_animation_set_additive(handle: *mut c_void, value: bool);
    pub fn ca_property_animation_get_cumulative(handle: *mut c_void) -> bool;
    pub fn ca_property_animation_set_cumulative(handle: *mut c_void, value: bool);
    pub fn ca_value_function_new(value: i32) -> *mut c_void;
    pub fn ca_value_function_get_name(handle: *mut c_void) -> i32;
    pub fn ca_timing_function_new_named(value: i32) -> *mut c_void;
    pub fn ca_timing_function_new_control_points(
        c1x: f32,
        c1y: f32,
        c2x: f32,
        c2y: f32,
    ) -> *mut c_void;
    pub fn ca_timing_function_get_name(handle: *mut c_void) -> i32;
    pub fn ca_timing_function_get_control_point(
        handle: *mut c_void,
        index: usize,
        out_values: *mut c_void,
    ) -> bool;

    pub fn ca_keyframe_animation_set_timing_function_names(
        handle: *mut c_void,
        values: *const i32,
        count: usize,
    );
    pub fn ca_keyframe_animation_timing_function_name_count(handle: *mut c_void) -> usize;
    pub fn ca_keyframe_animation_timing_function_name_at(handle: *mut c_void, index: usize) -> i32;
    pub fn ca_keyframe_animation_set_tension_values(
        handle: *mut c_void,
        values: *const f64,
        count: usize,
    );
    pub fn ca_keyframe_animation_tension_value_count(handle: *mut c_void) -> usize;
    pub fn ca_keyframe_animation_tension_value_at(handle: *mut c_void, index: usize) -> f64;
    pub fn ca_keyframe_animation_set_continuity_values(
        handle: *mut c_void,
        values: *const f64,
        count: usize,
    );
    pub fn ca_keyframe_animation_continuity_value_count(handle: *mut c_void) -> usize;
    pub fn ca_keyframe_animation_continuity_value_at(handle: *mut c_void, index: usize) -> f64;
    pub fn ca_keyframe_animation_set_bias_values(
        handle: *mut c_void,
        values: *const f64,
        count: usize,
    );
    pub fn ca_keyframe_animation_bias_value_count(handle: *mut c_void) -> usize;
    pub fn ca_keyframe_animation_bias_value_at(handle: *mut c_void, index: usize) -> f64;

    pub fn ca_animation_group_append_animation(handle: *mut c_void, animation_handle: *mut c_void);
    pub fn ca_animation_group_clear_animations(handle: *mut c_void);
    pub fn ca_spring_animation_configure(
        handle: *mut c_void,
        mass: f64,
        stiffness: f64,
        damping: f64,
        initial_velocity: f64,
    );
    pub fn ca_transition_has_subtype(handle: *mut c_void) -> bool;
    pub fn ca_transition_copy_filter_name(handle: *mut c_void) -> *mut c_char;
    pub fn ca_transition_set_filter_name(handle: *mut c_void, name: *const c_char) -> bool;
    pub fn ca_transition_clear_subtype(handle: *mut c_void);

    pub fn ca_transaction_lock();
    pub fn ca_transaction_unlock();
    pub fn ca_transaction_get_animation_timing_function() -> *mut c_void;
    pub fn ca_transaction_set_animation_timing_function(value_handle: *mut c_void);
    pub fn ca_transaction_get_animation_timing_function_name() -> i32;
    pub fn ca_transaction_set_animation_timing_function_name(value: i32);

    pub fn ca_quartz_display_link_new_main_screen() -> *mut c_void;
    pub fn ca_quartz_display_link_new_main_screen_with_callback(
        callback: Option<unsafe extern "C" fn(*mut c_void, f64, f64)>,
        context: *mut c_void,
    ) -> *mut c_void;
    pub fn ca_quartz_display_link_set_preferred_frame_rate_range(
        handle: *mut c_void,
        minimum: f32,
        maximum: f32,
        preferred: f32,
    );
    pub fn ca_quartz_display_link_add_to_main_run_loop(handle: *mut c_void);
    pub fn ca_quartz_display_link_remove_from_main_run_loop(handle: *mut c_void);
    pub fn ca_quartz_display_link_invalidate(handle: *mut c_void);
    pub fn ca_quartz_display_link_is_paused(handle: *mut c_void) -> bool;
    pub fn ca_quartz_display_link_set_paused(handle: *mut c_void, paused: bool);
    pub fn ca_quartz_display_link_get_timestamp(handle: *mut c_void) -> f64;
    pub fn ca_quartz_display_link_get_duration(handle: *mut c_void) -> f64;
    pub fn ca_quartz_display_link_get_target_timestamp(handle: *mut c_void) -> f64;

    pub fn ca_metal_display_link_is_available() -> bool;
    pub fn ca_metal_display_link_new(layer_handle: *mut c_void) -> *mut c_void;
    pub fn ca_metal_display_link_add_to_current_run_loop(handle: *mut c_void);
    pub fn ca_metal_display_link_remove_from_current_run_loop(handle: *mut c_void);
    pub fn ca_metal_display_link_invalidate(handle: *mut c_void);
    pub fn ca_metal_display_link_is_paused(handle: *mut c_void) -> bool;
    pub fn ca_metal_display_link_set_paused(handle: *mut c_void, value: bool);
    pub fn ca_metal_display_link_get_preferred_frame_latency(handle: *mut c_void) -> f32;
    pub fn ca_metal_display_link_set_preferred_frame_latency(handle: *mut c_void, value: f32);
    pub fn ca_metal_display_link_get_preferred_frame_rate_range(
        handle: *mut c_void,
        out_range: *mut c_void,
    );
    pub fn ca_metal_display_link_set_preferred_frame_rate_range(
        handle: *mut c_void,
        range: *const c_void,
    );
    pub fn ca_metal_display_link_set_delegate(
        handle: *mut c_void,
        callback: MetalDisplayLinkUpdateCallback,
        context: *mut c_void,
        context_retain: extern "C" fn(*mut c_void),
        context_release: extern "C" fn(*mut c_void),
    );
    pub fn ca_metal_display_link_update_get_drawable(handle: *mut c_void) -> *mut c_void;
    pub fn ca_metal_display_link_update_get_target_timestamp(handle: *mut c_void) -> f64;
    pub fn ca_metal_display_link_update_get_target_presentation_timestamp(
        handle: *mut c_void,
    ) -> f64;

    pub fn ca_metal_layer_get_framebuffer_only(handle: *mut c_void) -> bool;
    pub fn ca_metal_layer_set_framebuffer_only(handle: *mut c_void, value: bool);
    pub fn ca_metal_layer_get_maximum_drawable_count(handle: *mut c_void) -> usize;
    pub fn ca_metal_layer_set_maximum_drawable_count(handle: *mut c_void, value: usize) -> bool;
    pub fn ca_metal_layer_get_presents_with_transaction(handle: *mut c_void) -> bool;
    pub fn ca_metal_layer_set_presents_with_transaction(handle: *mut c_void, value: bool);
    #[cfg(target_os = "macos")]
    pub fn ca_metal_layer_get_display_sync_enabled(handle: *mut c_void) -> bool;
    #[cfg(target_os = "macos")]
    pub fn ca_metal_layer_set_display_sync_enabled(handle: *mut c_void, value: bool);
    pub fn ca_metal_layer_get_allows_next_drawable_timeout(handle: *mut c_void) -> bool;
    pub fn ca_metal_layer_set_allows_next_drawable_timeout(handle: *mut c_void, value: bool);
    pub fn ca_metal_layer_get_colorspace(handle: *mut c_void) -> *mut c_void;
    pub fn ca_metal_layer_set_colorspace(handle: *mut c_void, value_handle: *mut c_void);
    pub fn ca_metal_layer_get_edr_metadata(handle: *mut c_void) -> *mut c_void;
    pub fn ca_metal_layer_get_wants_extended_dynamic_range_content(handle: *mut c_void) -> bool;
    pub fn ca_metal_layer_set_wants_extended_dynamic_range_content(
        handle: *mut c_void,
        value: bool,
    );
    pub fn ca_metal_layer_get_preferred_device_registry_id(handle: *mut c_void) -> u64;
    pub fn ca_metal_layer_supports_developer_hud_properties() -> bool;
    pub fn ca_metal_layer_copy_developer_hud_properties(
        handle: *mut c_void,
        out_count: *mut usize,
    ) -> *mut *mut c_char;
    pub fn ca_metal_layer_set_developer_hud_properties(
        handle: *mut c_void,
        keys: *const *const c_char,
        values: *const *const c_char,
        count: usize,
        present: bool,
    ) -> bool;
    pub fn ca_metal_layer_set_edr_metadata(handle: *mut c_void, value_handle: *mut c_void);
    pub fn ca_edr_metadata_is_available() -> bool;
    pub fn ca_edr_metadata_new_hdr10_with_display_info(
        display_info_bytes: *const c_void,
        display_info_len: usize,
        content_info_bytes: *const c_void,
        content_info_len: usize,
        optical_output_scale: f32,
    ) -> *mut c_void;
    pub fn ca_edr_metadata_new_hdr10(
        min_luminance: f32,
        max_luminance: f32,
        optical_output_scale: f32,
    ) -> *mut c_void;
    pub fn ca_edr_metadata_new_hlg(
        ambient_viewing_environment_bytes: *const c_void,
        ambient_viewing_environment_len: usize,
    ) -> *mut c_void;
    pub fn ca_edr_metadata_get_hlg() -> *mut c_void;

    pub fn ca_gradient_layer_get_color_components_at(
        handle: *mut c_void,
        index: usize,
        out_components: *mut c_void,
    ) -> bool;

    pub fn ca_text_layer_get_wrapped(handle: *mut c_void) -> bool;
    pub fn ca_text_layer_set_wrapped(handle: *mut c_void, value: bool);
    pub fn ca_text_layer_get_allows_font_subpixel_quantization(handle: *mut c_void) -> bool;
    pub fn ca_text_layer_set_allows_font_subpixel_quantization(handle: *mut c_void, value: bool);

    pub fn ca_shape_layer_get_fill_rule(handle: *mut c_void) -> i32;
    pub fn ca_shape_layer_set_fill_rule(handle: *mut c_void, value: i32);
    pub fn ca_shape_layer_get_stroke_start(handle: *mut c_void) -> f64;
    pub fn ca_shape_layer_set_stroke_start(handle: *mut c_void, value: f64);
    pub fn ca_shape_layer_get_stroke_end(handle: *mut c_void) -> f64;
    pub fn ca_shape_layer_set_stroke_end(handle: *mut c_void, value: f64);
    pub fn ca_shape_layer_get_line_dash_phase(handle: *mut c_void) -> f64;
    pub fn ca_shape_layer_set_line_dash_phase(handle: *mut c_void, value: f64);

    pub fn ca_transform_layer_new() -> *mut c_void;

    pub fn ca_replicator_layer_new() -> *mut c_void;
    pub fn ca_replicator_layer_get_instance_count(handle: *mut c_void) -> isize;
    pub fn ca_replicator_layer_set_instance_count(handle: *mut c_void, value: isize);
    pub fn ca_replicator_layer_get_preserves_depth(handle: *mut c_void) -> bool;
    pub fn ca_replicator_layer_set_preserves_depth(handle: *mut c_void, value: bool);
    pub fn ca_replicator_layer_get_instance_delay(handle: *mut c_void) -> f64;
    pub fn ca_replicator_layer_set_instance_delay(handle: *mut c_void, value: f64);
    pub fn ca_replicator_layer_get_instance_transform(
        handle: *mut c_void,
        out_transform: *mut c_void,
    ) -> bool;
    pub fn ca_replicator_layer_set_instance_transform(
        handle: *mut c_void,
        transform: *const c_void,
    );
    pub fn ca_replicator_layer_set_instance_color(handle: *mut c_void, color_handle: *mut c_void);
    pub fn ca_replicator_layer_get_instance_color(handle: *mut c_void) -> *mut c_void;
    pub fn ca_replicator_layer_get_instance_red_offset(handle: *mut c_void) -> f32;
    pub fn ca_replicator_layer_set_instance_red_offset(handle: *mut c_void, value: f32);
    pub fn ca_replicator_layer_get_instance_green_offset(handle: *mut c_void) -> f32;
    pub fn ca_replicator_layer_set_instance_green_offset(handle: *mut c_void, value: f32);
    pub fn ca_replicator_layer_get_instance_blue_offset(handle: *mut c_void) -> f32;
    pub fn ca_replicator_layer_set_instance_blue_offset(handle: *mut c_void, value: f32);
    pub fn ca_replicator_layer_get_instance_alpha_offset(handle: *mut c_void) -> f32;
    pub fn ca_replicator_layer_set_instance_alpha_offset(handle: *mut c_void, value: f32);

    pub fn ca_emitter_layer_get_emitter_z_position(handle: *mut c_void) -> f64;
    pub fn ca_emitter_layer_set_emitter_z_position(handle: *mut c_void, value: f64);
    pub fn ca_emitter_layer_get_emitter_depth(handle: *mut c_void) -> f64;
    pub fn ca_emitter_layer_set_emitter_depth(handle: *mut c_void, value: f64);
    pub fn ca_emitter_layer_get_preserves_depth(handle: *mut c_void) -> bool;
    pub fn ca_emitter_layer_set_preserves_depth(handle: *mut c_void, value: bool);
    pub fn ca_emitter_layer_get_spin(handle: *mut c_void) -> f32;
    pub fn ca_emitter_layer_set_spin(handle: *mut c_void, value: f32);
    pub fn ca_emitter_layer_get_seed(handle: *mut c_void) -> u32;
    pub fn ca_emitter_layer_set_seed(handle: *mut c_void, value: u32);

    pub fn ca_scroll_layer_new() -> *mut c_void;
    pub fn ca_scroll_layer_get_scroll_mode(handle: *mut c_void) -> i32;
    pub fn ca_scroll_layer_set_scroll_mode(handle: *mut c_void, value: i32);
    pub fn ca_scroll_layer_get_visible_rect(handle: *mut c_void, out_rect: *mut c_void) -> bool;
    pub fn ca_scroll_layer_scroll_to_point(
        handle: *mut c_void,
        x: f64,
        y: f64,
        out_error: *mut *mut c_char,
    ) -> bool;
    pub fn ca_scroll_layer_scroll_to_rect(
        handle: *mut c_void,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        out_error: *mut *mut c_char,
    ) -> bool;

    pub fn ca_tiled_layer_new() -> *mut c_void;
    pub fn ca_tiled_layer_get_levels_of_detail(handle: *mut c_void) -> usize;
    pub fn ca_tiled_layer_set_levels_of_detail(handle: *mut c_void, value: usize);
    pub fn ca_tiled_layer_get_levels_of_detail_bias(handle: *mut c_void) -> usize;
    pub fn ca_tiled_layer_set_levels_of_detail_bias(handle: *mut c_void, value: usize);
    pub fn ca_tiled_layer_get_tile_size(handle: *mut c_void, out_size: *mut c_void) -> bool;
    pub fn ca_tiled_layer_set_tile_size(handle: *mut c_void, width: f64, height: f64);
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    pub fn ca_remote_layer_server_shared() -> *mut c_void;
    pub fn ca_remote_layer_server_get_port(handle: *mut c_void) -> u32;
    pub fn ca_remote_layer_server_layer_with_client_id(client_id: u32) -> *mut c_void;
    pub fn ca_remote_layer_client_new(server_port: u32) -> *mut c_void;
    pub fn ca_remote_layer_client_invalidate(handle: *mut c_void);
    pub fn ca_remote_layer_client_get_client_id(handle: *mut c_void) -> u32;
    pub fn ca_remote_layer_client_get_layer(handle: *mut c_void) -> *mut c_void;
    pub fn ca_remote_layer_client_set_layer(handle: *mut c_void, layer_handle: *mut c_void);

    pub fn CVDisplayLinkCreateWithActiveCGDisplays(display_link_out: *mut *mut c_void) -> i32;
    pub fn CVDisplayLinkSetCurrentCGDisplay(display_link: *mut c_void, display_id: u32) -> i32;
    pub fn CVDisplayLinkGetCurrentCGDisplay(display_link: *mut c_void) -> u32;
    pub fn CVDisplayLinkSetOutputCallback(
        display_link: *mut c_void,
        callback: CVDisplayLinkOutputCallback,
        user_info: *mut c_void,
    ) -> i32;
    pub fn CVDisplayLinkStart(display_link: *mut c_void) -> i32;
    pub fn CVDisplayLinkStop(display_link: *mut c_void) -> i32;
    pub fn CVDisplayLinkGetNominalOutputVideoRefreshPeriod(display_link: *mut c_void) -> CVTime;
    pub fn CVDisplayLinkGetActualOutputVideoRefreshPeriod(display_link: *mut c_void) -> f64;
    pub fn CVDisplayLinkIsRunning(display_link: *mut c_void) -> bool;
    pub fn CVDisplayLinkGetCurrentTime(
        display_link: *mut c_void,
        out_time: *mut CVTimeStamp,
    ) -> i32;
    pub fn CVDisplayLinkTranslateTime(
        display_link: *mut c_void,
        in_time: *const CVTimeStamp,
        out_time: *mut CVTimeStamp,
    ) -> i32;
    pub fn CVDisplayLinkRetain(display_link: *mut c_void) -> *mut c_void;
    pub fn CVDisplayLinkRelease(display_link: *mut c_void);
}
