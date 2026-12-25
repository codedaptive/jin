use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Judge {
    Build,
    Answer,
}

impl Judge {
    pub fn bound(self, deadline: Option<Instant>) -> Option<Instant> {
        match self {
            Judge::Build => deadline,
            Judge::Answer => None,
        }
    }
}
