use std::{
    collections::HashSet,
    iter::Rev,
    ops::{Deref, DerefMut, RangeInclusive},
    path::Path,
};

use hashable::HashableHashSet;
use rayon::prelude::*;
use thiserror::*;

use super::{bounds::Bounds, cell::Cell};

#[derive(Debug, Error)]
pub enum CellsError {
    #[error("inconsistent line lengths")]
    InconsistentLineLengths,

    #[error("io error: {0}")]
    FileError(#[from] std::io::Error),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Cells(HashableHashSet<Cell>);

impl Cells {
    pub fn new(cells: HashSet<Cell>) -> Self {
        Cells(HashableHashSet::from_iter(cells))
    }

    pub fn bounds(&self) -> Bounds {
        let mut bounds = Bounds::default();
        self.0.iter().for_each(|cell| {
            bounds.encompass(cell);
        });
        bounds
    }

    pub fn rotate(self, n: isize) -> Self {
        const ORDER: isize = 4;
        let cycle = n.rem_euclid(ORDER);
        let bounds = self.bounds();
        let row = bounds.rows();
        let row_reversed = row.clone().rev();
        let column = bounds.columns();
        let column_reversed = column.clone().rev();

        let rev_index = |range: &RangeInclusive<isize>, rev: &Rev<RangeInclusive<isize>>| {
            let enumerated_range = Vec::from_iter(range.clone().enumerate());
            let rev = Vec::from_iter(rev.clone());
            move |original: isize| {
                let index = enumerated_range
                    .iter()
                    .find_map(|(i, c)| (*c == original).then_some(i))
                    .unwrap();
                rev[*index]
            }
        };

        let row_reversed = rev_index(row, &row_reversed);
        let column_reversed = rev_index(column, &column_reversed);

        let new_cells = self
            .0
            .par_iter()
            .map(|c| {
                match cycle {
                    0 => *c,
                    1 => Cell::new(c.column(), row_reversed(c.row())),
                    2 => Cell::new(row_reversed(c.row()), column_reversed(c.column())),
                    _ => Cell::new(column_reversed(c.column()), c.row()), // 3, unreachable -1 & 4 conditions.
                }
            })
            .collect::<Vec<_>>();

        Cells::from_iter(new_cells)
    }
}

impl Deref for Cells {
    type Target = HashableHashSet<Cell>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Cells {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl std::str::FromStr for Cells {
    type Err = CellsError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        use std::collections::HashSet;

        let mut lengths = HashSet::new();
        let mut cells = HashSet::new();

        for (ri, line) in value
            .lines()
            .map(|l| l.trim().replace(" ", ""))
            .filter(|l| !l.is_empty())
            .enumerate()
        {
            lengths.insert(line.len());
            (lengths.len() <= 1)
                .then_some(())
                .ok_or(CellsError::InconsistentLineLengths)?;

            for (ci, c) in line.chars().enumerate() {
                if c != '.' {
                    cells.insert(Cell::new(ri as isize, ci as isize));
                }
            }
        }

        Ok(Cells(HashableHashSet::from_iter(cells)))
    }
}

impl TryFrom<&Path> for Cells {
    type Error = CellsError;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        use std::str::FromStr;
        let content = std::fs::read_to_string(value)?;
        Cells::from_str(content.as_str())
    }
}

impl FromIterator<Cell> for Cells {
    fn from_iter<T: IntoIterator<Item = Cell>>(iter: T) -> Self {
        let cells = HashableHashSet::from_iter(iter);
        Self(cells)
    }
}

impl std::fmt::Display for Cells {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ordered = Vec::from_iter(self.0.iter());
        ordered.sort();

        write!(
            f,
            "{}",
            ordered
                .iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

#[cfg(test)]
mod test {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn cells_can_be_displayed() {
        let cells = Cells::from_iter([Cell::new(42, 31), Cell::new(31, 42)]);
        assert_eq!(cells.to_string(), "Cell(31, 42), Cell(42, 31)");
    }
}
