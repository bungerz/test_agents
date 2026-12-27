//! Nature: places, what grows and can be made there, how far they are from each other, what can be hidden. Nothing here says
//! what people should do about it.
use crate::luck::Luck;
use crate::person::GOODS;

/// How many things people can do together in a season; which is best changes.
pub const TOGETHER: usize = 3;

#[derive(Clone, Debug)]
pub struct Land {
    /// what one piece of a season brings there, for each good; the hard craft only for a master
    pub brings: Vec<[f32; GOODS]>,
    /// how many the ground of each place feeds before it gets poorer
    pub room: Vec<f32>,
    /// what working with the big thing brings at best; about so many can work there; which good; 0: there is none
    pub big: f32,
    pub big_kind: usize,
    pub big_hands: f32,
    /// what each of the things that can be done together brings each of very many hands (times what grows there): some are for three people, some for hundreds
    pub together: [f32; TOGETHER],
    /// with so many hands it brings half of that to each
    pub need: [f32; TOGETHER],
    /// this part of it falls to everybody there, also to those who did nothing for it
    pub spill: f32,
    /// how much of itself each good keeps over a season
    pub keeps: [f32; GOODS],
    /// going to another place takes this part of a piece of a season; moving there costs this much
    pub way: f32,
    pub move_: f32,
    /// how much one can carry away from somebody
    pub carry: f32,
    /// chance that others do not find or see what one has
    pub hide: f32,
}
impl Land {
    /// What a joint work brings to each when so many do it.
    #[inline]
    pub fn many(&self, o: usize, n: f32) -> f32 { self.together[o] * n / (n + self.need[o]) }
    /// What working with the big thing brings for one piece of a season: when too many work there, they stand in each other's way.
    #[inline]
    pub fn hands(&self, n: f32) -> f32 { let x = n / self.big_hands; self.big / (1.0 + x * x) }
    /// An invented land, drawn by luck.
    pub fn draw(seed: u64, places: usize) -> Land {
        let mut l = Luck(seed ^ 0x1a2d);
        let two = |l: &mut Luck, a: f32, b: f32| a * (b / a).powf(l.unit());
        let brings = (0..places).map(|_| [two(&mut l, 0.3, 1.2), two(&mut l, 0.3, 1.2), two(&mut l, 0.15, 0.5), two(&mut l, 0.5, 1.5), two(&mut l, 0.1, 1.0)]).collect();
        let room = vec![two(&mut l, 30.0, 80.0); places];
        Land { brings, room, big: 0.0, big_kind: l.below(4), big_hands: two(&mut l, 5.0, 20.0), together: [two(&mut l, 1.5, 5.0); TOGETHER], need: [two(&mut l, 3.0, 40.0); TOGETHER], spill: l.unit() * 0.8, keeps: [two(&mut l, 0.2, 0.6), two(&mut l, 0.4, 0.9), 0.9, 0.9, 0.98], way: two(&mut l, 0.1, 0.8), move_: two(&mut l, 0.2, 2.0), carry: two(&mut l, 0.5, 3.0), hide: l.unit() * 0.6 }
    }
    /// The same on a large scale: poor corners that feed twenty, and plains that feed many hundreds; works that three can do, and works
    /// that need hundreds of hands. Leaving is hard, nothing can be hidden, and there is nothing one could sit on; `Change` turns one of these round.
    pub fn wide(seed: u64, places: usize, change: Change) -> Land {
        let mut d = Land::draw(seed, places);
        let mut l = Luck(seed ^ 0x77e1);
        let two = |l: &mut Luck, a: f32, b: f32| a * (b / a).powf(l.unit());
        for r in &mut d.room { *r = two(&mut l, 20.0, 800.0); }
        for o in 0..TOGETHER { d.need[o] = two(&mut l, 3.0, 300.0); d.together[o] = two(&mut l, 1.0, 6.0); }
        d.big_hands = two(&mut l, 5.0, 100.0);
        d.move_ = two(&mut l, 1.5, 6.0);
        d.hide = 0.0;
        match change { Change::None => {} Change::Leave => d.move_ *= 0.1, Change::Hide => d.hide = 0.8, Change::Source => d.big = 1.5 }
        d
    }
}
/// The one thing that is different in the second life of the same world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change { None, Leave, Hide, Source }
pub const CHANGES: [Change; 4] = [Change::None, Change::Leave, Change::Hide, Change::Source];
