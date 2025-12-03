# nih_plug_vstgui Architecture

This document provides a detailed overview of the nih_plug_vstgui integration architecture, design decisions, and implementation details.

## Table of Contents

- [Overview](#overview)
- [Layer Architecture](#layer-architecture)
- [Memory Management](#memory-management)
- [Threading Model](#threading-model)
- [FFI Bridge](#ffi-bridge)
- [Type System](#type-system)
- [Parameter Binding](#parameter-binding)
- [Event System](#event-system)
- [Resource Management](#resource-management)
- [Error Handling](#error-handling)
- [Build System](#build-system)

## Overview

The nih_plug_vstgui integration bridges three distinct worlds:

1. **Rust**: Memory-safe, strongly-typed, with ownership semantics
2. **VSTGUI (C++)**: Reference-counted, object-oriented, not thread-safe
3. **nih-plug**: Plugin framework with its own parameter and editor abstractions

The architecture is designed to:
- Maintain Rust's safety guarantees at FFI boundaries
- Respect VSTGUI's reference counting and threading requirements
- Integrate seamlessly with nih-plug's patterns and conventions
- Provide an ergonomic API for plugin developers

## Layer Architecture

The integration consists of three distinct layers:

```
┌─────────────────────────────────────────────────────────────┐
│                    Plugin (Rust)                             │
│  ┌────────────────────────────────────────────────────┐    │
│  │         nih-plug Plugin Implementation              │    │
│  └────────────────────────────────────────────────────┘    │
│                           │                                  │
│                           │ Editor trait                     │
│                           ▼                                  │
│  ┌────────────────────────────────────────────────────┐    │
│  │           nih_plug_vstgui Integration               │    │
│  │  ┌──────────────────────────────────────────────┐  │    │
│  │  │  VSTGUIEditor (Editor implementation)        │  │    │
│  │  └──────────────────────────────────────────────┘  │    │
│  │  ┌──────────────────────────────────────────────┐  │    │
│  │  │  Safe Rust Wrappers                          │  │    │
│  │  │  - Frame, View, Control types                │  │    │
│  │  │  - Resource management                       │  │    │
│  │  │  - Event handling                            │  │    │
│  │  └──────────────────────────────────────────────┘  │    │
│  │  ┌──────────────────────────────────────────────┐  │    │
│  │  │  FFI Bindings (bindgen + manual)            │  │    │
│  │  └──────────────────────────────────────────────┘  │    │
│  └────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────┘
                           │
                           │ C++ FFI
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                    VSTGUI (C++)                              │
│  ┌────────────────────────────────────────────────────┐    │
│  │  CFrame, CView, CControl, etc.                      │    │
│  └────────────────────────────────────────────────────┘    │
│                           │                                  │
│                           │ Platform API                     │
│                           ▼                                  │
│  ┌────────────────────────────────────────────────────┐    │
│  │  Platform Implementation (Win32/Cocoa/X11)         │    │
│  └────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────┘
```

### Layer 1: FFI Bindings

The lowest layer consists of raw FFI bindings to VSTGUI's C++ API:

- **Generated Bindings**: Created by bindgen from C++ headers
- **Manual Wrappers**: C++ wrapper functions that provide C-compatible interfaces
- **Type Definitions**: FFI-safe type definitions for passing data across the boundary

Key files:
- `wrapper.h` / `wrapper.cpp`: C++ wrapper functions
- `src/ffi.rs`: Generated and manual FFI declarations
- `build.rs`: Build script that generates bindings and compiles C++

### Layer 2: Safe Rust Wrappers

The middle layer provides safe, idiomatic Rust wrappers:

- **Frame**: Manages the root VSTGUI window
- **View**: Represents UI elements
- **Control**: Interactive elements with values
- **DrawContext**: Custom drawing operations
- **Bitmap/Font**: Resource management

These wrappers:
- Use `NonNull<T>` for non-nullable pointers
- Implement `Drop` for automatic cleanup
- Check for null pointers at all FFI boundaries
- Enforce thread safety in debug builds
- Provide ergonomic Rust APIs

Key files:
- `src/frame.rs`, `src/view.rs`, `src/control.rs`
- `src/draw_context.rs`, `src/custom_view.rs`
- `src/bitmap.rs`, `src/font.rs`

### Layer 3: nih-plug Integration

The top layer integrates with nih-plug:

- **VSTGUIEditor**: Implements nih-plug's `Editor` trait
- **VSTGUIState**: Persistent editor state (window size, scale factor)
- **ParamControl**: Binds VSTGUI controls to nih-plug parameters
- **create_vstgui_editor()**: Factory function following nih-plug conventions

Key files:
- `src/editor.rs`: Editor implementation
- `src/state.rs`: State management
- `src/param_control.rs`: Parameter binding
- `src/lib.rs`: Public API

## Memory Management

VSTGUI uses reference counting for memory management, which must be carefully bridged to Rust's ownership system.

### Reference Counting

VSTGUI objects inherit from `CBaseObject` which provides:
- `remember()`: Increments reference count
- `forget()`: Decrements reference count, destroys object when count reaches 0

Our Rust wrappers:
- Call `remember()` when creating a wrapper from a pointer (in `from_ptr()`)
- Call `forget()` in the `Drop` implementation
- Never expose raw pointers that could outlive the wrapper

Example from `View`:

```rust
impl View {
    pub unsafe fn from_ptr(ptr: *mut ffi::View) -> Result<Self, ViewError> {
        let inner = NonNull::new(ptr).ok_or(ViewError::NullPointer)?;
        
        // Increment reference count
        unsafe {
            ffi::vstgui_view_add_ref(ptr);
        }
        
        Ok(Self {
            inner,
            _marker: PhantomData,
        })
    }
}

impl Drop for View {
    fn drop(&mut self) {
        // Decrement reference count
        unsafe {
            ffi::vstgui_view_release(self.inner.as_ptr());
        }
    }
}
```

### Ownership Rules

1. **Rust owns the wrapper**: The Rust wrapper owns its reference to the VSTGUI object
2. **VSTGUI owns the object**: The underlying C++ object is managed by VSTGUI's reference counting
3. **No aliasing**: We never create multiple Rust wrappers for the same object without incrementing the reference count
4. **Parent-child relationships**: When adding a view to a frame, VSTGUI takes ownership (increments ref count)

## Threading Model

VSTGUI is **not thread-safe** and must be accessed from the main/GUI thread only.

### Thread Safety Enforcement

In debug builds, we enforce thread safety:

```rust
// Store the main thread ID on first use
static MAIN_THREAD_ID: OnceLock<ThreadId> = OnceLock::new();

pub fn assert_main_thread() -> Result<()> {
    #[cfg(debug_assertions)]
    {
        let main_thread_id = MAIN_THREAD_ID.get_or_init(|| std::thread::current().id());
        let current_thread_id = std::thread::current().id();

        if *main_thread_id != current_thread_id {
            return Err(VSTGUIError::ThreadSafetyViolation);
        }
    }
    Ok(())
}
```

All VSTGUI operations call `assert_main_thread()` in debug builds. In release builds, this is a no-op for performance.

### Parameter Updates from Audio Thread

Parameter changes from the audio thread must be queued and applied on the GUI thread:

1. Audio thread calls `param_value_changed()` on the Editor
2. Editor queues the update (or ignores it, as ParamControl handles updates)
3. GUI thread processes the queue during idle or event handling
4. ParamControl updates the VSTGUI control

## FFI Bridge

The FFI bridge consists of C++ wrapper functions that provide C-compatible interfaces to VSTGUI.

### C++ Wrapper Pattern

```cpp
// wrapper.cpp
extern "C" {
    void* vstgui_frame_new(VSTGUIRect rect, void* system_window) {
        CRect cRect(rect.left, rect.top, rect.right, rect.bottom);
        CFrame* frame = new CFrame(cRect, nullptr);
        if (frame) {
            frame->remember(); // Increment ref count for Rust
        }
        return frame;
    }

    void vstgui_frame_free(void* frame) {
        if (frame) {
            static_cast<CFrame*>(frame)->forget();
        }
    }
}
```

### Callback Bridge

For callbacks from C++ to Rust, we use function pointers and user data:

```cpp
// C++ side
typedef void (*ControlValueChangedCallback)(void* user_data, void* control);

void vstgui_control_set_listener(
    void* control,
    void* user_data,
    ControlValueChangedCallback value_changed,
    ControlBeginEditCallback begin_edit,
    ControlEndEditCallback end_edit
) {
    // Store callbacks and user_data in the control
    // Call them when events occur
}
```

```rust
// Rust side
unsafe extern "C" fn control_value_changed_callback(
    user_data: *mut c_void,
    control: *mut ffi::Control,
) {
    catch_unwind_ffi(|| {
        let listener = &mut *(user_data as *mut Box<dyn ControlListener>);
        if let Ok(control_wrapper) = Control::from_ptr(control) {
            listener.value_changed(&control_wrapper);
        }
    });
}
```

## Type System

### Core Types

We provide Rust types that mirror VSTGUI's core types:

- **Rect**: Rectangle with left, top, right, bottom coordinates
- **Point**: 2D point with x, y coordinates
- **Color**: RGBA color with 8-bit components

These types:
- Implement `Copy` for efficiency
- Provide `From` conversions to/from FFI types
- Include helper methods (e.g., `width()`, `height()`)

### Type Conversions

Conversions are implemented using `From` traits:

```rust
impl From<Rect> for ffi::Rect {
    fn from(rect: Rect) -> Self {
        ffi::Rect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }
}

impl From<ffi::Rect> for Rect {
    fn from(rect: ffi::Rect) -> Self {
        Rect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }
}
```

This allows seamless conversion at FFI boundaries:

```rust
let rust_rect = Rect::new(0.0, 0.0, 100.0, 50.0);
let ffi_rect: ffi::Rect = rust_rect.into();
unsafe {
    ffi::vstgui_view_set_size(view_ptr, ffi_rect);
}
```

## Parameter Binding

Parameter binding connects VSTGUI controls to nih-plug parameters.

### ParamControl

`ParamControl` wraps a VSTGUI control and automatically:
- Updates the control when the parameter changes
- Calls `begin_edit()` when the user starts interacting
- Updates the parameter value during interaction
- Calls `end_edit()` when the user finishes

```rust
pub struct ParamControl {
    control: Control,
    param_ptr: ParamPtr,
    context: Arc<dyn GuiContext>,
}

impl ParamControl {
    pub fn new<P: Param>(
        mut control: Control,
        param: &P,
        context: Arc<dyn GuiContext>,
    ) -> Self {
        let param_ptr = param.as_ptr();
        
        // Create a listener that handles parameter updates
        let listener = ParamControlListener {
            param_ptr,
            context: context.clone(),
        };
        
        control.set_listener(Box::new(listener));
        
        Self {
            control,
            param_ptr,
            context,
        }
    }
}
```

### Parameter Update Flow

1. **User Interaction → Parameter**:
   - User clicks control
   - `begin_edit()` called → `GuiContext::raw_begin_set_parameter()`
   - User drags control
   - `value_changed()` called → `GuiContext::raw_set_parameter_normalized()`
   - User releases control
   - `end_edit()` called → `GuiContext::raw_end_set_parameter()`

2. **Parameter → Control**:
   - Parameter changes (automation, preset, etc.)
   - `param_value_changed()` called on Editor
   - `ParamControl::update_from_param()` called
   - Control value updated

## Event System

The event system bridges VSTGUI's event handling to Rust callbacks.

### Mouse Events

```rust
pub trait MouseEventHandler: Send {
    fn on_mouse_down(&mut self, event: MouseEvent) -> bool;
    fn on_mouse_up(&mut self, event: MouseEvent) -> bool;
    fn on_mouse_moved(&mut self, event: MouseEvent) -> bool;
    fn on_mouse_dragged(&mut self, event: MouseEvent) -> bool;
}
```

Mouse events include:
- Position (x, y coordinates)
- Button (left, right, middle)
- Modifiers (shift, ctrl, alt, cmd)

### Keyboard Events

```rust
pub trait KeyboardEventHandler: Send {
    fn on_key_down(&mut self, event: KeyboardEvent) -> bool;
    fn on_key_up(&mut self, event: KeyboardEvent) -> bool;
}
```

Keyboard events include:
- Virtual key code
- Character (if printable)
- Modifiers (shift, ctrl, alt, cmd)

### Event Flow

1. Platform generates event (mouse click, key press, etc.)
2. VSTGUI receives event and dispatches to appropriate view
3. C++ wrapper calls Rust callback with event data
4. Rust handler processes event and returns handled/not-handled
5. If not handled, VSTGUI continues event propagation

## Resource Management

Resources (bitmaps, fonts) are managed through safe wrappers.

### Bitmap

```rust
pub struct Bitmap {
    inner: NonNull<ffi::Bitmap>,
    _marker: PhantomData<ffi::Bitmap>,
}

impl Bitmap {
    pub fn from_path(path: &str) -> Result<Self, VSTGUIError> {
        let c_path = CString::new(path)?;
        let ptr = unsafe { ffi::vstgui_bitmap_new(c_path.as_ptr()) };
        
        if ptr.is_null() {
            return Err(VSTGUIError::ResourceLoadFailed(path.to_string()));
        }
        
        Ok(Self {
            inner: NonNull::new(ptr).unwrap(),
            _marker: PhantomData,
        })
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            ffi::vstgui_bitmap_free(self.inner.as_ptr());
        }
    }
}
```

### Font

```rust
pub struct FontDesc {
    inner: NonNull<ffi::FontDesc>,
    _marker: PhantomData<ffi::FontDesc>,
}

impl FontDesc {
    pub fn new(name: &str, size: f64, style: FontStyle) -> Result<Self, VSTGUIError> {
        let c_name = CString::new(name)?;
        let ptr = unsafe {
            ffi::vstgui_font_new(c_name.as_ptr(), size, style.bits())
        };
        
        if ptr.is_null() {
            return Err(VSTGUIError::CreationFailed);
        }
        
        Ok(Self {
            inner: NonNull::new(ptr).unwrap(),
            _marker: PhantomData,
        })
    }
}
```

## Error Handling

Comprehensive error handling at all FFI boundaries.

### Error Types

```rust
pub enum VSTGUIError {
    NullPointer,
    InvalidHandle,
    CreationFailed,
    OperationFailed(String),
    PlatformError(String),
    WindowOpenFailed,
    WindowCloseFailed,
    InvalidView,
    InvalidControl,
    ResourceLoadFailed(String),
    InvalidParameter(String),
    ThreadSafetyViolation,
}
```

### Panic Safety

All callbacks use `catch_unwind` to prevent panics from crossing FFI boundaries:

```rust
pub fn catch_unwind_ffi<F, R>(f: F) -> Option<R>
where
    F: FnOnce() -> R + std::panic::UnwindSafe,
{
    match std::panic::catch_unwind(f) {
        Ok(result) => Some(result),
        Err(panic_info) => {
            log_error(&format!("Panic in FFI callback: {:?}", panic_info));
            None
        }
    }
}
```

### Null Pointer Checks

All FFI calls check for null pointers:

```rust
pub fn check_null_ptr<T>(ptr: *const T, context: &str) -> Result<()> {
    if ptr.is_null() {
        log_error(&format!("Null pointer encountered: {}", context));
        Err(VSTGUIError::NullPointer)
    } else {
        Ok(())
    }
}
```

## Build System

The build system integrates CMake (for VSTGUI) with Cargo (for Rust).

### build.rs

```rust
fn main() {
    // Build VSTGUI with CMake
    let dst = cmake::Config::new("../../vstgui")
        .define("VSTGUI_STANDALONE", "OFF")
        .build();
    
    println!("cargo:rustc-link-search=native={}/lib", dst.display());
    println!("cargo:rustc-link-lib=static=vstgui");
    
    // Platform-specific linking
    #[cfg(target_os = "windows")]
    link_windows();
    
    #[cfg(target_os = "macos")]
    link_macos();
    
    #[cfg(target_os = "linux")]
    link_linux();
    
    // Generate bindings
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .expect("Unable to generate bindings");
    
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
```

### Platform-Specific Linking

**Windows:**
```rust
fn link_windows() {
    println!("cargo:rustc-link-lib=user32");
    println!("cargo:rustc-link-lib=gdi32");
    println!("cargo:rustc-link-lib=ole32");
    println!("cargo:rustc-link-lib=shell32");
}
```

**macOS:**
```rust
fn link_macos() {
    println!("cargo:rustc-link-lib=framework=Cocoa");
    println!("cargo:rustc-link-lib=framework=QuartzCore");
    println!("cargo:rustc-link-lib=framework=Accelerate");
}
```

**Linux:**
```rust
fn link_linux() {
    println!("cargo:rustc-link-lib=X11");
    println!("cargo:rustc-link-lib=cairo");
    println!("cargo:rustc-link-lib=fontconfig");
}
```

## Design Decisions

### Why NonNull instead of Option?

We use `NonNull<T>` instead of `Option<*mut T>` because:
- VSTGUI pointers should never be null after creation
- `NonNull` is more efficient (no extra discriminant)
- It makes the non-nullability explicit in the type system

### Why PhantomData?

We include `PhantomData<T>` in wrapper structs to:
- Indicate ownership of the pointed-to data
- Ensure proper variance for lifetime parameters
- Make the relationship between wrapper and pointee explicit

### Why Arc for State?

`VSTGUIState` is wrapped in `Arc` because:
- It needs to be shared between the plugin and editor
- It must persist across editor open/close cycles
- nih-plug's persistence system expects `Arc<T>`

### Why Separate Error Types?

Each module has its own error type (FrameError, ViewError, etc.) because:
- It provides more specific error information
- It allows module-specific error variants
- Errors can be converted to the general `VSTGUIError` when needed

## Future Improvements

Potential areas for enhancement:

1. **Async Operations**: Support for async resource loading
2. **More Widgets**: Wrappers for more VSTGUI widget types
3. **UI Description**: Support for VSTGUI's XML-based UI descriptions
4. **Animation**: Integration with VSTGUI's animation system
5. **Accessibility**: Screen reader and keyboard navigation support
6. **Performance**: Reduce FFI overhead through batching
7. **Testing**: More comprehensive integration tests

## References

- [VSTGUI Documentation](https://steinbergmedia.github.io/vst3_doc/vstgui/html/index.html)
- [nih-plug Documentation](https://github.com/robbert-vdh/nih-plug)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) - For FFI and unsafe code
- [Rust FFI Omnibus](http://jakegoulding.com/rust-ffi-omnibus/) - FFI patterns
