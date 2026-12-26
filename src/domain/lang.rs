//! The languages of the app (CR-006). English is the original; the others are translations of it.

/// The discriminant is the language's index in every array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    English,
    Indonesian,
    Dutch,
}

impl Lang {
    pub const ALL: [Self; 3] = [Self::English, Self::Indonesian, Self::Dutch];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The code for `lang` attributes, addresses and data folders.
    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Indonesian => "id",
            Self::Dutch => "nl",
        }
    }

    /// What its own speakers call it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Indonesian => "Bahasa Indonesia",
            Self::Dutch => "Nederlands",
        }
    }
}
