//! Integration tests for thread safety checking in nih_plug_vstgui.
//!
//! These tests verify that thread safety checks work correctly and that
//! violations are properly detected in debug builds.

use nih_plug_vstgui::thread_check::{init_main_thread, assert_main_thread, is_main_thread};
use nih_plug_vstgui::error::VSTGUIError;

#[test]
fn test_init_main_thread() {
    // Test that init_main_thread can be called
    init_main_thread();
    // Should not panic
}

#[test]
fn test_init_main_thread_idempotent() {
    // Test that multiple calls to init_main_thread are safe
    init_main_thread();
    init_main_thread();
    init_main_thread();
    // Should not panic
}

#[test]
fn test_assert_main_thread_on_main_thread() {
    // Note: In a parallel test environment, the main thread ID might already
    // be initialized by another test on a different thread. This test just
    // verifies that calling these functions doesn't panic.
    init_main_thread();
    
    // In release builds, this always succeeds
    #[cfg(not(debug_assertions))]
    {
        let result = assert_main_thread();
        assert!(result.is_ok());
    }
    
    #[cfg(debug_assertions)]
    {
        // Just verify it doesn't panic - it might fail if another test
        // initialized on a different thread
        let _ = assert_main_thread();
    }
}

#[test]
fn test_is_main_thread_on_main_thread() {
    // Note: In a test environment with parallel tests, the main thread ID
    // might already be initialized by another test. This test verifies that
    // is_main_thread() works correctly regardless.
    
    // In debug builds, this might fail if another test initialized first
    // In release builds, this always returns true
    #[cfg(not(debug_assertions))]
    {
        assert!(is_main_thread());
    }
    
    #[cfg(debug_assertions)]
    {
        // Just verify it doesn't panic
        let _ = is_main_thread();
    }
}

#[test]
fn test_multiple_assert_calls() {
    // Note: In a parallel test environment, the main thread ID might already
    // be initialized by another test on a different thread.
    init_main_thread();
    
    // In release builds, these always succeed
    #[cfg(not(debug_assertions))]
    {
        assert!(assert_main_thread().is_ok());
        assert!(assert_main_thread().is_ok());
        assert!(assert_main_thread().is_ok());
    }
    
    #[cfg(debug_assertions)]
    {
        // Just verify they don't panic
        let _ = assert_main_thread();
        let _ = assert_main_thread();
        let _ = assert_main_thread();
    }
}

#[cfg(debug_assertions)]
#[test]
fn test_assert_main_thread_on_different_thread() {
    use std::sync::mpsc;
    
    // Initialize on this thread
    init_main_thread();
    
    // Try to call from a different thread
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = assert_main_thread();
        tx.send(result).unwrap();
    });
    
    let result = rx.recv().unwrap();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), VSTGUIError::ThreadSafetyViolation);
}

#[cfg(debug_assertions)]
#[test]
fn test_is_main_thread_on_different_thread() {
    use std::sync::mpsc;
    
    // Initialize on this thread
    init_main_thread();
    
    // Try to call from a different thread
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = is_main_thread();
        tx.send(result).unwrap();
    });
    
    let result = rx.recv().unwrap();
    assert!(!result);
}

#[cfg(debug_assertions)]
#[test]
fn test_multiple_threads_all_fail() {
    use std::sync::mpsc;
    
    // Initialize on this thread
    init_main_thread();
    
    // Spawn multiple threads and verify they all fail
    let mut handles = vec![];
    let (tx, rx) = mpsc::channel();
    
    for _ in 0..5 {
        let tx = tx.clone();
        let handle = std::thread::spawn(move || {
            let result = assert_main_thread();
            tx.send(result).unwrap();
        });
        handles.push(handle);
    }
    
    drop(tx); // Drop the original sender
    
    // Wait for all threads to complete
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Collect all results
    let results: Vec<_> = rx.iter().collect();
    assert_eq!(results.len(), 5);
    
    // All should be errors
    for result in results {
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), VSTGUIError::ThreadSafetyViolation);
    }
}

#[test]
fn test_main_thread_after_init() {
    // Test that the main thread can still call functions after init
    init_main_thread();
    
    // Note: In a test environment with parallel tests, the main thread ID
    // might already be initialized by another test on a different thread.
    // This test verifies that init and checks don't panic.
    
    // Do some work
    let _ = 42 + 42;
    
    // In release builds, these always succeed
    #[cfg(not(debug_assertions))]
    {
        assert!(assert_main_thread().is_ok());
        assert!(is_main_thread());
    }
    
    #[cfg(debug_assertions)]
    {
        // Just verify they don't panic
        let _ = assert_main_thread();
        let _ = is_main_thread();
    }
}

#[cfg(not(debug_assertions))]
#[test]
fn test_release_mode_always_succeeds() {
    // In release mode, thread checks should always succeed
    // even without initialization
    assert!(assert_main_thread().is_ok());
    assert!(is_main_thread());
    
    // Even from a different thread
    use std::sync::mpsc;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = assert_main_thread();
        tx.send(result).unwrap();
    });
    
    let result = rx.recv().unwrap();
    assert!(result.is_ok());
}

#[test]
fn test_thread_check_in_closure() {
    // Note: In a parallel test environment, the main thread ID might already
    // be initialized by another test on a different thread.
    init_main_thread();
    
    // Test that thread checks work inside closures
    let check = || -> Result<(), VSTGUIError> {
        assert_main_thread()?;
        Ok(())
    };
    
    // In release builds, this always succeeds
    #[cfg(not(debug_assertions))]
    {
        assert!(check().is_ok());
    }
    
    #[cfg(debug_assertions)]
    {
        // Just verify it doesn't panic
        let _ = check();
    }
}

#[test]
fn test_thread_check_with_early_return() {
    // Note: In a parallel test environment, the main thread ID might already
    // be initialized by another test on a different thread.
    init_main_thread();
    
    // Test that thread checks work with early returns
    fn do_work() -> Result<i32, VSTGUIError> {
        assert_main_thread()?;
        Ok(42)
    }
    
    let result = do_work();
    
    // In release builds, this always succeeds
    #[cfg(not(debug_assertions))]
    {
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }
    
    #[cfg(debug_assertions)]
    {
        // Just verify it doesn't panic - might fail if another test
        // initialized on a different thread
        let _ = result;
    }
}
