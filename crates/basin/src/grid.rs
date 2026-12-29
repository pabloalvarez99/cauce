/// Row-major raster, row 0 = north, column 0 = west.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid<T> {
    pub nx: usize,
    pub ny: usize,
    pub data: Vec<T>,
}

impl<T: Copy> Grid<T> {
    /// # Panics
    /// If `data.len() != nx * ny`.
    pub fn new(nx: usize, ny: usize, data: Vec<T>) -> Self {
        assert_eq!(data.len(), nx * ny, "grid size mismatch");
        Self { nx, ny, data }
    }

    pub fn filled(nx: usize, ny: usize, value: T) -> Self {
        Self::new(nx, ny, vec![value; nx * ny])
    }

    /// The up to eight neighbours of cell `k`, with their distance in cells.
    pub fn neighbours(&self, k: usize) -> impl Iterator<Item = (usize, f64)> + use<T> {
        let (nx, ny) = (self.nx as isize, self.ny as isize);
        let (i, j) = (k as isize % nx, k as isize / nx);
        [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ]
        .into_iter()
        .filter_map(move |(di, dj)| {
            let (a, b) = (i + di, j + dj);
            let dist = if di != 0 && dj != 0 {
                core::f64::consts::SQRT_2
            } else {
                1.0
            };
            (a >= 0 && a < nx && b >= 0 && b < ny).then(|| ((b * nx + a) as usize, dist))
        })
    }

    pub fn on_edge(&self, k: usize) -> bool {
        let (i, j) = (k % self.nx, k / self.nx);
        i == 0 || j == 0 || i + 1 == self.nx || j + 1 == self.ny
    }
}
