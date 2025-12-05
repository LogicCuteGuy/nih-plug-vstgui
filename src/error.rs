//! Error handling for VSTGUI integration.
//!
//! This module provides a unified error type for all VSTGUI operations, panic safety
//! helpers for FFI boundaries, and error logging utilities.

use std::fmt;

/// The main error type for VSTGUI operations.
///
/// This enum covers all possible errors that can occur when working with VSTGUI
/// through the Rust bindings. It provides detailed error information and implements
/// the standard Error trait for integration with Rust's error handling ecosystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VSTGUIError {
    /// A null pointer was encountered where a valid pointer was expected.
    ///
    /// This typically indicates a programming error or that VSTGUI failed to
    /// create an object.
    NullPointer,

    /// An invalid handle was provided to an operation.
    ///
    /// This can occur when using a handle after the underlying object has been
    /// destroyed or when passing an incorrect handle type.
    InvalidHandle,

    /// Failed to create a VSTGUI object.
    ///
    /// This can occur due to insufficient memory, invalid parameters, or
    /// platform-specific initialization failures.
    CreationFailed,

    /// A VSTGUI operation failed.
    ///
    /// The string contains additional details about what operation failed and why.
    OperationFailed(String),

    /// A platform-specific error occurred.
    ///
    /// The string contains platform-specific error information (e.g., Win32 error
    /// codes, Cocoa error messages, X11 error codes).
    PlatformError(String),

    /// Failed to open a window.
    ///
    /// This can occur when the parent window handle is invalid or when the
    /// platform window system rejects the window creation.
    WindowOpenFailed,

    /// Failed to close a window.
    ///
    /// This typically indicates the window was already closed or the handle
    /// is invalid.
    WindowCloseFailed,

    /// An invalid view was provided.
    ///
    /// This can occur when a view has been destroyed or when the wrong type
    /// of view is used for an operation.
    InvalidView,

    /// An invalid control was provided.
    ///
    /// This can occur when a control has been destroyed or when the wrong type
    /// of control is used for an operation.
    InvalidControl,

    /// Failed to load a resource (bitmap, font, etc.).
    ///
    /// The string contains the resource path or identifier that failed to load.
    ResourceLoadFailed(String),

    /// An invalid parameter was provided to an operation.
    ///
    /// The string describes which parameter was invalid and why.
    InvalidParameter(String),

    /// A thread safety violation was detected.
    ///
    /// VSTGUI is not thread-safe and must be accessed from the main/GUI thread.
    /// This error is raised when an operation is attempted from the wrong thread.
    ThreadSafetyViolation,

    /// Failed to create a UIDescription from an XML file.
    ///
    /// The string contains details about why the UIDescription could not be created.
    FailedToCreateUIDescription(String),

    /// Failed to create a view from a UIDescription template.
    ///
    /// The string contains the name of the view that failed to create.
    FailedToCreateView(String),

    /// A view or control was not found.
    ///
    /// The string contains the name or tag of the view/control that was not found.
    NotFound(String),
}

impl fmt::Display for VSTGUIError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VSTGUIError::NullPointer => {
                write!(f, "Null pointer encountered")
            }
            VSTGUIError::InvalidHandle => {
                write!(f, "Invalid handle provided")
            }
            VSTGUIError::CreationFailed => {
                write!(f, "Failed to create VSTGUI object")
            }
            VSTGUIError::OperationFailed(msg) => {
                write!(f, "Operation failed: {}", msg)
            }
            VSTGUIError::PlatformError(msg) => {
                write!(f, "Platform error: {}", msg)
            }
            VSTGUIError::WindowOpenFailed => {
                write!(f, "Failed to open window")
            }
            VSTGUIError::WindowCloseFailed => {
                write!(f, "Failed to close window")
            }
            VSTGUIError::InvalidView => {
                write!(f, "Invalid view")
            }
            VSTGUIError::InvalidControl => {
                write!(f, "Invalid control")
            }
            VSTGUIError::ResourceLoadFailed(resource) => {
                write!(f, "Failed to load resource: {}", resource)
            }
            VSTGUIError::InvalidParameter(msg) => {
                write!(f, "Invalid parameter: {}", msg)
            }
            VSTGUIError::ThreadSafetyViolation => {
                write!(
                    f,
                    "Thread safety violation: VSTGUI must be accessed from the main thread"
                )
            }
            VSTGUIError::FailedToCreateUIDescription(msg) => {
                write!(f, "Failed to create UIDescription: {}", msg)
            }
            VSTGUIError::FailedToCreateView(msg) => {
                write!(f, "Failed to create view: {}", msg)
            }
            VSTGUIError::NotFound(msg) => {
                write!(f, "Not found: {}", msg)
            }
        }
    }
}

impl std::error::Error for VSTGUIError {}

/// A specialized Result type for VSTGUI operations.
///
/// This type alias simplifies function signatures by providing a default
/// error type of `VSTGUIError`.
pub type Result<T> = std::result::Result<T, VSTGUIError>;

/// Catches panics at FFI boundaries to prevent unwinding into C++.
///
/// Rust panics must not unwind into C++ code as this causes undefined behavior.
/// This function wraps a closure and catches any panics, converting them into
/// an Option. If the closure panics, None is returned and the panic is logged.
///
/// # Arguments
///
/// * `f` - The closure to execute with panic protection
///
/// # Returns
///
/// * `Some(R)` - If the closure executed successfully
/// * `None` - If the closure panicked
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::error::catch_unwind_ffi;
///
/// unsafe extern "C" fn my_callback(user_data: *mut c_void) {
///     catch_unwind_ffi(|| {
///         // Rust code that might panic
///         let data = &mut *(user_data as *mut MyData);
///         data.process();
///     });
/// }
/// ```
///
/// # Safety
///
/// This function is safe to call, but it's typically used in unsafe contexts
/// (FFI callbacks). The closure must be UnwindSafe, which means it cannot
/// contain references to data that would be left in an inconsistent state
/// if a panic occurs.
pub fn catch_unwind_ffi<F, R>(f: F) -> Option<R>
where
    F: FnOnce() -> R + std::panic::UnwindSafe,
{
    match std::panic::catch_unwind(f) {
        Ok(result) => Some(result),
        Err(panic_info) => {
            // Log the panic for debugging
            if let Some(s) = panic_info.downcast_ref::<&str>() {
                log_error(&format!("Panic in FFI callback: {}", s));
            } else if let Some(s) = panic_info.downcast_ref::<String>() {
                log_error(&format!("Panic in FFI callback: {}", s));
            } else {
                log_error("Panic in FFI callback: unknown panic payload");
            }
            None
        }
    }
}

/// Logs an error message for debugging.
///
/// This function logs errors to help with debugging VSTGUI integration issues.
/// In debug builds, it prints to stderr. In release builds, it uses the
/// nih_plug logging system if available.
///
/// # Arguments
///
/// * `message` - The error message to log
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::error::log_error;
///
/// if ptr.is_null() {
///     log_error("Received null pointer from VSTGUI");
///     return Err(VSTGUIError::NullPointer);
/// }
/// ```
pub fn log_error(message: &str) {
    #[cfg(debug_assertions)]
    {
        eprintln!("[VSTGUI Error] {}", message);
    }

    #[cfg(not(debug_assertions))]
    {
        // In release builds, use nih_plug's logging if available
        // For now, we'll use eprintln as a fallback
        // TODO: Integrate with nih_plug's logging system
        eprintln!("[VSTGUI Error] {}", message);
    }
}

/// Checks if a pointer is null and returns an error if it is.
///
/// This is a convenience function for the common pattern of checking for
/// null pointers at FFI boundaries.
///
/// # Arguments
///
/// * `ptr` - The pointer to check
/// * `context` - A description of what the pointer represents (for error messages)
///
/// # Returns
///
/// * `Ok(())` - If the pointer is not null
/// * `Err(VSTGUIError::NullPointer)` - If the pointer is null
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::error::{check_null_ptr, Result};
///
/// fn create_view(ptr: *mut ffi::View) -> Result<View> {
///     check_null_ptr(ptr, "view pointer")?;
///     // ... rest of the function
/// }
/// ```
pub fn check_null_ptr<T>(ptr: *const T, context: &str) -> Result<()> {
    if ptr.is_null() {
        log_error(&format!("Null pointer encountered: {}", context));
        Err(VSTGUIError::NullPointer)
    } else {
        Ok(())
    }
}

/// Checks if a mutable pointer is null and returns an error if it is.
///
/// This is a convenience function for the common pattern of checking for
/// null pointers at FFI boundaries.
///
/// # Arguments
///
/// * `ptr` - The pointer to check
/// * `context` - A description of what the pointer represents (for error messages)
///
/// # Returns
///
/// * `Ok(())` - If the pointer is not null
/// * `Err(VSTGUIError::NullPointer)` - If the pointer is null
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::error::{check_null_ptr_mut, Result};
///
/// fn modify_view(ptr: *mut ffi::View) -> Result<()> {
///     check_null_ptr_mut(ptr, "view pointer")?;
///     // ... rest of the function
/// }
/// ```
pub fn check_null_ptr_mut<T>(ptr: *mut T, context: &str) -> Result<()> {
    if ptr.is_null() {
        log_error(&format!("Null pointer encountered: {}", context));
        Err(VSTGUIError::NullPointer)
    } else {
        Ok(())
    }
}

/// Wraps an FFI call with null pointer checking and error logging.
///
/// This macro simplifies the common pattern of calling an FFI function,
/// checking if the result is null, and returning an appropriate error.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::ffi_call;
///
/// let frame = ffi_call!(
///     ffi::vstgui_frame_new(rect, system_window),
///     "frame creation"
/// )?;
/// ```
#[macro_export]
macro_rules! ffi_call {
    ($call:expr, $context:expr) => {{
        let result = unsafe { $call };
        if result.is_null() {
            $crate::error::log_error(&format!("FFI call failed: {}", $context));
            Err($crate::error::VSTGUIError::OperationFailed($context.to_string()))
        } else {
            Ok(result)
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        assert_eq!(
            VSTGUIError::NullPointer.to_string(),
            "Null pointer encountered"
        );
        assert_eq!(
            VSTGUIError::InvalidHandle.to_string(),
            "Invalid handle provided"
        );
        assert_eq!(
            VSTGUIError::CreationFailed.to_string(),
            "Failed to create VSTGUI object"
        );
        assert_eq!(
            VSTGUIError::OperationFailed("test".to_string()).to_string(),
            "Operation failed: test"
        );
        assert_eq!(
            VSTGUIError::PlatformError("Win32 error 123".to_string()).to_string(),
            "Platform error: Win32 error 123"
        );
        assert_eq!(
            VSTGUIError::WindowOpenFailed.to_string(),
            "Failed to open window"
        );
        assert_eq!(
            VSTGUIError::WindowCloseFailed.to_string(),
            "Failed to close window"
        );
        assert_eq!(VSTGUIError::InvalidView.to_string(), "Invalid view");
        assert_eq!(
            VSTGUIError::InvalidControl.to_string(),
            "Invalid control"
        );
        assert_eq!(
            VSTGUIError::ResourceLoadFailed("image.png".to_string()).to_string(),
            "Failed to load resource: image.png"
        );
        assert_eq!(
            VSTGUIError::InvalidParameter("size must be positive".to_string()).to_string(),
            "Invalid parameter: size must be positive"
        );
        assert_eq!(
            VSTGUIError::ThreadSafetyViolation.to_string(),
            "Thread safety violation: VSTGUI must be accessed from the main thread"
        );
    }

    #[test]
    fn test_error_equality() {
        assert_eq!(VSTGUIError::NullPointer, VSTGUIError::NullPointer);
        assert_eq!(VSTGUIError::InvalidHandle, VSTGUIError::InvalidHandle);
        assert_ne!(VSTGUIError::NullPointer, VSTGUIError::InvalidHandle);

        assert_eq!(
            VSTGUIError::OperationFailed("test".to_string()),
            VSTGUIError::OperationFailed("test".to_string())
        );
        assert_ne!(
            VSTGUIError::OperationFailed("test1".to_string()),
            VSTGUIError::OperationFailed("test2".to_string())
        );
    }

    #[test]
    fn test_error_is_error_trait() {
        // Verify that VSTGUIError implements std::error::Error
        fn assert_error<T: std::error::Error>() {}
        assert_error::<VSTGUIError>();
    }

    #[test]
    fn test_catch_unwind_ffi_success() {
        let result = catch_unwind_ffi(|| 42);
        assert_eq!(result, Some(42));
    }

    #[test]
    fn test_catch_unwind_ffi_panic() {
        let result = catch_unwind_ffi(|| {
            panic!("test panic");
        });
        assert_eq!(result, None);
    }

    #[test]
    fn test_catch_unwind_ffi_with_string_panic() {
        let result = catch_unwind_ffi(|| {
            panic!("test panic with string");
        });
        assert_eq!(result, None);
    }

    #[test]
    fn test_check_null_ptr_valid() {
        let value = 42;
        let ptr = &value as *const i32;
        assert!(check_null_ptr(ptr, "test pointer").is_ok());
    }

    #[test]
    fn test_check_null_ptr_null() {
        let ptr: *const i32 = std::ptr::null();
        let result = check_null_ptr(ptr, "test pointer");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), VSTGUIError::NullPointer);
    }

    #[test]
    fn test_check_null_ptr_mut_valid() {
        let mut value = 42;
        let ptr = &mut value as *mut i32;
        assert!(check_null_ptr_mut(ptr, "test pointer").is_ok());
    }

    #[test]
    fn test_check_null_ptr_mut_null() {
        let ptr: *mut i32 = std::ptr::null_mut();
        let result = check_null_ptr_mut(ptr, "test pointer");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), VSTGUIError::NullPointer);
    }

    #[test]
    fn test_result_type_alias() {
        // Verify that Result<T> works as expected
        fn returns_result() -> Result<i32> {
            Ok(42)
        }

        fn returns_error() -> Result<i32> {
            Err(VSTGUIError::CreationFailed)
        }

        assert_eq!(returns_result().unwrap(), 42);
        assert!(returns_error().is_err());
    }

    #[test]
    fn test_log_error() {
        // This test just ensures log_error doesn't panic
        log_error("test error message");
    }
}
