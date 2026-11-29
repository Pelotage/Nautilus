//! Named sea passages and the policy that closes them.

use std::collections::BTreeSet;

macro_rules! passages {
    ($($v:ident = $t:literal),* $(,)?) => {
        /// A named passage tagged on MARNET edges.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Passage { $(
            #[doc = concat!("MARNET tag `", $t, "`.")]
            $v,
        )* }

        impl Passage {
            /// Every passage, in declaration order (code = index + 1).
            pub const ALL: &'static [Passage] = &[$(Passage::$v),*];

            /// Passage for an exact MARNET tag string.
            pub fn from_tag(s: &str) -> Option<Self> {
                match s { $($t => Some(Self::$v),)* _ => None }
            }

            /// The MARNET tag string.
            pub fn tag(self) -> &'static str {
                match self { $(Self::$v => $t,)* }
            }
        }
    };
}

passages! {
    Suez = "suez", Panama = "panama", BabAlMandab = "babalmandab", Malacca = "malacca",
    Sunda = "sunda", Gibraltar = "gibraltar", Bosporus = "bosporus",
    Dardanelles = "dardanelles", Ormuz = "ormuz", SouthAfrica = "south_africa",
    Chili = "chili", Bering = "bering", Northwest = "northwest", DonVolga = "don-volga",
}

impl Passage {
    /// Graph edge tag: 1-based index; `nautilus_geo::NO_TAG` (0) means untagged.
    pub fn code(self) -> u32 {
        Self::ALL
            .iter()
            .position(|p| *p == self)
            .expect("listed in ALL") as u32
            + 1
    }

    /// Inverse of [`Passage::code`]; `None` for 0 or out of range.
    pub fn from_code(c: u32) -> Option<Self> {
        (c as usize)
            .checked_sub(1)
            .and_then(|i| Self::ALL.get(i).copied())
    }
}

/// Which passages are closed to routing.
///
/// The model is distance-only. To model Red Sea avoidance for ships too large for the Panama
/// Canal, close Suez/BabAlMandab AND Panama; otherwise Panama may be the shortest detour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassagePolicy {
    /// Closed passages; edges carrying them are skipped.
    pub closed: BTreeSet<Passage>,
}

impl Default for PassagePolicy {
    /// Closes Northwest, Bering and Don-Volga (not container routes).
    fn default() -> Self {
        Self {
            closed: [Passage::Northwest, Passage::Bering, Passage::DonVolga].into(),
        }
    }
}

impl PassagePolicy {
    /// Also closes `p`.
    pub fn closing(mut self, p: Passage) -> Self {
        self.closed.insert(p);
        self
    }

    /// Reopens `p`.
    pub fn opening(mut self, p: Passage) -> Self {
        self.closed.remove(&p);
        self
    }
}
