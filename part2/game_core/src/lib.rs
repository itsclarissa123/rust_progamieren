//! Tiny Tetris core: board, pieces, rules. No WASM/JS here.
//!
//! Board is 10 x 20 (visible). Coordinates: (x,y), x:0..10, y:0..20 (0 at top).

use rand::{rng, seq::SliceRandom};

pub const W: usize = 10;
pub const H: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Solid(PieceKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind { I, O, T, S, Z, J, L }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rot { R0, R90, R180, R270 }

impl Rot {
    pub fn cw(self) -> Self {
        match self { Rot::R0=>Rot::R90, Rot::R90=>Rot::R180, Rot::R180=>Rot::R270, Rot::R270=>Rot::R0 }
    }
    pub fn ccw(self) -> Self { self.cw().cw().cw() }
}

#[derive(Debug, Clone)]
pub struct Piece {
    pub kind: PieceKind,
    pub rot: Rot,
    pub x: i32, // top-left of the 4x4 local grid
    pub y: i32,
}

impl Piece {
    pub fn spawn(kind: PieceKind) -> Self {
        // Spawn near the top; x so that 4x4 fits centered-ish
        Self { kind, rot: Rot::R0, x: 3, y: -1 }
    }

    /// Return the 4 blocks that make up this piece in board coords.
    pub fn blocks(&self) -> [(i32, i32); 4] {
        let base: [(i32, i32); 4] = match self.kind {
            PieceKind::I => [(0, 1), (1, 1), (2, 1), (3, 1)],
            PieceKind::O => [(1, 0), (2, 0), (1, 1), (2, 1)],
            PieceKind::T => [(1, 0), (0, 1), (1, 1), (2, 1)],
            PieceKind::S => [(1, 0), (2, 0), (0, 1), (1, 1)],
            PieceKind::Z => [(0, 0), (1, 0), (1, 1), (2, 1)],
            PieceKind::J => [(0, 0), (0, 1), (1, 1), (2, 1)],
            PieceKind::L => [(2, 0), (0, 1), (1, 1), (2, 1)],
        };

        let mut result = [(0, 0); 4];
        for (i, (lx, ly)) in base.iter().enumerate() {
            let (rx, ry) = match self.rot {
                Rot::R0 => (*lx, *ly),
                Rot::R90 => (3 - *ly, *lx),
                Rot::R180 => (3 - *lx, 3 - *ly),
                Rot::R270 => (*ly, 3 - *lx),
            };
            result[i] = (rx + self.x, ry + self.y);
        }
        result
    }
}

#[derive(Debug, Clone)]
pub struct Board {
    pub cells: [[Cell; W]; H],
    pub active: Piece,
    pub bag: Vec<PieceKind>,
    pub next: PieceKind,
    pub score: u32,
    pub lines_cleared: u32,
    pub game_over: bool,
}

impl Default for Board {
    fn default() -> Self {
        let mut b = Self {
            cells: [[Cell::Empty; W]; H],
            active: Piece::spawn(PieceKind::T),
            bag: Vec::new(),
            next: PieceKind::I,
            score: 0,
            lines_cleared: 0,
            game_over: false,
        };
        b.refill_bag();
        b.spawn_new_active();
        b
    }
}

impl Board {
    fn refill_bag(&mut self) {
        if self.bag.is_empty() {
            self.bag = vec![
                PieceKind::I, PieceKind::O, PieceKind::T, PieceKind::S,
                PieceKind::Z, PieceKind::J, PieceKind::L,
            ];
            self.bag.shuffle(&mut rng());
        }
    }

    fn draw_from_bag(&mut self) -> PieceKind {
        self.refill_bag();
        self.bag.pop().unwrap()
    }

    fn spawn_new_active(&mut self) {
        self.active = Piece::spawn(self.draw_from_bag());
        self.next = self.draw_from_bag();
        // If it collides immediately -> game over
        if self.collides(&self.active) {
            self.game_over = true;
        }
    }

    pub fn collides(&self, p: &Piece) -> bool {
        for (x, y) in p.blocks() {
            if x < 0 || x >= W as i32 || y >= H as i32 {
                return true;
            }
            if y >= 0 && self.cells[y as usize][x as usize] != Cell::Empty {
                return true;
            }
        }
        false
    }

    pub fn move_side(&mut self, dx: i32) {
        if self.game_over { return; }
        let mut np = self.active.clone();
        np.x += dx;
        if !self.collides(&np) {
            self.active = np;
        }
    }

    pub fn rotate_cw(&mut self) {
        if self.game_over {
            return;
        }

        let mut rotated = self.active.clone();
        rotated.rot = rotated.rot.cw();
        for dx in [0, -1, 1] {
            let mut candidate = rotated.clone();
            candidate.x += dx;
            if !self.collides(&candidate) {
                self.active = candidate;
                return;
            }
        }
    }

    pub fn ghost_piece(&self) -> Piece {
        let mut ghost = self.active.clone();
        loop {
            let mut below = ghost.clone();
            below.y += 1;
            if self.collides(&below) {
                break;
            }
            ghost = below;
        }
        ghost
    }

    pub fn soft_drop(&mut self) -> bool {
        // returns true if piece moved down
        if self.game_over { return false; }
        let mut np = self.active.clone();
        np.y += 1;
        if !self.collides(&np) {
            self.active = np;
            true
        } else {
            self.lock_active();
            false
        }
    }

    pub fn hard_drop(&mut self) {
        if self.game_over { return; }
        while self.soft_drop() {}
    }

    fn lock_active(&mut self) {
        let mut above_top = false;
        for (x, y) in self.active.blocks() {
            if y < 0 {
                above_top = true;
            } else if x >= 0 && x < W as i32 && y >= 0 && y < H as i32 {
                self.cells[y as usize][x as usize] = Cell::Solid(self.active.kind);
            }
        }

        let cleared = self.clear_lines();
        self.lines_cleared = self.lines_cleared.saturating_add(cleared);
        self.score = self.score.saturating_add(match cleared {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => 0,
        });

        if above_top {
            self.game_over = true;
            return;
        }
        self.spawn_new_active();
    }

    pub fn clear_lines(&mut self) -> u32 {
        let kept: Vec<[Cell; W]> = self
            .cells
            .iter()
            .filter(|row| row.contains(&Cell::Empty))
            .copied()
            .collect();

        let cleared = (H - kept.len()) as u32;
        if cleared == 0 {
            return 0;
        }

        let mut new_cells = [[Cell::Empty; W]; H];
        let start = H - kept.len();
        new_cells[start..].copy_from_slice(&kept);
        self.cells = new_cells;
        cleared
    }
}

