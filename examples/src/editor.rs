use atomic_float::AtomicF32;
use nih_plug::prelude::{Editor, Param};
use nih_plug_vstgui::{
    create_vstgui_editor, Color, CustomView, CustomViewHandler, DrawContext, Rect, VSTGUIState,
};
use std::sync::Arc;

use super::GainParams;

pub(crate) fn default_state() -> Arc<VSTGUIState> {
    VSTGUIState::new(|| (400, 300))
}

pub(crate) fn create(
    params: Arc<GainParams>,
    _peak_meter: Arc<AtomicF32>,
    editor_state: Arc<VSTGUIState>,
) -> Option<Box<dyn Editor>> {
    eprintln!("[EDITOR] create() called");
    create_vstgui_editor(editor_state, move |frame, context| {
        eprintln!("[EDITOR] Building GUI...");

        // Create background view
        let background = CustomView::new(
            Rect::new(0.0, 0.0, 400.0, 300.0),
            Box::new(BackgroundView),
        )
        .expect("Failed to create background view");

        frame
            .add_view(background.view().as_ptr())
            .expect("Failed to add background");
        eprintln!("[EDITOR] Added background view");
        
        // Prevent Rust from dropping the view - VSTGUI now owns it via reference counting
        std::mem::forget(background);

        // Create gain knob visualization
        let gain_params = params.clone();
        let gui_context = context.clone();
        let gain_view = CustomView::new(
            Rect::new(150.0, 80.0, 250.0, 180.0),
            Box::new(GainKnobView {
                params: gain_params,
                context: gui_context,
                mouse_down_y: None,
                initial_value: None,
            }),
        )
        .expect("Failed to create gain knob view");

        frame
            .add_view(gain_view.view().as_ptr())
            .expect("Failed to add gain knob");
        eprintln!("[EDITOR] Added gain knob view");
        // Enable interaction on the gain knob view
        let mut gain_view_for_input = gain_view; // move into mut for enabling input
        eprintln!("[EDITOR] Enabling mouse on gain knob...");
        gain_view_for_input.view_mut().enable_mouse(true);
        eprintln!("[EDITOR] Requesting focus on gain knob...");
        gain_view_for_input.view_mut().request_focus();
        eprintln!("[EDITOR] Mouse and focus enabled for gain knob");
        // Prevent Rust from dropping the view - VSTGUI now owns it via reference counting
        std::mem::forget(gain_view_for_input);

        // Peak meter disabled to prevent automatic GUI updates
        // Uncomment below to re-enable peak meter visualization
        /*
        // Create peak meter
        let meter = CustomView::new(
            Rect::new(280.0, 80.0, 320.0, 220.0),
            Box::new(PeakMeterView {
                peak_meter: peak_meter.clone(),
            }),
        )
        .expect("Failed to create peak meter");

        frame
            .add_view(meter.view().as_ptr())
            .expect("Failed to add peak meter");
        eprintln!("[EDITOR] Added peak meter view");
        
        // Prevent Rust from dropping the view - VSTGUI now owns it via reference counting
        std::mem::forget(meter);
        */
        
        eprintln!("[EDITOR] GUI build closure completed successfully");
    })
}

// Background view with gradient-like effect
struct BackgroundView;

impl CustomViewHandler for BackgroundView {
    fn draw(&mut self, ctx: &mut DrawContext, rect: Rect) {
        eprintln!("[EDITOR] BackgroundView::draw called");
        // Dark background
        ctx.set_color(Color::rgb(30, 30, 35));
        ctx.fill_rect(rect);

        // Draw some decorative lines
        ctx.set_line_width(2.0);
        ctx.set_color(Color::rgb(60, 60, 70));

        // Top border
        ctx.draw_line(
            nih_plug_vstgui::Point::new(rect.left, rect.top + 40.0),
            nih_plug_vstgui::Point::new(rect.right, rect.top + 40.0),
        );

        // Title area
        ctx.set_color(Color::rgb(80, 80, 90));
        ctx.fill_rect(Rect::new(rect.left, rect.top, rect.right, rect.top + 40.0));

        // Plugin name area (simulated text with rectangles)
        ctx.set_color(Color::rgb(200, 200, 210));
        let title_x = 20.0;
        let title_y = 15.0;
        // "GAIN" spelled out with rectangles
        ctx.fill_rect(Rect::new(title_x, title_y, title_x + 15.0, title_y + 15.0));
        ctx.fill_rect(Rect::new(title_x + 20.0, title_y, title_x + 35.0, title_y + 15.0));
        ctx.fill_rect(Rect::new(title_x + 40.0, title_y, title_x + 55.0, title_y + 15.0));
        ctx.fill_rect(Rect::new(title_x + 60.0, title_y, title_x + 75.0, title_y + 15.0));
    }
}

// Gain knob visualization
struct GainKnobView {
    params: Arc<GainParams>,
    context: Arc<dyn nih_plug::prelude::GuiContext>,
    mouse_down_y: Option<f64>,  // Track Y position when mouse was pressed
    initial_value: Option<f32>,  // Initial gain value when drag started
}

impl CustomViewHandler for GainKnobView {
    fn draw(&mut self, ctx: &mut DrawContext, rect: Rect) {
        eprintln!("[EDITOR] GainKnobView::draw called");
        let center_x = (rect.left + rect.right) / 2.0;
        let center_y = (rect.top + rect.bottom) / 2.0;
        let radius = 40.0;

        // Outer circle (knob background)
        ctx.set_color(Color::rgb(50, 50, 60));
        ctx.fill_ellipse(Rect::new(
            center_x - radius,
            center_y - radius,
            center_x + radius,
            center_y + radius,
        ));

        // Inner circle
        ctx.set_color(Color::rgb(70, 70, 80));
        let inner_radius = radius * 0.8;
        ctx.fill_ellipse(Rect::new(
            center_x - inner_radius,
            center_y - inner_radius,
            center_x + inner_radius,
            center_y + inner_radius,
        ));

        // Get current gain value (normalized 0-1)
        let gain_value = self.params.gain.value();
        // Manually normalize the value based on the parameter range
        let gain_normalized = ((gain_value - nih_plug::util::db_to_gain(-30.0)) 
            / (nih_plug::util::db_to_gain(30.0) - nih_plug::util::db_to_gain(-30.0))) as f64;

        // Draw value indicator (line from center)
        let angle = -135.0 + (gain_normalized * 270.0); // -135° to +135°
        let angle_rad = angle * std::f64::consts::PI / 180.0;
        let indicator_length = radius * 0.6;
        let end_x = center_x + (angle_rad.cos() * indicator_length);
        let end_y = center_y + (angle_rad.sin() * indicator_length);

        ctx.set_line_width(3.0);
        ctx.set_color(Color::rgb(255, 140, 0)); // Orange indicator
        ctx.draw_line(
            nih_plug_vstgui::Point::new(center_x, center_y),
            nih_plug_vstgui::Point::new(end_x, end_y),
        );

        // Draw tick marks around the knob
        ctx.set_line_width(2.0);
        ctx.set_color(Color::rgb(100, 100, 110));
        for i in 0..11 {
            let tick_angle = -135.0 + (i as f64 * 27.0);
            let tick_rad = tick_angle * std::f64::consts::PI / 180.0;
            let tick_start = radius * 0.85;
            let tick_end = radius * 0.95;

            let start_x = center_x + (tick_rad.cos() * tick_start);
            let start_y = center_y + (tick_rad.sin() * tick_start);
            let end_x = center_x + (tick_rad.cos() * tick_end);
            let end_y = center_y + (tick_rad.sin() * tick_end);

            ctx.draw_line(
                nih_plug_vstgui::Point::new(start_x, start_y),
                nih_plug_vstgui::Point::new(end_x, end_y),
            );
        }

        // Draw value as dB (simulated with rectangles)
        let db_value = nih_plug::util::gain_to_db(gain_value);
        let is_positive = db_value >= 0.0;

        // Value display background
        ctx.set_color(Color::rgb(40, 40, 50));
        ctx.fill_rect(Rect::new(
            center_x - 30.0,
            center_y + radius + 10.0,
            center_x + 30.0,
            center_y + radius + 30.0,
        ));

        // Value indicator (bar representing magnitude)
        let bar_width = ((db_value.abs() / 30.0).min(1.0) * 50.0) as f64;
        ctx.set_color(if is_positive {
            Color::rgb(255, 100, 100) // Red for positive gain
        } else {
            Color::rgb(100, 255, 100) // Green for attenuation
        });
        ctx.fill_rect(Rect::new(
            center_x - bar_width / 2.0,
            center_y + radius + 12.0,
            center_x + bar_width / 2.0,
            center_y + radius + 28.0,
        ));
    }

    fn on_mouse_down(&mut self, _x: f64, y: f64) -> bool {
        eprintln!("[EDITOR] GainKnobView::on_mouse_down at y={}", y);
        // Begin parameter edit
        unsafe {
            self.context.raw_begin_set_parameter(self.params.gain.as_ptr());
        }
        // Store the initial Y position and current parameter value
        self.mouse_down_y = Some(y);
        self.initial_value = Some(self.params.gain.value());
        true // Event handled
    }

    fn on_mouse_up(&mut self, _x: f64, y: f64) -> bool {
        eprintln!("[EDITOR] GainKnobView::on_mouse_up at y={}", y);
        // End parameter edit
        unsafe {
            self.context.raw_end_set_parameter(self.params.gain.as_ptr());
        }
        // Clear the drag state
        self.mouse_down_y = None;
        self.initial_value = None;
        true // Event handled
    }

    fn on_mouse_moved(&mut self, _x: f64, y: f64, is_dragging: bool) -> bool {
        if !is_dragging {
            return false; // Not dragging, don't handle
        }

        if let (Some(start_y), Some(initial_value)) = (self.mouse_down_y, self.initial_value) {
            eprintln!("[EDITOR] GainKnobView::on_mouse_moved drag at y={}", y);
            
            // Calculate the change in Y (inverted: drag up = increase)
            let delta_y = start_y - y;
            
            // Scale factor: 100 pixels = full range (-30dB to +30dB)
            // Range is from gain(-30dB) to gain(+30dB) in linear gain units
            let min_gain = nih_plug::util::db_to_gain(-30.0);
            let max_gain = nih_plug::util::db_to_gain(30.0);
            let range = max_gain - min_gain;
            
            let sensitivity = range / 100.0; // 100 pixels for full range
            let delta_value = (delta_y as f32) * sensitivity;
            
            // Calculate new value and clamp
            let new_value = (initial_value + delta_value).clamp(min_gain, max_gain);
            
            // Normalize the value to 0.0-1.0 range for nih-plug
            let normalized = (new_value - min_gain) / (max_gain - min_gain);
            
            // Set the parameter value using GuiContext
            unsafe {
                self.context.raw_set_parameter_normalized(self.params.gain.as_ptr(), normalized);
            }
            
            eprintln!("[EDITOR] Updated gain from {} to {} (normalized={}, delta_y={}, delta_value={})",
                     initial_value, new_value, normalized, delta_y, delta_value);
            
            // Note: The view will be redrawn automatically by VSTGUI when the parameter changes
            // or we could call invalid() on the view to force a redraw
            
            true // Event handled
        } else {
            false
        }
    }
}

// Peak meter visualization
struct PeakMeterView {
    peak_meter: Arc<AtomicF32>,
}

impl CustomViewHandler for PeakMeterView {
    fn draw(&mut self, ctx: &mut DrawContext, rect: Rect) {
        eprintln!("[EDITOR] PeakMeterView::draw called");
        // Meter background
        ctx.set_color(Color::rgb(40, 40, 50));
        ctx.fill_rect(rect);

        // Border
        ctx.set_line_width(2.0);
        ctx.set_color(Color::rgb(80, 80, 90));
        ctx.draw_rect(rect);

        // Get peak value
        let peak = self
            .peak_meter
            .load(std::sync::atomic::Ordering::Relaxed);
        let peak_db = nih_plug::util::gain_to_db(peak);

        // Convert to normalized value (0 = -60dB, 1 = 0dB)
        let normalized = ((peak_db + 60.0) / 60.0).clamp(0.0, 1.0) as f64;

        // Calculate meter height
        let meter_height = (rect.bottom - rect.top - 8.0) * normalized;
        let meter_top = rect.bottom - 4.0 - meter_height;

        // Draw meter bar with gradient effect (multiple segments)
        let segments = 20;
        let segment_height = meter_height / segments as f64;

        for i in 0..segments {
            let segment_top = meter_top + (i as f64 * segment_height);
            let segment_bottom = segment_top + segment_height;

            // Color gradient: green -> yellow -> red
            let segment_normalized = i as f32 / segments as f32;
            let color = if segment_normalized < 0.6 {
                Color::rgb(0, 200, 0) // Green
            } else if segment_normalized < 0.85 {
                Color::rgb(200, 200, 0) // Yellow
            } else {
                Color::rgb(200, 0, 0) // Red
            };

            ctx.set_color(color);
            ctx.fill_rect(Rect::new(
                rect.left + 4.0,
                segment_top,
                rect.right - 4.0,
                segment_bottom,
            ));
        }

        // Draw tick marks
        ctx.set_line_width(1.0);
        ctx.set_color(Color::rgb(150, 150, 160));
        for i in 0..7 {
            let y = rect.bottom - 4.0 - ((rect.bottom - rect.top - 8.0) * i as f64 / 6.0);
            ctx.draw_line(
                nih_plug_vstgui::Point::new(rect.left + 2.0, y),
                nih_plug_vstgui::Point::new(rect.right - 2.0, y),
            );
        }
    }
}
