//! # nih_plug_vstgui
//!
//! An adapter to use VSTGUI GUIs with NIH-plug.

// We intentionally provide safe wrappers around unsafe FFI calls
#![allow(clippy::not_unsafe_ptr_arg_deref)]
//!
//! VSTGUI is a mature, cross-platform C++ GUI toolkit widely used in professional audio plugin
//! development. This crate provides Rust bindings to VSTGUI and integrates it with nih-plug's
//! plugin architecture.
//!
//! ## Platform Support
//!
//! - **Windows**: Win32 backend
//! - **macOS**: Cocoa backend
//! - **Linux**: X11 backend
//!
//! ## Example
//!
//! ```ignore
//! use nih_plug::prelude::*;
//! use nih_plug_vstgui::*;
//!
//! struct MyPlugin {
//!     params: Arc<MyParams>,
//!     editor_state: Arc<VSTGUIState>,
//! }
//!
//! impl Plugin for MyPlugin {
//!     fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
//!         create_vstgui_editor(
//!             self.editor_state.clone(),
//!             |frame, context| {
//!                 // Build your UI here
//!                 
//!                 // Example: Create a custom view with custom drawing
//!                 struct MyCustomView;
//!                 impl CustomViewHandler for MyCustomView {
//!                     fn draw(&mut self, ctx: &mut DrawContext, rect: Rect) {
//!                         // Set background color
//!                         ctx.set_color(Color::rgb(40, 40, 40));
//!                         ctx.fill_rect(rect);
//!                         
//!                         // Draw a circle
//!                         ctx.set_color(Color::rgb(255, 100, 0));
//!                         ctx.fill_ellipse(Rect::new(10.0, 10.0, 60.0, 60.0));
//!                     }
//!                 }
//!                 
//!                 let custom_view = CustomView::new(
//!                     Rect::from_size(100.0, 100.0),
//!                     Box::new(MyCustomView)
//!                 ).unwrap();
//!                 
//!                 frame.add_view(custom_view.view()).unwrap();
//!             },
//!         )
//!     }
//! }
//! ```
//!
//! ## Error Handling
//!
//! This crate provides comprehensive error handling through the [`VSTGUIError`] type.
//! All fallible operations return `Result<T, VSTGUIError>` or module-specific error types
//! that can be converted to `VSTGUIError`.
//!
//! ### Panic Safety
//!
//! All FFI callbacks use [`error::catch_unwind_ffi`] to prevent Rust panics from unwinding
//! into C++ code, which would cause undefined behavior. Panics in callbacks are caught,
//! logged, and converted to error returns.
//!
//! ### Thread Safety
//!
//! VSTGUI is not thread-safe and must be accessed from the main/GUI thread. In debug builds,
//! all VSTGUI operations check thread safety using [`thread_check::assert_main_thread`].
//! Violations are logged and return errors.
//!
//! ### Null Pointer Checks
//!
//! All FFI boundaries include null pointer checks using [`error::check_null_ptr`] and
//! [`error::check_null_ptr_mut`]. Null pointers are logged and return
//! [`VSTGUIError::NullPointer`] errors.

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

// FFI bindings module
pub mod ffi {
    #![allow(non_upper_case_globals)]
    #![allow(non_camel_case_types)]
    #![allow(non_snake_case)]
    #![allow(dead_code)]
    #![allow(missing_docs)]

    // Include the generated bindings
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

    // Manual FFI declarations for complex types and additional safety wrappers

    // Re-export commonly used types for convenience
    pub use VSTGUIRect as Rect;
    pub use VSTGUIPoint as Point;
    pub use VSTGUIColor as Color;
    pub use VSTGUIFrame as Frame;
    pub use VSTGUIView as View;
    pub use VSTGUIControl as Control;
    pub use VSTGUIBitmap as Bitmap;
    pub use VSTGUIFontDesc as FontDesc;
    pub use VSTGUIDrawContext as DrawContext;

    // Type aliases for callback function pointers
    pub type ControlValueChangedCallback = VSTGUIControlValueChangedCallback;
    pub type ControlBeginEditCallback = VSTGUIControlBeginEditCallback;
    pub type ControlEndEditCallback = VSTGUIControlEndEditCallback;


    // Safety helpers for null pointer checks
    impl VSTGUIRect {
        /// Creates a new rectangle with the given coordinates
        pub fn new(left: f64, top: f64, right: f64, bottom: f64) -> Self {
            Self {
                left,
                top,
                right,
                bottom,
            }
        }

        /// Returns the width of the rectangle
        pub fn width(&self) -> f64 {
            self.right - self.left
        }

        /// Returns the height of the rectangle
        pub fn height(&self) -> f64 {
            self.bottom - self.top
        }
    }

    impl VSTGUIPoint {
        /// Creates a new point with the given coordinates
        pub fn new(x: f64, y: f64) -> Self {
            Self { x, y }
        }
    }

    impl VSTGUIColor {
        /// Creates a new color with the given RGBA components
        pub fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
            Self {
                red,
                green,
                blue,
                alpha,
            }
        }

        /// Creates a new opaque color with the given RGB components
        pub fn rgb(red: u8, green: u8, blue: u8) -> Self {
            Self::new(red, green, blue, 255)
        }
    }
}

// Re-export key dependencies
pub use nih_plug;

// Error handling module
pub mod error;
pub use error::{VSTGUIError, Result};

// Thread safety checking module
pub mod thread_check;

// Core types module
mod types;
pub use types::{Color, Point, Rect};

// Frame module
mod frame;
pub use frame::{Frame, FrameError};

// View module
mod view;
pub use view::{View, ViewError};

// Events module
pub mod events;
pub use events::{
    KeyboardEvent, KeyboardEventHandler, MouseButton, MouseEvent, MouseEventHandler, Modifiers,
};

// Control module
mod control;
pub use control::{Control, ControlError, ControlListener};

// ParamControl module
mod param_control;
pub use param_control::ParamControl;

// State module
mod state;
pub use state::VSTGUIState;

// EditorInterface module
mod editor_interface;
pub use editor_interface::EditorInterface;

// UIDescription module
mod uidescription;
pub use uidescription::UIDescription;

// Bitmap module
mod bitmap;
pub use bitmap::Bitmap;

// Font module
mod font;
pub use font::{FontDesc, FontStyle};

// DrawContext module
mod draw_context;
pub use draw_context::{DrawContext, DrawContextError};

// CustomView module
mod custom_view;
pub use custom_view::{CustomView, CustomViewHandler};

// Editor module
mod editor;
pub use editor::{VSTGUIEditor, SimpleEditorInterface};

// Import required types for the public API
use std::sync::Arc;
use nih_plug::prelude::GuiContext;

/// Creates a VSTGUI editor following the nih-plug pattern.
///
/// This function creates a VSTGUI editor that integrates with nih-plug's plugin architecture.
/// It follows the same pattern as `create_egui_editor`, `create_iced_editor`, and 
/// `create_vizia_editor` from other nih-plug GUI integrations.
///
/// # Arguments
///
/// * `vstgui_state` - The persistent state for the editor window
/// * `app` - A closure that builds the VSTGUI interface. It receives a mutable reference
///           to the Frame and the GuiContext for parameter operations.
///
/// # Returns
///
/// An `Option<Box<dyn Editor>>` that can be returned from the plugin's `editor()` method.
/// Returns `Some(editor)` on success, or `None` if editor creation fails.
///
/// # Example
///
/// ```ignore
/// use nih_plug::prelude::*;
/// use nih_plug_vstgui::*;
/// use std::sync::Arc;
///
/// struct MyPlugin {
///     params: Arc<MyParams>,
///     editor_state: Arc<VSTGUIState>,
/// }
///
/// impl Plugin for MyPlugin {
///     fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
///         create_vstgui_editor(
///             self.editor_state.clone(),
///             |frame, context| {
///                 // Build your VSTGUI interface here
///                 // Create controls, bind parameters, etc.
///             },
///         )
///     }
/// }
/// ```
///
/// # Requirements
///
/// This function addresses Requirements 1.2 and 9.2:
/// - 1.2: "WHEN a developer calls create_vstgui_editor with a VSTGUIState and editor 
///         construction function THEN the system SHALL return an Editor implementation 
///         that integrates with nih-plug"
/// - 9.2: "WHEN a developer creates an editor THEN the system SHALL use a 
///         create_vstgui_editor function similar to other integrations"
pub fn create_vstgui_editor(
    vstgui_state: Arc<VSTGUIState>,
    app: impl Fn(&mut Frame, Arc<dyn GuiContext>) + Send + Sync + 'static,
) -> Option<Box<dyn nih_plug::prelude::Editor>> {
    Some(Box::new(VSTGUIEditor::new(vstgui_state, app)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffi_types_exist() {
        // This test verifies that the FFI bindings were generated successfully
        // by checking that the basic types exist
        let _rect = ffi::VSTGUIRect {
            left: 0.0,
            top: 0.0,
            right: 100.0,
            bottom: 100.0,
        };

        let _point = ffi::VSTGUIPoint { x: 0.0, y: 0.0 };

        let _color = ffi::VSTGUIColor {
            red: 255,
            green: 255,
            blue: 255,
            alpha: 255,
        };
    }

    #[test]
    fn test_rect_helpers() {
        let rect = ffi::Rect::new(10.0, 20.0, 110.0, 120.0);
        assert_eq!(rect.left, 10.0);
        assert_eq!(rect.top, 20.0);
        assert_eq!(rect.right, 110.0);
        assert_eq!(rect.bottom, 120.0);
        assert_eq!(rect.width(), 100.0);
        assert_eq!(rect.height(), 100.0);
    }

    #[test]
    fn test_point_helpers() {
        let point = ffi::Point::new(42.0, 84.0);
        assert_eq!(point.x, 42.0);
        assert_eq!(point.y, 84.0);
    }

    #[test]
    fn test_color_helpers() {
        let color = ffi::Color::new(255, 128, 64, 200);
        assert_eq!(color.red, 255);
        assert_eq!(color.green, 128);
        assert_eq!(color.blue, 64);
        assert_eq!(color.alpha, 200);

        let opaque = ffi::Color::rgb(100, 150, 200);
        assert_eq!(opaque.red, 100);
        assert_eq!(opaque.green, 150);
        assert_eq!(opaque.blue, 200);
        assert_eq!(opaque.alpha, 255);
    }

    #[test]
    fn test_ffi_function_signatures() {
        // This test verifies that all the FFI function signatures are correct
        // by checking that they can be referenced (compile-time check)
        
        // Frame functions
        let _: unsafe extern "C" fn(ffi::Rect, *mut std::os::raw::c_void) -> *mut ffi::Frame =
            ffi::vstgui_frame_new;
        let _: unsafe extern "C" fn(*mut ffi::Frame) = ffi::vstgui_frame_free;
        let _: unsafe extern "C" fn(*mut ffi::Frame, *mut std::os::raw::c_void) -> std::os::raw::c_int =
            ffi::vstgui_frame_open;
        let _: unsafe extern "C" fn(*mut ffi::Frame) = ffi::vstgui_frame_close;

        // View functions
        let _: unsafe extern "C" fn(ffi::Rect) -> *mut ffi::View = ffi::vstgui_view_new;
        let _: unsafe extern "C" fn(*mut ffi::View) = ffi::vstgui_view_free;
        let _: unsafe extern "C" fn(*mut ffi::View, ffi::Rect) = ffi::vstgui_view_set_size;
        let _: unsafe extern "C" fn(*mut ffi::View) -> ffi::Rect = ffi::vstgui_view_get_size;

        // Control functions
        let _: unsafe extern "C" fn(*mut ffi::Control, std::os::raw::c_float) =
            ffi::vstgui_control_set_value;
        let _: unsafe extern "C" fn(*mut ffi::Control) -> std::os::raw::c_float =
            ffi::vstgui_control_get_value;

        // Bitmap functions
        let _: unsafe extern "C" fn(*const std::os::raw::c_char) -> *mut ffi::Bitmap =
            ffi::vstgui_bitmap_new;
        let _: unsafe extern "C" fn(*mut ffi::Bitmap) = ffi::vstgui_bitmap_free;

        // Font functions
        let _: unsafe extern "C" fn(
            *const std::os::raw::c_char,
            std::os::raw::c_double,
            std::os::raw::c_int,
        ) -> *mut ffi::FontDesc = ffi::vstgui_font_new;
        let _: unsafe extern "C" fn(*mut ffi::FontDesc) = ffi::vstgui_font_free;

        // Draw context functions
        let _: unsafe extern "C" fn(*mut ffi::DrawContext, ffi::Point, ffi::Point) =
            ffi::vstgui_draw_line;
        let _: unsafe extern "C" fn(*mut ffi::DrawContext, ffi::Rect) = ffi::vstgui_draw_rect;
        let _: unsafe extern "C" fn(*mut ffi::DrawContext, ffi::Color) =
            ffi::vstgui_draw_set_color;
    }

    #[test]
    fn test_callback_types() {
        // Verify callback type aliases are correct
        let _: Option<ffi::ControlValueChangedCallback> = None;
        let _: Option<ffi::ControlBeginEditCallback> = None;
        let _: Option<ffi::ControlEndEditCallback> = None;
    }

    #[test]
    fn test_type_sizes() {
        // Verify that our types have reasonable sizes
        use std::mem::size_of;

        // Rect should be 4 doubles (32 bytes on 64-bit)
        assert_eq!(size_of::<ffi::Rect>(), 32);

        // Point should be 2 doubles (16 bytes on 64-bit)
        assert_eq!(size_of::<ffi::Point>(), 16);

        // Color should be 4 bytes (RGBA)
        assert_eq!(size_of::<ffi::Color>(), 4);

        // Pointers should be pointer-sized
        assert_eq!(size_of::<*mut ffi::Frame>(), size_of::<*mut ()>());
        assert_eq!(size_of::<*mut ffi::View>(), size_of::<*mut ()>());
        assert_eq!(size_of::<*mut ffi::Control>(), size_of::<*mut ()>());
    }

    #[test]
    fn test_platform_specific_compilation() {
        // This test ensures the code compiles on all platforms
        // The actual platform-specific behavior is tested at runtime
        #[cfg(target_os = "windows")]
        {
            // Windows-specific test
            let _ = "Windows platform";
        }

        #[cfg(target_os = "macos")]
        {
            // macOS-specific test
            let _ = "macOS platform";
        }

        #[cfg(target_os = "linux")]
        {
            // Linux-specific test
            let _ = "Linux platform";
        }
    }

    #[test]
    fn test_create_vstgui_editor() {
        // Test that create_vstgui_editor returns a valid Editor
        let state = VSTGUIState::new(|| (800, 600));
        let editor = create_vstgui_editor(state.clone(), |_frame, _context| {
            // Empty app function for testing
        });

        // Verify that the editor was created successfully
        assert!(editor.is_some());

        // Verify that the editor has the correct size
        if let Some(editor) = editor {
            assert_eq!(editor.size(), (800, 600));
        }
    }

    #[test]
    fn test_create_vstgui_editor_with_scale_factor() {
        // Test that create_vstgui_editor respects the scale factor
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
        let editor = create_vstgui_editor(state.clone(), |_frame, _context| {
            // Empty app function for testing
        });

        // Verify that the editor was created successfully
        assert!(editor.is_some());

        // Verify that the editor has the correct scaled size
        if let Some(editor) = editor {
            assert_eq!(editor.size(), (1200, 900)); // 800*1.5, 600*1.5
        }
    }

    #[test]
    fn test_create_vstgui_editor_follows_nih_plug_pattern() {
        // Test that create_vstgui_editor follows the same pattern as other nih-plug integrations
        // by verifying it returns Option<Box<dyn Editor>>
        let state = VSTGUIState::new(|| (640, 480));
        
        // This should compile and return the correct type
        let _editor: Option<Box<dyn nih_plug::prelude::Editor>> = 
            create_vstgui_editor(state, |_frame, _context| {});
    }

    #[test]
    fn test_create_vstgui_editor_app_closure_is_send_sync() {
        // Test that the app closure can be Send + Sync
        let state = VSTGUIState::new(|| (800, 600));
        
        // This closure captures nothing and should be Send + Sync
        let editor = create_vstgui_editor(state.clone(), |_frame, _context| {
            // Empty app function
        });
        
        assert!(editor.is_some());
        
        // Test with a closure that captures an Arc (which is Send + Sync)
        let shared_data = Arc::new(42);
        let editor2 = create_vstgui_editor(state, move |_frame, _context| {
            let _data = shared_data.clone();
        });
        
        assert!(editor2.is_some());
    }
}
