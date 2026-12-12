use crate::Vec2;
use crate::GameState;

/// Information published for the use in app
///
/// The data here is a copy of `GameState` data, intended for the app to read.
/// The data fields may diverge from `GameState`, see ADR-0002
pub struct PublishedTick {
    tick: u32,
    positions: Vec<Vec2>,
    facings: Vec<Vec2>,
}

// Crate functions
impl PublishedTick {
    pub(crate) fn from_state(state: &GameState) -> PublishedTick {
        PublishedTick {
            tick: state.tick,
            positions: state.positions.clone(),
            facings: state.facings.clone(),
        }
    }

    /// Updates the tick from `state` without allocating
    ///
    /// # Panics
    ///
    /// Panics if `state` has a different number of soldiers
    pub(crate) fn copy_from(&mut self, state: &GameState) {
        self.tick = state.tick;
        self.positions.copy_from_slice(&state.positions);
        self.facings.copy_from_slice(&state.facings);
    }
}

// Public functions
impl PublishedTick {
    pub fn tick(&self) -> u32 {
        self.tick
    }
    pub fn positions(&self) -> &[Vec2] {
        &self.positions
    }
    pub fn facings(&self) -> &[Vec2] {
        &self.facings
    }
}