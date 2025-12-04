//! Custom view support for VSTGUI.
//!
//! This module provides the ability to create custom views with custom drawing
//! and event handling logic. Custom views can override the draw method to provide
//! custom rendering.

use crate::draw_context::DrawContext;
use crate::types::Rect;
use crate::view::View;
use std::os::raw::c_void;

/// Trait for custom view implementations.
///
/// Implement this trait to create custom views with custom drawing logic.
/// The draw method will be called whenever the view needs to be redrawn.
///
/// # Thread Safety
///
/// All methods must be called on the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{CustomViewHandler, DrawContext, Color, Rect};
///
/// struct MyCustomView {
///     background_color: Color,
/// }
///
/// impl CustomViewHandler for MyCustomView {
///     fn draw(&mut self, context: &mut DrawContext, rect: Rect) {
///         // Fill the background
///         context.set_color(self.background_color);
///         context.fill_rect(rect);
///         
///         // Draw some custom content
///         context.set_color(Color::rgb(255, 255, 255));
///         context.draw_line(
///             Point::new(rect.left, rect.top),
///             Point::new(rect.right, rect.bottom)
///         );
///     }
/// }
/// ```
///
/// # Requirements
///
/// This trait addresses Requirement 7.3: "WHEN a developer creates custom view
/// classes THEN the system SHALL support subclassing VSTGUI views from Rust"
pub trait CustomViewHandler: Send {
    /// Called when the view needs to be redrawn.
    ///
    /// # Arguments
    ///
    /// * `context` - The drawing context to use for rendering
    /// * `rect` - The rectangle that needs to be redrawn (may be smaller than the view)
    ///
    /// # Safety
    ///
    /// This method is called on the main/GUI thread.
    fn draw(&mut self, context: &mut DrawContext, rect: Rect);

    /// Called when the view size changes.
    ///
    /// Override this method to respond to size changes. The default implementation
    /// does nothing.
    ///
    /// # Arguments
    ///
    /// * `new_size` - The new size of the view
    ///
    /// # Safety
    ///
    /// This method is called on the main/GUI thread.
    fn on_size_changed(&mut self, _new_size: Rect) {
        // Default implementation does nothing
    }

    /// Called when a mouse button is pressed down.
    ///
    /// Return true if the event was handled, false otherwise.
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate of the mouse
    /// * `y` - Y coordinate of the mouse
    ///
    /// # Safety
    ///
    /// This method is called on the main/GUI thread.
    fn on_mouse_down(&mut self, _x: f64, _y: f64) -> bool {
        false // Default: not handled
    }

    /// Called when a mouse button is released.
    ///
    /// Return true if the event was handled, false otherwise.
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate of the mouse
    /// * `y` - Y coordinate of the mouse
    ///
    /// # Safety
    ///
    /// This method is called on the main/GUI thread.
    fn on_mouse_up(&mut self, _x: f64, _y: f64) -> bool {
        false // Default: not handled
    }

    /// Called when the mouse is moved or dragged.
    ///
    /// Return true if the event was handled, false otherwise.
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate of the mouse
    /// * `y` - Y coordinate of the mouse
    /// * `is_dragging` - True if a mouse button is currently pressed
    ///
    /// # Safety
    ///
    /// This method is called on the main/GUI thread.
    fn on_mouse_moved(&mut self, _x: f64, _y: f64, _is_dragging: bool) -> bool {
        false // Default: not handled
    }
}

/// A view that supports custom drawing through a handler.
///
/// CustomView wraps a regular View and adds support for custom drawing by
/// calling a user-provided handler during the draw cycle.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All CustomView operations must be performed on
/// the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{CustomView, CustomViewHandler, DrawContext, Color, Rect};
///
/// struct MyHandler {
///     color: Color,
/// }
///
/// impl CustomViewHandler for MyHandler {
///     fn draw(&mut self, context: &mut DrawContext, rect: Rect) {
///         context.set_color(self.color);
///         context.fill_rect(rect);
///     }
/// }
///
/// let handler = MyHandler { color: Color::rgb(255, 0, 0) };
/// let custom_view = CustomView::new(Rect::from_size(100.0, 100.0), Box::new(handler))?;
/// ```
///
/// # Requirements
///
/// This type addresses Requirement 7.3: "WHEN a developer creates custom view
/// classes THEN the system SHALL support subclassing VSTGUI views from Rust"
pub struct CustomView {
    view: View,
    // We keep the handler pointer here to ensure it stays alive
    _handler_ptr: *mut c_void,
}

impl CustomView {
    /// Creates a new custom view with the given size and handler.
    ///
    /// # Arguments
    ///
    /// * `size` - The initial size and position of the view
    /// * `handler` - The handler that will provide custom drawing logic
    ///
    /// # Errors
    ///
    /// Returns an error if the view could not be created.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    ///
    /// # Requirements
    ///
    /// This method addresses Requirement 7.3: "WHEN a developer creates custom view
    /// classes THEN the system SHALL support subclassing VSTGUI views from Rust"
    pub fn new(size: Rect, handler: Box<dyn CustomViewHandler>) -> Result<Self, crate::view::ViewError> {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        crate::thread_check::assert_main_thread()
            .map_err(|_| crate::view::ViewError::OperationFailed("thread safety violation".to_string()))?;

        // Double-box the handler to create a thin pointer that can pass through C FFI
        // Box<dyn Trait> is a fat pointer (data + vtable), which cannot pass through void*
        // So we box it again to get a thin pointer to the fat pointer
        let handler_ptr = Box::into_raw(Box::new(handler)) as *mut c_void;

        let ffi_rect: crate::ffi::Rect = size.into();
        
        // Create the custom view with the draw callback
        let ptr = unsafe {
            crate::ffi::vstgui_custom_view_new(
                ffi_rect,
                handler_ptr,
                Some(vstgui_custom_view_draw),
            )
        };
        
        if ptr.is_null() {
            // Clean up the double-boxed handler if view creation failed
            unsafe {
                let _ = Box::from_raw(handler_ptr as *mut Box<Box<dyn CustomViewHandler>>);
            }
            crate::error::log_error("Failed to create custom view: vstgui_custom_view_new returned null");
            return Err(crate::view::ViewError::CreationFailed);
        }
        
        // Set up mouse event callbacks
        unsafe {
            crate::ffi::vstgui_custom_view_set_mouse_callbacks(
                ptr,
                handler_ptr,
                Some(vstgui_custom_view_mouse_down),
                Some(vstgui_custom_view_mouse_up),
                Some(vstgui_custom_view_mouse_moved),
            );
        }
        
        // Create a View wrapper from the pointer
        let view = unsafe { View::from_ptr(ptr)? };
        
        Ok(Self {
            view,
            _handler_ptr: handler_ptr,
        })
    }

    /// Returns a reference to the underlying view.
    ///
    /// This allows access to standard view operations like setting visibility,
    /// enabling mouse events, etc.
    pub fn view(&self) -> &View {
        &self.view
    }

    /// Returns a mutable reference to the underlying view.
    ///
    /// This allows access to standard view operations like setting visibility,
    /// enabling mouse events, etc.
    pub fn view_mut(&mut self) -> &mut View {
        &mut self.view
    }

    /// Triggers a redraw of the view.
    ///
    /// This will cause the handler's draw method to be called on the next update cycle.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn invalidate(&mut self) {
        self.view.invalid();
    }

    /// Sets the size of the view.
    ///
    /// # Arguments
    ///
    /// * `size` - The new size and position
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn set_size(&mut self, size: Rect) {
        self.view.set_view_size(size);
        
        // Notify the handler of the size change
        if !self._handler_ptr.is_null() {
            unsafe {
                let handler_box = &mut *(self._handler_ptr as *mut Box<Box<dyn CustomViewHandler>>);
                handler_box.as_mut().on_size_changed(size);
            }
        }
    }

    /// Gets the current size of the view.
    ///
    /// # Returns
    ///
    /// The current view size and position as a `Rect`.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn get_size(&self) -> Rect {
        self.view.get_view_size()
    }
}

impl Drop for CustomView {
    fn drop(&mut self) {
        // Clean up the double-boxed handler
        if !self._handler_ptr.is_null() {
            unsafe {
                let _ = Box::from_raw(self._handler_ptr as *mut Box<Box<dyn CustomViewHandler>>);
            }
        }
    }
}

// CustomView is not Send or Sync because VSTGUI is not thread-safe
// The compiler will automatically prevent sending CustomView across threads

/// C callback for custom view drawing.
///
/// This function is called from C++ when a custom view needs to be redrawn.
/// It retrieves the Rust handler and calls its draw method.
///
/// # Safety
///
/// This function must only be called from VSTGUI's draw cycle with valid pointers.
#[no_mangle]
pub unsafe extern "C" fn vstgui_custom_view_draw(
    user_data: *mut c_void,
    context: *mut crate::ffi::DrawContext,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
) {
    // Catch any panics to prevent unwinding into C++
    let _ = std::panic::catch_unwind(|| {
        eprintln!("[RUST] vstgui_custom_view_draw: entry, user_data={:p}, context={:p}", user_data, context);
        if user_data.is_null() || context.is_null() {
            crate::error::log_error("vstgui_custom_view_draw: null pointer");
            return;
        }

        // Extra safety: validate user_data alignment and rule out obvious sentinels
        let ud_addr = user_data as usize;
        let required_align = std::mem::align_of::<Box<dyn CustomViewHandler>>();
        if ud_addr % required_align != 0 {
            crate::error::log_error(&format!(
                "vstgui_custom_view_draw: misaligned user_data {:p} (align {}), skipping draw",
                user_data, required_align
            ));
            return;
        }
        if ud_addr <= 0xFF {
            crate::error::log_error(&format!(
                "vstgui_custom_view_draw: suspicious small user_data value {:p}, skipping draw",
                user_data
            ));
            return;
        }

        eprintln!("[RUST] vstgui_custom_view_draw: dereferencing handler_box...");
        // SAFETY: The caller guarantees these pointers are valid and alignment was checked above
        // We double-boxed the handler, but user_data stores a thin pointer to Box<dyn Trait>
        let handler_box = unsafe { &mut *(user_data as *mut Box<dyn CustomViewHandler>) };
        eprintln!("[RUST] vstgui_custom_view_draw: getting handler from box...");
        // Dereference the outer Box to get the inner Box<dyn Trait>
        let handler = &mut **handler_box;
        eprintln!("[RUST] vstgui_custom_view_draw: handler obtained, creating DrawContext...");
        
        let mut draw_context = match unsafe { DrawContext::from_ptr(context) } {
            Ok(ctx) => ctx,
            Err(e) => {
                crate::error::log_error(&format!("Failed to create DrawContext: {}", e));
                return;
            }
        };

        eprintln!("[RUST] vstgui_custom_view_draw: calling handler.draw...");
        let rect = Rect::new(left, top, right, bottom);
        handler.draw(&mut draw_context, rect);
        eprintln!("[RUST] vstgui_custom_view_draw: handler.draw completed");
    });
}

/// C callback for mouse down events from VSTGUI custom views.
///
/// Returns 1 if the event was handled, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn vstgui_custom_view_mouse_down(
    user_data: *mut c_void,
    x: f64,
    y: f64,
) -> i32 {
    std::panic::catch_unwind(|| {
        if user_data.is_null() {
            return 0;
        }
        let handler_box = unsafe { &mut *(user_data as *mut Box<dyn CustomViewHandler>) };
        let handler = &mut **handler_box;
        if handler.on_mouse_down(x, y) { 1 } else { 0 }
    }).unwrap_or(0)
}

/// C callback for mouse up events from VSTGUI custom views.
///
/// Returns 1 if the event was handled, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn vstgui_custom_view_mouse_up(
    user_data: *mut c_void,
    x: f64,
    y: f64,
) -> i32 {
    std::panic::catch_unwind(|| {
        if user_data.is_null() {
            return 0;
        }
        let handler_box = unsafe { &mut *(user_data as *mut Box<dyn CustomViewHandler>) };
        let handler = &mut **handler_box;
        if handler.on_mouse_up(x, y) { 1 } else { 0 }
    }).unwrap_or(0)
}

/// C callback for mouse moved/dragged events from VSTGUI custom views.
///
/// Returns 1 if the event was handled, 0 otherwise.
#[no_mangle]
pub unsafe extern "C" fn vstgui_custom_view_mouse_moved(
    user_data: *mut c_void,
    x: f64,
    y: f64,
    is_dragging: i32,
) -> i32 {
    std::panic::catch_unwind(|| {
        if user_data.is_null() {
            return 0;
        }
        let handler_box = unsafe { &mut *(user_data as *mut Box<dyn CustomViewHandler>) };
        let handler = &mut **handler_box;
        if handler.on_mouse_moved(x, y, is_dragging != 0) { 1 } else { 0 }
    }).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestHandler {
        draw_called: bool,
        size_changed_called: bool,
    }

    impl CustomViewHandler for TestHandler {
        fn draw(&mut self, _context: &mut DrawContext, _rect: Rect) {
            self.draw_called = true;
        }

        fn on_size_changed(&mut self, _new_size: Rect) {
            self.size_changed_called = true;
        }
    }

    #[test]
    fn test_custom_view_handler_trait() {
        // Test that we can create a handler
        let handler = TestHandler {
            draw_called: false,
            size_changed_called: false,
        };

        // Verify initial state
        assert!(!handler.draw_called);
        assert!(!handler.size_changed_called);

        // Note: We can't actually call draw without a valid DrawContext
        // which requires a VSTGUI environment
    }

    #[test]
    fn test_custom_view_handler_is_send() {
        // Verify that CustomViewHandler requires Send
        fn assert_send<T: Send>() {}
        assert_send::<Box<dyn CustomViewHandler>>();
    }
}
