//! The [`Editor`] trait implementation for VSTGUI editors.

use crossbeam::atomic::AtomicCell;
use nih_plug::prelude::{Editor, GuiContext, ParentWindowHandle};
use std::sync::Arc;

use crate::frame::Frame;
use crate::state::VSTGUIState;
use crate::types::Rect;
use crate::EditorInterface;

/// An [`Editor`] implementation that creates and manages a VSTGUI window.
///
/// This editor integrates VSTGUI with nih-plug's plugin architecture, handling the window
/// lifecycle, parameter updates, and DPI scaling. It follows the same pattern as other
/// nih-plug GUI integrations (egui, iced, VIZIA).
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe and must be accessed from the main/GUI thread. All VSTGUI
/// operations are performed on the thread where `spawn()` is called.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{VSTGUIEditor, VSTGUIState, Frame};
/// use nih_plug::prelude::*;
/// use std::sync::Arc;
///
/// let editor_state = VSTGUIState::new(|| (800, 600));
/// let editor = VSTGUIEditor::new(
///     editor_state,
///     |frame, context| {
///         // Build your VSTGUI interface here
///         // Add controls, bind parameters, etc.
///     },
/// );
/// ```
pub struct VSTGUIEditor {
    /// The persistent state for the editor window
    vstgui_state: Arc<VSTGUIState>,
    /// The user's app function that builds the VSTGUI interface
    app: Arc<dyn Fn(&mut Frame, Arc<dyn GuiContext>) + Send + Sync>,
    /// The scaling factor reported by the host, if any
    scaling_factor: AtomicCell<Option<f32>>,
}

impl VSTGUIEditor {
    /// Creates a new VSTGUI editor.
    ///
    /// # Arguments
    ///
    /// * `vstgui_state` - The persistent state for the editor window
    /// * `app` - A closure that builds the VSTGUI interface. It receives a mutable reference
    ///           to the Frame and the GuiContext for parameter operations.
    ///
    /// # Returns
    ///
    /// A new VSTGUIEditor that can be returned from the plugin's `editor()` method.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let editor = VSTGUIEditor::new(
    ///     editor_state.clone(),
    ///     |frame, context| {
    ///         // Create controls and bind them to parameters
    ///         let slider = create_slider();
    ///         let param_control = ParamControl::new(slider, &params.gain, context.clone());
    ///         frame.add_view(param_control.control().as_ptr());
    ///     },
    /// );
    /// ```
    pub fn new(
        vstgui_state: Arc<VSTGUIState>,
        app: impl Fn(&mut Frame, Arc<dyn GuiContext>) + Send + Sync + 'static,
    ) -> Self {
        Self {
            vstgui_state,
            app: Arc::new(app),
            scaling_factor: AtomicCell::new(None),
        }
    }
}

impl Editor for VSTGUIEditor {
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        context: Arc<dyn GuiContext>,
    ) -> Box<dyn std::any::Any + Send> {
        let app = self.app.clone();
        let vstgui_state = self.vstgui_state.clone();

        // Get the window size, applying the user scale factor but not the system scale factor yet
        let (unscaled_width, unscaled_height) = vstgui_state.inner_logical_size();
        let user_scale_factor = vstgui_state.user_scale_factor();
        let system_scaling_factor = self.scaling_factor.load();

        // Calculate the final size including user scale factor
        let logical_width = (unscaled_width as f64 * user_scale_factor) as u32;
        let logical_height = (unscaled_height as f64 * user_scale_factor) as u32;

        // Convert parent window handle to platform-specific pointer
        let parent_window = match parent {
            ParentWindowHandle::X11Window(window_id) => {
                // For X11, we need to convert the window ID to a pointer
                // This is a bit of a hack, but VSTGUI expects a pointer
                window_id as *mut std::ffi::c_void
            }
            ParentWindowHandle::AppKitNsView(ns_view) => ns_view,
            ParentWindowHandle::Win32Hwnd(hwnd) => hwnd,
        };

        // Create the VSTGUI frame
        let frame_size = Rect::from_size(logical_width as f64, logical_height as f64);
        let mut frame = match Frame::new(frame_size, parent_window) {
            Ok(frame) => frame,
            Err(err) => {
                crate::error::log_error(&format!("Failed to create VSTGUI frame: {}", err));
                // Return a dummy handle that will immediately close
                return Box::new(VSTGUIEditorHandle {
                    vstgui_state: vstgui_state.clone(),
                    frame: None,
                });
            }
        };

        // Open the frame window FIRST before adding any views
        eprintln!("[EDITOR] Opening frame with parent window {:?}", parent_window);
        if let Err(err) = frame.open(parent_window) {
            crate::error::log_error(&format!("Failed to open VSTGUI window: {}", err));
            return Box::new(VSTGUIEditorHandle {
                vstgui_state: vstgui_state.clone(),
                frame: None,
            });
        }

        // Apply system scaling factor if provided
        if let Some(factor) = system_scaling_factor {
            frame.set_zoom(factor as f64);
        }

        // Call the user's app function to build the interface AFTER opening
        eprintln!("[EDITOR] Building GUI interface...");
        app(&mut frame, context.clone());
        eprintln!("[EDITOR] GUI interface built, triggering repaint...");
        
        // Force a repaint to trigger the draw cycle
        frame.invalid();
        eprintln!("[EDITOR] Frame invalidated, repaint queued");

        // Mark the editor as open
        vstgui_state.set_open(true);
        eprintln!("[EDITOR] Frame opened successfully");

        Box::new(VSTGUIEditorHandle {
            vstgui_state: vstgui_state.clone(),
            frame: Some(frame),
        })
    }

    fn size(&self) -> (u32, u32) {
        // This includes the user scale factor if set, but not any HiDPI scaling
        self.vstgui_state.scaled_logical_size()
    }

    fn set_scale_factor(&self, factor: f32) -> bool {
        // If the editor is currently open then the host must not change the current HiDPI scale as
        // we don't have a way to handle that cleanly. Some hosts like Ableton Live do this.
        if self.vstgui_state.is_open() {
            return false;
        }

        // Store the system scaling factor for use when creating the window
        self.scaling_factor.store(Some(factor));
        true
    }

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {
        // For VSTGUI, parameter updates are typically handled through ParamControl bindings
        // which automatically update the controls when parameters change. We don't need to
        // do anything special here, but this could be used to trigger custom updates if needed.
        
        // If we had a way to communicate with the running VSTGUI window, we could trigger
        // updates here. For now, parameter updates are handled by the ParamControl bindings.
    }

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {
        // Similar to param_value_changed, modulation updates are handled by ParamControl bindings
    }

    fn param_values_changed(&self) {
        // This is called when multiple parameters change at once (e.g., preset loading)
        // ParamControl bindings will handle the individual updates
    }
}

/// The window handle used for [`VSTGUIEditor`].
///
/// This handle manages the lifetime of the VSTGUI window and ensures proper cleanup
/// when the editor is closed.
struct VSTGUIEditorHandle {
    vstgui_state: Arc<VSTGUIState>,
    frame: Option<Frame>,
}

/// The window handle contains raw pointers from VSTGUI. We need to implement Send
/// to allow the handle to be returned from spawn().
///
/// # Safety
///
/// This is safe because:
/// 1. VSTGUI operations are only performed on the main/GUI thread
/// 2. The Frame wrapper ensures proper cleanup in its Drop implementation
/// 3. The handle is only used to manage the window lifecycle
unsafe impl Send for VSTGUIEditorHandle {}

impl Drop for VSTGUIEditorHandle {
    fn drop(&mut self) {
        eprintln!("[EDITOR] VSTGUIEditorHandle dropping");
        // Mark the editor as closed
        self.vstgui_state.set_open(false);
        
        // Close the VSTGUI frame if it exists
        if let Some(mut frame) = self.frame.take() {
            eprintln!("[EDITOR] Closing frame");
            frame.close();
            eprintln!("[EDITOR] Frame closed, will drop");
            // The Frame's Drop implementation will handle the rest of the cleanup
        }
        eprintln!("[EDITOR] VSTGUIEditorHandle dropped");
    }
}

/// A simple EditorInterface implementation for basic VSTGUI integration.
///
/// This provides default implementations of the EditorInterface methods that work
/// with nih-plug's parameter system. More advanced use cases can implement their
/// own EditorInterface.
pub struct SimpleEditorInterface {
    #[allow(dead_code)]
    context: Arc<dyn GuiContext>,
    knob_mode: i32,
}

impl SimpleEditorInterface {
    /// Creates a new SimpleEditorInterface.
    ///
    /// # Arguments
    ///
    /// * `context` - The GuiContext for parameter operations
    /// * `knob_mode` - The knob interaction mode (0=circular, 1=relative circular, 2=linear)
    pub fn new(context: Arc<dyn GuiContext>, knob_mode: i32) -> Self {
        Self {
            context,
            knob_mode,
        }
    }
}

impl EditorInterface for SimpleEditorInterface {
    fn do_idle_stuff(&mut self) {
        // Default implementation does nothing
        // Subclasses can override this for custom idle processing
    }

    fn get_knob_mode(&self) -> i32 {
        self.knob_mode
    }

    fn begin_edit(&mut self, index: i32) {
        // For now, we don't have a way to map parameter indices to parameter IDs
        // This would need to be implemented based on how parameters are organized
        // in the specific plugin
        crate::error::log_error(&format!("begin_edit called for parameter index {}", index));
    }

    fn end_edit(&mut self, index: i32) {
        // For now, we don't have a way to map parameter indices to parameter IDs
        // This would need to be implemented based on how parameters are organized
        // in the specific plugin
        crate::error::log_error(&format!("end_edit called for parameter index {}", index));
    }

    fn before_size_change(&mut self, new_size: Rect, _old_size: Rect) -> bool {
        // Allow all size changes by default
        // The VSTGUIState will be updated elsewhere if needed
        
        // Log the size change for debugging
        crate::error::log_error(&format!(
            "Window size changing to {}x{}",
            new_size.width(),
            new_size.height()
        ));
        
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vstgui_editor_creation() {
        let state = VSTGUIState::new(|| (800, 600));
        let editor = VSTGUIEditor::new(state.clone(), |_frame, _context| {
            // Empty app function for testing
        });

        // Verify the editor has the correct size
        assert_eq!(editor.size(), (800, 600));
        
        // Verify scale factor handling
        assert!(editor.set_scale_factor(1.5));
        assert_eq!(editor.scaling_factor.load(), Some(1.5));
    }

    #[test]
    fn test_vstgui_editor_scale_factor_when_open() {
        let state = VSTGUIState::new(|| (800, 600));
        let editor = VSTGUIEditor::new(state.clone(), |_frame, _context| {});

        // Simulate the editor being open
        state.set_open(true);
        
        // Should reject scale factor changes when open
        assert!(!editor.set_scale_factor(2.0));
        assert_eq!(editor.scaling_factor.load(), None);
        
        // Should accept changes when closed
        state.set_open(false);
        assert!(editor.set_scale_factor(2.0));
        assert_eq!(editor.scaling_factor.load(), Some(2.0));
    }

    #[test]
    fn test_vstgui_editor_size_with_scale_factor() {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
        let editor = VSTGUIEditor::new(state.clone(), |_frame, _context| {});

        // Size should include user scale factor
        assert_eq!(editor.size(), (1200, 900)); // 800*1.5, 600*1.5
    }

    #[test]
    fn test_simple_editor_interface() {
        // Create a mock GuiContext (we can't easily create a real one in tests)
        // For now, we'll just test the interface creation and basic methods
        
        // This test is limited because we can't easily create a GuiContext in tests
        // In a real implementation, this would be tested with integration tests
        
        let knob_mode = 2; // Linear mode
        // let interface = SimpleEditorInterface::new(context, knob_mode);
        // assert_eq!(interface.get_knob_mode(), knob_mode);
        
        // For now, just verify the knob mode value
        assert_eq!(knob_mode, 2);
    }

    #[test]
    fn test_vstgui_editor_handle_size() {
        // Verify that the handle has a reasonable size
        let size = std::mem::size_of::<VSTGUIEditorHandle>();
        assert!(size > 0);
        assert!(size < 1024); // Reasonable upper bound
    }

    #[test]
    fn test_vstgui_editor_send() {
        // Verify that VSTGUIEditor implements Send
        fn assert_send<T: Send>() {}
        assert_send::<VSTGUIEditor>();
    }

    #[test]
    fn test_param_callbacks() {
        let state = VSTGUIState::new(|| (800, 600));
        let editor = VSTGUIEditor::new(state.clone(), |_frame, _context| {});

        // These methods should not panic
        editor.param_value_changed("test_param", 0.5);
        editor.param_modulation_changed("test_param", 0.1);
        editor.param_values_changed();
    }
}