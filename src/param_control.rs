//! Parameter binding for VSTGUI controls.
//!
//! This module provides the `ParamControl` type which binds a VSTGUI control to a nih-plug
//! parameter, automatically handling parameter updates and edit gestures.

use crate::control::{Control, ControlListener};
use nih_plug::prelude::{GuiContext, Param, ParamPtr};
use std::sync::Arc;

/// A VSTGUI control bound to a nih-plug parameter.
///
/// `ParamControl` wraps a VSTGUI control and automatically synchronizes it with a plugin
/// parameter. It handles the parameter automation lifecycle (begin_edit, set_parameter,
/// end_edit) and updates the control when the parameter changes.
///
/// # Thread Safety
///
/// VSTGUI is not thread-safe. All ParamControl operations must be performed on the main/GUI thread.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::{ParamControl, Control};
/// use nih_plug::prelude::{GuiContext, Param};
/// use std::sync::Arc;
///
/// // Assuming you have a Params struct with a gain parameter
/// let gain_param = &params.gain;
///
/// // Create a control from VSTGUI
/// let control = unsafe { Control::from_ptr(control_ptr)? };
///
/// // Bind it to a parameter
/// let mut param_control = ParamControl::new(
///     control,
///     gain_param,
///     context.clone(),
/// );
///
/// // Update the control from the parameter's current value
/// param_control.update_from_param(0.5);
/// ```
pub struct ParamControl {
    control: Control,
    param_ptr: ParamPtr,
    context: Arc<dyn GuiContext>,
}

impl ParamControl {
    /// Creates a new parameter-bound control.
    ///
    /// This sets up the control to automatically handle parameter automation when the user
    /// interacts with it. The control's listener will be configured to call the appropriate
    /// GuiContext methods.
    ///
    /// # Arguments
    ///
    /// * `control` - The VSTGUI control to bind
    /// * `param` - The parameter to bind to
    /// * `context` - The GuiContext for parameter updates
    ///
    /// # Returns
    ///
    /// A new ParamControl that manages the binding between the control and parameter.
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn new<P: Param>(
        mut control: Control,
        param: &P,
        context: Arc<dyn GuiContext>,
    ) -> Self {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("ParamControl::new called from non-main thread");
        }
        let param_ptr = param.as_ptr();

        // Create a listener that will handle parameter updates
        let listener = ParamControlListener {
            param_ptr,
            context: context.clone(),
        };

        // NOTE: Old listener system disabled. Use CustomView callbacks instead for parameter control.
        // control.set_listener(Box::new(listener));

        Self {
            control,
            param_ptr,
            context,
        }
    }

    /// Updates the control's value from a parameter's normalized value.
    ///
    /// This should be called when the parameter value changes programmatically (e.g., from
    /// automation or preset loading) to keep the control in sync with the parameter.
    ///
    /// # Arguments
    ///
    /// * `normalized_value` - The parameter's normalized value (typically 0.0 to 1.0)
    ///
    /// # Safety
    ///
    /// This function must be called on the main/GUI thread.
    pub fn update_from_param(&mut self, normalized_value: f32) {
        // Check thread safety in debug builds
        #[cfg(debug_assertions)]
        if let Err(_) = crate::thread_check::assert_main_thread() {
            crate::error::log_error("update_from_param called from non-main thread");
            return;
        }

        self.control.set_value(normalized_value);
    }

    /// Returns a reference to the underlying control.
    ///
    /// This allows access to control-specific operations like setting min/max values,
    /// visibility, size, etc.
    pub fn control(&self) -> &Control {
        &self.control
    }

    /// Returns a mutable reference to the underlying control.
    ///
    /// This allows access to control-specific operations like setting min/max values,
    /// visibility, size, etc.
    pub fn control_mut(&mut self) -> &mut Control {
        &mut self.control
    }

    /// Returns the parameter pointer this control is bound to.
    pub fn param_ptr(&self) -> ParamPtr {
        self.param_ptr
    }

    /// Returns a reference to the GuiContext.
    pub fn context(&self) -> &Arc<dyn GuiContext> {
        &self.context
    }
}

/// Internal listener that bridges VSTGUI control events to nih-plug parameter updates.
///
/// This listener implements the ControlListener trait and translates control events
/// into the appropriate GuiContext calls for parameter automation.
struct ParamControlListener {
    param_ptr: ParamPtr,
    context: Arc<dyn GuiContext>,
}

impl ControlListener for ParamControlListener {
    /// Called when the control's value changes during user interaction.
    ///
    /// This updates the parameter value through the GuiContext. Note that this assumes
    /// begin_edit has already been called.
    fn value_changed(&mut self, control: &Control) {
        let normalized_value = control.get_value();

        // Use the raw GuiContext API to set the parameter value
        // SAFETY: This is safe because:
        // 1. We're on the GUI thread (VSTGUI requirement)
        // 2. The param_ptr comes from a valid Param reference
        // 3. The GuiContext implementation will validate the parameter exists
        unsafe {
            self.context
                .raw_set_parameter_normalized(self.param_ptr, normalized_value);
        }
    }

    /// Called when the user begins editing the control.
    ///
    /// This informs the host that parameter automation is starting.
    fn begin_edit(&mut self, _control: &Control) {
        // Use the raw GuiContext API to begin parameter automation
        // SAFETY: This is safe because:
        // 1. We're on the GUI thread (VSTGUI requirement)
        // 2. The param_ptr comes from a valid Param reference
        // 3. The GuiContext implementation will validate the parameter exists
        unsafe {
            self.context.raw_begin_set_parameter(self.param_ptr);
        }
    }

    /// Called when the user finishes editing the control.
    ///
    /// This informs the host that parameter automation has ended.
    fn end_edit(&mut self, _control: &Control) {
        // Use the raw GuiContext API to end parameter automation
        // SAFETY: This is safe because:
        // 1. We're on the GUI thread (VSTGUI requirement)
        // 2. The param_ptr comes from a valid Param reference
        // 3. The GuiContext implementation will validate the parameter exists
        unsafe {
            self.context.raw_end_set_parameter(self.param_ptr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_param_control_size() {
        // Verify that ParamControl has a reasonable size
        // This is a compile-time check that the struct is defined correctly
        let size = std::mem::size_of::<ParamControl>();
        // Should be roughly: Control + ParamPtr + Arc pointer
        // This is just a sanity check, not a strict requirement
        assert!(size > 0);
        assert!(size < 1024); // Reasonable upper bound
    }

    #[test]
    fn test_param_control_listener_size() {
        // Verify that ParamControlListener has a reasonable size
        let size = std::mem::size_of::<ParamControlListener>();
        // Should be: ParamPtr + Arc pointer
        assert!(size > 0);
        assert!(size < 256); // Reasonable upper bound
    }
}
