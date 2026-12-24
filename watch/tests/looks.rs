//! Watching must never change what is watched.
use world::world::{Knobs, World};

#[test]
fn looking_changes_nothing() {
    let grow = |look: bool| {
        let mut w = World::new(5, 12, 12, Knobs::default());
        w.settle(8);
        let mut seen = vec![];
        for y in 0..70 {
            for _ in 0..12 {
                w.step();
            }
            if look && y > 20 {
                let s = watch::record::snapshot(&mut w);
                seen.push(s);
            }
        }
        if look {
            watch::record::finish(&mut w, seen);
        }
        (w.stamp(), w.n.t.list.len(), w.n.outcomes.len(), w.count())
    };
    let (a, b) = (grow(false), grow(true));
    assert!(a.3 > 20, "nobody left to watch");
    assert_eq!(a, b);
}
