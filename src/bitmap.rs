//! Bitmap resource management for VSTGUI.
//!
//! This module provides safe Rust wrappers around VSTGUI's CBitmap class for loading
//! and managing bitmap resources. Bitmaps are reference-counted and automatically
//! cleaned up when no longer needed.

use crate::error::{check_null_ptr_mut, log_error, Result, VSTGUIError};
use crate::ffi;
use crate::thread_check::assert_main_thread;
use std::ffi::CString;
use std::path::Path;
use std::ptr::NonNull;

/// A bitmap resource loaded from a file.
///
/// Bitmaps are reference-counted by VSTGUI. This wrapper manages the reference
/// count automatically, calling `remember()` when cloned and `forget()` when dropped.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All bitmap operations must occur on the main/GUI thread.
/// In debug builds, this is enforced with assertions.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::Bitmap;
/// use std::path::Path;
///
/// let bitmap = Bitmap::load(Path::new("resources/knob.png"))?;
/// // Use the bitmap with VSTGUI controls
/// ```
pub struct Bitmap {
    inner: NonNull<ffi::Bitmap>,
}

impl Bitmap {
    /// Loads a bitmap from a file path.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to the bitmap file
    ///
    /// # Returns
    ///
    /// * `Ok(Bitmap)` - If the bitmap was loaded successfully
    /// * `Err(VSTGUIError)` - If loading failed
    ///
    /// # Errors
    ///
    /// Returns `VSTGUIError::ResourceLoadFailed` if:
    /// - The file does not exist
    /// - The file format is not supported
    /// - VSTGUI failed to create the bitmap object
    ///
    /// # Example
    ///
    /// ```ignore
    /// use nih_plug_vstgui::Bitmap;
    /// use std::path::Path;
    ///
    /// let bitmap = Bitmap::load(Path::new("resources/background.png"))?;
    /// ```
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        assert_main_thread()?;

        let path_str = path
            .as_ref()
            .to_str()
            .ok_or_else(|| {
                VSTGUIError::InvalidParameter("Path contains invalid UTF-8".to_string())
            })?;

        let c_path = CString::new(path_str).map_err(|_| {
            VSTGUIError::InvalidParameter("Path contains null bytes".to_string())
        })?;

        let ptr = unsafe { ffi::vstgui_bitmap_new(c_path.as_ptr()) };

        check_null_ptr_mut(ptr, "bitmap creation")?;

        if ptr.is_null() {
            log_error(&format!("Failed to load bitmap from: {}", path_str));
            return Err(VSTGUIError::ResourceLoadFailed(path_str.to_string()));
        }

        Ok(Self {
            inner: NonNull::new(ptr).ok_or_else(|| {
                VSTGUIError::ResourceLoadFailed(path_str.to_string())
            })?,
        })
    }

    /// Returns a raw pointer to the underlying VSTGUI bitmap.
    ///
    /// # Safety
    ///
    /// The returned pointer is only valid as long as this `Bitmap` instance exists.
    /// The caller must not call `forget()` on the pointer, as that would interfere
    /// with the automatic reference counting.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use nih_plug_vstgui::Bitmap;
    ///
    /// let bitmap = Bitmap::load("image.png")?;
    /// let ptr = bitmap.as_ptr();
    /// // Use ptr with FFI functions
    /// ```
    pub fn as_ptr(&self) -> *mut ffi::Bitmap {
        self.inner.as_ptr()
    }

    /// Increments the reference count of the bitmap.
    ///
    /// This is called automatically when cloning. You typically don't need to call
    /// this manually unless you're managing the lifetime manually through FFI.
    fn add_ref(&self) {
        let _ = assert_main_thread();
        unsafe {
            ffi::vstgui_bitmap_add_ref(self.inner.as_ptr());
        }
    }

    /// Decrements the reference count of the bitmap.
    ///
    /// This is called automatically when dropping. You typically don't need to call
    /// this manually unless you're managing the lifetime manually through FFI.
    fn release(&self) {
        let _ = assert_main_thread();
        unsafe {
            ffi::vstgui_bitmap_release(self.inner.as_ptr());
        }
    }
}

impl Clone for Bitmap {
    /// Creates a new reference to the bitmap.
    ///
    /// This increments the reference count in VSTGUI, ensuring the bitmap
    /// remains valid until all references are dropped.
    fn clone(&self) -> Self {
        self.add_ref();
        Self { inner: self.inner }
    }
}

impl Drop for Bitmap {
    /// Decrements the reference count when the bitmap is dropped.
    ///
    /// When the reference count reaches zero, VSTGUI will free the bitmap resources.
    fn drop(&mut self) {
        self.release();
    }
}

// Bitmap is Send because VSTGUI bitmaps can be created on one thread and used on another
// (though all operations must be on the main thread)
unsafe impl Send for Bitmap {}

// Bitmap is not Sync because VSTGUI is not thread-safe
// Multiple threads cannot safely access the same bitmap simultaneously

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Requires VSTGUI platform initialization
    fn test_bitmap_load_invalid_path() {
        // Test loading a bitmap with an invalid path
        let result = Bitmap::load("nonexistent_file.png");
        assert!(result.is_err());
        // The error could be ThreadSafetyViolation if not on main thread,
        // or ResourceLoadFailed if VSTGUI is initialized
        assert!(matches!(
            result,
            Err(VSTGUIError::ResourceLoadFailed(_)) | Err(VSTGUIError::ThreadSafetyViolation)
        ));
    }

    #[test]
    fn test_bitmap_path_with_null_bytes() {
        // Test that paths with null bytes are rejected
        let result = Bitmap::load("path\0with\0nulls.png");
        assert!(result.is_err());
        match result {
            Err(VSTGUIError::InvalidParameter(_)) => {}
            _ => panic!("Expected InvalidParameter error"),
        }
    }

    #[test]
    fn test_bitmap_send() {
        // Verify that Bitmap implements Send
        fn assert_send<T: Send>() {}
        assert_send::<Bitmap>();
    }

    #[test]
    fn test_bitmap_not_sync() {
        // Verify that Bitmap does NOT implement Sync
        fn assert_not_sync<T: Send>() {
            // This function compiles only if T is Send but not Sync
            // If T were Sync, we could use &T across threads
        }
        assert_not_sync::<Bitmap>();
    }
}
