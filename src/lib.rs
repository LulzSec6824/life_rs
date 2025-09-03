use rand::Rng;

pub mod gui;

pub const WINDOW_WIDTH: i32 = 1000;
pub const WINDOW_HEIGHT: i32 = 800;
pub const CELL_SIZE: i32 = 10;

pub struct Board {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<bool>,
    buffer: Vec<bool>,
    pub generation: u32,
}

impl Board {
    pub fn new(width: usize, height: usize) -> Self {
        let len = width * height;
        Self {
            width,
            height,
            cells: vec![false; len],
            buffer: vec![false; len],
            generation: 0,
        }
    }

    #[inline]
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.cells[self.idx(x, y)]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, val: bool) {
        let i = self.idx(x, y);
        self.cells[i] = val;
    }

    pub fn clear(&mut self) {
        for c in &mut self.cells {
            *c = false;
        }
        self.generation = 0;
    }

    pub fn randomize(&mut self, density: f32) {
        let mut rng = rand::rng();
        for c in &mut self.cells {
            *c = rng.random_range(0.0..1.0) < density;
        }
        self.generation = 0;
    }

    fn neighbor_count_wrap(&self, x: usize, y: usize) -> u8 {
        let w = self.width as isize;
        let h = self.height as isize;
        let xi = x as isize;
        let yi = y as isize;
        let mut count = 0u8;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = ((xi + dx + w) % w) as usize;
                let ny = ((yi + dy + h) % h) as usize;
                if self.get(nx, ny) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let alive = self.get(x, y);
                let n = self.neighbor_count_wrap(x, y);
                let next = if alive { n == 2 || n == 3 } else { n == 3 };
                let i = self.idx(x, y);
                self.buffer[i] = next;
            }
        }
        self.cells.copy_from_slice(&self.buffer);
        self.generation += 1;
    }
}
