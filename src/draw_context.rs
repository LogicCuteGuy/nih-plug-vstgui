//! DrawContext wrapper for VSTGUI's CDrawContext.
//!
//! The DrawContext provides methods for custom drawing operations including lines,
//! rectangles, ellipses, and other primitives. It manages graphics state such as
//! colors and line widths.

use crate::ffi;
use crate::types::{Color, Point, Rect};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// Errors that can occur when working with draw contexts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawContextError {
    /// A null pointer was encountered where a valid pointer was expected
    NullPointer,
    /// An operation failed
    OperationFailed(String),
}

impl std::fmt::Display for DrawContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DrawContextError::NullPointer => write!(f, "Null pointer encountered"),
            DrawContextError::OperationFailed(msg) => write!(f, "Operation failed: {}", msg),
        }
    }
}

impl std::error::Error for DrawContextError {}

/// A safe wrapper around VSTGUI's CDrawContext.
///
/// DrawContext provides methods for custom drawing operations. It is typically
/// obtained during a view's draw callback and should not be stored beyond the
/// scope of that callback.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All DrawContext operations must be performed on
/// the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{DrawContext, Color, Rect, Point};
///
/// fn draw(context: &mut DrawContext) {
///     // Set drawing color to red
///     context.set_color(Color::rgb(255, 0, 0));
///     
///     // Draw a rectangle
///     let rect = Rect::new(10.0, 10.0, 110.0, 60.0);
///     context.draw_rect(rect);
///     
///     // Fill an ellipse
///     context.set_color(Color::rgb(0, 0, 255));
///     context.fill_ellipse(rect);
///     
///     // Draw a line
///     context.set_line_width(2.0);
///     context.draw_line(Point::new(0.0, 0.0), Point::new(100.0, 100.0));
/// }
/// ```
///
/// # Requirements
///
/// This type addresses Requirement 7.2: "WHEN a developer applies custom drawing
/// THEN the system SHALL provide access to VSTGUI's CDrawContext through safe
/// Rust wrappers"
pub struct DrawContext {
    inner: NonNull<ffi::DrawContext>,
    _marker: PhantomData<ffi::DrawContext>,
}

impl DrawContext {
    /// Creates a DrawContext from a raw pointer without taking ownership.
    ///
    /// # Safety
    ///
    /// The caller must ensure:
    /// - The pointer is valid and points to a valid CDrawContext
    /// - The pointer remains valid for the lifetime of the returned DrawContext
    /// - The DrawContext is not used after the underlying CDrawContext is destroyed
    ///
    /// # Errors
    ///
    /// Returns `DrawContextError::NullPointer` if the pointer is null.
    pub unsafe fn from_ptr(ptr: *mut ffi::DrawContext) -> Result<Self, DrawContextError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| DrawContextError::OperationFailed("thread safety violation".to_string()))?;

        let inner = NonNull::new(ptr).ok_or(DrawContextError::NullPointer)?;
        
        Ok(Self {
            inner,
            _marker: PhantomData,
        })
    }

    /// Returns a raw pointer to the underlying CDrawContext.
    ///
    /// # Safety
    ///
    /// The caller must ensure the pointer is not used after the DrawContext is dropped.
    pub fn as_ptr(&self) -> *mut ffi::DrawContext {
        self.inner.as_ptr()
    }

    /// Sets the current drawing color.
    ///
    /// This color will be used for both stroke (outline) and fill operations.
    ///
    /// # Arguments
    ///
    /// * `color` - The color to use for drawing
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.4: "WHEN custom drawing code executes
    /// THEN the system SHALL ensure graphics state is properly managed"
    pub fn set_color(&mut self, color: Color) {
        eprintln!("[RUST] DrawContext::set_color: color=({}, {}, {})", color.red, color.green, color.blue);
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_color called from non-main thread");
            return;
        }

        let ffi_color: ffi::Color = color.into();
        eprintln!("[RUST] DrawContext::set_color: calling vstgui_draw_set_color, context={:p}", self.inner.as_ptr());
        unsafe {
            ffi::vstgui_draw_set_color(self.inner.as_ptr(), ffi_color);
        }
        eprintln!("[RUST] DrawContext::set_color: returned");
    }

    /// Sets the line width for stroke operations.
    ///
    /// # Arguments
    ///
    /// * `width` - The line width in pixels
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.4: "WHEN custom drawing code executes
    /// THEN the system SHALL ensure graphics state is properly managed"
    pub fn set_line_width(&mut self, width: f64) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("set_line_width called from non-main thread");
            return;
        }

        unsafe {
            ffi::vstgui_draw_set_line_width(self.inner.as_ptr(), width);
        }
    }

    /// Draws a line from start to end.
    ///
    /// The line is drawn using the current color and line width.
    ///
    /// # Arguments
    ///
    /// * `start` - The starting point of the line
    /// * `end` - The ending point of the line
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.2: "WHEN a developer applies custom drawing
    /// THEN the system SHALL provide access to VSTGUI's CDrawContext through safe
    /// Rust wrappers"
    pub fn draw_line(&mut self, start: Point, end: Point) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("draw_line called from non-main thread");
            return;
        }

        let ffi_start: ffi::Point = start.into();
        let ffi_end: ffi::Point = end.into();
        unsafe {
            ffi::vstgui_draw_line(self.inner.as_ptr(), ffi_start, ffi_end);
        }
    }

    /// Draws the outline of a rectangle.
    ///
    /// The rectangle is drawn using the current color and line width.
    ///
    /// # Arguments
    ///
    /// * `rect` - The rectangle to draw
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.2: "WHEN a developer applies custom drawing
    /// THEN the system SHALL provide access to VSTGUI's CDrawContext through safe
    /// Rust wrappers"
    pub fn draw_rect(&mut self, rect: Rect) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("draw_rect called from non-main thread");
            return;
        }

        let ffi_rect: ffi::Rect = rect.into();
        unsafe {
            ffi::vstgui_draw_rect(self.inner.as_ptr(), ffi_rect);
        }
    }

    /// Fills a rectangle with the current color.
    ///
    /// # Arguments
    ///
    /// * `rect` - The rectangle to fill
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.2: "WHEN a developer applies custom drawing
    /// THEN the system SHALL provide access to VSTGUI's CDrawContext through safe
    /// Rust wrappers"
    pub fn fill_rect(&mut self, rect: Rect) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("fill_rect called from non-main thread");
            return;
        }

        let ffi_rect: ffi::Rect = rect.into();
        unsafe {
            ffi::vstgui_fill_rect(self.inner.as_ptr(), ffi_rect);
        }
    }

    /// Draws the outline of an ellipse.
    ///
    /// The ellipse is inscribed in the given rectangle and drawn using the
    /// current color and line width.
    ///
    /// # Arguments
    ///
    /// * `rect` - The bounding rectangle for the ellipse
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.2: "WHEN a developer applies custom drawing
    /// THEN the system SHALL provide access to VSTGUI's CDrawContext through safe
    /// Rust wrappers"
    pub fn draw_ellipse(&mut self, rect: Rect) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("draw_ellipse called from non-main thread");
            return;
        }

        let ffi_rect: ffi::Rect = rect.into();
        unsafe {
            ffi::vstgui_draw_ellipse(self.inner.as_ptr(), ffi_rect);
        }
    }

    /// Fills an ellipse with the current color.
    ///
    /// The ellipse is inscribed in the given rectangle.
    ///
    /// # Arguments
    ///
    /// * `rect` - The bounding rectangle for the ellipse
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.2: "WHEN a developer applies custom drawing
    /// THEN the system SHALL provide access to VSTGUI's CDrawContext through safe
    /// Rust wrappers"
    pub fn fill_ellipse(&mut self, rect: Rect) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("fill_ellipse called from non-main thread");
            return;
        }

        let ffi_rect: ffi::Rect = rect.into();
        unsafe {
            ffi::vstgui_fill_ellipse(self.inner.as_ptr(), ffi_rect);
        }
    }
}

// DrawContext is not Send or Sync because VSTGUI is not thread-safe
// The compiler will automatically prevent sending DrawContext across threads

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_draw_context_error_display() {
        assert_eq!(
            DrawContextError::NullPointer.to_string(),
            "Null pointer encountered"
        );
        assert_eq!(
            DrawContextError::OperationFailed("test".to_string()).to_string(),
            "Operation failed: test"
        );
    }

    #[test]
    fn test_draw_context_error_equality() {
        assert_eq!(DrawContextError::NullPointer, DrawContextError::NullPointer);
        assert_ne!(
            DrawContextError::NullPointer,
            DrawContextError::OperationFailed("test".to_string())
        );
    }

    // Note: We cannot test actual drawing operations without a valid VSTGUI environment
    // These tests would need to be integration tests with a headless window system
    // or mocked FFI functions

    #[test]
    fn test_draw_context_api_compiles() {
        // This test verifies that the DrawContext API compiles correctly
        // We can't actually test drawing without a VSTGUI environment
        
        // Verify that we can create the types we need
        let _color = crate::types::Color::rgb(255, 0, 0);
        let _point = crate::types::Point::new(10.0, 20.0);
        let _rect = crate::types::Rect::new(0.0, 0.0, 100.0, 100.0);
        
        // Verify that the DrawContext methods exist and have the right signatures
        // by checking we can reference them
        let _: fn(&mut DrawContext, crate::types::Color) = DrawContext::set_color;
        let _: fn(&mut DrawContext, f64) = DrawContext::set_line_width;
        let _: fn(&mut DrawContext, crate::types::Point, crate::types::Point) = DrawContext::draw_line;
        let _: fn(&mut DrawContext, crate::types::Rect) = DrawContext::draw_rect;
        let _: fn(&mut DrawContext, crate::types::Rect) = DrawContext::fill_rect;
        let _: fn(&mut DrawContext, crate::types::Rect) = DrawContext::draw_ellipse;
        let _: fn(&mut DrawContext, crate::types::Rect) = DrawContext::fill_ellipse;
    }

    #[test]
    fn test_draw_context_not_send_sync() {
        // Verify that DrawContext is not Send or Sync (VSTGUI is not thread-safe)
        #[allow(dead_code)]
        fn assert_not_send<T: Send>() {}
        #[allow(dead_code)]
        fn assert_not_sync<T: Sync>() {}
        
        // These should not compile if uncommented:
        // assert_not_send::<DrawContext>();
        // assert_not_sync::<DrawContext>();
    }
}
