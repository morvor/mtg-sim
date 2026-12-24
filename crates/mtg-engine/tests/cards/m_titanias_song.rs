//! Titania's Song (formerly hand-written; compiled by `src/oracle/patterns/lingering_statics.rs`,
//! rules in `src/kw/lingering_statics.rs`): noncreature artifacts lose
//! all abilities and are artifact creatures with P/T equal to their mana value; when it
//! leaves the battlefield the effect continues until end of turn.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn is_creature(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).is_creature()
}

#[test]
fn noncreature_artifacts_become_creatures_without_abilities() {
    cr!("613.1d", "613.1f", "613.6");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Titania's Song");
    let stone = t.battlefield(P1, "Mind Stone");
    t.g.recompute();
    assert!(is_creature(&t, stone));
    assert_eq!(t.obj_now(stone).chars.power, Some(2));
    assert_eq!(t.obj_now(stone).chars.toughness, Some(2));
    assert!(t.obj_now(stone).chars.abilities.is_empty());
}

#[test]
fn the_effect_continues_until_end_of_turn_after_it_leaves() {
    cr!("514.2", "611.3a", "611.3c");
    interp!("static-effect-continuing-after-its-source-leaves-keeps-its-objects");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let song = t.battlefield(P0, "Titania's Song");
    let stone = t.battlefield(P1, "Mind Stone");
    t.g.recompute();
    t.g.destroy(song, None);
    t.settle();
    t.g.recompute();
    assert!(!t.on_battlefield(song));
    assert!(is_creature(&t, stone));
    assert_eq!(t.obj_now(stone).chars.power, Some(2));
    assert!(t.obj_now(stone).chars.abilities.is_empty());
    // It's still the static ability's effect: an artifact that arrives later is affected too,
    // as it enters.
    let later = t.enter(P1, "Mind Stone");
    t.g.recompute();
    assert!(is_creature(&t, later));
    assert_eq!(t.obj_now(later).chars.toughness, Some(2));
    assert!(t.obj_now(later).chars.abilities.is_empty());
    t.advance_to(P1, Step::Upkeep);
    assert!(!is_creature(&t, stone));
    assert!(!is_creature(&t, later));
    assert!(!t.obj_now(stone).chars.abilities.is_empty());
}

#[test]
fn the_continuing_effect_keeps_its_timestamp() {
    cr!("613.7a", "613.1f");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let song = t.battlefield(P0, "Titania's Song");
    let stone = t.battlefield(P0, "Mind Stone");
    t.g.recompute();
    // A later effect gives the artifact creature flying: it has it despite the Song.
    t.lands(P0, "Island", 1);
    let jump = t.hand(P0, "Jump");
    t.cast(P0, jump).target(stone).go();
    t.resolve();
    t.g.recompute();
    assert!(t.obj_now(stone).has_keyword(keywords::KeywordKind::Flying));
    // The Song leaves: its effect goes on with its own (earlier) timestamp, so the flying
    // from the later effect stays.
    t.g.destroy(song, None);
    t.settle();
    t.g.recompute();
    assert!(is_creature(&t, stone));
    assert!(t.obj_now(stone).has_keyword(keywords::KeywordKind::Flying));
}

#[test]
fn an_artifact_it_affected_stays_affected_after_it_leaves_though_a_later_effect_animates_it() {
    // Titania's Song, then March of the Machines ("Each noncreature artifact is an artifact
    // creature with power and toughness each equal to its mana value."). The two effects
    // form a dependency loop in layer 4 (each changes what the other applies to), so they
    // apply in timestamp order (CR 613.8b): the Song's applies to Mind Stone, March's then
    // doesn't (the Stone is a creature by then).
    cr!("613.8a", "613.8b");
    interp!("static-effect-continuing-after-its-source-leaves-keeps-its-objects");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let song = t.battlefield(P0, "Titania's Song");
    let stone = t.battlefield(P1, "Mind Stone");
    let march = t.battlefield(P0, "March of the Machines");
    t.g.recompute();
    assert!(is_creature(&t, stone));
    assert!(t.obj_now(stone).chars.abilities.is_empty());
    // The Song leaves: its effect continues until end of turn for the artifacts it was
    // affecting, the Stone among them, though March of the Machines alone would now make
    // it a creature with its abilities.
    t.g.destroy(song, None);
    t.settle();
    t.g.recompute();
    assert!(is_creature(&t, stone));
    assert_eq!(t.obj_now(stone).chars.power, Some(2));
    assert_eq!(t.obj_now(stone).chars.toughness, Some(2));
    assert!(t.obj_now(stone).chars.abilities.is_empty());
    // The Song's continuing effect does all of that by itself: it's the same with March of
    // the Machines gone too.
    let mut without_march = t.g.clone();
    without_march.destroy(march, None);
    without_march.settle();
    without_march.recompute();
    let o = without_march.obj(stone);
    assert!(o.is_creature() && o.chars.abilities.is_empty());
    assert_eq!((o.power(), o.toughness()), (2, 2));
    // In the next turn only March of the Machines applies: a 2/2 with its two abilities.
    t.advance_to(P1, Step::Upkeep);
    assert!(is_creature(&t, stone));
    assert_eq!(t.pt(stone), (2, 2));
    let abilities = &t.obj_now(stone).chars.abilities;
    assert_eq!(abilities.len(), 2);
    for printed in ["Add {C}", "Draw a card"] {
        assert!(
            abilities.iter().any(|a| a.text.contains(printed)),
            "{printed}"
        );
    }
}
