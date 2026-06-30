use fi_core::{HotkeyConfig, MouseButton, ModifierState, SelectionEvent};
use parking_lot::Mutex;
use rdev::{Event, EventType, Key, Button};
use std::sync::Arc;
use chrono::Utc;

pub type SelectionCallback = Arc<dyn Fn(SelectionEvent) + Send + Sync>;

pub struct CaptureManager {
    config: HotkeyConfig,
    is_selecting: Arc<Mutex<bool>>,
    start: Arc<Mutex<Option<(f64, f64)>>>,
    current_modifiers: Arc<Mutex<ModifierState>>,
    callback: SelectionCallback,
}

impl CaptureManager {
    pub fn new(config: HotkeyConfig, callback: SelectionCallback) -> Self {
        Self {
            config,
            is_selecting: Arc::new(Mutex::new(false)),
            start: Arc::new(Mutex::new(None)),
            current_modifiers: Arc::new(Mutex::new(ModifierState::default())),
            callback,
        }
    }

    /// Spawn the capture loop. Blocks the calling thread; run in a dedicated thread.
    pub fn run(self) -> anyhow::Result<()> {
        let is_selecting = self.is_selecting.clone();
        let start = self.start.clone();
        let modifiers = self.current_modifiers.clone();
        let config = self.config.clone();
        let callback = self.callback.clone();

        // Note: rdev::listen doesn't implement From<ListenError> for anyhow::Error
        // So we use debug format to display the error
        rdev::listen(move |event: Event| {
            Self::handle_event(
                &event,
                &config,
                &is_selecting,
                &start,
                &modifiers,
                &callback,
            );
        })
        .map_err(|e| anyhow::anyhow!("Failed to start event listener: {:?}", e))?;

        Ok(())
    }

    fn handle_event(
        event: &Event,
        config: &HotkeyConfig,
        is_selecting: &Arc<Mutex<bool>>,
        start: &Arc<Mutex<Option<(f64, f64)>>>,
        modifiers: &Arc<Mutex<ModifierState>>,
        callback: &SelectionCallback,
    ) {
        match &event.event_type {
            EventType::KeyPress(key) => {
                let mut mods = modifiers.lock();
                match key {
                    Key::ControlLeft | Key::ControlRight => mods.ctrl = true,
                    Key::ShiftLeft | Key::ShiftRight => mods.shift = true,
                    Key::Alt | Key::AltGr => mods.alt = true,
                    Key::Escape => {
                        // Cancel selection
                        *is_selecting.lock() = false;
                        *start.lock() = None;
                    }
                    _ => {}
                }
            }
            EventType::KeyRelease(key) => {
                let mut mods = modifiers.lock();
                match key {
                    Key::ControlLeft | Key::ControlRight => mods.ctrl = false,
                    Key::ShiftLeft | Key::ShiftRight => mods.shift = false,
                    Key::Alt | Key::AltGr => mods.alt = false,
                    _ => {}
                }
            }
            EventType::ButtonPress(button) => {
                let mods = *modifiers.lock();
                let triggered = mods.ctrl == config.ctrl
                    && mods.shift == config.shift
                    && mods.alt == config.alt
                    && matches!(
                        (button, config.mouse_button),
                        (Button::Left, MouseButton::Left)
                            | (Button::Right, MouseButton::Right)
                            | (Button::Middle, MouseButton::Middle)
                    );

                if triggered {
                    *is_selecting.lock() = true;
                    // Note: rdev doesn't provide mouse coordinates directly.
                    // This is a limitation of the rdev crate on Windows.
                    // For now, we'll use 0,0 as placeholder and recommend
                    // users use manual path input instead.
                    *start.lock() = Some((0.0, 0.0));
                }
            }
            EventType::ButtonRelease(_button) => {
                let was_selecting = *is_selecting.lock();
                if was_selecting {
                    *is_selecting.lock() = false;
                    let start_pt = start.lock().take();
                    if let Some((sx, sy)) = start_pt {
                        let mods = *modifiers.lock();
                        let evt = SelectionEvent {
                            start_x: sx,
                            start_y: sy,
                            end_x: 0.0,  // Placeholder - rdev limitation
                            end_y: 0.0,  // Placeholder - rdev limitation
                            modifiers: mods,
                            timestamp: Utc::now(),
                            screen_id: "primary".into(),
                            deep: mods.alt,
                        };
                        callback(evt);
                    }
                }
            }
            _ => {}
        }
    }
}
