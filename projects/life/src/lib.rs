//! Conway's Game of Life. The rules are safe, tested Rust; `wasm` below is the
//! thin layer that React talks to.

pub mod wasm;

/// A cell is 0 when dead, otherwise how many generations it has been alive (up to 255).
pub struct Life {
    width: usize,
    height: usize,
    cells: Vec<u8>,
    next: Vec<u8>,
}

impl Life {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0, "the board needs at least one cell");
        let size = width * height;
        Life { width, height, cells: vec![0; size], next: vec![0; size] }
    }

    pub fn cells(&self) -> &[u8] {
        &self.cells
    }

    pub fn population(&self) -> usize {
        self.cells.iter().filter(|&&age| age > 0).count()
    }

    /// Flips a cell. Coordinates off the board are ignored.
    pub fn toggle(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            let cell = &mut self.cells[y * self.width + x];
            *cell = u8::from(*cell == 0);
        }
    }

    pub fn clear(&mut self) {
        self.cells.fill(0);
    }

    /// Fills about a third of the board using a small xorshift random generator.
    pub fn randomize(&mut self, seed: u32) {
        let mut state = seed.max(1); // xorshift gets stuck on zero
        for cell in &mut self.cells {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *cell = u8::from(state % 3 == 0);
        }
    }

    /// Moves one generation forward. Edges wrap around, so the board is a torus.
    pub fn tick(&mut self) {
        let (w, h) = (self.width, self.height);
        for y in 0..h {
            let rows = [(y + h - 1) % h * w, y * w, (y + 1) % h * w];
            for x in 0..w {
                let columns = [(x + w - 1) % w, x, (x + 1) % w];
                let here = rows[1] + x;
                let around = rows
                    .iter()
                    .flat_map(|row| columns.iter().map(move |column| row + column))
                    .filter(|&i| self.cells[i] > 0)
                    .count();
                let age = self.cells[here];
                self.next[here] = match (age > 0, around - usize::from(age > 0)) {
                    (true, 2 | 3) => age.saturating_add(1),
                    (false, 3) => 1,
                    _ => 0,
                };
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(width: usize, height: usize, alive: &[(usize, usize)]) -> Life {
        let mut life = Life::new(width, height);
        alive.iter().for_each(|&(x, y)| life.toggle(x, y));
        life
    }
    fn alive(life: &Life) -> Vec<(usize, usize)> {
        (0..life.cells.len()).filter(|&i| life.cells[i] > 0).map(|i| (i % life.width, i / life.width)).collect()
    }

    #[test]
    fn blinker_flips_and_returns() {
        let mut life = board(5, 5, &[(1, 2), (2, 2), (3, 2)]);
        life.tick();
        assert_eq!(alive(&life), [(2, 1), (2, 2), (2, 3)]);
        life.tick();
        assert_eq!(alive(&life), [(1, 2), (2, 2), (3, 2)]);
    }

    #[test]
    fn block_is_still_and_gets_older() {
        let mut life = board(6, 6, &[(2, 2), (3, 2), (2, 3), (3, 3)]);
        (0..300).for_each(|_| life.tick());
        assert_eq!(life.population(), 4);
        assert_eq!(life.cells().iter().max(), Some(&255));
    }

    #[test]
    fn glider_wraps_around_the_edges() {
        let start = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
        let mut life = board(8, 8, &start);
        (0..4 * 8).for_each(|_| life.tick()); // one step diagonally every 4 ticks
        assert_eq!(alive(&life), alive(&board(8, 8, &start)));
    }

    #[test]
    fn off_board_and_zero_seed_are_safe() {
        let mut life = Life::new(3, 3);
        life.toggle(9, 9);
        assert_eq!(life.population(), 0);
        life.randomize(0);
        assert!(life.population() > 0);
    }
}
