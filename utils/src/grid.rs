use std::ops::{Add, Sub};

/// `x` is the column, `y` is the row (y grows downwards).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn manhattan(self, other: Point) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

/// Up, right, down, left.
pub const DIRS4: [Point; 4] = [
    Point::new(0, -1),
    Point::new(1, 0),
    Point::new(0, 1),
    Point::new(-1, 0),
];

/// Clockwise starting from up.
pub const DIRS8: [Point; 8] = [
    Point::new(0, -1),
    Point::new(1, -1),
    Point::new(1, 0),
    Point::new(1, 1),
    Point::new(0, 1),
    Point::new(-1, 1),
    Point::new(-1, 0),
    Point::new(-1, -1),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<Vec<T>>,
}

impl<T> Grid<T> {
    pub fn new(cells: Vec<Vec<T>>) -> Self {
        Self { cells }
    }

    pub fn height(&self) -> usize {
        self.cells.len()
    }

    pub fn width(&self) -> usize {
        self.cells.first().map_or(0, Vec::len)
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width() && (p.y as usize) < self.height()
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        if self.contains(p) {
            Some(&self.cells[p.y as usize][p.x as usize])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.contains(p) {
            Some(&mut self.cells[p.y as usize][p.x as usize])
        } else {
            None
        }
    }

    /// In-bounds orthogonal neighbours.
    pub fn neighbors4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        DIRS4
            .into_iter()
            .map(move |d| p + d)
            .filter(move |q| self.contains(*q))
    }

    /// In-bounds neighbours including diagonals.
    pub fn neighbors8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        DIRS8
            .into_iter()
            .map(move |d| p + d)
            .filter(move |q| self.contains(*q))
    }

    /// Every cell with its position, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> + '_ {
        self.cells.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, c)| (Point::new(x as i64, y as i64), c))
        })
    }

    /// Position of the first cell matching `pred`.
    pub fn find(&self, pred: impl Fn(&T) -> bool) -> Option<Point> {
        self.iter().find(|(_, c)| pred(c)).map(|(p, _)| p)
    }
}

impl Grid<char> {
    pub fn parse(s: &str) -> Self {
        Self::new(crate::parse::grid(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_has_two_orthogonal_neighbors() {
        let g = Grid::<char>::parse("ab\ncd");
        assert_eq!(g.neighbors4(Point::new(0, 0)).count(), 2);
        assert_eq!(g.neighbors8(Point::new(0, 0)).count(), 3);
        assert_eq!(g.get(Point::new(1, 1)), Some(&'d'));
        assert_eq!(g.get(Point::new(2, 0)), None);
        assert_eq!(g.find(|c| *c == 'c'), Some(Point::new(0, 1)));
    }
}
