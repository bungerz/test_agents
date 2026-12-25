//! What people do to and with each other.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Social {}
impl Social {
    pub fn size(&self) -> usize { 0 }
    pub fn learn_from(&mut self, _o: &Social, _l: &mut nature::luck::Luck) {}
}
