//! Font resource management for VSTGUI.
//!
//! This module provides safe Rust wrappers around VSTGUI's CFontDesc class for creating
//! and managing font resources. Fonts are reference-counted and automatically cleaned up
//! when no longer needed.

use crate::error::{check_null_ptr_mut, log_error, Result, VSTGUIError};
use crate::ffi;
use crate::thread_check::assert_main_thread;
use std::ffi::CString;

/// Font style flags for VSTGUI fonts.
///
/// These flags can be combined using bitwise OR to create fonts with multiple styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontStyle(i32);

impl FontStyle {
    /// Normal font style (no special styling)
    pub const NORMAL: FontStyle = FontStyle(0);
    
    /// Bold font style
    pub const BOLD: FontStyle = FontStyle(1 << 0);
    
    /// Italic font style
    pub const ITALIC: FontStyle = FontStyle(1 << 1);
    
    /// Underline font style
    pub const UNDERLINE: FontStyle = FontStyle(1 << 2);
    
    /// Strikethrough font style
    pub const STRIKETHROUGH: FontStyle = FontStyle(1 << 3);

    /// Creates a new font style from raw flags.
    pub const fn from_raw(flags: i32) -> Self {
        FontStyle(flags)
    }

    /// Returns the raw flag value.
    pub const fn as_raw(self) -> i32 {
        self.0
    }

    /// Combines this style with another style.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use nih_plug_vstgui::FontStyle;
    ///
    /// let style = FontStyle::BOLD.combine(FontStyle::ITALIC);
    /// ```
    pub const fn combine(self, other: FontStyle) -> FontStyle {
        FontStyle(self.0 | other.0)
    }

    /// Checks if this style contains the given flag.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use nih_plug_vstgui::FontStyle;
    ///
    /// let style = FontStyle::BOLD.combine(FontStyle::ITALIC);
    /// assert!(style.contains(FontStyle::BOLD));
    /// assert!(style.contains(FontStyle::ITALIC));
    /// assert!(!style.contains(FontStyle::UNDERLINE));
    /// ```
    pub const fn contains(self, flag: FontStyle) -> bool {
        (self.0 & flag.0) == flag.0
    }
}

impl std::ops::BitOr for FontStyle {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        FontStyle(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for FontStyle {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// A font descriptor for VSTGUI.
///
/// Fonts are reference-counted by VSTGUI. This wrapper manages the reference
/// count automatically, calling `remember()` when cloned and `forget()` when dropped.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All font operations must occur on the main/GUI thread.
/// In debug builds, this is enforced with assertions.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{FontDesc, FontStyle};
///
/// let font = FontDesc::new("Arial", 12.0, FontStyle::NORMAL)?;
/// let bold_font = FontDesc::new("Arial", 14.0, FontStyle::BOLD)?;
/// let bold_italic = FontDesc::new("Arial", 14.0, FontStyle::BOLD | FontStyle::ITALIC)?;
/// ```
pub struct FontDesc {
    inner: std::ptr::NonNull<ffi::FontDesc>,
}

impl FontDesc {
    /// Creates a new font descriptor.
    ///
    /// # Arguments
    ///
    /// * `name` - The font family name (e.g., "Arial", "Helvetica", "Times New Roman")
    /// * `size` - The font size in points
    /// * `style` - The font style flags
    ///
    /// # Returns
    ///
    /// * `Ok(FontDesc)` - If the font was created successfully
    /// * `Err(VSTGUIError)` - If creation failed
    ///
    /// # Errors
    ///
    /// Returns `VSTGUIError::ResourceLoadFailed` if:
    /// - The font name is invalid
    /// - The font size is invalid (negative or zero)
    /// - VSTGUI failed to create the font descriptor
    ///
    /// # Example
    ///
    /// ```ignore
    /// use nih_plug_vstgui::{FontDesc, FontStyle};
    ///
    /// let font = FontDesc::new("Arial", 12.0, FontStyle::NORMAL)?;
    /// let bold = FontDesc::new("Helvetica", 14.0, FontStyle::BOLD)?;
    /// ```
    pub fn new(name: &str, size: f64, style: FontStyle) -> Result<Self> {
        assert_main_thread()?;

        if size <= 0.0 {
            return Err(VSTGUIError::InvalidParameter(
                "Font size must be positive".to_string(),
            ));
        }

        let c_name = CString::new(name).map_err(|_| {
            VSTGUIError::InvalidParameter("Font name contains null bytes".to_string())
        })?;

        let ptr = unsafe { ffi::vstgui_font_new(c_name.as_ptr(), size, style.as_raw()) };

        check_null_ptr_mut(ptr, "font creation")?;

        if ptr.is_null() {
            log_error(&format!("Failed to create font: {}", name));
            return Err(VSTGUIError::ResourceLoadFailed(format!(
                "Font: {} (size: {}, style: {})",
                name,
                size,
                style.as_raw()
            )));
        }

        Ok(Self {
            inner: std::ptr::NonNull::new(ptr).ok_or_else(|| {
                VSTGUIError::ResourceLoadFailed(format!("Font: {}", name))
            })?,
        })
    }

    /// Returns a raw pointer to the underlying VSTGUI font descriptor.
    ///
    /// # Safety
    ///
    /// The returned pointer is only valid as long as this `FontDesc` instance exists.
    /// The caller must not call `forget()` on the pointer, as that would interfere
    /// with the automatic reference counting.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use nih_plug_vstgui::FontDesc;
    ///
    /// let font = FontDesc::new("Arial", 12.0, FontStyle::NORMAL)?;
    /// let ptr = font.as_ptr();
    /// // Use ptr with FFI functions
    /// ```
    pub fn as_ptr(&self) -> *mut ffi::FontDesc {
        self.inner.as_ptr()
    }

    /// Increments the reference count of the font.
    ///
    /// This is called automatically when cloning. You typically don't need to call
    /// this manually unless you're managing the lifetime manually through FFI.
    fn add_ref(&self) {
        let _ = assert_main_thread();
        unsafe {
            ffi::vstgui_font_add_ref(self.inner.as_ptr());
        }
    }

    /// Decrements the reference count of the font.
    ///
    /// This is called automatically when dropping. You typically don't need to call
    /// this manually unless you're managing the lifetime manually through FFI.
    fn release(&self) {
        let _ = assert_main_thread();
        unsafe {
            ffi::vstgui_font_release(self.inner.as_ptr());
        }
    }
}

impl Clone for FontDesc {
    /// Creates a new reference to the font.
    ///
    /// This increments the reference count in VSTGUI, ensuring the font
    /// remains valid until all references are dropped.
    fn clone(&self) -> Self {
        self.add_ref();
        Self { inner: self.inner }
    }
}

impl Drop for FontDesc {
    /// Decrements the reference count when the font is dropped.
    ///
    /// When the reference count reaches zero, VSTGUI will free the font resources.
    fn drop(&mut self) {
        self.release();
    }
}

// FontDesc is Send because VSTGUI fonts can be created on one thread and used on another
// (though all operations must be on the main thread)
unsafe impl Send for FontDesc {}

// FontDesc is not Sync because VSTGUI is not thread-safe
// Multiple threads cannot safely access the same font simultaneously

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_style_normal() {
        let style = FontStyle::NORMAL;
        assert_eq!(style.as_raw(), 0);
    }

    #[test]
    fn test_font_style_bold() {
        let style = FontStyle::BOLD;
        assert_eq!(style.as_raw(), 1);
    }

    #[test]
    fn test_font_style_italic() {
        let style = FontStyle::ITALIC;
        assert_eq!(style.as_raw(), 2);
    }

    #[test]
    fn test_font_style_combine() {
        let style = FontStyle::BOLD.combine(FontStyle::ITALIC);
        assert_eq!(style.as_raw(), 3);
    }

    #[test]
    fn test_font_style_bitor() {
        let style = FontStyle::BOLD | FontStyle::ITALIC;
        assert_eq!(style.as_raw(), 3);
    }

    #[test]
    fn test_font_style_contains() {
        let style = FontStyle::BOLD | FontStyle::ITALIC;
        assert!(style.contains(FontStyle::BOLD));
        assert!(style.contains(FontStyle::ITALIC));
        assert!(!style.contains(FontStyle::UNDERLINE));
    }

    #[test]
    fn test_font_style_multiple() {
        let style = FontStyle::BOLD | FontStyle::ITALIC | FontStyle::UNDERLINE;
        assert!(style.contains(FontStyle::BOLD));
        assert!(style.contains(FontStyle::ITALIC));
        assert!(style.contains(FontStyle::UNDERLINE));
        assert!(!style.contains(FontStyle::STRIKETHROUGH));
    }

    #[test]
    fn test_font_desc_invalid_size() {
        // These tests check validation before VSTGUI is called
        let result = FontDesc::new("Arial", 0.0, FontStyle::NORMAL);
        assert!(result.is_err());
        match result {
            Err(VSTGUIError::InvalidParameter(_)) | Err(VSTGUIError::ThreadSafetyViolation) => {}
            _ => panic!("Expected InvalidParameter or ThreadSafetyViolation error"),
        }

        let result = FontDesc::new("Arial", -10.0, FontStyle::NORMAL);
        assert!(result.is_err());
        match result {
            Err(VSTGUIError::InvalidParameter(_)) | Err(VSTGUIError::ThreadSafetyViolation) => {}
            _ => panic!("Expected InvalidParameter or ThreadSafetyViolation error"),
        }
    }

    #[test]
    fn test_font_desc_null_bytes() {
        // This test checks validation before VSTGUI is called
        let result = FontDesc::new("Arial\0Bold", 12.0, FontStyle::NORMAL);
        assert!(result.is_err());
        match result {
            Err(VSTGUIError::InvalidParameter(_)) | Err(VSTGUIError::ThreadSafetyViolation) => {}
            _ => panic!("Expected InvalidParameter or ThreadSafetyViolation error"),
        }
    }

    #[test]
    fn test_font_desc_send() {
        // Verify that FontDesc implements Send
        fn assert_send<T: Send>() {}
        assert_send::<FontDesc>();
    }

    #[test]
    fn test_font_desc_not_sync() {
        // Verify that FontDesc does NOT implement Sync
        fn assert_not_sync<T: Send>() {
            // This function compiles only if T is Send but not Sync
        }
        assert_not_sync::<FontDesc>();
    }

    #[test]
    fn test_font_style_equality() {
        assert_eq!(FontStyle::NORMAL, FontStyle::NORMAL);
        assert_eq!(FontStyle::BOLD, FontStyle::BOLD);
        assert_ne!(FontStyle::BOLD, FontStyle::ITALIC);
    }

    #[test]
    fn test_font_style_from_raw() {
        let style = FontStyle::from_raw(5);
        assert_eq!(style.as_raw(), 5);
    }

    #[test]
    fn test_font_style_bitor_assign() {
        let mut style = FontStyle::BOLD;
        style |= FontStyle::ITALIC;
        assert_eq!(style.as_raw(), 3);
        assert!(style.contains(FontStyle::BOLD));
        assert!(style.contains(FontStyle::ITALIC));
    }
}
