//! The layouts a mashup arranges its views in. Each view has a place on a grid
//! of equal columns and rows, and the share of the grid it spans is its size,
//! which decides what a screen draws in it. The places are TRMNL's mashup
//! layouts; the model's `MashupLayout` names the same ones.

/// The size of the view a screen is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewSize {
    /// The whole screen.
    Full,
    /// Part of the width and all the height.
    HalfVertical,
    /// All the width and part of the height.
    HalfHorizontal,
    /// Part of the width and part of the height.
    Quadrant,
}

/// A view's place on its layout's grid: its first column and row, counted from
/// the top left from 0, and how many of each it spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub column: u8,
    pub row: u8,
    pub columns: u8,
    pub rows: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Layout {
    pub name: &'static str,
    pub columns: u8,
    pub rows: u8,
    /// In the order the layout's name reads.
    pub places: &'static [Place],
}

const fn place(column: u8, row: u8, columns: u8, rows: u8) -> Place {
    Place {
        column,
        row,
        columns,
        rows,
    }
}

const fn halves(name: &'static str, places: &'static [Place]) -> Layout {
    Layout {
        name,
        columns: 2,
        rows: 2,
        places,
    }
}

/// Every layout a mashup takes.
pub const LAYOUTS: &[Layout] = &[
    halves("1Lx1R", &[place(0, 0, 1, 2), place(1, 0, 1, 2)]),
    halves("1Tx1B", &[place(0, 0, 2, 1), place(0, 1, 2, 1)]),
    halves(
        "1Lx2R",
        &[place(0, 0, 1, 2), place(1, 0, 1, 1), place(1, 1, 1, 1)],
    ),
    halves(
        "2Lx1R",
        &[place(0, 0, 1, 1), place(0, 1, 1, 1), place(1, 0, 1, 2)],
    ),
    halves(
        "2Tx1B",
        &[place(0, 0, 1, 1), place(1, 0, 1, 1), place(0, 1, 2, 1)],
    ),
    halves(
        "1Tx2B",
        &[place(0, 0, 2, 1), place(0, 1, 1, 1), place(1, 1, 1, 1)],
    ),
    halves(
        "2x2",
        &[
            place(0, 0, 1, 1),
            place(1, 0, 1, 1),
            place(0, 1, 1, 1),
            place(1, 1, 1, 1),
        ],
    ),
];

impl Layout {
    /// The layout named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        LAYOUTS.iter().find(|layout| layout.name == name)
    }

    /// The first layout whose every view is `size`, in which a screen is drawn
    /// to see how it looks at that size; none for the full size.
    #[must_use]
    pub fn of(size: ViewSize) -> Option<&'static Self> {
        LAYOUTS
            .iter()
            .find(|layout| layout.sizes().all(|each| each == size))
    }

    /// The size of each view, in the order of the places.
    pub fn sizes(&self) -> impl Iterator<Item = ViewSize> + '_ {
        self.places.iter().map(|place| {
            match (place.columns == self.columns, place.rows == self.rows) {
                (true, true) => ViewSize::Full,
                (false, true) => ViewSize::HalfVertical,
                (true, false) => ViewSize::HalfHorizontal,
                (false, false) => ViewSize::Quadrant,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_covers_its_grid_once() {
        for layout in LAYOUTS {
            let mut covered = vec![0; usize::from(layout.columns) * usize::from(layout.rows)];
            for place in layout.places {
                assert!(
                    place.column + place.columns <= layout.columns,
                    "{}",
                    layout.name
                );
                assert!(place.row + place.rows <= layout.rows, "{}", layout.name);
                for column in place.column..place.column + place.columns {
                    for row in place.row..place.row + place.rows {
                        covered[usize::from(row) * usize::from(layout.columns)
                            + usize::from(column)] += 1;
                    }
                }
            }
            assert!(covered.iter().all(|cells| *cells == 1), "{}", layout.name);
        }
    }

    #[test]
    fn a_views_size_is_its_share_of_the_grid() {
        use ViewSize::{HalfHorizontal, HalfVertical, Quadrant};
        let sizes = |name| Layout::named(name).unwrap().sizes().collect::<Vec<_>>();
        assert_eq!(sizes("1Lx1R"), [HalfVertical, HalfVertical]);
        assert_eq!(sizes("1Tx1B"), [HalfHorizontal, HalfHorizontal]);
        assert_eq!(sizes("2Lx1R"), [Quadrant, Quadrant, HalfVertical]);
        assert_eq!(sizes("1Tx2B"), [HalfHorizontal, Quadrant, Quadrant]);
        assert_eq!(sizes("2x2"), [Quadrant; 4]);
    }

    #[test]
    fn each_size_but_the_full_one_has_a_layout_of_its_own() {
        assert_eq!(Layout::of(ViewSize::HalfVertical).unwrap().name, "1Lx1R");
        assert_eq!(Layout::of(ViewSize::HalfHorizontal).unwrap().name, "1Tx1B");
        assert_eq!(Layout::of(ViewSize::Quadrant).unwrap().name, "2x2");
        assert_eq!(Layout::of(ViewSize::Full), None);
    }
}
