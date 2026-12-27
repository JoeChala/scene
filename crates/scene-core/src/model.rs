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

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn each_mode_has_its_own_name() {
        assert_eq!(Mode::Casual.name(), "casual");
        assert_eq!(Mode::Theater.name(), "theater");
    }
}
