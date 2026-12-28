//! What everybody in a room is dipped in: paper, wax or gold, by the act it belongs to.

use crate::data::LayerDef;
use crate::world::Sim;

impl Sim {
    /// The layer this room wears, if its act's layer is switched on.
    pub fn layer(&self) -> Option<&LayerDef> {
        let r = self.run.as_ref().filter(|r| !r.practice)?;
        if !self.map_def().room.as_ref().is_some_and(|m| m.layer) {
            return None;
        }
        let name = &self.data.run.act[r.place().act].layer;
        self.data.layers.get(name).filter(|l| l.on)
    }
    /// If a hit only cracks a shell, how hard a hit has to be to break shell and body at once.
    pub(crate) fn shell_hard(&self) -> Option<f32> {
        self.layer().filter(|l| l.shell).map(|l| l.hard)
    }
}
