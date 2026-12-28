//! What everybody in a room is dipped in: paper, wax or gold, by the act it belongs to.

use crate::data::LayerDef;
use crate::world::Sim;

impl Sim {
    /// The layer of this room, if there is one and it is switched on.
    pub fn layer(&self) -> Option<&LayerDef> {
        let r = self.run.as_ref().filter(|r| !r.practice)?;
        self.map_def().room.as_ref().filter(|m| m.layer)?;
        self.data.layers.get(&self.data.run.act[r.place().act].layer).filter(|l| l.on)
    }
}
