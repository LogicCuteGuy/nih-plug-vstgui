# VSTGUI and Rust Patterns

This document explains the key differences between VSTGUI's C++ patterns and Rust patterns, and how the nih_plug_vstgui integration bridges these differences.

## Table of Contents

- [Memory Management](#memory-management)
- [Object Ownership](#object-ownership)
- [Error Handling](#error-handling)
- [Callbacks and Closures](#callbacks-and-closures)
- [Type System](#type-system)
- [Concurrency and Threading](#concurrency-and-threading)
- [Resource Management](#resource-management)
- [Inheritance vs Composition](#inheritance-vs-composition)

## Memory Management

### VSTGUI (C++)

VSTGUI uses **reference counting** for memory management:

```cpp
// C++ code
CView* view = new CView(rect);
view->remember();  // Increment reference count
// ... use view ...
view->forget();    // Decrement reference count, may delete
```

- Manual reference counting with `remember()` and `forget()`
- Objects are deleted when reference count reaches zero
- Easy to create memory leaks if counts are wrong
- No compile-time guarantees about object lifetime

### Rust

Rust uses **ownership** and **RAII** (Resource Acquisition Is Initialization):

```rust
// Rust code
let view = View::new(rect)?;  // Ownership acquired
// ... use view ...
// view is automatically dropped when it goes out of scope
```

- Automatic cleanup through `Drop` trait
- Compile-time guarantees about object lifetime
- Impossible to forget to clean up (unless using `std::mem::forget`)
- Borrow checker prevents use-after-free

### Bridge Pattern

The integration bridges these patterns by:

1. **Wrapping pointers in RAII types**:
   ```rust
   pub struct View {
       inner: NonNull<ffi::View>,
       _marker: PhantomData<ffi::View>,
   }
   
   impl Drop for View {
       fn drop(&mut self) {
           unsafe {
               ffi::vstgui_view_release(self.inner.as_ptr());
           }
       }
   }
   ```

2. **Incrementing reference count on creation**:
   ```rust
   pub unsafe fn from_ptr(ptr: *mut ffi::View) -> Result<Self, ViewError> {
       let inner = NonNull::new(ptr).ok_or(ViewError::NullPointer)?;
       unsafe {
           ffi::vstgui_view_add_ref(ptr);  // Increment ref count
       }
       Ok(Self { inner, _marker: PhantomData })
   }
   ```

3. **Decrementing in Drop**:
   ```rust
   impl Drop for View {
       fn drop(&mut self) {
           unsafe {
               ffi::vstgui_view_release(self.inner.as_ptr());  // Decrement ref count
           }
       }
   }
   ```

## Object Ownership

### VSTGUI (C++)

VSTGUI has **shared ownership** through reference counting:

```cpp
// C++ code
CFrame* frame = new CFrame(rect, nullptr);
CView* view = new CView(rect);

frame->addView(view);  // Frame increments view's ref count
// Both frame and caller have references to view

view->forget();  // Caller releases its reference
// View still exists because frame has a reference
```

- Multiple owners possible
- Ownership transfer not explicit
- Easy to create dangling pointers

### Rust

Rust has **exclusive ownership** by default:

```rust
// Rust code
let mut frame = Frame::new(rect, parent)?;
let view = View::new(rect)?;

// Transfer ownership to frame
frame.add_view(view.as_ptr())?;
// view still exists in Rust, but frame also has a reference
```

- Single owner by default
- Ownership transfer is explicit
- Borrow checker prevents dangling references

### Bridge Pattern

The integration handles ownership by:

1. **Rust wrapper owns its reference**:
   ```rust
   let view = View::new(rect)?;  // Rust owns one reference
   ```

2. **VSTGUI takes its own reference**:
   ```rust
   frame.add_view(view.as_ptr())?;  // Frame increments ref count
   ```

3. **Both can coexist**:
   ```rust
   // Rust wrapper still valid
   view.set_visible(true);
   
   // Frame also has access
   // When Rust wrapper drops, ref count decrements
   // When frame removes view, ref count decrements
   // Object deleted when count reaches zero
   ```

## Error Handling

### VSTGUI (C++)

VSTGUI uses **return codes and null pointers**:

```cpp
// C++ code
CFrame* frame = new CFrame(rect, nullptr);
if (!frame) {
    // Handle error
    return;
}

bool success = frame->open(parentWindow);
if (!success) {
    // Handle error
    delete frame;
    return;
}
```

- Null pointers indicate failure
- Boolean return values for success/failure
- Easy to forget to check errors
- No type-level distinction between success and failure

### Rust

Rust uses **Result types**:

```rust
// Rust code
let mut frame = Frame::new(rect, parent)?;  // ? propagates errors
frame.open(parent_window)?;  // ? propagates errors

// Or explicit handling
match Frame::new(rect, parent) {
    Ok(frame) => { /* use frame */ },
    Err(e) => { /* handle error */ },
}
```

- `Result<T, E>` type for fallible operations
- Compiler forces error handling
- Type-level distinction between success and failure
- `?` operator for convenient error propagation

### Bridge Pattern

The integration converts between error styles:

1. **Check for null pointers**:
   ```rust
   let ptr = unsafe { ffi::vstgui_frame_new(rect, system_window) };
   if ptr.is_null() {
       return Err(FrameError::CreationFailed);
   }
   ```

2. **Convert boolean returns to Result**:
   ```rust
   let result = unsafe { ffi::vstgui_frame_open(self.inner.as_ptr(), parent_window) };
   if result != 0 {
       Ok(())
   } else {
       Err(FrameError::OpenFailed)
   }
   ```

3. **Provide detailed error types**:
   ```rust
   pub enum FrameError {
       NullPointer,
       CreationFailed,
       OpenFailed,
       OperationFailed(String),
   }
   ```

## Callbacks and Closures

### VSTGUI (C++)

VSTGUI uses **virtual methods and function pointers**:

```cpp
// C++ code
class MyListener : public CControlListener {
public:
    void valueChanged(CControl* control) override {
        // Handle value change
    }
};

MyListener* listener = new MyListener();
control->setListener(listener);
```

- Inheritance-based callbacks
- Manual lifetime management of listener objects
- No capture of local variables

### Rust

Rust uses **traits and closures**:

```rust
// Rust code
struct MyListener;

impl ControlListener for MyListener {
    fn value_changed(&mut self, control: &Control) {
        // Handle value change
    }
}

control.set_listener(Box::new(MyListener));

// Or with a closure
let value = Arc::new(AtomicF32::new(0.0));
let value_clone = value.clone();
control.set_listener(Box::new(move |control| {
    value_clone.store(control.get_value(), Ordering::Relaxed);
}));
```

- Trait-based callbacks
- Automatic lifetime management through `Box`
- Closures can capture local variables

### Bridge Pattern

The integration bridges callbacks by:

1. **Store Rust callback in C++**:
   ```rust
   let listener_ptr = Box::into_raw(listener) as *mut c_void;
   unsafe {
       ffi::vstgui_control_set_listener(
           control_ptr,
           listener_ptr,
           Some(control_value_changed_callback),
           Some(control_begin_edit_callback),
           Some(control_end_edit_callback),
       );
   }
   ```

2. **C++ calls Rust callback**:
   ```rust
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

3. **Panic safety**:
   ```rust
   pub fn catch_unwind_ffi<F, R>(f: F) -> Option<R>
   where
       F: FnOnce() -> R + std::panic::UnwindSafe,
   {
       std::panic::catch_unwind(f).ok()
   }
   ```

## Type System

### VSTGUI (C++)

VSTGUI uses **runtime polymorphism**:

```cpp
// C++ code
CView* view = new CControl(rect);  // CControl inherits from CView
CControl* control = dynamic_cast<CControl*>(view);  // Runtime cast
if (control) {
    control->setValue(0.5);
}
```

- Inheritance hierarchies
- Runtime type checking with `dynamic_cast`
- Virtual methods for polymorphism
- No compile-time guarantees about types

### Rust

Rust uses **compile-time polymorphism** and **trait objects**:

```rust
// Rust code
let view = View::new(rect)?;  // Concrete type
let control = Control::from_ptr(control_ptr)?;  // Different concrete type

// Trait objects for runtime polymorphism
let listener: Box<dyn ControlListener> = Box::new(MyListener);
```

- Traits instead of inheritance
- Compile-time type checking
- Trait objects for runtime polymorphism
- Strong type safety guarantees

### Bridge Pattern

The integration handles types by:

1. **Separate wrapper types**:
   ```rust
   pub struct View { /* ... */ }
   pub struct Control { /* ... */ }
   ```

2. **Explicit conversions**:
   ```rust
   impl Control {
       pub fn view(&self) -> &View {
           &self.view
       }
   }
   ```

3. **Type-safe APIs**:
   ```rust
   // Can't accidentally use a View where a Control is needed
   fn set_value(control: &mut Control, value: f32) {
       control.set_value(value);
   }
   ```

## Concurrency and Threading

### VSTGUI (C++)

VSTGUI is **not thread-safe**:

```cpp
// C++ code
// All VSTGUI operations must be on the main thread
// No compile-time enforcement
// Easy to accidentally call from wrong thread
```

- No thread safety
- No compile-time checks
- Undefined behavior if called from wrong thread

### Rust

Rust has **compile-time thread safety**:

```rust
// Rust code
// Types that are Send can be moved between threads
// Types that are Sync can be shared between threads
// Compiler enforces these rules
```

- `Send` and `Sync` traits for thread safety
- Compile-time enforcement
- Impossible to accidentally violate thread safety (in safe code)

### Bridge Pattern

The integration enforces thread safety by:

1. **Not implementing Send/Sync**:
   ```rust
   pub struct Frame {
       inner: NonNull<ffi::Frame>,
       _marker: PhantomData<ffi::Frame>,
   }
   // Frame is !Send and !Sync by default
   ```

2. **Runtime checks in debug builds**:
   ```rust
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

3. **Documentation warnings**:
   ```rust
   /// # Thread Safety
   ///
   /// VSTGUI is not thread-safe. All Frame operations must be performed
   /// on the main/GUI thread.
   pub fn new(size: Rect, system_window: *mut c_void) -> Result<Self, FrameError> {
       assert_main_thread()?;
       // ...
   }
   ```

## Resource Management

### VSTGUI (C++)

VSTGUI manages resources through **reference counting**:

```cpp
// C++ code
CBitmap* bitmap = new CBitmap("image.png");
bitmap->remember();  // Increment ref count

// Use bitmap in multiple places
view1->setBackground(bitmap);  // Increments ref count
view2->setBackground(bitmap);  // Increments ref count

bitmap->forget();  // Decrement ref count
// Bitmap deleted when all views release it
```

- Manual reference counting
- Resources shared between objects
- Easy to leak resources

### Rust

Rust manages resources through **RAII and ownership**:

```rust
// Rust code
let bitmap = Bitmap::from_path("image.png")?;
// Bitmap automatically freed when it goes out of scope

// To share, use Arc
let bitmap = Arc::new(Bitmap::from_path("image.png")?);
let bitmap_clone = bitmap.clone();  // Increment ref count
// Bitmap freed when all Arc instances drop
```

- Automatic resource management
- Explicit sharing with `Arc`
- Impossible to leak resources (in safe code)

### Bridge Pattern

The integration manages resources by:

1. **RAII wrappers**:
   ```rust
   pub struct Bitmap {
       inner: NonNull<ffi::Bitmap>,
       _marker: PhantomData<ffi::Bitmap>,
   }
   
   impl Drop for Bitmap {
       fn drop(&mut self) {
           unsafe {
               ffi::vstgui_bitmap_free(self.inner.as_ptr());
           }
       }
   }
   ```

2. **Explicit sharing when needed**:
   ```rust
   let bitmap = Arc::new(Bitmap::from_path("image.png")?);
   // Share bitmap between multiple views
   ```

3. **No manual reference counting**:
   ```rust
   // Rust handles reference counting automatically
   // No need to call remember()/forget()
   ```

## Inheritance vs Composition

### VSTGUI (C++)

VSTGUI uses **inheritance hierarchies**:

```cpp
// C++ code
class CView : public CBaseObject { /* ... */ };
class CControl : public CView { /* ... */ };
class CSlider : public CControl { /* ... */ };

// Deep inheritance hierarchies
// Virtual methods for polymorphism
// Diamond problem possible
```

- Deep inheritance hierarchies
- Virtual methods for behavior
- Can lead to complex relationships

### Rust

Rust uses **composition and traits**:

```rust
// Rust code
pub struct View { /* ... */ }
pub struct Control {
    view: View,  // Composition
    // ...
}

pub trait ControlListener {
    fn value_changed(&mut self, control: &Control);
}

// Flat structure
// Traits for shared behavior
// No diamond problem
```

- Composition over inheritance
- Traits for shared behavior
- Simpler relationships

### Bridge Pattern

The integration uses composition:

1. **Wrap instead of inherit**:
   ```rust
   pub struct Control {
       view: View,  // Control contains a View
       inner: NonNull<ffi::Control>,
       _marker: PhantomData<ffi::Control>,
   }
   ```

2. **Provide access to inner types**:
   ```rust
   impl Control {
       pub fn view(&self) -> &View {
           &self.view
       }
       
       pub fn view_mut(&mut self) -> &mut View {
           &mut self.view
       }
   }
   ```

3. **Use traits for behavior**:
   ```rust
   pub trait ControlListener: Send {
       fn value_changed(&mut self, control: &Control);
       fn begin_edit(&mut self, control: &Control);
       fn end_edit(&mut self, control: &Control);
   }
   ```

## Summary

| Aspect | VSTGUI (C++) | Rust | Bridge Pattern |
|--------|--------------|------|----------------|
| Memory Management | Reference counting | Ownership + RAII | RAII wrappers with ref counting |
| Object Ownership | Shared ownership | Exclusive ownership | Rust wrapper + VSTGUI ref count |
| Error Handling | Null pointers, booleans | Result types | Convert to Result |
| Callbacks | Virtual methods | Traits + closures | FFI callbacks with panic safety |
| Type System | Runtime polymorphism | Compile-time polymorphism | Separate wrapper types |
| Threading | Not thread-safe | Compile-time safety | Runtime checks + !Send/!Sync |
| Resources | Manual ref counting | RAII | RAII wrappers |
| Code Reuse | Inheritance | Composition + traits | Composition |

## Best Practices

When working with nih_plug_vstgui:

1. **Trust the wrappers**: Let Rust's RAII handle cleanup, don't manually manage references
2. **Use Result types**: Always handle errors, don't ignore them
3. **Stay on the main thread**: All VSTGUI operations must be on the GUI thread
4. **Prefer composition**: Use composition and traits instead of trying to mimic inheritance
5. **Use Arc for sharing**: When you need to share resources, use `Arc`
6. **Handle panics**: Never let panics cross FFI boundaries
7. **Check for null**: Always check FFI return values for null pointers
8. **Read the docs**: Understand both VSTGUI and Rust patterns

## Learning Resources

### VSTGUI
- [VSTGUI Documentation](https://steinbergmedia.github.io/vst3_doc/vstgui/html/index.html)
- [VSTGUI Tutorial](https://steinbergmedia.github.io/vst3_doc/vstgui/html/page_tutorial.html)

### Rust
- [The Rust Book](https://doc.rust-lang.org/book/)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) - Advanced topics including FFI
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

### FFI
- [Rust FFI Omnibus](http://jakegoulding.com/rust-ffi-omnibus/)
- [Rust FFI Guide](https://doc.rust-lang.org/nomicon/ffi.html)

### nih-plug
- [nih-plug Repository](https://github.com/robbert-vdh/nih-plug)
- [nih-plug Examples](https://github.com/robbert-vdh/nih-plug/tree/master/plugins)
