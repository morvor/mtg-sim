//! CR 707.9b, 707.10c: a copy effect's exceptions ("except that the copy is red", Fork) are
//! part of the copy's copiable values as it's created, so the copy's new targets are chosen
//! with them: Fork's red copy can't be given a new target with protection from red
//! (702.16b). (The engine made the copy red only after its new targets were chosen; found by
//! the differential harness against the clean-room stack reference, nversion-stack-2.)

use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn lots(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 3);
    }
}

#[test]
fn forks_red_copy_chooses_new_targets_as_a_red_spell() {
    cr!("707.9b", "707.10c", "702.16b");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let paladin = t.battlefield(P0, "Paladin en-Vec");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.set_step(P1, Step::PrecombatMain);
    lots(&mut t, P1);
    let growth = t.hand(P1, "Giant Growth");
    let growth = t.cast(P1, growth).target(bears).go();
    lots(&mut t, P0);
    let fork = t.hand(P0, "Fork");
    t.cast(P0, fork).target(growth).go();
    // Choose new targets for the copy: Paladin en-Vec (protection from black and from red)
    // isn't offered; the Elves are.
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Object(paladin)]);
    t.resolve();
    let offered = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == P0 => Some(candidates),
            _ => None,
        })
        .expect("new targets offered");
    assert!(offered.contains(&Entity::Object(elves)), "{offered:?}");
    assert!(!offered.contains(&Entity::Object(paladin)), "{offered:?}");
    // The copy (red) kept the Bears as its target.
    t.resolve_all();
    assert_eq!(t.pt(bears), (8, 8));
    assert_eq!(t.pt(paladin), (2, 2));
}

#[test]
fn an_added_copy_of_forks_has_its_exceptions_before_its_new_targets() {
    cr!("707.9b", "707.10c", "614.1a", "702.16b");
    ruling!(
        "Fork",
        "will be red rather than whatever color that mana cost would have made it"
    );
    // Twinning Staff: "If you would copy a spell one or more times, instead copy it that many
    // times plus an additional time. You may choose new targets for the additional copy."
    // The additional copy is Fork's copy too, so it's red as it's created, and its new
    // targets are chosen as a red spell's. (Fork's own copy chose them red since the review
    // of nversion-stack-2's fix; the additional copy chose them green until then.)
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let paladin = t.battlefield(P0, "Paladin en-Vec");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.battlefield(P0, "Twinning Staff");
    t.set_step(P1, Step::PrecombatMain);
    lots(&mut t, P1);
    let growth = t.hand(P1, "Giant Growth");
    let growth = t.cast(P1, growth).target(bears).go();
    lots(&mut t, P0);
    let fork = t.hand(P0, "Fork");
    t.cast(P0, fork).target(growth).go();
    // Fork's copy keeps the Bears; the additional copy asks for Paladin en-Vec, which
    // isn't offered, so it keeps the Bears too.
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Object(paladin)]);
    t.resolve();
    let offered: Vec<Vec<Entity>> = t
        .asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == P0 => Some(candidates),
            _ => None,
        })
        .collect();
    let last = offered
        .last()
        .expect("new targets offered for the additional copy");
    assert!(last.contains(&Entity::Object(elves)), "{last:?}");
    assert!(!last.contains(&Entity::Object(paladin)), "{last:?}");
    // Two red copies and the original, all on the Bears.
    let copies: Vec<_> = t.g.stack.iter().copied().filter(|s| *s != growth).collect();
    assert_eq!(copies.len(), 2);
    for c in &copies {
        assert_eq!(
            t.g.obj(*c).chars.colors,
            ColorSet::single(Color::Red),
            "{c:?}"
        );
    }
    t.resolve_all();
    assert_eq!(t.pt(bears), (11, 11));
    assert_eq!(t.pt(paladin), (2, 2));
}
