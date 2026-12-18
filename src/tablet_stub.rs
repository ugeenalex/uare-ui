//! Перо распознаётся только на Linux (XInput2); на других системах нажим всегда 1.0.

#[derive(Clone, Debug, Default)]
pub struct Tablet;

impl Tablet {
    #[must_use]
    pub fn start(_window: &impl raw_window_handle::HasWindowHandle) -> Self {
        Self
    }

    #[must_use]
    pub const fn pen_active(&self) -> bool {
        false
    }

    #[must_use]
    pub fn pressure_at(&self, _pos_px: [f32; 2]) -> f32 {
        1.0
    }
}
