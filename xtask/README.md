# xtask

This is the xtask helper for building and bundling NIH-plug plugins. It uses the `nih_plug_xtask` library from the main NIH-plug repository.

## Usage

Bundle the plugin:
```bash
cargo xtask bundle nih_plug_vstgui [--release]
```

Bundle for macOS universal (x86_64 + aarch64):
```bash
cargo xtask bundle-universal nih_plug_vstgui [--release]
```

All standard `cargo build` options are supported, including `--target` and `--profile`.

## What it does

The xtask command:
- Compiles the plugin
- Creates the appropriate bundle structure (VST3, CLAP, etc.)
- Copies the compiled binary to the correct location
- Sets up the bundle metadata

This is the standard way to build NIH-plug plugins for distribution.
