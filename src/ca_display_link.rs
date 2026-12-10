use core::cell::{Cell, RefCell};
use core::ffi::c_void;
use std::rc::Rc;

use doom_fish_utils::panic_safe::catch_user_panic_result_with_cleanup;

type FrameCallback = RefCell<Box<dyn FnMut(f64, f64)>>;

/// Safe wrapper around `CADisplayLink`. See <https://developer.apple.com/documentation/quartzcore/cadisplaylink>.
pub struct QuartzDisplayLink {
    ptr: *mut c_void,
    callback: Cell<*const FrameCallback>,
}

impl core::fmt::Debug for QuartzDisplayLink {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("QuartzDisplayLink")
            .field("ptr", &self.ptr)
            .field("has_callback", &!self.callback.get().is_null())
            .finish()
    }
}

unsafe extern "C" fn quartz_display_link_tick(context: *mut c_void, timestamp: f64, target: f64) {
    if context.is_null() {
        return;
    }
    let context = context.cast::<FrameCallback>();
    unsafe { Rc::increment_strong_count(context) };
    let callback = unsafe { Rc::from_raw(context) };
    let _ = catch_user_panic_result_with_cleanup(
        "coreanimation::QuartzDisplayLink",
        callback,
        |callback| {
            if let Ok(mut callback) = callback.try_borrow_mut() {
                callback(timestamp, target);
            }
        },
        |_| (),
    );
}

impl QuartzDisplayLink {
    #[must_use]
    /// Creates a `CADisplayLink` wrapper for the main screen.
    pub fn new_main_screen() -> Option<Self> {
        let ptr = unsafe { crate::ffi::ca_quartz_display_link_new_main_screen() };
        if ptr.is_null() {
            None
        } else {
            Some(Self {
                ptr,
                callback: Cell::new(core::ptr::null()),
            })
        }
    }

    #[must_use]
    pub fn new_main_screen_with_callback(callback: impl FnMut(f64, f64) + 'static) -> Option<Self> {
        let callback: Rc<FrameCallback> = Rc::new(RefCell::new(Box::new(callback)));
        let callback = Rc::into_raw(callback);
        let ptr = unsafe {
            crate::ffi::ca_quartz_display_link_new_main_screen_with_callback(
                Some(quartz_display_link_tick),
                callback.cast_mut().cast(),
            )
        };
        if ptr.is_null() {
            drop(unsafe { Rc::from_raw(callback) });
            None
        } else {
            Some(Self {
                ptr,
                callback: Cell::new(callback),
            })
        }
    }

    pub fn set_preferred_frame_rate_range(&self, minimum: f32, maximum: f32, preferred: f32) {
        if !minimum.is_finite()
            || !maximum.is_finite()
            || minimum < 0.0
            || minimum > maximum
            || (preferred != 0.0 && !(minimum..=maximum).contains(&preferred))
        {
            return;
        }
        unsafe {
            crate::ffi::ca_quartz_display_link_set_preferred_frame_rate_range(
                self.ptr, minimum, maximum, preferred,
            );
        }
    }

    /// Adds the display link to the main run loop.
    pub fn add_to_main_run_loop(&self) {
        unsafe { crate::ffi::ca_quartz_display_link_add_to_main_run_loop(self.ptr) };
    }

    /// Removes the display link from the main run loop.
    pub fn remove_from_main_run_loop(&self) {
        unsafe { crate::ffi::ca_quartz_display_link_remove_from_main_run_loop(self.ptr) };
    }

    /// Invalidates the display link.
    pub fn invalidate(&self) {
        unsafe { crate::ffi::ca_quartz_display_link_invalidate(self.ptr) };
        let callback = self.callback.replace(core::ptr::null());
        if !callback.is_null() {
            drop(unsafe { Rc::from_raw(callback) });
        }
    }

    #[must_use]
    /// Returns whether the display link is paused.
    pub fn is_paused(&self) -> bool {
        unsafe { crate::ffi::ca_quartz_display_link_is_paused(self.ptr) }
    }

    /// Pauses or resumes the display link.
    pub fn set_paused(&self, paused: bool) {
        unsafe { crate::ffi::ca_quartz_display_link_set_paused(self.ptr, paused) };
    }

    #[must_use]
    /// Returns the display link timestamp.
    pub fn timestamp(&self) -> f64 {
        unsafe { crate::ffi::ca_quartz_display_link_get_timestamp(self.ptr) }
    }

    #[must_use]
    /// Returns the display link frame duration.
    pub fn duration(&self) -> f64 {
        unsafe { crate::ffi::ca_quartz_display_link_get_duration(self.ptr) }
    }

    #[must_use]
    /// Returns the display link target timestamp.
    pub fn target_timestamp(&self) -> f64 {
        unsafe { crate::ffi::ca_quartz_display_link_get_target_timestamp(self.ptr) }
    }
}

impl Drop for QuartzDisplayLink {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            self.invalidate();
            unsafe { crate::ffi::ca_release(self.ptr) };
            self.ptr = core::ptr::null_mut();
        }
    }
}
