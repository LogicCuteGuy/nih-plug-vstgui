# Gain UIDescription Example

This example demonstrates how to use VSTGUI's UIDescription system to create plugin UIs from XML files.

## Features

- ✅ XML-based UI definition (`gain_ui.xml`)
- ✅ Modern color palette and styling
- ✅ Gain parameter with slider control
- ✅ Real-time value display
- ✅ Responsive UI (min/max sizes defined in XML)

## Building

Build the plugin:
```bash
# From the gain_uidesc directory
cargo build --release

# Or from the workspace root
cargo build --release -p gain_uidesc_example
```

Build the standalone version:
```bash
cargo build --release --features standalone
```

## Files

- `src/lib.rs` - Plugin implementation
- `src/gain_uidesc_main.rs` - Standalone entry point
- `src/gain_ui.xml` - VSTGUI UIDescription XML defining the UI
- `Cargo.toml` - Package configuration

## How it Works

1. **XML Definition**: The UI is defined in `gain_ui.xml` with:
   - Color palette
   - Font definitions
   - Control tags for parameter binding
   - View hierarchy with positions and styling

2. **Loading**: `UIDescription::new("gain_ui.xml")` loads and parses the XML

3. **View Creation**: `ui_desc.create_view("GainEditor", None)` instantiates the UI from the template

4. **Integration**: The view is added to the frame and rendered by VSTGUI

## Next Steps

To fully integrate parameters with the UI, you would:

1. Find controls by tag: `ui_desc.find_control(tag)`
2. Set up parameter listeners to update controls when parameters change
3. Set up control callbacks to update parameters when UI changes
4. Use `ui_desc.set_control_value(tag, value)` to update controls

This example demonstrates the core UIDescription workflow for loading XML-based UIs in nih-plug-vstgui.
