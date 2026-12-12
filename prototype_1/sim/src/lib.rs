pub mod published;

pub use glam::Vec2 as Vec2;
use crate::published::PublishedTick;

pub struct Sim {
    /// Maximum amount of soldiers
    ///
    /// Currently only represents the capacity of a gamestate
    soldier_max: usize,
    /// the latest finished tick. The only state that may be read.
    current: GameState,

    /// Scratch buffer that [ step ] writes the next tick into.
    ///
    /// Its data is NOT a valid state. It may hold stale data.
    next: GameState,

    /// Published Tick used by `app` for rendering
    published_tick: PublishedTick,
}

/// Information describing the current state of game.
///
/// This may hold more data than `PublishedTick`.
/// Currently, they hold the same values, but that will change.
#[derive(Clone)]
pub(crate) struct GameState {
    pub(crate) tick: u32,
    pub(crate) positions: Vec<Vec2>,
    pub(crate) facings: Vec<Vec2>,
}

impl Sim {

    /// Creates a new simulation with all soldiers in their starting formation.
    ///
    /// Note: the game is meant to own exactly one `Sim` for its whole run.
    /// Calling this again creates a separate, independent simulation;
    /// it does not reset the existing one.
    pub fn new(soldier_max: usize) -> Sim {
        let mut initial_positions: Vec<Vec2> = Vec::with_capacity(soldier_max);
        let columns = 10;
        for i in 0..soldier_max {
            let col = i % columns;
            let row = i / columns; //integer division, rounds down
            // row is stored negated so the block grows downwards
            initial_positions.push(Vec2::new(col as f32, 0.0 - row as f32));
        }

        let mut initial_gamestate: GameState = GameState {
            tick: 0,
            positions: initial_positions,
            facings: vec![Vec2::Y; soldier_max],
        };

        Sim {
            soldier_max,
            published_tick: PublishedTick::from_state(&initial_gamestate),
            current: initial_gamestate.clone(),
            next: initial_gamestate,
        }
    }

    /// Advances simulation by 1 tick and updates the published tick
    ///
    /// Does not allocate new memory.
    /// Intended to be run repeatedly to form a game-loop.
    pub fn update(&mut self) {
        step(&self.current, &mut self.next);
        std::mem::swap(&mut self.current, &mut self.next);
        self.published_tick.copy_from(&self.current);
    }

    pub fn published(&self) -> &PublishedTick {
        &self.published_tick
    }
}

/// Simulate a single step.
///
/// Reads the `current` and writes the updated state into `next`.
/// No memory shall be allocated inside `step()`.
fn step(current: &GameState, next: &mut GameState) {
    next.tick = current.tick + 1;
    next.positions.copy_from_slice(&current.positions);
    next.facings.copy_from_slice(&current.facings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_100() {
        let sim = Sim::new(100);
        assert_eq!(sim.soldier_max, 100);
        assert_eq!(sim.current.positions.len(), 100);
        assert_eq!(sim.current.positions[0], Vec2::new(0.0, 0.0));
        assert_eq!(sim.current.positions[9], Vec2::new(9.0, 0.0));
        assert_eq!(sim.current.positions[10], Vec2::new(0.0, -1.0));
        assert_eq!(sim.current.positions[99], Vec2::new(9.0, -9.0));
    }

    #[test]
    fn update_advances_published_tick() {
        let mut sim = Sim::new(100);
        for _ in 0..3 {
            sim.update();
        }
        assert_eq!(sim.soldier_max, 100);
        assert_eq!(sim.published().tick(), 3);
        assert_eq!(sim.current.positions, sim.published().positions());
        assert_eq!(sim.current.facings, sim.published().facings());
    }
}