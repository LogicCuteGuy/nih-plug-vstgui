//! Event handling for VSTGUI views.
//!
//! This module provides types and traits for handling mouse and keyboard events
//! in VSTGUI views. Events are dispatched from C++ to Rust through callbacks
//! with proper panic guards and thread safety checks.

use crate::ffi;
use crate::types::Point;
use std::os::raw::c_void;

/// Mouse button identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    /// Left mouse button
    Left,
    /// Right mouse button
    Right,
    /// Middle mouse button
    Middle,
}

impl MouseButton {
    /// Returns the bitmask value for this button.
    pub fn mask(&self) -> i32 {
        match self {
            MouseButton::Left => 1 << 0,
            MouseButton::Right => 1 << 1,
            MouseButton::Middle => 1 << 2,
        }
    }
}

/// Modifier key flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Modifiers {
    bits: i32,
}

impl Modifiers {
    /// No modifiers pressed.
    pub const NONE: Modifiers = Modifiers { bits: 0 };
    
    /// Shift key pressed.
    pub const SHIFT: Modifiers = Modifiers { bits: 1 << 0 };
    
    /// Control key pressed (Command on macOS).
    pub const CONTROL: Modifiers = Modifiers { bits: 1 << 1 };
    
    /// Alt/Option key pressed.
    pub const ALT: Modifiers = Modifiers { bits: 1 << 2 };
    
    /// Super/Windows key pressed.
    pub const SUPER: Modifiers = Modifiers { bits: 1 << 3 };

    /// Creates modifiers from a raw bitmask.
    pub fn from_bits(bits: i32) -> Self {
        Self { bits }
    }

    /// Returns the raw bitmask.
    pub fn bits(&self) -> i32 {
        self.bits
    }

    /// Checks if shift is pressed.
    pub fn shift(&self) -> bool {
        self.bits & Self::SHIFT.bits != 0
    }

    /// Checks if control is pressed.
    pub fn control(&self) -> bool {
        self.bits & Self::CONTROL.bits != 0
    }

    /// Checks if alt is pressed.
    pub fn alt(&self) -> bool {
        self.bits & Self::ALT.bits != 0
    }

    /// Checks if super is pressed.
    pub fn super_key(&self) -> bool {
        self.bits & Self::SUPER.bits != 0
    }

    /// Checks if no modifiers are pressed.
    pub fn is_empty(&self) -> bool {
        self.bits == 0
    }
}

/// A mouse event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseEvent {
    /// The position of the mouse cursor relative to the view.
    pub position: Point,
    /// Bitmask of currently pressed mouse buttons.
    pub buttons: i32,
    /// Modifier keys pressed during the event.
    pub modifiers: Modifiers,
}

impl MouseEvent {
    /// Creates a new mouse event.
    pub fn new(position: Point, buttons: i32, modifiers: i32) -> Self {
        Self {
            position,
            buttons,
            modifiers: Modifiers::from_bits(modifiers),
        }
    }

    /// Checks if a specific mouse button is pressed.
    pub fn is_button_pressed(&self, button: MouseButton) -> bool {
        self.buttons & button.mask() != 0
    }

    /// Checks if the left mouse button is pressed.
    pub fn is_left_button(&self) -> bool {
        self.is_button_pressed(MouseButton::Left)
    }

    /// Checks if the right mouse button is pressed.
    pub fn is_right_button(&self) -> bool {
        self.is_button_pressed(MouseButton::Right)
    }

    /// Checks if the middle mouse button is pressed.
    pub fn is_middle_button(&self) -> bool {
        self.is_button_pressed(MouseButton::Middle)
    }
}

impl From<ffi::VSTGUIMouseEvent> for MouseEvent {
    fn from(event: ffi::VSTGUIMouseEvent) -> Self {
        Self::new(
            Point::new(event.position.x, event.position.y),
            event.buttons,
            event.modifiers,
        )
    }
}

/// A keyboard event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardEvent {
    /// Virtual key code.
    pub key_code: u32,
    /// Character code (if applicable).
    pub character: u32,
    /// Modifier keys pressed during the event.
    pub modifiers: Modifiers,
}

impl KeyboardEvent {
    /// Creates a new keyboard event.
    pub fn new(key_code: u32, character: u32, modifiers: i32) -> Self {
        Self {
            key_code,
            character,
            modifiers: Modifiers::from_bits(modifiers),
        }
    }

    /// Returns the character as a char if it's a valid Unicode character.
    pub fn as_char(&self) -> Option<char> {
        char::from_u32(self.character)
    }
}

impl From<ffi::VSTGUIKeyboardEvent> for KeyboardEvent {
    fn from(event: ffi::VSTGUIKeyboardEvent) -> Self {
        Self::new(event.key_code, event.character, event.modifiers)
    }
}

/// Trait for handling mouse events on a view.
///
/// Implement this trait to respond to mouse interactions with a view.
/// All callbacks are invoked on the main/GUI thread.
///
/// # Thread Safety
///
/// All callbacks are invoked on the main/GUI thread. Implementations must be Send
/// to allow the view to be moved between threads, but the callbacks themselves
/// will only be called on the GUI thread.
pub trait MouseEventHandler: Send {
    /// Called when a mouse button is pressed down on the view.
    ///
    /// # Arguments
    ///
    /// * `event` - The mouse event containing position and button information
    ///
    /// # Returns
    ///
    /// `true` if the event was handled, `false` to pass it to the parent view
    fn mouse_down(&mut self, event: MouseEvent) -> bool {
        let _ = event;
        false
    }

    /// Called when a mouse button is released on the view.
    ///
    /// # Arguments
    ///
    /// * `event` - The mouse event containing position and button information
    ///
    /// # Returns
    ///
    /// `true` if the event was handled, `false` to pass it to the parent view
    fn mouse_up(&mut self, event: MouseEvent) -> bool {
        let _ = event;
        false
    }

    /// Called when the mouse moves over the view without any buttons pressed.
    ///
    /// # Arguments
    ///
    /// * `event` - The mouse event containing position information
    ///
    /// # Returns
    ///
    /// `true` if the event was handled, `false` to pass it to the parent view
    fn mouse_moved(&mut self, event: MouseEvent) -> bool {
        let _ = event;
        false
    }

    /// Called when the mouse moves over the view with a button pressed (dragging).
    ///
    /// # Arguments
    ///
    /// * `event` - The mouse event containing position and button information
    ///
    /// # Returns
    ///
    /// `true` if the event was handled, `false` to pass it to the parent view
    fn mouse_dragged(&mut self, event: MouseEvent) -> bool {
        let _ = event;
        false
    }
}

/// Trait for handling keyboard events on a view.
///
/// Implement this trait to respond to keyboard input on a view.
/// All callbacks are invoked on the main/GUI thread.
///
/// # Thread Safety
///
/// All callbacks are invoked on the main/GUI thread. Implementations must be Send
/// to allow the view to be moved between threads, but the callbacks themselves
/// will only be called on the GUI thread.
pub trait KeyboardEventHandler: Send {
    /// Called when a key is pressed down.
    ///
    /// # Arguments
    ///
    /// * `event` - The keyboard event containing key code and character information
    ///
    /// # Returns
    ///
    /// `true` if the event was handled, `false` to pass it to the parent view
    fn key_down(&mut self, event: KeyboardEvent) -> bool {
        let _ = event;
        false
    }

    /// Called when a key is released.
    ///
    /// # Arguments
    ///
    /// * `event` - The keyboard event containing key code and character information
    ///
    /// # Returns
    ///
    /// `true` if the event was handled, `false` to pass it to the parent view
    fn key_up(&mut self, event: KeyboardEvent) -> bool {
        let _ = event;
        false
    }
}

// C callback functions that bridge from C++ to Rust

/// Callback invoked when a mouse button is pressed down.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
pub(crate) unsafe extern "C" fn mouse_down_callback(
    user_data: *mut c_void,
    _view: *mut ffi::View,
    event: ffi::VSTGUIMouseEvent,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() {
            crate::error::log_error("Null pointer in mouse_down_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a MouseEventHandler
        let handler = unsafe { &mut *(user_data as *mut Box<dyn MouseEventHandler>) };
        let mouse_event: MouseEvent = event.into();
        handler.mouse_down(mouse_event);
    });
}

/// Callback invoked when a mouse button is released.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
pub(crate) unsafe extern "C" fn mouse_up_callback(
    user_data: *mut c_void,
    _view: *mut ffi::View,
    event: ffi::VSTGUIMouseEvent,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() {
            crate::error::log_error("Null pointer in mouse_up_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a MouseEventHandler
        let handler = unsafe { &mut *(user_data as *mut Box<dyn MouseEventHandler>) };
        let mouse_event: MouseEvent = event.into();
        handler.mouse_up(mouse_event);
    });
}

/// Callback invoked when the mouse moves without buttons pressed.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
pub(crate) unsafe extern "C" fn mouse_moved_callback(
    user_data: *mut c_void,
    _view: *mut ffi::View,
    event: ffi::VSTGUIMouseEvent,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() {
            crate::error::log_error("Null pointer in mouse_moved_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a MouseEventHandler
        let handler = unsafe { &mut *(user_data as *mut Box<dyn MouseEventHandler>) };
        let mouse_event: MouseEvent = event.into();
        handler.mouse_moved(mouse_event);
    });
}

/// Callback invoked when the mouse moves with buttons pressed (dragging).
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
pub(crate) unsafe extern "C" fn mouse_dragged_callback(
    user_data: *mut c_void,
    _view: *mut ffi::View,
    event: ffi::VSTGUIMouseEvent,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() {
            crate::error::log_error("Null pointer in mouse_dragged_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a MouseEventHandler
        let handler = unsafe { &mut *(user_data as *mut Box<dyn MouseEventHandler>) };
        let mouse_event: MouseEvent = event.into();
        handler.mouse_dragged(mouse_event);
    });
}

/// Callback invoked when a key is pressed down.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
pub(crate) unsafe extern "C" fn key_down_callback(
    user_data: *mut c_void,
    _view: *mut ffi::View,
    event: ffi::VSTGUIKeyboardEvent,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() {
            crate::error::log_error("Null pointer in key_down_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a KeyboardEventHandler
        let handler = unsafe { &mut *(user_data as *mut Box<dyn KeyboardEventHandler>) };
        let keyboard_event: KeyboardEvent = event.into();
        handler.key_down(keyboard_event);
    });
}

/// Callback invoked when a key is released.
///
/// # Safety
///
/// This function is called from C++ and must handle all panics.
pub(crate) unsafe extern "C" fn key_up_callback(
    user_data: *mut c_void,
    _view: *mut ffi::View,
    event: ffi::VSTGUIKeyboardEvent,
) {
    // Use catch_unwind_ffi to prevent panics from crossing the FFI boundary
    crate::error::catch_unwind_ffi(|| {
        if user_data.is_null() {
            crate::error::log_error("Null pointer in key_up_callback");
            return;
        }

        // SAFETY: user_data is a valid pointer to a KeyboardEventHandler
        let handler = unsafe { &mut *(user_data as *mut Box<dyn KeyboardEventHandler>) };
        let keyboard_event: KeyboardEvent = event.into();
        handler.key_up(keyboard_event);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mouse_button_mask() {
        assert_eq!(MouseButton::Left.mask(), 1);
        assert_eq!(MouseButton::Right.mask(), 2);
        assert_eq!(MouseButton::Middle.mask(), 4);
    }

    #[test]
    fn test_modifiers() {
        let mods = Modifiers::from_bits(Modifiers::SHIFT.bits | Modifiers::CONTROL.bits);
        assert!(mods.shift());
        assert!(mods.control());
        assert!(!mods.alt());
        assert!(!mods.super_key());
        assert!(!mods.is_empty());

        let empty = Modifiers::NONE;
        assert!(empty.is_empty());
        assert!(!empty.shift());
    }

    #[test]
    fn test_mouse_event() {
        let event = MouseEvent::new(
            Point::new(10.0, 20.0),
            MouseButton::Left.mask() | MouseButton::Right.mask(),
            Modifiers::SHIFT.bits,
        );

        assert_eq!(event.position.x, 10.0);
        assert_eq!(event.position.y, 20.0);
        assert!(event.is_left_button());
        assert!(event.is_right_button());
        assert!(!event.is_middle_button());
        assert!(event.modifiers.shift());
    }

    #[test]
    fn test_keyboard_event() {
        let event = KeyboardEvent::new(65, 'A' as u32, Modifiers::CONTROL.bits);
        assert_eq!(event.key_code, 65);
        assert_eq!(event.character, 'A' as u32);
        assert_eq!(event.as_char(), Some('A'));
        assert!(event.modifiers.control());
    }

    #[test]
    fn test_keyboard_event_invalid_char() {
        let event = KeyboardEvent::new(0, 0xD800, 0); // Invalid Unicode
        assert_eq!(event.as_char(), None);
    }
}
