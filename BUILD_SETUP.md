# Build System Setup Documentation

This document describes the build system configuration for nih_plug_vstgui.

## Overview

The nih_plug_vstgui crate uses a multi-stage build process that:
1. Builds VSTGUI as a static library using CMake
2. Compiles a C++ wrapper layer that provides C-compatible FFI functions
3. Generates Rust FFI bindings using bindgen
4. Links everything together with platform-specific system libraries

## Build Dependencies

### Required Tools
- **Rust**: 1.80 or later (matching nih-plug requirements)
- **CMake**: 3.15 or later (for building VSTGUI)
- **C++ Compiler**: C++17 compatible
  - Windows: MSVC (Visual Studio 2019+)
  - macOS: Clang (Xcode Command Line Tools)
  - Linux: GCC 7+ or Clang 5+
- **bindgen**: Automatically installed as a build dependency

### VSTGUI Source
The build script expects VSTGUI source code to be located at `../../vstgui` relative to the workspace root. This should be the official VSTGUI repository.

## Build Process

### Stage 1: CMake Configuration
The build.rs script configures VSTGUI with:
- `VSTGUI_STANDALONE=OFF`: We only need the library, not standalone support
- `VSTGUI_TOOLS=OFF`: Don't build VSTGUI's development tools
- Static library output

### Stage 2: C++ Wrapper Compilation
The wrapper layer (wrapper.cpp) is compiled using the `cc` crate with:
- C++17 standard
- VSTGUI include paths
- Platform-specific flags

### Stage 3: FFI Binding Generation
bindgen generates Rust bindings from wrapper.h with:
- C++ mode enabled
- Platform-specific defines (WINDOWS, MAC, or LINUX)
- Allowlist for vstgui_* functions only
- Core types (no_std compatible base)

### Stage 4: Linking
Platform-specific system libraries are linked:

#### Windows (Win32)
- user32, gdi32: Window management and GDI
- ole32, oleaut32: COM support
- shell32: Shell integration
- comdlg32: Common dialogs
- advapi32: Advanced Windows API
- uuid: GUID support
- d2d1, dwrite: Direct2D rendering
- windowscodecs: Image codecs

#### macOS (Cocoa)
- Cocoa: Window management and UI
- QuartzCore: Core Animation
- Accelerate: Vector operations
- OpenGL: Graphics rendering
- Carbon: Legacy API support

#### Linux (X11)
- X11: X Window System
- cairo: 2D graphics
- fontconfig: Font configuration
- freetype: Font rendering
- xcb-*: X protocol C bindings
- xkbcommon: Keyboard handling

## File Structure

```
nih_plug_vstgui/
├── Cargo.toml          # Package manifest with dependencies
├── build.rs            # Build script (CMake + bindgen)
├── wrapper.h           # C header with FFI function declarations
├── wrapper.cpp         # C++ implementation of FFI functions
├── src/
│   └── lib.rs          # Main Rust library with FFI module
├── README.md           # User-facing documentation
├── BUILD_SETUP.md      # This file
└── .gitignore          # Ignore build artifacts
```

## Troubleshooting

### CMake Not Found
Ensure CMake is installed and in your PATH:
```bash
cmake --version  # Should show 3.15 or later
```

### VSTGUI Source Not Found
The build script will panic if VSTGUI source is not at `../../vstgui`. Clone it:
```bash
cd <workspace-root>
git clone https://github.com/steinbergmedia/vstgui.git
```

### Platform Library Not Found

#### Linux
Install development packages:
```bash
# Ubuntu/Debian
sudo apt-get install libx11-dev libcairo2-dev libfontconfig1-dev \
                     libfreetype6-dev libxcb1-dev libxcb-util-dev \
                     libxcb-cursor-dev libxcb-keysyms1-dev libxcb-xkb-dev \
                     libxkbcommon-dev libxkbcommon-x11-dev

# Fedora/RHEL
sudo dnf install libX11-devel cairo-devel fontconfig-devel \
                 freetype-devel libxcb-devel xcb-util-devel \
                 libxkbcommon-devel libxkbcommon-x11-devel
```

#### macOS
Install Xcode Command Line Tools:
```bash
xcode-select --install
```

#### Windows
Install Visual Studio with C++ development tools or the standalone MSVC build tools.

### Bindgen Errors
Bindgen requires libclang. Install it:
- **Ubuntu/Debian**: `sudo apt-get install libclang-dev`
- **Fedora/RHEL**: `sudo dnf install clang-devel`
- **macOS**: Included with Xcode Command Line Tools
- **Windows**: Install LLVM from https://releases.llvm.org/

## Build Time

**IMPORTANT**: The initial build can take 10-30 minutes or more depending on:
- System performance
- Whether VSTGUI needs to be built from scratch
- Number of CPU cores available
- Build configuration (Debug vs Release)

VSTGUI is a large C++ codebase with hundreds of source files. The first build will:
1. Configure VSTGUI with CMake (~1-2 minutes)
2. Compile all VSTGUI source files (~8-25 minutes)
3. Compile the C++ wrapper (~1 minute)
4. Generate Rust bindings (~1 minute)
5. Compile the Rust crate (~1-2 minutes)

Subsequent builds are much faster as CMake caches the VSTGUI build. Only changed files will be recompiled.

**Tip**: Use `cargo build --release` for faster runtime performance, though the initial build will take even longer.

## Verification

To verify the build setup works:
```bash
cd nih-plug/nih_plug_vstgui
cargo test --lib
```

This will:
1. Run the CMake build
2. Compile the C++ wrapper
3. Generate FFI bindings
4. Compile the Rust code
5. Run basic FFI type tests

## Next Steps

After the build system is working:
1. Implement safe Rust wrappers around FFI types (Task 2)
2. Create the Editor integration (Task 10)
3. Add parameter binding support (Task 11)
4. Build example plugins (Task 19)
