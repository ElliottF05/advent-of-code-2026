use std::{
    fmt::{Debug, Display},
    ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub},
    slice,
};

use anyhow::bail;

#[derive(Clone, Debug)]
pub struct Grid<T> {
    data: Vec<T>,
    num_rows: usize,
    num_cols: usize,
}

impl<T> Grid<T> {
    pub fn filled(num_rows: usize, num_cols: usize, value: T) -> Self
    where
        T: Clone,
    {
        Self { data: vec![value; num_rows * num_cols], num_rows, num_cols }
    }

    pub fn from_rows<I, R>(rows: I) -> anyhow::Result<Self>
    where
        I: IntoIterator<Item = R>,
        R: AsRef<[T]>,
        T: Clone,
    {
        let mut data = Vec::new();
        let mut num_rows = 0;
        let mut num_cols = None;
        for row in rows {
            let row = row.as_ref();
            match num_cols {
                None => num_cols = Some(row.len()),
                Some(c) if c != row.len() => {
                    bail!(
                        "unequal row lengths, row {num_rows} has length {}, expected {c}",
                        row.len()
                    )
                },
                _ => {},
            }
            data.extend_from_slice(row);
            num_rows += 1;
        }
        Ok(Self { data, num_rows, num_cols: num_cols.unwrap_or(0) })
    }

    pub fn num_rows(&self) -> usize {
        self.num_rows
    }

    pub fn num_cols(&self) -> usize {
        self.num_cols
    }

    pub fn max_dim(&self) -> usize {
        self.num_rows.max(self.num_cols)
    }

    fn index_of(&self, pos: Pos) -> Option<usize> {
        let row = usize::try_from(pos.row).ok()?;
        let col = usize::try_from(pos.col).ok()?;
        (row < self.num_rows && col < self.num_cols).then(|| row * self.num_cols + col)
    }

    pub fn in_bounds(&self, pos: impl Into<Pos>) -> bool {
        self.index_of(pos.into()).is_some()
    }

    pub fn get(&self, pos: impl Into<Pos>) -> Option<&T> {
        self.index_of(pos.into()).map(|i| &self.data[i])
    }

    pub fn get_mut(&mut self, pos: impl Into<Pos>) -> Option<&mut T> {
        self.index_of(pos.into()).map(|i| &mut self.data[i])
    }

    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.data.iter()
    }

    pub fn iter_with_pos(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, x)| ((i / self.num_cols, i % self.num_cols).into(), x))
    }

    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        let (num_rows, num_cols) = (self.num_rows, self.num_cols);
        (0..num_rows).flat_map(move |r| (0..num_cols).map(move |c| (r, c).into()))
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.data.chunks(self.num_cols)
    }

    pub fn neighbor_positions(&self, pos: Pos) -> impl Iterator<Item = Pos> + use<T> {
        let (num_rows, num_cols) = (self.num_rows, self.num_cols);
        Pos::DIRS.into_iter().filter_map(move |dir| {
            let p = pos + dir;
            (p.row >= 0 && p.col >= 0 && p.row < num_rows as i32 && p.col < num_cols as i32)
                .then_some(p)
        })
    }
}

impl<I, T> Index<I> for Grid<T>
where
    I: Into<Pos>,
{
    type Output = T;

    #[track_caller]
    fn index(&self, pos: I) -> &Self::Output {
        let pos = pos.into();
        let Some(cell) = self.get(pos) else {
            panic!(
                "position {pos:?} is out of bounds for grid of size {}x{}",
                self.num_rows, self.num_cols
            )
        };
        cell
    }
}

impl<I, T> IndexMut<I> for Grid<T>
where
    I: Into<Pos>,
{
    #[track_caller]
    fn index_mut(&mut self, pos: I) -> &mut Self::Output {
        let pos = pos.into();
        let (rows, cols) = (self.num_rows, self.num_cols);
        let Some(cell) = self.get_mut(pos) else {
            panic!("position {pos:?} is out of bounds for grid of size {rows}x{cols}",)
        };
        cell
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos {
    pub row: i32,
    pub col: i32,
}

impl Pos {
    pub const DIRS: [Self; 4] = [Self::LEFT, Self::RIGHT, Self::UP, Self::DOWN];
    pub const DOWN: Self = Self::new(1, 0);
    pub const LEFT: Self = Self::new(0, -1);
    pub const RIGHT: Self = Self::new(0, 1);
    pub const UP: Self = Self::new(-1, 0);

    pub const fn new(row: i32, col: i32) -> Self {
        Self { row, col }
    }
}

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.row, self.col)
    }
}

impl From<(usize, usize)> for Pos {
    fn from((row, col): (usize, usize)) -> Self {
        Self { row: row as i32, col: col as i32 }
    }
}

impl From<(i32, i32)> for Pos {
    fn from((row, col): (i32, i32)) -> Self {
        Self { row, col }
    }
}

impl From<Pos> for (i32, i32) {
    fn from(Pos { row, col }: Pos) -> Self {
        (row, col)
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        (self.row + rhs.row, self.col + rhs.col).into()
    }
}

impl Sub for Pos {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        (self.row - rhs.row, self.col - rhs.col).into()
    }
}

impl Neg for Pos {
    type Output = Self;

    fn neg(self) -> Self::Output {
        (-self.row, -self.col).into()
    }
}

impl Mul<i32> for Pos {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        (self.row * rhs, self.col * rhs).into()
    }
}

impl Mul<Pos> for i32 {
    type Output = Pos;

    fn mul(self, rhs: Pos) -> Self::Output {
        rhs * self
    }
}

impl Div<i32> for Pos {
    type Output = Pos;

    fn div(self, rhs: i32) -> Self::Output {
        (self.row / rhs, self.col / rhs).into()
    }
}
