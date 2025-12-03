# Troubleshooting Guide

This guide covers common issues you might encounter when using nih_plug_vstgui and how to resolve them.

## Table of Contents

- [Build Issues](#build-issues)
- [Runtime Errors](#runtime-errors)
- [Thread Safety Issues](#thread-safety-issues)
- [Memory Issues](#memory-issues)
- [Platform-Specific Issues](#platform-specific-issues)
- [Performance Issues](#performance-issues)
- [Debugging Tips](#debugging-tips)

## Build Issues

### CMake Not Found

**Symptom:**
```
error: failed to run custom build command for `nih_plug_vstgui`
CMake not found
```

**Solution:**
Install CMake 3.15 or later:

- **Windows**: Download from [cmake.org](https://cmake.org/download/) or use `winget install Kitware.CMake`
- **macOS**: `brew install cmake`
- **Linux**: `sudo apt-get install cmake` (Ubuntu/Debian) or `sudo dnf install cmake` (Fedora)

### C++ Compiler Not Found

**Symptom:**
```
error: No suitable C++ compiler found
```

**Solution:**

- **Windows**: Install Visual Studio 2019 or later with C++ development tools
- **macOS**: Install Xcode Command Line Tools: `xcode-select --install`
- **Linux**: Install GCC: `sudo apt-get install build-essential` or Clang: `sudo apt-get install clang`

### Bindgen Fails to Generate Bindings

**Symptom:**
```
error: Unable to generate bindings
```

**Solution:**

1. Ensure you have libclang installed:
   - **Windows**: Comes with Visual Studio
   - **macOS**: Comes with Xcode Command Line Tools
   - **Linux**: `sudo apt-get install libclang-dev`

2. Set the `LIBCLANG_PATH` environment variable if needed:
   ```bash
   export LIBCLANG_PATH=/usr/lib/llvm-14/lib
   ```

### Missing Platform Libraries (Linux)

**Symptom:**
```
error: linking with `cc` failed
/usr/bin/ld: cannot find -lX11
```

**Solution:**
Install required development libraries:

```bash
# Ubuntu/Debian
sudo apt-get install libx11-dev libxcursor-dev libxrandr-dev libcairo2-dev libfontconfig1-dev

# Fedora
sudo dnf install libX11-devel libXcursor-devel libXrandr-devel cairo-devel fontconfig-devel

# Arch
sudo pacman -S libx11 libxcursor libxrandr cairo fontconfig
```

### VSTGUI Submodule Not Initialized

**Symptom:**
```
error: VSTGUI source directory not found
```

**Solution:**
Initialize and update git submodules:

```bash
git submodule update --init --recursive
```

## Runtime Errors

### Null Pointer Errors

**Symptom:**
```
[VSTGUI Error] Null pointer encountered: frame creation
```

**Causes:**
1. VSTGUI failed to create an object (out of memory, invalid parameters)
2. Platform window system rejected the operation
3. Invalid parent window handle

**Solutions:**

1. Check that the parent window handle is valid
2. Verify window size is reasonable (not zero, not too large)
3. Check system resources (memory, window handles)
4. Enable debug logging to see more details:
   ```rust
   std::env::set_var("RUST_LOG", "debug");
   ```

### Window Won't Open

**Symptom:**
Editor window doesn't appear when plugin is loaded

**Causes:**
1. Invalid parent window handle
2. Platform-specific window creation failure
3. VSTGUI initialization failure

**Solutions:**

1. Verify the parent window handle is correct for your platform:
   ```rust
   let parent_window = match parent {
       ParentWindowHandle::X11Window(window_id) => window_id as *mut c_void,
       ParentWindowHandle::AppKitNsView(ns_view) => ns_view,
       ParentWindowHandle::Win32Hwnd(hwnd) => hwnd,
   };
   ```

2. Check host compatibility - some hosts have specific requirements

3. Try a minimal example first to isolate the issue

### Controls Don't Respond

**Symptom:**
VSTGUI controls are visible but don't respond to mouse clicks

**Causes:**
1. Mouse events not enabled on the view
2. View is not visible
3. View is behind another view
4. Event handler not set up correctly

**Solutions:**

1. Enable mouse events:
   ```rust
   view.set_mouse_enabled(true);
   view.set_visible(true);
   ```

2. Check view hierarchy - ensure the view is added to the frame

3. Verify event handlers are set up:
   ```rust
   view.set_mouse_handler(Box::new(MyMouseHandler));
   ```

### Parameter Updates Don't Work

**Symptom:**
Changing a parameter doesn't update the control, or vice versa

**Causes:**
1. ParamControl not set up correctly
2. Parameter pointer is invalid
3. GuiContext not available

**Solutions:**

1. Verify ParamControl is created correctly:
   ```rust
   let param_control = ParamControl::new(
       control,
       &params.gain,  // Make sure this is the right parameter
       context.clone(),
   );
   ```

2. Ensure the parameter exists and is accessible

3. Check that `update_from_param()` is called when parameters change

## Thread Safety Issues

### Thread Safety Violation

**Symptom:**
```
[VSTGUI Error] Thread safety violation: VSTGUI operation attempted on thread ThreadId(2), but main thread is ThreadId(1)
```

**Cause:**
VSTGUI operation called from a non-GUI thread

**Solution:**

1. Ensure all VSTGUI operations occur on the main/GUI thread

2. If you need to update the UI from another thread, queue the update:
   ```rust
   // From audio thread
   let update = UIUpdate::ParameterChanged(param_id, value);
   ui_queue.send(update).unwrap();
   
   // On GUI thread (in idle or event handler)
   while let Ok(update) = ui_queue.try_recv() {
       match update {
           UIUpdate::ParameterChanged(id, value) => {
               param_control.update_from_param(value);
           }
       }
   }
   ```

3. Use nih-plug's parameter change notifications which are already thread-safe

### Deadlock

**Symptom:**
Application freezes, no error message

**Causes:**
1. Holding a lock while calling VSTGUI (which might call back into Rust)
2. Circular callback dependencies
3. Blocking on the GUI thread

**Solutions:**

1. Never hold locks when calling VSTGUI:
   ```rust
   // BAD
   let _guard = mutex.lock();
   frame.add_view(view);  // Might call back into Rust
   
   // GOOD
   let view_ptr = {
       let _guard = mutex.lock();
       view.as_ptr()
   };
   frame.add_view(view_ptr);
   ```

2. Avoid blocking operations on the GUI thread

3. Use message passing instead of shared state when possible

## Memory Issues

### Memory Leak

**Symptom:**
Memory usage grows over time, especially when opening/closing the editor

**Causes:**
1. Reference count not decremented (missing `forget()` call)
2. Circular references
3. Event handlers not cleaned up

**Solutions:**

1. Verify Drop implementations are correct

2. Use a memory profiler (Valgrind on Linux, Instruments on macOS)

3. Check that event handlers are cleared when views are destroyed:
   ```rust
   view.clear_event_handlers();
   ```

4. Ensure ParamControl listeners are properly cleaned up

### Use-After-Free

**Symptom:**
Crash with segmentation fault or access violation

**Causes:**
1. Using a pointer after the object was destroyed
2. Reference count went to zero prematurely
3. Dangling pointer in callback

**Solutions:**

1. Never store raw pointers - always use the safe wrappers

2. Ensure reference counts are correct:
   - Call `remember()` when creating a wrapper
   - Call `forget()` in Drop

3. Use AddressSanitizer to detect use-after-free:
   ```bash
   RUSTFLAGS="-Z sanitizer=address" cargo build
   ```

### Double Free

**Symptom:**
Crash when destroying objects

**Cause:**
Calling `forget()` twice on the same object

**Solution:**

1. Ensure Drop is only called once per wrapper

2. Don't manually call Drop - let Rust handle it

3. Be careful with `std::mem::forget()` - it prevents Drop from running

## Platform-Specific Issues

### Windows: DLL Load Failed

**Symptom:**
```
error: The specified module could not be found
```

**Solution:**

1. Ensure Visual C++ Redistributable is installed

2. Check that all required DLLs are in the same directory as the plugin

3. Use Dependency Walker to identify missing dependencies

### macOS: Code Signing Issues

**Symptom:**
```
error: code signature invalid
```

**Solution:**

1. Sign your plugin:
   ```bash
   codesign --force --sign "Developer ID Application: Your Name" plugin.vst3
   ```

2. For development, disable Gatekeeper temporarily:
   ```bash
   sudo spctl --master-disable
   ```

3. Add entitlements if needed for hardened runtime

### Linux: X11 Connection Failed

**Symptom:**
```
error: Cannot open display
```

**Solution:**

1. Ensure X11 is running:
   ```bash
   echo $DISPLAY
   ```

2. Set DISPLAY environment variable if needed:
   ```bash
   export DISPLAY=:0
   ```

3. For headless testing, use Xvfb:
   ```bash
   Xvfb :99 -screen 0 1024x768x24 &
   export DISPLAY=:99
   ```

### Linux: Wayland Compatibility

**Symptom:**
Window doesn't appear or behaves incorrectly on Wayland

**Solution:**

1. Use XWayland compatibility layer (usually automatic)

2. Force X11 mode:
   ```bash
   GDK_BACKEND=x11 your-daw
   ```

3. Some Wayland compositors have better X11 support than others

## Performance Issues

### Slow Drawing

**Symptom:**
UI feels sluggish, high CPU usage during drawing

**Solutions:**

1. Use `invalid_rect()` instead of `invalid()` to minimize redraws:
   ```rust
   // Only invalidate the changed area
   frame.invalid_rect(changed_rect);
   ```

2. Avoid unnecessary redraws - only invalidate when something actually changed

3. Use bitmap caching for complex graphics

4. Profile with a profiler to identify hot spots

### High CPU Usage When Idle

**Symptom:**
CPU usage remains high even when not interacting with the UI

**Solutions:**

1. Reduce idle update frequency

2. Only update controls when values actually change:
   ```rust
   if new_value != old_value {
       control.set_value(new_value);
   }
   ```

3. Batch parameter updates instead of updating individually

### Memory Usage Growing

**Symptom:**
Memory usage increases over time during normal operation

**Solutions:**

1. Check for memory leaks (see Memory Issues section)

2. Reuse allocations instead of creating new ones:
   ```rust
   // Reuse a buffer instead of allocating each time
   let mut buffer = Vec::with_capacity(1024);
   ```

3. Profile memory usage to identify allocations

## Debugging Tips

### Enable Debug Logging

Set environment variables to enable detailed logging:

```bash
export RUST_LOG=debug
export RUST_BACKTRACE=1
```

### Use Debug Builds

Debug builds include:
- Thread safety checks
- More detailed error messages
- Panic backtraces
- Assertions

```bash
cargo build  # Debug build
cargo build --release  # Release build (no checks)
```

### Debugging with GDB/LLDB

```bash
# Linux
gdb --args your-daw

# macOS
lldb -- your-daw
```

Set breakpoints in Rust code:
```
(gdb) break nih_plug_vstgui::frame::Frame::new
(gdb) run
```

### Debugging with Visual Studio

1. Build with debug symbols:
   ```bash
   cargo build
   ```

2. Attach Visual Studio debugger to the DAW process

3. Load symbols for your plugin DLL

4. Set breakpoints in Rust code

### Memory Debugging

**Linux (Valgrind):**
```bash
valgrind --leak-check=full --show-leak-kinds=all your-daw
```

**macOS (Instruments):**
```bash
instruments -t Leaks your-daw
```

**Windows (Dr. Memory):**
```bash
drmemory -- your-daw.exe
```

### Sanitizers

Use Rust's sanitizers to detect issues:

```bash
# Address Sanitizer (use-after-free, buffer overflows)
RUSTFLAGS="-Z sanitizer=address" cargo build

# Thread Sanitizer (data races)
RUSTFLAGS="-Z sanitizer=thread" cargo build

# Memory Sanitizer (uninitialized memory)
RUSTFLAGS="-Z sanitizer=memory" cargo build
```

### Logging FFI Calls

Add logging to FFI calls to trace execution:

```rust
unsafe {
    eprintln!("Calling vstgui_frame_new with rect: {:?}", rect);
    let ptr = ffi::vstgui_frame_new(rect, system_window);
    eprintln!("vstgui_frame_new returned: {:?}", ptr);
    ptr
}
```

### Minimal Reproduction

When reporting issues, create a minimal example that reproduces the problem:

1. Start with the example plugin
2. Remove unrelated code
3. Isolate the specific operation that fails
4. Document the exact steps to reproduce

## Getting Help

If you're still stuck:

1. Check the [example plugin](nih-plug/plugins/examples/gain_gui_vstgui) for working code
2. Search existing issues on GitHub
3. Ask on the nih-plug Discord server
4. Create a GitHub issue with:
   - Minimal reproduction case
   - Platform and version information
   - Full error messages and backtraces
   - What you've already tried

## Common Pitfalls

### Don't Store Raw Pointers

```rust
// BAD - pointer might become invalid
struct MyStruct {
    view_ptr: *mut ffi::View,
}

// GOOD - wrapper manages lifetime
struct MyStruct {
    view: View,
}
```

### Don't Call VSTGUI from Audio Thread

```rust
// BAD - VSTGUI is not thread-safe
fn process(&mut self, buffer: &mut Buffer) {
    self.frame.invalid();  // WRONG!
}

// GOOD - queue update for GUI thread
fn process(&mut self, buffer: &mut Buffer) {
    self.ui_queue.send(UIUpdate::Invalidate).ok();
}
```

### Don't Forget to Enable Mouse Events

```rust
// BAD - view won't respond to clicks
let view = View::new(rect)?;
frame.add_view(view.as_ptr())?;

// GOOD - enable mouse events
let mut view = View::new(rect)?;
view.set_mouse_enabled(true);
view.set_visible(true);
frame.add_view(view.as_ptr())?;
```

### Don't Hold Locks Across FFI Calls

```rust
// BAD - might deadlock
let _guard = self.state.lock();
frame.add_view(view);  // Might call back into Rust

// GOOD - release lock before FFI call
let view_ptr = {
    let _guard = self.state.lock();
    view.as_ptr()
};
frame.add_view(view_ptr);
```

### Don't Panic in Callbacks

```rust
// BAD - panic crosses FFI boundary
impl ControlListener for MyListener {
    fn value_changed(&mut self, control: &Control) {
        panic!("Something went wrong!");  // WRONG!
    }
}

// GOOD - handle errors gracefully
impl ControlListener for MyListener {
    fn value_changed(&mut self, control: &Control) {
        if let Err(e) = self.handle_change(control) {
            log_error(&format!("Error handling change: {}", e));
        }
    }
}
```

## Additional Resources

- [VSTGUI Documentation](https://steinbergmedia.github.io/vst3_doc/vstgui/html/index.html)
- [nih-plug Documentation](https://github.com/robbert-vdh/nih-plug)
- [Rust FFI Guide](https://doc.rust-lang.org/nomicon/ffi.html)
- [Platform-Specific Notes](PLATFORM_NOTES.md)
- [Architecture Guide](ARCHITECTURE.md)
