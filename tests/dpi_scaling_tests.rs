//! DPI scaling tests for nih_plug_vstgui.
//!
//! These tests verify that DPI scaling works correctly on all platforms,
//! including Windows (100%, 125%, 150%, 200%), macOS (Retina 2x), and Linux (various DPI settings).

use nih_plug_vstgui::*;

/// Test basic scale factor calculations
#[test]
fn test_scale_factor_calculations() {
    // Test 100% scaling (1.0)
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 800);
    assert_eq!(height, 600);
    
    // Test 125% scaling (1.25)
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.25);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 1000);
    assert_eq!(height, 750);
    
    // Test 150% scaling (1.5)
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.5);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 1200);
    assert_eq!(height, 900);
    
    // Test 200% scaling (2.0)
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 2.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 1600);
    assert_eq!(height, 1200);
}

/// Test fractional scale factors
#[test]
fn test_fractional_scale_factors() {
    let test_cases = vec![
        (1.1, 1100, 880),
        (1.3, 1300, 1040),
        (1.4, 1400, 1120),
        (1.75, 1750, 1400),
        (2.5, 2500, 2000),
    ];
    
    for (factor, expected_width, expected_height) in test_cases {
        let state = VSTGUIState::new_with_default_scale_factor(|| (1000, 800), factor);
        let (width, height) = state.scaled_logical_size();
        assert_eq!(width, expected_width, "Width mismatch for factor {}", factor);
        assert_eq!(height, expected_height, "Height mismatch for factor {}", factor);
    }
}

/// Test that scale factor changes are atomic
#[test]
fn test_scale_factor_atomicity() {
    use std::thread;
    
    let mut handles = vec![];
    
    // Spawn threads that create states with different scale factors
    for i in 0..10 {
        let handle = thread::spawn(move || {
            let factor = 1.0 + (i as f64 * 0.1);
            let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), factor);
            assert_eq!(state.user_scale_factor(), factor);
        });
        handles.push(handle);
    }
    
    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }
}

/// Test scale factor with very small sizes
#[test]
fn test_scale_factor_small_sizes() {
    let state = VSTGUIState::new_with_default_scale_factor(|| (10, 10), 2.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 20);
    assert_eq!(height, 20);
    
    let state = VSTGUIState::new_with_default_scale_factor(|| (10, 10), 1.5);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 15);
    assert_eq!(height, 15);
}

/// Test scale factor with very large sizes
#[test]
fn test_scale_factor_large_sizes() {
    let state = VSTGUIState::new_with_default_scale_factor(|| (4000, 3000), 2.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 8000);
    assert_eq!(height, 6000);
    
    let state = VSTGUIState::new_with_default_scale_factor(|| (4000, 3000), 1.5);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 6000);
    assert_eq!(height, 4500);
}

/// Test that scale factor doesn't affect inner logical size
#[test]
fn test_scale_factor_preserves_logical_size() {
    let factors = vec![1.0, 1.25, 1.5, 2.0, 2.5];
    
    for factor in factors {
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), factor);
        
        // Inner logical size should always be the same
        let (width, height) = state.inner_logical_size();
        assert_eq!(width, 800);
        assert_eq!(height, 600);
    }
}

/// Test scale factor rounding behavior
#[test]
fn test_scale_factor_rounding() {
    // Test that rounding works correctly for fractional results
    let state = VSTGUIState::new_with_default_scale_factor(|| (100, 100), 1.33);
    let (width, height) = state.scaled_logical_size();
    // 100 * 1.33 = 133.0, should round to 133
    assert_eq!(width, 133);
    assert_eq!(height, 133);
    
    let state = VSTGUIState::new_with_default_scale_factor(|| (100, 100), 1.66);
    let (width, height) = state.scaled_logical_size();
    // 100 * 1.66 = 166.0, should round to 166
    assert_eq!(width, 166);
    assert_eq!(height, 166);
}

/// Test scale factor with odd dimensions
#[test]
fn test_scale_factor_odd_dimensions() {
    let state = VSTGUIState::new_with_default_scale_factor(|| (801, 601), 1.5);
    let (width, height) = state.scaled_logical_size();
    // 801 * 1.5 = 1201.5, should round to 1202
    // 601 * 1.5 = 901.5, should round to 902
    assert_eq!(width, 1202);
    assert_eq!(height, 902);
}

/// Test that scale factor persists through serialization
#[test]
fn test_scale_factor_persistence() {
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.75);
    
    // Serialize
    let json = serde_json::to_string(&*state).unwrap();
    
    // Deserialize
    let restored: VSTGUIState = serde_json::from_str(&json).unwrap();
    
    // Verify scale factor is preserved
    assert_eq!(restored.user_scale_factor(), 1.75);
}

/// Test scale factor edge cases
#[test]
fn test_scale_factor_edge_cases() {
    // Test minimum reasonable scale factor
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 0.5);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 400);
    assert_eq!(height, 300);
    
    // Test maximum reasonable scale factor
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 4.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 3200);
    assert_eq!(height, 2400);
}

/// Test that zero scale factor doesn't cause issues
#[test]
fn test_zero_scale_factor() {
    // Setting zero scale factor should still work (though not recommended)
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 0.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 0);
    assert_eq!(height, 0);
}

/// Test negative scale factor (invalid but shouldn't crash)
#[test]
fn test_negative_scale_factor() {
    // Negative scale factor is invalid but shouldn't crash
    let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), -1.0);
    let _ = state.scaled_logical_size();
    // Just verify it doesn't panic
}

/// Test scale factor with zero-sized window
#[test]
fn test_scale_factor_zero_size() {
    let state = VSTGUIState::new_with_default_scale_factor(|| (0, 0), 2.0);
    let (width, height) = state.scaled_logical_size();
    assert_eq!(width, 0);
    assert_eq!(height, 0);
}

// Platform-specific DPI tests

#[cfg(target_os = "windows")]
mod windows_dpi_tests {
    use super::*;
    
    /// Test Windows standard DPI settings
    #[test]
    fn test_windows_standard_dpi() {
        // Windows standard DPI settings
        let dpi_settings = vec![
            (1.0, "100%", 800, 600),
            (1.25, "125%", 1000, 750),
            (1.5, "150%", 1200, 900),
            (1.75, "175%", 1400, 1050),
            (2.0, "200%", 1600, 1200),
            (2.25, "225%", 1800, 1350),
            (2.5, "250%", 2000, 1500),
        ];
        
        for (factor, label, expected_width, expected_height) in dpi_settings {
            let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), factor);
            let (width, height) = state.scaled_logical_size();
            
            assert_eq!(width, expected_width, "Width mismatch for {}", label);
            assert_eq!(height, expected_height, "Height mismatch for {}", label);
        }
    }
    
    /// Test Windows per-monitor DPI
    #[test]
    fn test_windows_per_monitor_dpi() {
        // Simulate moving between monitors with different DPI
        let monitors = vec![
            (1.0, "Primary 1080p", 1920, 1080),
            (1.5, "Secondary 1440p", 2880, 1620),
            (2.0, "4K monitor", 3840, 2160),
        ];
        
        for (factor, label, expected_width, expected_height) in monitors {
            let state = VSTGUIState::new_with_default_scale_factor(|| (1920, 1080), factor);
            let (width, height) = state.scaled_logical_size();
            
            println!("{}: {}x{}", label, width, height);
            assert_eq!(width, expected_width);
            assert_eq!(height, expected_height);
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_dpi_tests {
    use super::*;
    
    /// Test macOS Retina display scaling
    #[test]
    fn test_macos_retina_scaling() {
        // Non-Retina (1x)
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 1.0);
        let (width, height) = state.scaled_logical_size();
        assert_eq!(width, 800);
        assert_eq!(height, 600);
        
        // Retina (2x)
        let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), 2.0);
        let (width, height) = state.scaled_logical_size();
        assert_eq!(width, 1600);
        assert_eq!(height, 1200);
    }
    
    /// Test macOS scaled resolutions
    #[test]
    fn test_macos_scaled_resolutions() {
        // macOS allows various scaled resolutions on Retina displays
        let scales = vec![
            (1.0, "Default", 1440, 900),
            (1.25, "More Space", 1800, 1125),
            (1.5, "Even More Space", 2160, 1350),
            (2.0, "Retina", 2880, 1800),
        ];
        
        for (factor, label, expected_width, expected_height) in scales {
            let state = VSTGUIState::new_with_default_scale_factor(|| (1440, 900), factor);
            let (width, height) = state.scaled_logical_size();
            
            println!("{}: {}x{}", label, width, height);
            assert_eq!(width, expected_width);
            assert_eq!(height, expected_height);
        }
    }
}

#[cfg(target_os = "linux")]
mod linux_dpi_tests {
    use super::*;
    
    /// Test Linux X11 DPI settings
    #[test]
    fn test_linux_x11_dpi() {
        // Common Linux DPI settings (96 DPI is default)
        let dpi_settings = vec![
            (1.0, "96 DPI (default)", 800, 600),
            (1.25, "120 DPI", 1000, 750),
            (1.5, "144 DPI", 1200, 900),
            (2.0, "192 DPI (HiDPI)", 1600, 1200),
        ];
        
        for (factor, label, expected_width, expected_height) in dpi_settings {
            let state = VSTGUIState::new_with_default_scale_factor(|| (800, 600), factor);
            let (width, height) = state.scaled_logical_size();
            
            println!("{}: {}x{}", label, width, height);
            assert_eq!(width, expected_width);
            assert_eq!(height, expected_height);
        }
    }
    
    /// Test Linux fractional scaling
    #[test]
    fn test_linux_fractional_scaling() {
        // GNOME and KDE support fractional scaling
        let scales = vec![
            (1.0, "100%", 1920, 1080),
            (1.25, "125%", 2400, 1350),
            (1.5, "150%", 2880, 1620),
            (1.75, "175%", 3360, 1890),
            (2.0, "200%", 3840, 2160),
        ];
        
        for (factor, label, expected_width, expected_height) in scales {
            let state = VSTGUIState::new_with_default_scale_factor(|| (1920, 1080), factor);
            let (width, height) = state.scaled_logical_size();
            
            assert_eq!(width, expected_width, "Width mismatch for {}", label);
            assert_eq!(height, expected_height, "Height mismatch for {}", label);
        }
    }
}

/// Test that DPI scaling works with different aspect ratios
#[test]
fn test_dpi_scaling_aspect_ratios() {
    let aspect_ratios = vec![
        (800, 600, "4:3", 1200, 900),
        (1024, 768, "4:3", 1536, 1152),
        (1280, 720, "16:9", 1920, 1080),
        (1920, 1080, "16:9", 2880, 1620),
        (2560, 1440, "16:9", 3840, 2160),
        (3840, 2160, "16:9", 5760, 3240),
        (1440, 900, "16:10", 2160, 1350),
        (1680, 1050, "16:10", 2520, 1575),
    ];
    
    for (width, height, label, expected_width, expected_height) in aspect_ratios {
        let state = VSTGUIState::new_with_default_scale_factor(move || (width, height), 1.5);
        let (scaled_width, scaled_height) = state.scaled_logical_size();
        
        println!("{} ({}x{}) @ 1.5x = {}x{}", label, width, height, scaled_width, scaled_height);
        
        assert_eq!(scaled_width, expected_width);
        assert_eq!(scaled_height, expected_height);
    }
}
