# Gain GUI Example Plugin

A complete example plugin demonstrating VSTGUI integration with NIH-plug.

## What's Inside the Plugin Binary

The `gain_gui_vstgui.clap` (2.1MB) is a **single self-contained binary** that includes:

### Plugin Code
- Gain processing with smoothing
- Peak meter calculation
- Parameter management

### GUI Components (All Built-In!)
1. **BackgroundView** - Dark themed background with title bar
2. **GainKnobView** - Interactive gain knob with:
   - Visual knob with tick marks
   - Orange indicator showing current value
   - Value bar showing dB level (green for attenuation, red for boost)
3. **PeakMeterView** - Real-time peak meter with:
   - Color gradient (green → yellow → red)
   - Tick marks for reference
   - Smooth decay animation

### VSTGUI Library
- Complete VSTGUI framework statically linked
- Cross-platform drawing (X11 on Linux)
- Event handling system
- Custom view support

## Building

```bash
# Build and bundle the plugin
cargo xtask bundle gain_gui_vstgui --release

# Output locations:
# - CLAP: target/bundled/gain_gui_vstgui.clap
# - VST3: target/bundled/gain_gui_vstgui.vst3/
```

## GUI Features Demonstrated

### Custom Drawing
- Lines, rectangles, ellipses
- Color management
- Line width control
- Coordinate transformations

### Real-time Updates
- Peak meter updates during audio processing
- Parameter value visualization
- Smooth animations

### Layout
- Multiple custom views
- Absolute positioning
- View hierarchy management

## Code Structure

```
examples/
├── src/
│   ├── lib.rs       # Plugin implementation (Gain struct)
│   └── editor.rs    # GUI implementation (3 custom views)
└── Cargo.toml       # Plugin dependencies
```

## No External Dependencies

The plugin only depends on standard system libraries:
- libc, libstdc++, libm (standard C/C++ libraries)
- X11 libraries (on Linux)

Everything else is compiled into the binary!

## Testing the Plugin

Load the plugin in any CLAP or VST3 compatible host:
- Bitwig Studio
- Reaper
- Carla
- etc.

The GUI will display automatically when you open the plugin.
