# Build System Fix

## Problem
The build was failing with the error:
```
Unable to find libclang: "the `libclang` shared library at C:\\Users\\LogicCuteGuy\\.rustup\\toolchains\\esp\\xtensa-esp32-elf-clang\\esp-clang\\bin\\libclang.dll could not be opened: LoadLibraryExW failed"
```

## Root Cause
Bindgen (used to generate Rust FFI bindings from C++ headers) was trying to use libclang from an ESP32 toolchain, which is not appropriate for this project.

## Solution
Created `.cargo/config.toml` to configure the correct LIBCLANG_PATH:

```toml
[env]
LIBCLANG_PATH = "C:\\Program Files\\LLVM\\bin"
```

This points bindgen to the system-wide LLVM installation that comes with your development environment.

### Additional troubleshooting and Windows tips

- If you still see "Unable to find libclang" errors, make sure you have a system LLVM installed that includes `libclang.dll` (this is not always provided by cross-toolchains).
- Verify the file exists and is the correct architecture (64-bit vs 32-bit) using PowerShell:

```powershell
Test-Path 'C:\Program Files\LLVM\bin\libclang.dll'
```

- If the file is present, set `LIBCLANG_PATH` to the directory containing `libclang.dll` for the current PowerShell session:

```powershell
$env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
```

- To set it persistently (so builds and CI pick it up), use `setx` (requires a new shell to take effect):

```powershell
setx LIBCLANG_PATH 'C:\Program Files\LLVM\bin'
```

- Alternatively you can add the variable to this project by creating `.cargo/config.toml` in the repository root with:

```toml
[env]
LIBCLANG_PATH = "C:\\Program Files\\LLVM\\bin"
```

- Install LLVM on Windows using one of these options if you don't have it installed:
	- Official LLVM installer: https://llvm.org/builds/
	- Chocolatey: `choco install llvm -y`
	- Scoop: `scoop install llvm`

- Note: the `libclang.dll` must match your toolchain architecture (e.g., x86_64 for msvc x64 builds).

## Verification
After the fix:
- ✅ `cargo check` compiles successfully
- ✅ `cargo test --lib editor_interface` runs all 9 tests successfully
- ✅ Build works automatically without manual environment variable setup

## Notes
- The LLVM installation at `C:\Program Files\LLVM\bin` contains the required `libclang.dll`
- This configuration is now permanent for the project
- All future builds will use the correct libclang automatically
