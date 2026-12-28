//! Looks from outside. Changes nothing.
use crate::{deed::*, world::*};
impl World {
    pub fn people(&self) -> usize { self.p.iter().filter(|p| p.on).count() }
    /// One line about a year.
    pub fn line(&self) -> String {
        let g: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.p[*i as usize].grown).collect(); let n = g.len().max(1) as f32; let mean = |f: &dyn Fn(&Person) -> f32| g.iter().map(|i| f(&self.p[*i as usize])).sum::<f32>() / n; let places = self.cells.iter().filter(|c| c.grown > 0).count(); let largest = self.cells.iter().map(|c| c.people.len()).max().unwrap_or(0);
        let part = |f: &dyn Fn(&Deed) -> bool| g.iter().filter(|i| self.p[**i as usize].life.iter().any(|d| f(d))).count() as f32 / n; let c = &self.count; let digs = mean(&|p| self.made[p.hands[0] as usize].digs); let arm = mean(&|p| self.made[p.hands[1] as usize].arm); let keeps = mean(&|p| self.made[p.hands[2] as usize].keeps);
        format!("y{:4} people {:5} places {:3} largest {:4} | hours {:4.1} felt {:6.1} hungry {:.2} | sow {:.2} stay {:.2} press {:.2} told {:.2} deeds {:4.1} | eat with {:4.1} | digs {:.1} arm {:.1} keeps {:.2} bred {:.2} | say {:.0} hear {:.0} yes {:.0} fights {:.0} away {:.0} took {:.0} died {:?} born {:.0} moved {:.0}", self.month / 12, self.people(), places, largest, mean(&|p| p.hours / 365.0), mean(&|p| p.felt), mean(&|p| p.hungry),
            part(&|d| matches!(d.to, Spot::Field(_))), part(&|d| d.verb == Verb::Stay), part(&|d| d.verb == Verb::Press), part(&|d| d.told != 0), mean(&|p| p.life.len() as f32), g.iter().filter_map(|i| self.eats(*i)).map(|s| if let Spot::Heap(h) = s { self.heaps[h as usize].fires } else { 0.0 }).sum::<f32>() / n, digs, arm, keeps, mean(&|p| p.bred.iter().copied().fold(0.0, f32::max)), c.says, c.heard, c.yes, c.fights, c.away, c.took, c.died.map(|x| x as i32), c.born, c.moved)
    }
}
