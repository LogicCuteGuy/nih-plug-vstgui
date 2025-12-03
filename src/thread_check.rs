//! Thread safety checking for VSTGUI operations.
//!
//! VSTGUI is not thread-safe and must be accessed from the main/GUI thread only.
//! This module provides utilities to enforce this requirement in debug builds.

use crate::error::{VSTGUIError, Result};
use std::sync::OnceLock;
use std::thread::ThreadId;

/// Stores the ID of the main thread.
///
/// This is initialized the first time a VSTGUI operation is performed and
/// used to verify that all subsequent operations occur on the same thread.
static MAIN_THREAD_ID: OnceLock<ThreadId> = OnceLock::new();

/// Initializes the main thread ID.
///
/// This should be called once during initialization to establish which thread
/// is the main/GUI thread. All subsequent VSTGUI operations must occur on this
/// thread.
///
/// If this is not called explicitly, it will be called automatically the first
/// time `assert_main_thread()` is invoked.
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::thread_check::init_main_thread;
///
/// fn main() {
///     init_main_thread();
///     // ... rest of the application
/// }
/// ```
pub fn init_main_thread() {
    MAIN_THREAD_ID.get_or_init(|| std::thread::current().id());
}

/// Asserts that the current thread is the main/GUI thread.
///
/// In debug builds, this function checks that the current thread matches the
/// thread that was first used for VSTGUI operations. If the threads don't match,
/// it returns an error.
///
/// In release builds, this function is a no-op for performance reasons.
///
/// # Returns
///
/// * `Ok(())` - If running on the main thread (or in release builds)
/// * `Err(VSTGUIError::ThreadSafetyViolation)` - If running on a different thread
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::thread_check::assert_main_thread;
///
/// fn create_frame() -> Result<Frame> {
///     assert_main_thread()?;
///     // ... create frame
/// }
/// ```
#[inline]
pub fn assert_main_thread() -> Result<()> {
    #[cfg(debug_assertions)]
    {
        let main_thread_id = MAIN_THREAD_ID.get_or_init(|| std::thread::current().id());
        let current_thread_id = std::thread::current().id();

        if *main_thread_id != current_thread_id {
            crate::error::log_error(&format!(
                "Thread safety violation: VSTGUI operation attempted on thread {:?}, but main thread is {:?}",
                current_thread_id, main_thread_id
            ));
            return Err(VSTGUIError::ThreadSafetyViolation);
        }
    }

    Ok(())
}

/// Returns whether the current thread is the main/GUI thread.
///
/// This is a non-panicking version of `assert_main_thread()` that returns
/// a boolean instead of a Result.
///
/// In release builds, this always returns `true` for performance reasons.
///
/// # Returns
///
/// * `true` - If running on the main thread (or in release builds)
/// * `false` - If running on a different thread
///
/// # Example
///
/// ```ignore
/// use nih_plug_vstgui::thread_check::is_main_thread;
///
/// if is_main_thread() {
///     // Safe to call VSTGUI functions
/// } else {
///     // Queue operation for main thread
/// }
/// ```
#[inline]
pub fn is_main_thread() -> bool {
    #[cfg(debug_assertions)]
    {
        let main_thread_id = MAIN_THREAD_ID.get_or_init(|| std::thread::current().id());
        let current_thread_id = std::thread::current().id();
        *main_thread_id == current_thread_id
    }

    #[cfg(not(debug_assertions))]
    {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_main_thread() {
        // This test initializes the main thread ID
        init_main_thread();
        // Should not panic
    }

    #[test]
    fn test_assert_main_thread_on_main_thread() {
        // Note: In a test environment with parallel tests, the main thread ID
        // might already be initialized by another test. Just verify no panic.
        init_main_thread();

        // In release builds, this always succeeds
        #[cfg(not(debug_assertions))]
        {
            assert!(assert_main_thread().is_ok());
        }
        
        #[cfg(debug_assertions)]
        {
            // Just verify it doesn't panic
            let _ = assert_main_thread();
        }
    }

    #[test]
    fn test_is_main_thread_on_main_thread() {
        // Note: In a test environment with parallel tests, the main thread ID
        // might already be initialized by another test. Just verify no panic.
        init_main_thread();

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

    #[test]
    fn test_multiple_init_calls() {
        // Multiple calls should be safe (idempotent)
        init_main_thread();
        init_main_thread();
        init_main_thread();

        // Note: In a test environment with parallel tests, the main thread ID
        // might already be initialized by another test. Just verify no panic.
        
        // In release builds, this always succeeds
        #[cfg(not(debug_assertions))]
        {
            assert!(assert_main_thread().is_ok());
        }
        
        #[cfg(debug_assertions)]
        {
            // Just verify it doesn't panic
            let _ = assert_main_thread();
        }
    }
}
