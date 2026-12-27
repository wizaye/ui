use gpui::{Div, div, prelude::*};

/// Pass the same direction to nested rows and controls with their own RTL layout.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

impl Direction {
    pub fn is_rtl(self) -> bool {
        self == Self::Rtl
    }

    pub fn row(self) -> Div {
        let row = div().flex();
        match self {
            Self::Ltr => row.flex_row(),
            Self::Rtl => row.flex_row_reverse(),
        }
    }
}
