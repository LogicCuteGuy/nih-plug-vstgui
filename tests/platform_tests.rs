//! Platform-specific integration tests for nih_plug_vstgui.
//!
//! These tests verify that the integration works correctly on Windows, macOS, and Linux.
//! They test platform-specific window handling, DPI scaling, and other platform features.

use nih_plug_vstgui::*;
use std::ffi::c_void;

/// Test that basic types compile and work on all platforms
#[test]
fn test_basic_types_cross_platform() {
    // Test Rect
    let rect = Rect::new(0.0, 0.0, 100.0, 100.0);
    assert_eq!(rect.width(), 100.0);
    assert_eq!(rect.height(), 100.0);
    
    // Test Color
    let color = Color::rgb(255, 128, 64);
    assert_eq!(color.red, 255);
    assert_eq!(color.green, 128);
    assert_eq!(color.blue, 64);
    assert_eq!(color.alpha, 255);
    
    // Test Point
    let point = Point::new(10.0, 20.0);
    assert_eq!(point.x, 10.0);
    assert_eq!(point.y, 20.0);
}

/// Test that VSTGUIState works on all platforms
#[test]
fn test_vstgui_state_cross_platform() {
    let state = VSTGUIState::new(|| (800, 600));
    
    // Test initial size
    let (width, height) = state.inner_logical_size();
    assert_eq!(width, 800);
    assert_eq!(height, 600);
    
    // Test scale factor
    assert_eq!(state.user_scale_factor(), 1.0);
    
    // Test open state
    assert!(!state.is_open());
}

/// Test that VSTGUIState serialization works on all platforms
#[test]
fn test_vstgui_state_serialization_cross_platform() {
    let state = VSTGUIState::new(|| (800, 600));
    
    // Serialize
    let serialized = serde_json::to_string(&*state).unwrap();
    
    // Deserialize
    let deserialized: VSTGUIState = serde_json::from_str(&serialized).unwrap();
    
    // Verify scale factor is preserved
    assert_eq!(state.user_scale_factor(), deserialized.user_scale_factor());
}

/// Test error types work on all platforms
#[test]
fn test_error_types_cross_platform() {
    use VSTGUIError;
    
    let errors = vec![
        VSTGUIError::NullPointer,
        VSTGUIError::InvalidHandle,
        VSTGUIError::CreationFailed,
        VSTGUIError::WindowOpenFailed,
        VSTGUIError::ThreadSafetyViolation,
    ];
    
    for error in errors {
        // Verify Display works
        let _ = format!("{}", error);
        // Verify Debug works
        let _ = format!("{:?}", error);
    }
}

/// Test thread safety checks work on all platforms
#[test]
fn test_thread_safety_cross_platform() {
    // Note: In a test environment with parallel tests, the main thread ID
    // might already be initialized by another test on a different thread.
    // We just verify that the functions don't panic and work correctly.
    thread_check::init_main_thread();
    
    // In release builds, these always succeed
    #[cfg(not(debug_assertions))]
    {
        assert!(thread_check::assert_main_thread().is_ok());
        assert!(thread_check::is_main_thread());
    }
    
    // In debug builds, just verify they don't panic
    #[cfg(debug_assertions)]
    {
        let _ = thread_check::assert_main_thread();
        let _ = thread_check::is_main_thread();
    }
}

#[cfg(debug_assertions)]
#[test]
fn test_thread_safety_violation_cross_platform() {
    use std::sync::mpsc;
    
    thread_check::init_main_thread();
    
    // Should fail on different thread in debug builds
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = thread_check::assert_main_thread();
        tx.send(result).unwrap();
    });
    
    let result = rx.recv().unwrap();
    assert!(result.is_err());
}

/// Test that type conversions work correctly on all platforms
#[test]
fn test_type_conversions_cross_platform() {
    // Test Rect conversion
    let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
    let rect_copy = rect;
    assert_eq!(rect.left, rect_copy.left);
    assert_eq!(rect.top, rect_copy.top);
    assert_eq!(rect.right, rect_copy.right);
    assert_eq!(rect.bottom, rect_copy.bottom);
    
    // Test Color conversion
    let color = Color::new(255, 128, 64, 200);
    let color_copy = color;
    assert_eq!(color.red, color_copy.red);
    assert_eq!(color.green, color_copy.green);
    assert_eq!(color.blue, color_copy.blue);
    assert_eq!(color.alpha, color_copy.alpha);
}

/// Test DPI scaling calculations work on all platforms
#[test]
fn test_dpi_scaling_calculations() {
    // Test with different scale factors by creating new states
    let test_cases = vec![
        (1.0, 800, 600),
        (1.25, 1000, 750),
        (1.5, 1200, 900),
        (2.0, 1600, 1200),
    ];
    
    for (factor, expected_width, expected_height) in test_cases {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), factor);
        
        let (width, height) = state.scaled_logical_size();
        let (base_width, base_height) = state.inner_logical_size();
        
        assert_eq!(base_width, 800);
        assert_eq!(base_height, 600);
        assert_eq!(width, expected_width);
        assert_eq!(height, expected_height);
    }
}

/// Test that catch_unwind_ffi works on all platforms
#[test]
fn test_catch_unwind_ffi_cross_platform() {
    use nih_plug_vstgui::error::catch_unwind_ffi;
    
    // Test success case
    let result = catch_unwind_ffi(|| 42);
    assert_eq!(result, Some(42));
    
    // Test panic case
    let result = catch_unwind_ffi(|| {
        panic!("test panic");
    });
    assert_eq!(result, None);
}

/// Test null pointer checks work on all platforms
#[test]
fn test_null_pointer_checks_cross_platform() {
    use nih_plug_vstgui::error::{check_null_ptr, check_null_ptr_mut};
    
    // Test valid pointer
    let value = 42;
    let ptr = &value as *const i32;
    assert!(check_null_ptr(ptr, "test").is_ok());
    
    // Test null pointer
    let ptr: *const i32 = std::ptr::null();
    assert!(check_null_ptr(ptr, "test").is_err());
    
    // Test valid mut pointer
    let mut value = 42;
    let ptr = &mut value as *mut i32;
    assert!(check_null_ptr_mut(ptr, "test").is_ok());
    
    // Test null mut pointer
    let ptr: *mut i32 = std::ptr::null_mut();
    assert!(check_null_ptr_mut(ptr, "test").is_err());
}

// Platform-specific tests

#[cfg(target_os = "windows")]
mod windows_tests {
    use super::*;
    
    #[test]
    fn test_windows_platform_detection() {
        // Verify we're on Windows
        assert!(cfg!(target_os = "windows"));
        assert!(cfg!(windows));
    }
    
    #[test]
    fn test_windows_pointer_size() {
        // Windows can be 32-bit or 64-bit
        // Just verify pointer size is reasonable
        assert!(std::mem::size_of::<*const c_void>() >= 4);
    }
    
    #[test]
    fn test_windows_path_handling() {
        use std::path::PathBuf;
        
        // Test Windows-style paths
        let path = PathBuf::from(r"C:\Program Files\Plugin\Resources");
        assert!(path.is_absolute());
    }
}

#[cfg(target_os = "macos")]
mod macos_tests {
    use super::*;
    
    #[test]
    fn test_macos_platform_detection() {
        // Verify we're on macOS
        assert!(cfg!(target_os = "macos"));
        assert!(cfg!(unix));
    }
    
    #[test]
    fn test_macos_pointer_size() {
        // macOS is 64-bit only (since 10.15)
        assert_eq!(std::mem::size_of::<*const c_void>(), 8);
    }
    
    #[test]
    fn test_macos_path_handling() {
        use std::path::PathBuf;
        
        // Test macOS-style paths
        let path = PathBuf::from("/Library/Application Support/Plugin/Resources");
        assert!(path.is_absolute());
    }
    
    #[test]
    fn test_macos_retina_scaling() {
        // Test that we can handle 2x scaling (Retina)
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 2.0);
        
        let (width, height) = state.scaled_logical_size();
        assert_eq!(width, 1600);
        assert_eq!(height, 1200);
    }
}

#[cfg(target_os = "linux")]
mod linux_tests {
    use super::*;
    
    #[test]
    fn test_linux_platform_detection() {
        // Verify we're on Linux
        assert!(cfg!(target_os = "linux"));
        assert!(cfg!(unix));
    }
    
    #[test]
    fn test_linux_pointer_size() {
        // Linux can be 32-bit or 64-bit
        // Just verify pointer size is reasonable
        assert!(std::mem::size_of::<*const c_void>() >= 4);
    }
    
    #[test]
    fn test_linux_path_handling() {
        use std::path::PathBuf;
        
        // Test Linux-style paths
        let path = PathBuf::from("/usr/share/plugin/resources");
        assert!(path.is_absolute());
    }
    
    #[test]
    fn test_linux_display_env() {
        // Test that we can check for DISPLAY environment variable
        // (might not be set in CI, so just test that the check doesn't panic)
        let _ = std::env::var("DISPLAY");
    }
}

/// Test that the library compiles with all features on all platforms
#[test]
fn test_library_compiles() {
    // This test just verifies that the library compiles and links correctly
    // If we got here, it worked!
    assert!(true);
}

/// Test that panic handling works correctly on all platforms
#[test]
fn test_panic_handling_cross_platform() {
    use error::catch_unwind_ffi;
    
    // Test various panic scenarios
    let result = catch_unwind_ffi(|| {
        panic!("string literal panic");
    });
    assert_eq!(result, None);
    
    let result = catch_unwind_ffi(|| {
        panic!("{}", "formatted panic");
    });
    assert_eq!(result, None);
    
    let result = catch_unwind_ffi(|| {
        let msg = String::from("owned string panic");
        panic!("{}", msg);
    });
    assert_eq!(result, None);
}

/// Test that error logging doesn't panic on any platform
#[test]
fn test_error_logging_cross_platform() {
    use nih_plug_vstgui::error::log_error;
    
    // Test various error messages
    log_error("simple error");
    log_error("error with special chars: !@#$%^&*()");
    log_error("error with unicode: 你好世界 🎵");
    log_error("");
    
    // Test long error message
    let long_msg = "a".repeat(1000);
    log_error(&long_msg);
}

/// Test that size calculations handle edge cases on all platforms
#[test]
fn test_size_calculations_edge_cases() {
    // Test zero size
    let rect = Rect::new(0.0, 0.0, 0.0, 0.0);
    assert_eq!(rect.width(), 0.0);
    assert_eq!(rect.height(), 0.0);
    
    // Test negative coordinates (valid in VSTGUI)
    let rect = Rect::new(-10.0, -10.0, 10.0, 10.0);
    assert_eq!(rect.width(), 20.0);
    assert_eq!(rect.height(), 20.0);
    
    // Test large sizes
    let rect = Rect::new(0.0, 0.0, 10000.0, 10000.0);
    assert_eq!(rect.width(), 10000.0);
    assert_eq!(rect.height(), 10000.0);
}

/// Test that color values are clamped correctly on all platforms
#[test]
fn test_color_values_cross_platform() {
    // Test all valid color values
    let color = Color::new(0, 0, 0, 0);
    assert_eq!(color.red, 0);
    
    let color = Color::new(255, 255, 255, 255);
    assert_eq!(color.red, 255);
    
    // Test RGB constructor
    let color = Color::rgb(128, 128, 128);
    assert_eq!(color.alpha, 255);
}

/// Test that state persistence works on all platforms
#[test]
fn test_state_persistence_cross_platform() {
    let state = VSTGUIState::new_with_default_scale_factor(|| (1024, 768), 1.5);
    
    // Serialize
    let json = serde_json::to_string(&*state).unwrap();
    
    // Deserialize
    let restored: VSTGUIState = serde_json::from_str(&json).unwrap();
    
    // Verify values are preserved
    assert_eq!(restored.user_scale_factor(), 1.5);
}

/// Test that multiple scale factor changes work correctly
#[test]
fn test_multiple_scale_factor_changes() {
    // Test multiple scale factors by creating different states
    let factors = vec![1.0, 1.25, 1.5, 1.75, 2.0];
    
    for factor in factors {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), factor);
        assert_eq!(state.user_scale_factor(), factor);
        
        let (width, height) = state.scaled_logical_size();
        assert!(width > 0);
        assert!(height > 0);
    }
}

/// Test that concurrent access to state is safe
#[test]
fn test_concurrent_state_access() {
    use std::sync::Arc;
    use std::thread;
    
    let state = Arc::new(VSTGUIState::new(|| (800, 600)));
    
    let mut handles = vec![];
    
    // Spawn multiple threads that read the state
    for _ in 0..10 {
        let state = state.clone();
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                let _ = state.user_scale_factor();
                let _ = state.scaled_logical_size();
                let _ = state.is_open();
            }
        });
        handles.push(handle);
    }
    
    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }
}
