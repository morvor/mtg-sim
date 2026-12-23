//! "Other target creature" after an earlier target that isn't a creature ("destroy target
//! artifact or land. Distribute three +1/+1 counters among up to three other target
//! creatures"): other than the ability's source, the last creature mentioned (register entry
//! `other-target-than-the-last-of-its-kind`). After an earlier target creature it means other
//! than that one (`oracle_roundtrip.rs`).

use super::vg4f_common::*;

/// Amy Rose: "Whenever Amy Rose attacks, attach up to one target Equipment to her. Then up to
/// one other target attacking creature gets +X/+0 until end of turn, where X is Amy Rose's
/// power."
#[test]
fn amy_rose_gives_another_attacking_creature_her_power() {
    cr!("115.6", "608.2c", "611.2a");
    interp!("other-target-than-the-last-of-its-kind");
    let t = &mut TestGame::new(2);
    let amy = t.battlefield(P0, "Amy Rose");
    let (b, theirs, ring) = board(t);
    let home = t.battlefield(P0, "Hill Giant");
    let sword = t.battlefield(P0, "Short Sword");
    let attack = |t: &mut TestGame, sword: &[Entity], other: &[Entity]| {
        t.answer_targets(P0, sword);
        t.answer_targets(P0, other);
        declare(t, &[(amy, pl(P1)), (b, pl(P1))]);
        at(t, P0, Step::DeclareAttackers);
        t.clear_answers();
    };
    attack(t, &[obj(sword)], &[obj(b)]);
    let k = target_choices(t, P0);
    assert_eq!(bounds(t), vec![(0, 1); 2]);
    among(t, &k[0], &[obj(sword)], &[obj(ring), obj(amy), obj(b)]);
    among(
        t,
        &k[1],
        &[obj(b)],
        &[obj(amy), obj(home), obj(theirs), obj(sword)],
    );
    // Short Sword: "Equipped creature gets +1/+1." It's attached first, so X is 4.
    assert_eq!(t.obj_now(sword).attached_to, Some(obj(amy)));
    assert_eq!((t.pt(amy), t.pt(b)), ((4, 4), (6, 2)));
    at(t, P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 10);
    next_main(t, P0);
    assert_eq!((t.pt(amy), t.pt(b)), ((4, 4), (2, 2)));
    // Neither.
    attack(t, &[], &[]);
    assert_eq!(aimed(t), 4);
    assert_eq!((t.pt(amy), t.pt(b)), ((4, 4), (2, 2)));
}

/// The earlier target isn't excluded: an artifact creature can be both the artifact destroyed
/// and one of the other creatures, for which nothing happens then (CR 400.7, 608.2b).
#[test]
fn an_artifact_creature_can_be_both_targets() {
    cr!("115.3", "400.7");
    interp!("other-target-than-the-last-of-its-kind");
    // Rhino, Terrible Trampler: "... destroy target artifact or land. Distribute three +1/+1
    // counters among up to three other target creatures. They gain trample until end of turn."
    let t = &mut TestGame::new(2);
    let b = t.battlefield(P0, "Grizzly Bears");
    let mem = t.battlefield(P1, "Memnite");
    t.answer_targets(P0, &[obj(mem)]);
    t.answer_targets(P0, &[obj(mem), obj(b)]);
    divide(t, &[1, 2]);
    let r = etb(t, P0, "Rhino, Terrible Trampler");
    offers_n(t, (0, 2), &[obj(mem), obj(b)], &[obj(r)]);
    assert!(!t.on_battlefield(mem));
    assert_eq!(p1s(t, &[b, r]), vec![2, 0]);
    // Kinetic Ooze: "... destroy up to one target artifact or enchantment .... If X is 10 or
    // more, double the number of +1/+1 counters on any number of other target creatures."
    let t = &mut TestGame::new(2);
    let b = t.battlefield(P0, "Grizzly Bears");
    let mem = t.battlefield(P1, "Memnite");
    plus(t, b, 1);
    plus(t, mem, 2);
    t.answer_targets(P0, &[obj(mem)]);
    t.answer_targets(P0, &[obj(mem), obj(b)]);
    let c = cast_x(t, "Kinetic Ooze", 10);
    offers_n(t, (0, 2), &[obj(mem), obj(b)], &[obj(c)]);
    assert!(!t.on_battlefield(mem));
    assert_eq!(p1s(t, &[b, c]), vec![2, 10]);
}
