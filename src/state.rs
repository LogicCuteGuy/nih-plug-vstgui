//! State management for VSTGUI editors.

use crossbeam::atomic::AtomicCell;
use nih_plug::params::persist::PersistentField;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// State for an `nih_plug_vstgui` editor. The scale factor can be manipulated at runtime.
#[derive(Serialize, Deserialize)]
pub struct VSTGUIState {
    /// A function that returns the window's current size in logical pixels, before any sort of
    /// scaling is applied. This size can be computed based on the plugin's current state.
    #[serde(skip, default = "empty_size_fn")]
    size_fn: Box<dyn Fn() -> (u32, u32) + Send + Sync>,
    /// A scale factor that should be applied to `size` separate from any system HiDPI scaling.
    /// This can be used to allow GUIs to be scaled uniformly.
    #[serde(with = "nih_plug::params::persist::serialize_atomic_cell")]
    scale_factor: AtomicCell<f64>,
    /// Whether the editor's window is currently open.
    #[serde(skip)]
    open: AtomicBool,
}

/// A default implementation for `size_fn` needed to be able to derive the `Deserialize` trait.
fn empty_size_fn() -> Box<dyn Fn() -> (u32, u32) + Send + Sync> {
    Box::new(|| (0, 0))
}

impl Debug for VSTGUIState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (width, height) = (self.size_fn)();

        f.debug_struct("VSTGUIState")
            .field("size_fn", &format!("<fn> ({}, {})", width, height))
            .field("scale_factor", &self.scale_factor)
            .field("open", &self.open)
            .finish()
    }
}

impl<'a> PersistentField<'a, VSTGUIState> for Arc<VSTGUIState> {
    fn set(&self, new_value: VSTGUIState) {
        self.scale_factor.store(new_value.scale_factor.load());
    }

    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&VSTGUIState) -> R,
    {
        f(self)
    }
}

impl VSTGUIState {
    /// Initialize the GUI's state. This value can be passed to `create_vstgui_editor()`. The
    /// callback always returns the window's current size in logical pixels, so before it is
    /// multiplied by the DPI scaling factor. This size can be computed based on the plugin's
    /// current state.
    pub fn new(size_fn: impl Fn() -> (u32, u32) + Send + Sync + 'static) -> Arc<VSTGUIState> {
        Arc::new(VSTGUIState {
            size_fn: Box::new(size_fn),
            scale_factor: AtomicCell::new(1.0),
            open: AtomicBool::new(false),
        })
    }

    /// The same as [`new()`][Self::new()], but with a separate initial scale factor. This scale
    /// factor gets applied on top of any HiDPI scaling, and it can be modified at runtime.
    pub fn new_with_default_scale_factor(
        size_fn: impl Fn() -> (u32, u32) + Send + Sync + 'static,
        default_scale_factor: f64,
    ) -> Arc<VSTGUIState> {
        Arc::new(VSTGUIState {
            size_fn: Box::new(size_fn),
            scale_factor: AtomicCell::new(default_scale_factor),
            open: AtomicBool::new(false),
        })
    }

    /// Returns a `(width, height)` pair for the current size of the GUI in logical pixels, after
    /// applying the user scale factor.
    pub fn scaled_logical_size(&self) -> (u32, u32) {
        let (logical_width, logical_height) = self.inner_logical_size();
        let scale_factor = self.scale_factor.load();

        (
            (logical_width as f64 * scale_factor).round() as u32,
            (logical_height as f64 * scale_factor).round() as u32,
        )
    }

    /// Returns a `(width, height)` pair for the current size of the GUI in logical pixels before
    /// applying the user scale factor.
    pub fn inner_logical_size(&self) -> (u32, u32) {
        (self.size_fn)()
    }

    /// Get the non-DPI related uniform scaling factor the GUI's size will be multiplied with.
    pub fn user_scale_factor(&self) -> f64 {
        self.scale_factor.load()
    }

    /// Whether the GUI is currently visible.
    // Called `is_open()` instead of `open()` to avoid the ambiguity.
    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }

    /// Set whether the GUI is currently open.
    /// This is used internally by the editor implementation.
    pub(crate) fn set_open(&self, open: bool) {
        self.open.store(open, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vstgui_state_new() {
        let state = VSTGUIState::new(|| (800, 600));
        assert_eq!(state.inner_logical_size(), (800, 600));
        assert_eq!(state.user_scale_factor(), 1.0);
        assert!(!state.is_open());
    }

    #[test]
    fn test_vstgui_state_with_scale_factor() {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
        assert_eq!(state.inner_logical_size(), (800, 600));
        assert_eq!(state.user_scale_factor(), 1.5);
        assert!(!state.is_open());
    }

    #[test]
    fn test_scaled_logical_size() {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
        let (width, height) = state.scaled_logical_size();
        assert_eq!(width, 1200); // 800 * 1.5
        assert_eq!(height, 900); // 600 * 1.5
    }

    #[test]
    fn test_scaled_logical_size_with_rounding() {
        let state = VSTGUIState::new_with_default_scale_factor(|| (100, 100), 1.3);
        let (width, height) = state.scaled_logical_size();
        // 100 * 1.3 = 130.0, which rounds to 130
        assert_eq!(width, 130);
        assert_eq!(height, 130);
    }

    #[test]
    fn test_debug_format() {
        let state = VSTGUIState::new(|| (800, 600));
        let debug_str = format!("{:?}", state);
        assert!(debug_str.contains("VSTGUIState"));
        assert!(debug_str.contains("800"));
        assert!(debug_str.contains("600"));
    }

    #[test]
    fn test_persistent_field_set() {
        let state1 = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.0);
        
        // Create a new state with different scale factor
        let new_state = VSTGUIState {
            size_fn: Box::new(|| (1024, 768)),
            scale_factor: AtomicCell::new(2.0),
            open: AtomicBool::new(false),
        };
        
        // Set state1's scale factor to new_state's scale factor
        state1.set(new_state);
        
        assert_eq!(state1.user_scale_factor(), 2.0);
        // Size function should remain unchanged
        assert_eq!(state1.inner_logical_size(), (800, 600));
    }

    #[test]
    fn test_persistent_field_map() {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
        
        let result = state.map(|s| s.user_scale_factor());
        assert_eq!(result, 1.5);
        
        let size = state.map(|s| s.inner_logical_size());
        assert_eq!(size, (800, 600));
    }

    #[test]
    fn test_serialization() {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
        
        // Serialize
        let serialized = serde_json::to_string(&*state).expect("Failed to serialize");
        
        // Deserialize
        let deserialized: VSTGUIState = serde_json::from_str(&serialized).expect("Failed to deserialize");
        
        // Scale factor should be preserved
        assert_eq!(deserialized.user_scale_factor(), 1.5);
        
        // Size function will be the default (0, 0) since it's not serialized
        assert_eq!(deserialized.inner_logical_size(), (0, 0));
        
        // Open state should be false (default)
        assert!(!deserialized.is_open());
    }
}
