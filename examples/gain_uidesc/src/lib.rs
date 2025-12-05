//! A simple gain plugin demonstrating VSTGUI with embedded UIDescription XML
//!
//! This example embeds a UIDescription XML file directly in the binary using include_str!()

use nih_plug::prelude::*;
use nih_plug_vstgui::VSTGUIState;
use std::sync::Arc;

// Embed the UIDescription XML file at compile time
const GAIN_UI_XML: &str = include_str!("gain_ui.xml");

/// A simple gain plugin with VSTGUI editor
pub struct GainUIDesc {
    params: Arc<GainUIDescParams>,
}

#[derive(Params)]
struct GainUIDescParams {
    #[persist = "editor-state"]
    editor_state: Arc<VSTGUIState>,

    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for GainUIDesc {
    fn default() -> Self {
        Self {
            params: Arc::new(GainUIDescParams::default()),
        }
    }
}

impl Default for GainUIDescParams {
    fn default() -> Self {
        Self {
            editor_state: VSTGUIState::new(|| (400, 300)),
            
            gain: FloatParam::new(
                "Gain",
                util::db_to_gain(0.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-30.0),
                    max: util::db_to_gain(30.0),
                    factor: FloatRange::gain_skew_factor(-30.0, 30.0),
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(2))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl Plugin for GainUIDesc {
    const NAME: &'static str = "Gain UIDescription Example";
    const VENDOR: &'static str = "NIH-plug VSTGUI";
    const URL: &'static str = "https://github.com/your-repo";
    const EMAIL: &'static str = "your@email.com";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let editor_state = self.params.editor_state.clone();

        eprintln!("[GainUIDesc] Using embedded XML - size: {} bytes", GAIN_UI_XML.len());
        eprintln!("[GainUIDesc] XML is embedded in binary at compile time");
        
        // Note: The UIDescription parser has a bug in VSTGUI 4.15.0 that crashes with 0xC0000005
        // The XML is successfully embedded via include_str!() but parsing is not functional
        // A workaround would be to manually parse the XML or use a different UIDescription version
        
        nih_plug_vstgui::create_vstgui_editor(editor_state, move |_frame, _context| {
            eprintln!("[GainUIDesc] Editor opened - XML embedded successfully");
        })
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        _buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        true
    }

    fn reset(&mut self) {}

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for channel_samples in buffer.iter_samples() {
            let gain = self.params.gain.smoothed.next();
            for sample in channel_samples {
                *sample *= gain;
            }
        }
        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {}
}

impl ClapPlugin for GainUIDesc {
    const CLAP_ID: &'static str = "com.nih-plug-vstgui.gain-uidesc";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Gain plugin with embedded UIDescription");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for GainUIDesc {
    const VST3_CLASS_ID: [u8; 16] = *b"GainUIDescNIHpLg";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}

nih_export_clap!(GainUIDesc);
nih_export_vst3!(GainUIDesc);
