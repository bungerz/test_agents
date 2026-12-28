//! Looks from outside. Changes nothing.
use crate::{deed::*, world::*};
impl World {
    pub fn people(&self) -> usize { self.p.iter().filter(|p| p.on).count() }
    /// One line about a year.
    pub fn line(&self) -> String {
        let g: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.p[*i as usize].grown).collect(); let n = g.len().max(1) as f32; let mean = |f: &dyn Fn(&Person) -> f32| g.iter().map(|i| f(&self.p[*i as usize])).sum::<f32>() / n; let places = self.cells.iter().filter(|c| c.grown > 0).count(); let largest = self.cells.iter().map(|c| c.people.len()).max().unwrap_or(0);
        let part = |f: &dyn Fn(&Deed) -> bool| g.iter().filter(|i| self.p[**i as usize].life.iter().any(|d| f(d))).count() as f32 / n; let c = &self.count;
        format!("y{:4} people {:5} places {:3} largest {:4} | hours {:4.1} felt {:7.2} hungry {:.2} | sow {:.2} stay {:.2} press {:.2} go {:.2} say {:.2} asked {:.2} deeds {:4.1} mind {:3.0} | dig {:.1} arm {:.1} keep {:.2} | thinks {:.0} changes {:.0} tries {:.0} stops {:.0} hoped {:.1} came {:.1} | fights {:.0} away {:.0} died {:?} born {:.0} moved {:.0}", self.month / 12, self.people(), places, largest, mean(&|p| p.hours / 30.4), mean(&|p| p.felt), mean(&|p| p.hungry),
            part(&|d| matches!(d.to, Spot::Field(_))), part(&|d| d.verb == Verb::Stay), part(&|d| d.verb == Verb::Press), part(&|d| d.verb == Verb::Go), part(&|d| d.verb == Verb::Say), part(&|d| d.told != 0 && d.verb != Verb::Say), mean(&|p| p.life.len() as f32), mean(&|p| p.head.len() as f32),
            mean(&|p| self.made[p.hands[0] as usize].digs), mean(&|p| self.made[p.hands[1] as usize].arm), mean(&|p| self.made[p.hands[2] as usize].keeps), c.thinks, c.changes, c.tries, c.stops, c.hoped / c.hoped_n.max(1.0), c.came / c.hoped_n.max(1.0), c.fights, c.away, c.died.map(|x| x as i32), c.born, c.moved)
    }
}
