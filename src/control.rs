//! Control wrapper for VSTGUI's CControl.
//!
//! Controls are interactive UI elements that have a value and can notify listeners when
//! that value changes. They extend views with parameter-like behavior including min/max
//! ranges and default values.

use crate::ffi;
use crate::view::{View, ViewError};
use std::marker::PhantomData;
use std::os::raw::c_void;
use std::ptr::NonNull;

/// Errors that can occur when working with controls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlError {
    /// A null pointer was encountered where a valid pointer was expected
    NullPointer,
    /// Failed to create the control
    CreationFailed,
    /// An operation failed
    OperationFailed(String),
    /// The underlying view is invalid
    InvalidView,
}

impl std::fmt::Display for ControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ControlError::NullPointer => write!(f, "Null pointer encountered"),
            ControlError::CreationFailed => write!(f, "Failed to create control"),
            ControlError::OperationFailed(msg) => write!(f, "Operation failed: {}", msg),
            ControlError::InvalidView => write!(f, "Invalid view"),
        }
    }
}

impl std::error::Error for ControlError {}

impl From<ViewError> for ControlError {
    fn from(err: ViewError) -> Self {
        match err {
            ViewError::NullPointer => ControlError::NullPointer,
            ViewError::CreationFailed => ControlError::CreationFailed,
            ViewError::OperationFailed(msg) => ControlError::OperationFailed(msg),
        }
    }
}

/// A trait for receiving control value change notifications.
///
/// Implement this trait to respond to user interactions with controls.
/// The callbacks are invoked from the GUI thread.
///
/// # Thread Safety
///
/// All callbacks are invoked on the main/GUI thread. Implementations must be Send
/// to allow the control to be moved between threads, but the callbacks themselves
/// will only be called on the GUI thread.
pub trait ControlListener: Send {
    /// Called when the control's value changes.
    ///
    /// This is called during user interaction as the value is being modified.
    ///
    /// # Arguments
    ///
    /// * `control` - The control whose value changed
    fn value_changed(&mut self, control: &Control);

    /// Called when the user begins editing the control.
    ///
    /// This typically happens when the user first clicks or touches the control.
    /// It should be paired with a corresponding `end_edit` call.
    ///
    /// # Arguments
    ///
    /// * `control` - The control being edited
    fn begin_edit(&mut self, control: &Control);

    /// Called when the user finishes editing the control.
    ///
    /// This typically happens when the user releases the mouse button or lifts their finger.
    /// It should be paired with a corresponding `begin_edit` call.
    ///
    /// # Arguments
    ///
    /// * `control` - The control that was being edited
    fn end_edit(&mut self, control: &Control);
}

/// A safe wrapper around VSTGUI's CControl.
///
/// Controls are interactive UI elements that have a value and can notify listeners when
/// that value changes. They extend views with parameter-like behavior including min/max
/// ranges and default values.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All Control operations must be performed on the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{Control, ControlListener};
///
/// struct MyListener;
///
/// impl ControlListener for MyListener {
///     fn value_changed(&mut self, control: &Control) {
///         println!("Value changed to: {}", control.get_value());
///     }
///
///     fn begin_edit(&mut self, _control: &Control) {
///         println!("Started editing");
///     }
///
///     fn end_edit(&mut self, _control: &Control) {
///         println!("Finished editing");
///     }
/// }
///
/// // Create a control from an existing CControl pointer
/// let mut control = unsafe { Control::from_ptr(control_ptr)? };
/// control.set_value(0.5);
/// control.set_min(0.0);
/// control.set_max(1.0);
/// control.set_listener(Box::new(MyListener));
/// ```
pub struct Control {
    view: View,
    inner: NonNull<ffi::Control>,
    _marker: PhantomData<ffi::Control>,
}

impl Control {
    /// Creates a Control from a raw pointer.
    ///
    /// This increments the reference count of the underlying CControl.
    ///
    /// # Safety
    ///
    /// The caller must ensure:
    /// - The pointer is valid and points to a valid CControl
    /// - The pointer remains valid for the lifetime of the returned Control
    ///
    /// # Errors
    ///
    /// Returns `ControlError::NullPointer` if the pointer is null.
    pub unsafe fn from_ptr(ptr: *mut ffi::Control) -> Result<Self, ControlError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| ControlError::OperationFailed("thread safety violation".to_string()))?;

        let inner = NonNull::new(ptr).ok_or(ControlError::NullPointer)?;

        // Get the view pointer from the control
        // SAFETY: The caller guarantees the pointer is valid
        let view_ptr = unsafe { ffi::vstgui_control_as_view(ptr) };

        // Create a View wrapper (this will increment the view's reference count)
        // SAFETY: vstgui_control_as_view returns a valid view pointer if control is valid
        let view = unsafe { View::from_ptr(view_ptr)? };

        Ok(Self {
            view,
            inner,
            _marker: PhantomData,
        })
    }

    /// Sets the control's value.
    ///
    /// The value is typically normalized to the range [0.0, 1.0], but this depends
    /// on the control's min and max settings.
    ///
    /// # Arguments
    ///
    /// * `value` - The new value for the control
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_value(&mut self, value: f32) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_value called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_control_set_value(self.inner.as_ptr(), value);
        }
    }

    /// Gets the control's current value.
    ///
    /// # Returns
    ///
    /// The current value of the control.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_value(&self) -> f32 {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_value called from non-main thread");
            return 0.0;
        }

        unsafe { ffi::vstgui_control_get_value(self.inner.as_ptr()) }
    }

    /// Sets the control's default value.
    ///
    /// The default value is used when the user resets the control (e.g., by double-clicking).
    ///
    /// # Arguments
    ///
    /// * `value` - The new default value
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_default_value(&mut self, value: f32) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_default_value called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_control_set_default_value(self.inner.as_ptr(), value);
        }
    }

    /// Gets the control's default value.
    ///
    /// # Returns
    ///
    /// The default value of the control.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_default_value(&self) -> f32 {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_default_value called from non-main thread");
            return 0.0;
        }

        unsafe { ffi::vstgui_control_get_default_value(self.inner.as_ptr()) }
    }

    /// Sets the minimum value for the control.
    ///
    /// # Arguments
    ///
    /// * `min` - The new minimum value
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_min(&mut self, min: f32) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_min called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_control_set_min(self.inner.as_ptr(), min);
        }
    }

    /// Gets the minimum value for the control.
    ///
    /// # Returns
    ///
    /// The minimum value of the control.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_min(&self) -> f32 {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_min called from non-main thread");
            return 0.0;
        }

        unsafe { ffi::vstgui_control_get_min(self.inner.as_ptr()) }
    }

    /// Sets the maximum value for the control.
    ///
    /// # Arguments
    ///
    /// * `max` - The new maximum value
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_max(&mut self, max: f32) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_max called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_control_set_max(self.inner.as_ptr(), max);
        }
    }

    /// Gets the maximum value for the control.
    ///
    /// # Returns
    ///
    /// The maximum value of the control.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_max(&self) -> f32 {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_max called from non-main thread");
            return 1.0;
        }

        unsafe { ffi::vstgui_control_get_max(self.inner.as_ptr()) }
    }

    // DEPRECATED: Old event system using RustEventView (commented out)
    /*
    /// Sets a listener to receive control value change notifications.
    ///
    /// The listener will be called when the control's value changes, when editing begins,
    /// and when editing ends. Only one listener can be active at a time; setting a new
    /// listener replaces the previous one.
    ///
    /// # Arguments
    ///
    /// * `listener` - The listener to receive notifications
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Note
    ///
    /// The listener is stored in a Box and leaked to C++. It will be cleaned up when
    /// the control is destroyed or when a new listener is set.
    pub fn set_listener(&mut self, listener: Box<dyn ControlListener>) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_listener called from non-main thread");
            return;
        }

        // Box the listener and convert to a raw pointer for C++
        let listener_ptr = Box::into_raw(listener) as *mut c_void;

        // Set up the C callbacks
        unsafe {
            ffi::vstgui_control_set_listener(
                self.inner.as_ptr(),
                listener_ptr,
                Some(control_value_changed_callback),
                Some(control_begin_edit_callback),
                Some(control_end_edit_callback),
            );
        }
    }
    */

    /// Returns a reference to the underlying view.
    ///
    /// This allows access to view-specific operations like setting visibility,
    /// size, and mouse handling.
    pub fn view(&self) -> &View {
        &self.view
    }

    /// Returns a mutable reference to the underlying view.
    ///
    /// This allows access to view-specific operations like setting visibility,
    /// size, and mouse handling.
    pub fn view_mut(&mut self) -> &mut View {
        &mut self.view
    }

    /// Returns a raw pointer to the underlying CControl.
    ///
    /// # Safety
    ///
    /// The caller must ensure the pointer is not used after the Control is dropped.
    pub fn as_ptr(&self) -> *mut ffi::Control {
        self.inner.as_ptr()
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        // The view's Drop implementation will handle releasing the reference
        // We don't need to do anything special here since CControl inherits from CView
    }
}

// Control is not Send or Sync because VSTGUI is not thread-safe
// The compiler will automatically prevent sending Control across threads

// C callback functions that bridge from C++ to Rust

/// Callback invoked when a control's value changes.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
unsafe extern "C" fn control_value_changed_callback(
    user_data: *mut c_void,
    control: *mut ffi::Control,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() || control.is_null() {
            crate::error::log_error("Null pointer in control_value_changed_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a ControlListener
        let listener = unsafe { &mut *(user_data as *mut Box<dyn ControlListener>) };

        // Create a temporary Control wrapper for the callback
        // SAFETY: control is a valid pointer from C++
        if let Ok(control_wrapper) = unsafe { Control::from_ptr(control) } {
            listener.value_changed(&control_wrapper);
            // control_wrapper is dropped here, decrementing the reference count
        }
    });
}

/// Callback invoked when editing begins on a control.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
unsafe extern "C" fn control_begin_edit_callback(
    user_data: *mut c_void,
    control: *mut ffi::Control,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() || control.is_null() {
            crate::error::log_error("Null pointer in control_begin_edit_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a ControlListener
        let listener = unsafe { &mut *(user_data as *mut Box<dyn ControlListener>) };

        // Create a temporary Control wrapper for the callback
        // SAFETY: control is a valid pointer from C++
        if let Ok(control_wrapper) = unsafe { Control::from_ptr(control) } {
            listener.begin_edit(&control_wrapper);
            // control_wrapper is dropped here, decrementing the reference count
        }
    });
}

/// Callback invoked when editing ends on a control.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
unsafe extern "C" fn control_end_edit_callback(
    user_data: *mut c_void,
    control: *mut ffi::Control,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() || control.is_null() {
            crate::error::log_error("Null pointer in control_end_edit_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a ControlListener
        let listener = unsafe { &mut *(user_data as *mut Box<dyn ControlListener>) };

        // Create a temporary Control wrapper for the callback
        // SAFETY: control is a valid pointer from C++
        if let Ok(control_wrapper) = unsafe { Control::from_ptr(control) } {
            listener.end_edit(&control_wrapper);
            // control_wrapper is dropped here, decrementing the reference count
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_control_error_display() {
        assert_eq!(
            ControlError::NullPointer.to_string(),
            "Null pointer encountered"
        );
        assert_eq!(
            ControlError::CreationFailed.to_string(),
            "Failed to create control"
        );
        assert_eq!(
            ControlError::OperationFailed("test".to_string()).to_string(),
            "Operation failed: test"
        );
        assert_eq!(ControlError::InvalidView.to_string(), "Invalid view");
    }

    #[test]
    fn test_control_error_equality() {
        assert_eq!(ControlError::NullPointer, ControlError::NullPointer);
        assert_eq!(ControlError::CreationFailed, ControlError::CreationFailed);
        assert_ne!(ControlError::NullPointer, ControlError::CreationFailed);
    }

    #[test]
    fn test_control_error_from_view_error() {
        let view_err = ViewError::NullPointer;
        let control_err: ControlError = view_err.into();
        assert_eq!(control_err, ControlError::NullPointer);

        let view_err = ViewError::CreationFailed;
        let control_err: ControlError = view_err.into();
        assert_eq!(control_err, ControlError::CreationFailed);

        let view_err = ViewError::OperationFailed("test".to_string());
        let control_err: ControlError = view_err.into();
        assert_eq!(
            control_err,
            ControlError::OperationFailed("test".to_string())
        );
    }

    // Note: We cannot test actual control creation without a valid VSTGUI environment
    // These tests would need to be integration tests with a headless window system
    // or mocked FFI functions
}
