//! View wrapper for VSTGUI's CView.
//!
//! Views are the basic building blocks of VSTGUI interfaces. They represent rectangular
//! areas that can be displayed, receive mouse and keyboard events, and be arranged in
//! hierarchies.

use crate::ffi;
use crate::types::Rect;
use crate::events::{MouseEventHandler, KeyboardEventHandler};
use std::marker::PhantomData;
use std::os::raw::c_void;
use std::ptr::NonNull;

/// Errors that can occur when working with views.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewError {
    /// A null pointer was encountered where a valid pointer was expected
    NullPointer,
    /// Failed to create the view
    CreationFailed,
    /// An operation failed
    OperationFailed(String),
}

impl std::fmt::Display for ViewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewError::NullPointer => write!(f, "Null pointer encountered"),
            ViewError::CreationFailed => write!(f, "Failed to create view"),
            ViewError::OperationFailed(msg) => write!(f, "Operation failed: {}", msg),
        }
    }
}

impl std::error::Error for ViewError {}

/// A safe wrapper around VSTGUI's CView.
///
/// Views are the basic building blocks of VSTGUI interfaces. They represent rectangular
/// areas that can be displayed, receive mouse and keyboard events, and be arranged in
/// hierarchies. Views use reference counting for memory management.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All View operations must be performed on the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{View, Rect};
///
/// let size = Rect::from_size(100.0, 50.0);
/// let mut view = View::new(size)?;
/// view.set_visible(true);
/// view.set_mouse_enabled(true);
/// ```
pub struct View {
    inner: NonNull<ffi::View>,
    _marker: PhantomData<ffi::View>,
}

impl View {
    /// Creates a new view with the given size.
    ///
    /// # Arguments
    ///
    /// * `size` - The initial size and position of the view
    ///
    /// # Errors
    ///
    /// Returns `ViewError::CreationFailed` if the view could not be created.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn new(size: Rect) -> Result<Self, ViewError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| ViewError::OperationFailed("thread safety violation".to_string()))?;

        let ffi_rect: ffi::Rect = size.into();
        
        let ptr = unsafe { ffi::vstgui_view_new(ffi_rect) };
        
        if ptr.is_null() {
            crate::error::log_error("Failed to create view: vstgui_view_new returned null");
            return Err(ViewError::CreationFailed);
        }
        
        let inner = NonNull::new(ptr).ok_or(ViewError::CreationFailed)?;
        
        Ok(Self {
            inner,
            _marker: PhantomData,
        })
    }

    /// Sets the size and position of the view.
    ///
    /// # Arguments
    ///
    /// * `rect` - The new size and position
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_view_size(&mut self, rect: Rect) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_view_size called from non-main thread");
            return;
        }

        let ffi_rect: ffi::Rect = rect.into();
        unsafe {
            ffi::vstgui_view_set_size(self.inner.as_ptr(), ffi_rect);
        }
    }

    /// Gets the current size and position of the view.
    ///
    /// # Returns
    ///
    /// The current view size and position as a `Rect`.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_view_size(&self) -> Rect {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_view_size called from non-main thread");
            return Rect::new(0.0, 0.0, 0.0, 0.0);
        }

        let ffi_rect = unsafe { ffi::vstgui_view_get_size(self.inner.as_ptr()) };
        ffi_rect.into()
    }

    /// Sets whether the view is visible.
    ///
    /// Invisible views are not drawn and do not receive events.
    ///
    /// # Arguments
    ///
    /// * `visible` - `true` to make the view visible, `false` to hide it
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_visible(&mut self, visible: bool) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_visible called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_view_set_visible(self.inner.as_ptr(), if visible { 1 } else { 0 });
        }
    }

    /// Checks whether the view is visible.
    ///
    /// # Returns
    ///
    /// `true` if the view is visible, `false` otherwise.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn is_visible(&self) -> bool {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("is_visible called from non-main thread");
            return false;
        }

        unsafe { ffi::vstgui_view_is_visible(self.inner.as_ptr()) != 0 }
    }

    /// Sets whether the view responds to mouse events.
    ///
    /// # Arguments
    ///
    /// * `enabled` - `true` to enable mouse events, `false` to disable them
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_mouse_enabled(&mut self, enabled: bool) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_mouse_enabled called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_view_set_mouse_enabled(self.inner.as_ptr(), if enabled { 1 } else { 0 });
        }
    }

    /// Checks whether the view responds to mouse events.
    ///
    /// # Returns
    ///
    /// `true` if mouse events are enabled, `false` otherwise.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn is_mouse_enabled(&self) -> bool {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("is_mouse_enabled called from non-main thread");
            return false;
        }

        unsafe { ffi::vstgui_view_is_mouse_enabled(self.inner.as_ptr()) != 0 }
    }

    /// Marks the view as needing redraw.
    ///
    /// This will cause the view to be redrawn on the next update cycle.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn invalid(&mut self) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("invalid called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_view_invalid(self.inner.as_ptr());
        }
    }

    /// Returns a raw pointer to the underlying CView.
    ///
    /// # Safety
    ///
    /// The caller must ensure the pointer is not used after the View is dropped.
    pub fn as_ptr(&self) -> *mut ffi::View {
        self.inner.as_ptr()
    }

    /// Enable or disable mouse input handling for this view.
    pub fn enable_mouse(&mut self, enabled: bool) {
        unsafe { ffi::vstgui_view_set_mouse_enabled(self.inner.as_ptr(), if enabled { 1 } else { 0 }) }
    }

    /// Request keyboard focus for this view.
    pub fn request_focus(&mut self) {
        unsafe { ffi::vstgui_view_request_focus(self.inner.as_ptr()) }
    }

    /// Creates a View from a raw pointer without taking ownership.
    ///
    /// This increments the reference count of the underlying CView.
    ///
    /// # Safety
    ///
    /// The caller must ensure:
    /// - The pointer is valid and points to a valid CView
    /// - The pointer remains valid for the lifetime of the returned View
    ///
    /// # Errors
    ///
    /// Returns `ViewError::NullPointer` if the pointer is null.
    pub unsafe fn from_ptr(ptr: *mut ffi::View) -> Result<Self, ViewError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| ViewError::OperationFailed("thread safety violation".to_string()))?;

        let inner = NonNull::new(ptr).ok_or(ViewError::NullPointer)?;
        
        // Increment reference count since we're creating a new Rust wrapper
        // SAFETY: The caller guarantees the pointer is valid
        unsafe {
            ffi::vstgui_view_add_ref(ptr);
        }
        
        Ok(Self {
            inner,
            _marker: PhantomData,
        })
    }
    // DEPRECATED: Old event system using RustEventView (commented out)
    // Use CustomViewHandler trait and CustomView instead for mouse events
    /*
    /// Sets a mouse event handler for this view.
    ///
    /// The handler will be called when mouse events occur on this view.
    /// Only one mouse handler can be active at a time; setting a new handler
    /// replaces the previous one.
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to receive mouse event notifications
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Note
    ///
    /// The handler is stored in a Box and leaked to C++. It will be cleaned up when
    /// the view is destroyed or when a new handler is set.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 5.2: "WHEN mouse events occur on VSTGUI views
    /// THEN the system SHALL provide access to those events through Rust callbacks"
    pub fn set_mouse_handler(&mut self, handler: Box<dyn MouseEventHandler>) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_mouse_handler called from non-main thread");
            return;
        }

        // Box the handler and convert to a raw pointer for C++
        let handler_ptr = Box::into_raw(handler) as *mut c_void;

        // Set up the C callbacks
        unsafe {
            ffi::vstgui_view_set_mouse_callbacks(
                self.inner.as_ptr(),
                handler_ptr,
                Some(crate::events::mouse_down_callback),
                Some(crate::events::mouse_up_callback),
                Some(crate::events::mouse_moved_callback),
                Some(crate::events::mouse_dragged_callback),
            );
        }
    }
    */

    // DEPRECATED: Old event system using RustEventView (commented out)
    /*
    /// Sets a keyboard event handler for this view.
    ///
    /// The handler will be called when keyboard events occur on this view.
    /// Only one keyboard handler can be active at a time; setting a new handler
    /// replaces the previous one.
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to receive keyboard event notifications
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Note
    ///
    /// The handler is stored in a Box and leaked to C++. It will be cleaned up when
    /// the view is destroyed or when a new handler is set.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 5.3: "WHEN keyboard events occur THEN the
    /// system SHALL dispatch them to the appropriate Rust handlers"
    pub fn set_keyboard_handler(&mut self, handler: Box<dyn KeyboardEventHandler>) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_keyboard_handler called from non-main thread");
            return;
        }

        // Box the handler and convert to a raw pointer for C++
        let handler_ptr = Box::into_raw(handler) as *mut c_void;

        // Set up the C callbacks
        unsafe {
            ffi::vstgui_view_set_keyboard_callbacks(
                self.inner.as_ptr(),
                handler_ptr,
                Some(crate::events::key_down_callback),
                Some(crate::events::key_up_callback),
            );
        }
    }
    */

    // DEPRECATED: Old event system using RustEventView (commented out)
    /*
    /// Clears all event handlers from this view.
    ///
    /// This removes both mouse and keyboard event handlers.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn clear_event_handlers(&mut self) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("clear_event_handlers called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_view_clear_callbacks(self.inner.as_ptr());
        }
    }
    */
}

impl Drop for View {
    fn drop(&mut self) {
        // Release the view (decrements reference count, calls forget() in C++)
        unsafe {
            ffi::vstgui_view_release(self.inner.as_ptr());
        }
    }
}

// View is not Send or Sync because VSTGUI is not thread-safe
// The compiler will automatically prevent sending View across threads

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_view_error_display() {
        assert_eq!(
            ViewError::NullPointer.to_string(),
            "Null pointer encountered"
        );
        assert_eq!(
            ViewError::CreationFailed.to_string(),
            "Failed to create view"
        );
        assert_eq!(
            ViewError::OperationFailed("test".to_string()).to_string(),
            "Operation failed: test"
        );
    }

    #[test]
    fn test_view_error_equality() {
        assert_eq!(ViewError::NullPointer, ViewError::NullPointer);
        assert_eq!(ViewError::CreationFailed, ViewError::CreationFailed);
        assert_ne!(ViewError::NullPointer, ViewError::CreationFailed);
    }

    // Note: We cannot test actual view creation without a valid VSTGUI environment
    // These tests would need to be integration tests with a headless window system
    // or mocked FFI functions
}
