//! The values Scene works with.

/// A mode the desktop can be in.
pub enum Mode {
    /// The settings the user had before.
    Casual,
    /// Notifications off and stereo Bluetooth, for films and music.
    Theater,
}

impl Mode {
    /// The name people type and see, such as "theater".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Mode::Casual => "casual",
            Mode::Theater => "theater",
        }
    }
}
