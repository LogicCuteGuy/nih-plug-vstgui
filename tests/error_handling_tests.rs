//! Integration tests for error handling in nih_plug_vstgui.
//!
//! These tests verify that error handling works correctly across the FFI boundary
//! and that all error types are properly implemented.

use nih_plug_vstgui::error::{VSTGUIError, Result, catch_unwind_ffi, check_null_ptr, check_null_ptr_mut, log_error};

#[test]
fn test_vstgui_error_implements_error_trait() {
    // Verify that VSTGUIError implements std::error::Error
    fn assert_is_error<T: std::error::Error>() {}
    assert_is_error::<VSTGUIError>();
}

#[test]
fn test_all_error_variants_display() {
    // Test that all error variants have proper Display implementations
    let errors = vec![
        VSTGUIError::NullPointer,
        VSTGUIError::InvalidHandle,
        VSTGUIError::CreationFailed,
        VSTGUIError::OperationFailed("test operation".to_string()),
        VSTGUIError::PlatformError("platform specific error".to_string()),
        VSTGUIError::WindowOpenFailed,
        VSTGUIError::WindowCloseFailed,
        VSTGUIError::InvalidView,
        VSTGUIError::InvalidControl,
        VSTGUIError::ResourceLoadFailed("test.png".to_string()),
        VSTGUIError::InvalidParameter("invalid size".to_string()),
        VSTGUIError::ThreadSafetyViolation,
    ];

    for error in errors {
        // Ensure Display is implemented and doesn't panic
        let display_string = format!("{}", error);
        assert!(!display_string.is_empty());
        
        // Ensure Debug is implemented
        let debug_string = format!("{:?}", error);
        assert!(!debug_string.is_empty());
    }
}

#[test]
fn test_error_equality() {
    // Test that error equality works correctly
    assert_eq!(VSTGUIError::NullPointer, VSTGUIError::NullPointer);
    assert_ne!(VSTGUIError::NullPointer, VSTGUIError::InvalidHandle);
    
    assert_eq!(
        VSTGUIError::OperationFailed("test".to_string()),
        VSTGUIError::OperationFailed("test".to_string())
    );
    assert_ne!(
        VSTGUIError::OperationFailed("test1".to_string()),
        VSTGUIError::OperationFailed("test2".to_string())
    );
}

#[test]
fn test_result_type_alias() {
    // Test that the Result type alias works correctly
    fn returns_ok() -> Result<i32> {
        Ok(42)
    }
    
    fn returns_err() -> Result<i32> {
        Err(VSTGUIError::CreationFailed)
    }
    
    assert_eq!(returns_ok().unwrap(), 42);
    assert!(returns_err().is_err());
    assert_eq!(returns_err().unwrap_err(), VSTGUIError::CreationFailed);
}

#[test]
fn test_catch_unwind_ffi_success() {
    // Test that catch_unwind_ffi returns Some on success
    let result = catch_unwind_ffi(|| {
        42
    });
    
    assert_eq!(result, Some(42));
}

#[test]
fn test_catch_unwind_ffi_panic_str() {
    // Test that catch_unwind_ffi returns None on panic with &str
    let result = catch_unwind_ffi(|| {
        panic!("test panic");
    });
    
    assert_eq!(result, None);
}

#[test]
fn test_catch_unwind_ffi_panic_string() {
    // Test that catch_unwind_ffi returns None on panic with String
    let result = catch_unwind_ffi(|| {
        let msg = String::from("test panic with string");
        panic!("{}", msg);
    });
    
    assert_eq!(result, None);
}

#[test]
fn test_catch_unwind_ffi_with_return_value() {
    // Test that catch_unwind_ffi preserves return values
    let result = catch_unwind_ffi(|| {
        let x = 10;
        let y = 32;
        x + y
    });
    
    assert_eq!(result, Some(42));
}

#[test]
fn test_check_null_ptr_valid() {
    // Test that check_null_ptr succeeds with valid pointer
    let value = 42;
    let ptr = &value as *const i32;
    
    let result = check_null_ptr(ptr, "test pointer");
    assert!(result.is_ok());
}

#[test]
fn test_check_null_ptr_null() {
    // Test that check_null_ptr fails with null pointer
    let ptr: *const i32 = std::ptr::null();
    
    let result = check_null_ptr(ptr, "test pointer");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), VSTGUIError::NullPointer);
}

#[test]
fn test_check_null_ptr_mut_valid() {
    // Test that check_null_ptr_mut succeeds with valid pointer
    let mut value = 42;
    let ptr = &mut value as *mut i32;
    
    let result = check_null_ptr_mut(ptr, "test pointer");
    assert!(result.is_ok());
}

#[test]
fn test_check_null_ptr_mut_null() {
    // Test that check_null_ptr_mut fails with null pointer
    let ptr: *mut i32 = std::ptr::null_mut();
    
    let result = check_null_ptr_mut(ptr, "test pointer");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), VSTGUIError::NullPointer);
}

#[test]
fn test_log_error_doesnt_panic() {
    // Test that log_error doesn't panic
    log_error("test error message");
    log_error("another error message with special chars: !@#$%^&*()");
    log_error("");
}

#[test]
fn test_error_chain() {
    // Test that errors can be chained using ?
    fn inner_function() -> Result<i32> {
        Err(VSTGUIError::InvalidHandle)
    }
    
    fn outer_function() -> Result<i32> {
        inner_function()?;
        Ok(42)
    }
    
    let result = outer_function();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), VSTGUIError::InvalidHandle);
}

#[test]
fn test_error_conversion_in_result() {
    // Test that errors work with Result combinators
    let result: Result<i32> = Err(VSTGUIError::CreationFailed);
    
    let mapped = result.map_err(|e| match e {
        VSTGUIError::CreationFailed => VSTGUIError::OperationFailed("creation failed".to_string()),
        other => other,
    });
    
    assert!(mapped.is_err());
    assert_eq!(
        mapped.unwrap_err(),
        VSTGUIError::OperationFailed("creation failed".to_string())
    );
}

#[test]
fn test_multiple_null_checks() {
    // Test multiple null checks in sequence
    let value1 = 42;
    let value2 = 84;
    let ptr1 = &value1 as *const i32;
    let ptr2 = &value2 as *const i32;
    
    let result = (|| -> Result<()> {
        check_null_ptr(ptr1, "first pointer")?;
        check_null_ptr(ptr2, "second pointer")?;
        Ok(())
    })();
    
    assert!(result.is_ok());
}

#[test]
fn test_null_check_early_return() {
    // Test that null check causes early return
    let ptr1: *const i32 = std::ptr::null();
    let value2 = 42;
    let ptr2 = &value2 as *const i32;
    
    let result = (|| -> Result<()> {
        check_null_ptr(ptr1, "first pointer")?;
        check_null_ptr(ptr2, "second pointer")?; // Should not be reached
        Ok(())
    })();
    
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), VSTGUIError::NullPointer);
}

#[test]
fn test_catch_unwind_with_complex_closure() {
    // Test catch_unwind_ffi with a more complex closure
    struct TestData {
        value: i32,
    }
    
    let data = TestData { value: 42 };
    
    let result = catch_unwind_ffi(|| {
        data.value * 2
    });
    
    assert_eq!(result, Some(84));
}

#[test]
fn test_error_in_option_context() {
    // Test that errors work well with Option
    fn maybe_fail(should_fail: bool) -> Result<i32> {
        if should_fail {
            Err(VSTGUIError::OperationFailed("failed".to_string()))
        } else {
            Ok(42)
        }
    }
    
    let success = maybe_fail(false).ok();
    assert_eq!(success, Some(42));
    
    let failure = maybe_fail(true).ok();
    assert_eq!(failure, None);
}
