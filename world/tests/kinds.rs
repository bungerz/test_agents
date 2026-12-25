//! A better tool must never make people forget what they knew: any part of the right kind serves where a way asks for that kind.

use world::matter::Matter;
use world::things::*;

#[test]
fn more_exact_parts_are_of_the_same_kind() {
    let m = Matter::new();
    let mut t = Things::new();
    let wood = m.id("hard wood");
    let mut wheel = |fine: u8, size: u8| {
        let disc = t.add(&m, Shape::Piece { stuff: wood, form: Form::Disc, size, sharp: 0, worked: 0, fine });
        let rod = t.add(&m, Shape::Piece { stuff: wood, form: Form::Rod, size: 3, sharp: 0, worked: 0, fine: 1 });
        t.add(&m, Shape::Joined { a: disc, b: rod, joint: Joint::Pivot })
    };
    let (rough, exact, bigger) = (wheel(1, 5), wheel(4, 5), wheel(1, 6));
    assert_ne!(rough, exact);
    assert_eq!(t.kin(rough), t.kin(exact));
    assert_ne!(t.kin(rough), t.kin(bigger));
    // The same after the lookup tables have been made anew, as after loading.
    let before: Vec<u32> = (0..t.list.len() as u32).map(|d| t.kin(d)).collect();
    t.reindex(&m);
    assert_eq!(before, (0..t.list.len() as u32).map(|d| t.kin(d)).collect::<Vec<_>>());
    // Forgetting what was only imagined leaves no trace.
    let n = t.list.len();
    let odd = Shape::Piece { stuff: wood, form: Form::Disc, size: 2, sharp: 0, worked: 0, fine: 7 };
    t.add(&m, odd);
    t.undo(&m, n);
    let again = t.add(&m, Shape::Piece { stuff: wood, form: Form::Disc, size: 2, sharp: 0, worked: 0, fine: 1 });
    assert_eq!(t.kin(again), again);
}
