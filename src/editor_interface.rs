//! EditorInterface trait for VSTGUI integration.
//!
//! This module provides the `EditorInterface` trait, which mirrors VSTGUI's VSTGUIEditorInterface.
//! It defines the lifecycle methods and callbacks that VSTGUI uses to communicate with the plugin.
//!
//! The trait is implemented by types that manage the VSTGUI editor state and handle events like
//! parameter edits, idle processing, and window size changes.

use crate::Rect;

/// Interface for VSTGUI editor lifecycle and event handling.
///
/// This trait mirrors VSTGUI's VSTGUIEditorInterface and provides the necessary callbacks
/// for VSTGUI to communicate with the plugin. Implementations of this trait handle:
///
/// - Idle processing for background tasks
/// - Knob interaction mode configuration
/// - Parameter edit lifecycle (begin/end edit)
/// - Window size change notifications
///
/// # Requirements
///
/// This trait is part of Requirements 3.3, 3.4, and 4.1:
/// - 3.3: Begin edit notifications when user starts editing a control
/// - 3.4: End edit notifications when user finishes editing a control
/// - 4.1: Window size change handling for persistence
pub trait EditorInterface {
    /// Called periodically by VSTGUI to allow the editor to perform idle tasks.
    ///
    /// This method is invoked regularly (typically on each event loop iteration) to allow
    /// the editor to perform background processing, update UI elements, or handle deferred
    /// operations.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// fn do_idle_stuff(&mut self) {
    ///     // Update parameter displays
    ///     // Process queued UI updates
    ///     // Handle deferred operations
    /// }
    /// ```
    fn do_idle_stuff(&mut self);

    /// Returns the knob interaction mode for VSTGUI controls.
    ///
    /// This method determines how knobs and similar controls respond to mouse input.
    /// The return value corresponds to VSTGUI's knob mode constants:
    ///
    /// - `0`: Circular mode (drag in a circle)
    /// - `1`: Relative circular mode
    /// - `2`: Linear mode (vertical drag)
    ///
    /// # Returns
    ///
    /// An integer representing the knob mode to use for controls.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// fn get_knob_mode(&self) -> i32 {
    ///     2 // Use linear mode
    /// }
    /// ```
    fn get_knob_mode(&self) -> i32;

    /// Called when a user begins editing a parameter.
    ///
    /// This method is invoked when the user starts interacting with a control bound to
    /// a parameter (e.g., mouse down on a slider). It should notify the host that
    /// parameter automation is beginning.
    ///
    /// This corresponds to Requirement 3.3: "WHEN a user begins editing a control THEN
    /// the system SHALL call GuiContext::begin_edit for the associated parameter"
    ///
    /// # Parameters
    ///
    /// - `index`: The parameter index being edited
    ///
    /// # Examples
    ///
    /// ```ignore
    /// fn begin_edit(&mut self, index: i32) {
    ///     if let Some(param_id) = self.get_param_id(index) {
    ///         self.context.begin_edit(param_id);
    ///     }
    /// }
    /// ```
    fn begin_edit(&mut self, index: i32);

    /// Called when a user finishes editing a parameter.
    ///
    /// This method is invoked when the user stops interacting with a control bound to
    /// a parameter (e.g., mouse up on a slider). It should notify the host that
    /// parameter automation has ended.
    ///
    /// This corresponds to Requirement 3.4: "WHEN a user finishes editing a control THEN
    /// the system SHALL call GuiContext::end_edit for the associated parameter"
    ///
    /// # Parameters
    ///
    /// - `index`: The parameter index that was being edited
    ///
    /// # Examples
    ///
    /// ```ignore
    /// fn end_edit(&mut self, index: i32) {
    ///     if let Some(param_id) = self.get_param_id(index) {
    ///         self.context.end_edit(param_id);
    ///     }
    /// }
    /// ```
    fn end_edit(&mut self, index: i32);

    /// Called before the editor window size changes.
    ///
    /// This method is invoked when VSTGUI is about to change the window size, allowing
    /// the implementation to validate or reject the size change. It can be used to
    /// enforce size constraints or update persistent state.
    ///
    /// This corresponds to Requirement 4.1: "WHEN a user resizes the editor window THEN
    /// the system SHALL update the VSTGUIState with the new dimensions"
    ///
    /// # Parameters
    ///
    /// - `new_size`: The proposed new size for the window
    /// - `old_size`: The current size of the window
    ///
    /// # Returns
    ///
    /// `true` if the size change should be allowed, `false` to reject it.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// fn before_size_change(&mut self, new_size: Rect, old_size: Rect) -> bool {
    ///     // Enforce minimum size
    ///     if new_size.width() < 400.0 || new_size.height() < 300.0 {
    ///         return false;
    ///     }
    ///     
    ///     // Update persistent state
    ///     self.state.update_size(new_size.width() as u32, new_size.height() as u32);
    ///     
    ///     true
    /// }
    /// ```
    fn before_size_change(&mut self, new_size: Rect, old_size: Rect) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test implementation of EditorInterface for testing purposes
    struct TestEditor {
        idle_count: usize,
        knob_mode: i32,
        last_begin_edit: Option<i32>,
        last_end_edit: Option<i32>,
        allow_resize: bool,
        last_size_change: Option<(Rect, Rect)>,
    }

    impl TestEditor {
        fn new() -> Self {
            Self {
                idle_count: 0,
                knob_mode: 2, // Linear mode
                last_begin_edit: None,
                last_end_edit: None,
                allow_resize: true,
                last_size_change: None,
            }
        }
    }

    impl EditorInterface for TestEditor {
        fn do_idle_stuff(&mut self) {
            self.idle_count += 1;
        }

        fn get_knob_mode(&self) -> i32 {
            self.knob_mode
        }

        fn begin_edit(&mut self, index: i32) {
            self.last_begin_edit = Some(index);
        }

        fn end_edit(&mut self, index: i32) {
            self.last_end_edit = Some(index);
        }

        fn before_size_change(&mut self, new_size: Rect, old_size: Rect) -> bool {
            self.last_size_change = Some((new_size, old_size));
            self.allow_resize
        }
    }

    #[test]
    fn test_do_idle_stuff() {
        let mut editor = TestEditor::new();
        assert_eq!(editor.idle_count, 0);

        editor.do_idle_stuff();
        assert_eq!(editor.idle_count, 1);

        editor.do_idle_stuff();
        assert_eq!(editor.idle_count, 2);
    }

    #[test]
    fn test_get_knob_mode() {
        let editor = TestEditor::new();
        assert_eq!(editor.get_knob_mode(), 2);

        let mut editor = TestEditor::new();
        editor.knob_mode = 0;
        assert_eq!(editor.get_knob_mode(), 0);
    }

    #[test]
    fn test_begin_edit() {
        let mut editor = TestEditor::new();
        assert_eq!(editor.last_begin_edit, None);

        editor.begin_edit(42);
        assert_eq!(editor.last_begin_edit, Some(42));

        editor.begin_edit(100);
        assert_eq!(editor.last_begin_edit, Some(100));
    }

    #[test]
    fn test_end_edit() {
        let mut editor = TestEditor::new();
        assert_eq!(editor.last_end_edit, None);

        editor.end_edit(42);
        assert_eq!(editor.last_end_edit, Some(42));

        editor.end_edit(100);
        assert_eq!(editor.last_end_edit, Some(100));
    }

    #[test]
    fn test_edit_lifecycle() {
        let mut editor = TestEditor::new();

        // Simulate a complete edit cycle
        editor.begin_edit(5);
        assert_eq!(editor.last_begin_edit, Some(5));
        assert_eq!(editor.last_end_edit, None);

        editor.end_edit(5);
        assert_eq!(editor.last_begin_edit, Some(5));
        assert_eq!(editor.last_end_edit, Some(5));
    }

    #[test]
    fn test_before_size_change_allowed() {
        let mut editor = TestEditor::new();
        editor.allow_resize = true;

        let old_size = Rect::new(0.0, 0.0, 800.0, 600.0);
        let new_size = Rect::new(0.0, 0.0, 1024.0, 768.0);

        let result = editor.before_size_change(new_size, old_size);
        assert!(result);
        assert_eq!(editor.last_size_change, Some((new_size, old_size)));
    }

    #[test]
    fn test_before_size_change_rejected() {
        let mut editor = TestEditor::new();
        editor.allow_resize = false;

        let old_size = Rect::new(0.0, 0.0, 800.0, 600.0);
        let new_size = Rect::new(0.0, 0.0, 1024.0, 768.0);

        let result = editor.before_size_change(new_size, old_size);
        assert!(!result);
        assert_eq!(editor.last_size_change, Some((new_size, old_size)));
    }

    #[test]
    fn test_before_size_change_captures_sizes() {
        let mut editor = TestEditor::new();

        let old_size = Rect::new(10.0, 20.0, 810.0, 620.0);
        let new_size = Rect::new(10.0, 20.0, 1034.0, 788.0);

        editor.before_size_change(new_size, old_size);

        let (captured_new, captured_old) = editor.last_size_change.unwrap();
        assert_eq!(captured_new, new_size);
        assert_eq!(captured_old, old_size);
    }

    #[test]
    fn test_trait_object_compatibility() {
        // Verify that EditorInterface can be used as a trait object
        let mut editor = TestEditor::new();
        
        {
            let editor_ref: &mut dyn EditorInterface = &mut editor;
            editor_ref.do_idle_stuff();
        }
        assert_eq!(editor.idle_count, 1);

        {
            let editor_ref: &mut dyn EditorInterface = &mut editor;
            let mode = editor_ref.get_knob_mode();
            assert_eq!(mode, 2);
        }

        {
            let editor_ref: &mut dyn EditorInterface = &mut editor;
            editor_ref.begin_edit(10);
        }
        assert_eq!(editor.last_begin_edit, Some(10));

        {
            let editor_ref: &mut dyn EditorInterface = &mut editor;
            editor_ref.end_edit(10);
        }
        assert_eq!(editor.last_end_edit, Some(10));

        {
            let editor_ref: &mut dyn EditorInterface = &mut editor;
            let old_size = Rect::new(0.0, 0.0, 800.0, 600.0);
            let new_size = Rect::new(0.0, 0.0, 1024.0, 768.0);
            let result = editor_ref.before_size_change(new_size, old_size);
            assert!(result);
        }
    }
}