//! What people say to each other about what will be done.
use crate::people::*;
use crate::world::World;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Pact {
    pub id: u32,
}
impl World {
    pub(crate) fn pact_watch(&self, _o: &Hearth) -> f32 { 0.0 }
    pub(crate) fn pact_dread(&self, _h: &Hearth, _o: &Hearth) -> f32 { 0.0 }
    pub(crate) fn pact_help(&self, _t: u32, _against: u32) -> f32 { 0.0 }
}
