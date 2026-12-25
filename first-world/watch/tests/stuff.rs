//! Whatever is made must be made of something that was there.
use world::world::{Knobs, World};

#[test]
fn nobody_uses_what_is_not_there() {
    let mut w = World::new(5, 12, 12, Knobs::default());
    w.settle(8);
    for _ in 0..150 * 12 {
        w.step();
        // Everyone alive lives at a hearth that is there and knows of them.
        for (i, p) in w.people.iter().enumerate().filter(|x| x.1.alive) {
            let h = &w.hearths[p.hearth as usize];
            assert!(h.alive && h.who.contains(&(i as u32)), "month {}: someone lives at a hearth that is not there", w.month);
        }
    }
    let kg: f32 = w.alive().flat_map(|h| h.gear.iter().map(|g| g.n * w.n.t.get(g.d).can.kg)).sum();
    assert!(w.count() > 100, "too few people to tell");
    assert!(w.log.nothing < 0.001 * kg as f64, "{} kg used up without being there, {kg} kg of things at home", w.log.nothing);
}
