//! Frame wrapper for VSTGUI's CFrame.
//!
//! The Frame is the root container for a VSTGUI window. It manages the window lifecycle,
//! contains child views, and handles platform-specific window integration.

use crate::ffi;
use crate::types::Rect;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::sync::Once;

/// Ensures VSTGUI platform is initialized exactly once
static VSTGUI_INIT: Once = Once::new();

/// Errors that can occur when working with frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    /// A null pointer was encountered where a valid pointer was expected
    NullPointer,
    /// Failed to create the frame
    CreationFailed,
    /// Failed to open the frame window
    OpenFailed,
    /// An operation failed
    OperationFailed(String),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::NullPointer => write!(f, "Null pointer encountered"),
            FrameError::CreationFailed => write!(f, "Failed to create frame"),
            FrameError::OpenFailed => write!(f, "Failed to open frame window"),
            FrameError::OperationFailed(msg) => write!(f, "Operation failed: {}", msg),
        }
    }
}

impl std::error::Error for FrameError {}

/// A safe wrapper around VSTGUI's CFrame.
///
/// The Frame is the root container for a VSTGUI window. It manages the window lifecycle
/// and contains all child views. Frames must be created, opened, and properly closed
/// to ensure correct resource management.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All Frame operations must be performed on the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{Frame, Rect};
///
/// let size = Rect::from_size(800.0, 600.0);
/// let mut frame = Frame::new(size, std::ptr::null_mut())?;
/// frame.open(parent_window)?;
/// // ... use the frame ...
/// frame.close();
/// ```
pub struct Frame {
    inner: NonNull<ffi::Frame>,
    is_open: bool,
    _marker: PhantomData<ffi::Frame>,
}

impl Frame {
    /// Creates a new frame with the given size.
    ///
    /// # Arguments
    ///
    /// * `size` - The initial size of the frame
    /// * `system_window` - Platform-specific window handle (can be null for now)
    ///
    /// # Errors
    ///
    /// Returns `FrameError::CreationFailed` if the frame could not be created.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn new(size: Rect, _system_window: *mut c_void) -> Result<Self, FrameError> {
        // Initialize VSTGUI platform once
        VSTGUI_INIT.call_once(|| {
            unsafe {
                ffi::vstgui_init();
            }
        });

        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| FrameError::OperationFailed("thread safety violation".to_string()))?;

        let ffi_rect: ffi::Rect = size.into();
        
        // Don't pass system_window to frame constructor - it should only be passed to open()
        let ptr = unsafe { ffi::vstgui_frame_new(ffi_rect, std::ptr::null_mut()) };
        
        if ptr.is_null() {
            crate::error::log_error("Failed to create frame: vstgui_frame_new returned null");
            return Err(FrameError::CreationFailed);
        }
        
        let inner = NonNull::new(ptr).ok_or(FrameError::CreationFailed)?;
        
        Ok(Self {
            inner,
            is_open: false,
            _marker: PhantomData,
        })
    }

    /// Opens the frame window with the given parent window.
    ///
    /// # Arguments
    ///
    /// * `parent_window` - Platform-specific parent window handle
    ///
    /// # Errors
    ///
    /// Returns `FrameError::OpenFailed` if the window could not be opened.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn open(&mut self, parent_window: *mut c_void) -> Result<(), FrameError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| FrameError::OperationFailed("thread safety violation".to_string()))?;

        let result = unsafe { ffi::vstgui_frame_open(self.inner.as_ptr(), parent_window) };
        
        if result != 0 {
            self.is_open = true;
            Ok(())
        } else {
            crate::error::log_error("Failed to open frame window");
            Err(FrameError::OpenFailed)
        }
    }

    /// Closes the frame window.
    ///
    /// This should be called before the frame is dropped to ensure proper cleanup.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn close(&mut self) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("close called from non-main thread");
            return;
        }

        if self.is_open {
            unsafe {
                ffi::vstgui_frame_close(self.inner.as_ptr());
            }
            self.is_open = false;
        }
    }

    /// Adds a view to the frame.
    ///
    /// The frame takes ownership of the view and will manage its lifetime.
    ///
    /// # Arguments
    ///
    /// * `view` - The view to add (as a raw pointer for now)
    ///
    /// # Errors
    ///
    /// Returns `FrameError::NullPointer` if the view pointer is null.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn add_view(&mut self, view: *mut ffi::View) -> Result<(), FrameError> {
        eprintln!("[FRAME] add_view called with view pointer: {:p}", view);
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| FrameError::OperationFailed("thread safety violation".to_string()))?;

        if view.is_null() {
            crate::error::log_error("Attempted to add null view to frame");
            return Err(FrameError::NullPointer);
        }
        
        eprintln!("[FRAME] Calling vstgui_frame_add_view...");
        unsafe {
            ffi::vstgui_frame_add_view(self.inner.as_ptr(), view);
        }
        eprintln!("[FRAME] vstgui_frame_add_view returned successfully");
        
        Ok(())
    }

    /// Removes a view from the frame.
    ///
    /// # Arguments
    ///
    /// * `view` - The view to remove (as a raw pointer for now)
    ///
    /// # Errors
    ///
    /// Returns `FrameError::NullPointer` if the view pointer is null.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn remove_view(&mut self, view: *mut ffi::View) -> Result<(), FrameError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| FrameError::OperationFailed("thread safety violation".to_string()))?;

        if view.is_null() {
            return Err(FrameError::NullPointer);
        }
        
        unsafe {
            ffi::vstgui_frame_remove_view(self.inner.as_ptr(), view);
        }
        
        Ok(())
    }

    /// Sets the size of the frame.
    ///
    /// # Arguments
    ///
    /// * `width` - The new width in pixels
    /// * `height` - The new height in pixels
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_size(&mut self, width: f64, height: f64) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_size called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_frame_set_size(self.inner.as_ptr(), width, height);
        }
    }

    /// Gets the current size of the frame.
    ///
    /// # Returns
    ///
    /// The current frame size as a `Rect`.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_size(&self) -> Rect {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_size called from non-main thread");
            return Rect::new(0.0, 0.0, 0.0, 0.0);
        }

        let ffi_rect = unsafe { ffi::vstgui_frame_get_size(self.inner.as_ptr()) };
        ffi_rect.into()
    }

    /// Sets the zoom factor for the frame.
    ///
    /// The zoom factor scales the entire frame content. A factor of 1.0 is normal size,
    /// 2.0 is double size, etc.
    ///
    /// # Arguments
    ///
    /// * `factor` - The zoom factor (must be positive)
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_zoom(&mut self, factor: f64) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_zoom called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_frame_set_zoom(self.inner.as_ptr(), factor);
        }
    }

    /// Gets the current zoom factor.
    ///
    /// # Returns
    ///
    /// The current zoom factor.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_zoom(&self) -> f64 {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("get_zoom called from non-main thread");
            return 1.0;
        }

        unsafe { ffi::vstgui_frame_get_zoom(self.inner.as_ptr()) }
    }

    /// Marks the entire frame as needing redraw.
    ///
    /// This will cause the frame and all its views to be redrawn on the next update cycle.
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
            ffi::vstgui_frame_invalid(self.inner.as_ptr());
        }
    }

    /// Marks a specific rectangle as needing redraw.
    ///
    /// This is more efficient than invalidating the entire frame when only a small
    /// area needs to be redrawn.
    ///
    /// # Arguments
    ///
    /// * `rect` - The rectangle to invalidate
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn invalid_rect(&mut self, rect: Rect) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("invalid_rect called from non-main thread");
            return;
        }

        let ffi_rect: ffi::Rect = rect.into();
        unsafe {
            ffi::vstgui_frame_invalid_rect(self.inner.as_ptr(), ffi_rect);
        }
    }

    /// Returns a raw pointer to the underlying CFrame.
    ///
    /// # Safety
    ///
    /// The caller must ensure the pointer is not used after the Frame is dropped.
    pub fn as_ptr(&self) -> *mut ffi::Frame {
        self.inner.as_ptr()
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        // Close the frame if it's still open
        if self.is_open {
            unsafe {
                ffi::vstgui_frame_close(self.inner.as_ptr());
            }
        }
        // Always release the frame (calls forget() in C++ for reference counting)
        unsafe {
            ffi::vstgui_frame_free(self.inner.as_ptr());
        }
    }
}

// Frame is not Send or Sync because VSTGUI is not thread-safe
// The compiler will automatically prevent sending Frame across threads

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_error_display() {
        assert_eq!(
            FrameError::NullPointer.to_string(),
            "Null pointer encountered"
        );
        assert_eq!(
            FrameError::CreationFailed.to_string(),
            "Failed to create frame"
        );
        assert_eq!(
            FrameError::OpenFailed.to_string(),
            "Failed to open frame window"
        );
        assert_eq!(
            FrameError::OperationFailed("test".to_string()).to_string(),
            "Operation failed: test"
        );
    }

    #[test]
    fn test_frame_error_equality() {
        assert_eq!(FrameError::NullPointer, FrameError::NullPointer);
        assert_eq!(FrameError::CreationFailed, FrameError::CreationFailed);
        assert_ne!(FrameError::NullPointer, FrameError::CreationFailed);
    }

    // Note: We cannot test actual frame creation without a valid window system
    // These tests would need to be integration tests with a headless window system
    // or mocked FFI functions
}
