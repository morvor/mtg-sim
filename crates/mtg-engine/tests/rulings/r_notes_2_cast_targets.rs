//! "Whenever you cast a spell that targets one or more creatures, those creatures ...": the
//! creatures it targeted as the ability triggered, whatever the spell targets by the time the
//! ability resolves, as Vesuvan Duplimancy's ruling has it for a single target. Found reviewing
//! item rulings-notes-2 (Storm, Windrider with Speedball, New Warrior).

use crate::r_notes_2_common::abilities_of;
use crate::r_oct26_1_common::{e, plus1};
use crate::r_s01_common::supported;
use crate::r_s04_common::is_creature;
use crate::r_s06_common::has_kw;
use crate::r_s17_common::{enter_transformed, name_of};
use crate::r_s25_common::{cast_new, targets_of};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 casts `spell` on `targets`; with what triggered on the stack above it, P1's Redirect gives
/// the spell the targets `instead`.
fn cast_and_redirect(t: &mut TestGame, spell: &str, targets: &[ObjectId], instead: &[ObjectId]) {
    let as_entities = |v: &[ObjectId]| v.iter().map(|x| e(*x)).collect::<Vec<_>>();
    let spell = cast_new(t, P0, spell, &as_entities(targets));
    t.settle();
    assert_eq!(t.stack_len(), 2, "its ability triggered");
    cast_new(t, P1, "Redirect", &[e(spell)]);
    t.answer_yes(P1, true);
    for x in instead {
        t.answer_targets(P1, &[e(*x)]);
    }
    t.resolve();
    assert_eq!(
        targets_of(t, spell),
        as_entities(instead),
        "{}",
        t.dump_log()
    );
    assert_eq!(t.stack_len(), 2);
}

#[test]
fn storm_gives_flying_to_the_creatures_targeted_as_the_spell_was_cast() {
    cr!("603.2", "608.2k", "115.7d");
    let mut t = TestGame::new(2);
    let storm = t.battlefield(P0, "Storm, Windrider");
    let [bears, giant, elves] =
        ["Grizzly Bears", "Hill Giant", "Llanowar Elves"].map(|n| t.battlefield(P0, n));
    // Common Bond: two target creatures get a +1/+1 counter each.
    cast_and_redirect(&mut t, "Common Bond", &[bears, giant], &[bears, elves]);
    assert_eq!(abilities_of(&t, storm).len(), 1);
    t.resolve();
    assert_eq!(t.stack_len(), 1, "before the spell");
    let flying = |t: &TestGame, x| has_kw(t, x, KeywordKind::Flying);
    assert_eq!(
        [bears, giant, elves].map(|x| flying(&t, x)),
        [true, true, false]
    );
    t.resolve_all();
    assert_eq!([bears, giant, elves].map(|x| plus1(&t, x)), [1, 0, 1]);
    assert_eq!(
        [bears, giant, elves].map(|x| flying(&t, x)),
        [true, true, false]
    );
}

#[test]
fn storm_and_speedball_with_the_same_spell() {
    // Speedball's ability is put on the stack above Storm's and sends the spell elsewhere.
    cr!("603.3b", "608.2k", "115.7d");
    let mut t = TestGame::new(2);
    let storm = t.battlefield(P0, "Storm, Windrider");
    let ball = t.battlefield(P0, "Speedball, New Warrior");
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Giant Growth", &[e(ball)]);
    t.settle();
    assert_eq!(t.stack_len(), 3);
    assert_eq!(abilities_of(&t, storm).len(), 1);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(bears)]);
    t.resolve_all();
    assert_eq!(
        (t.pt(bears), t.pt(ball)),
        ((5, 5), (4, 4)),
        "{}",
        t.dump_log()
    );
    assert!(has_kw(&t, ball, KeywordKind::Flying));
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
}

#[test]
fn storm_and_a_target_that_changed_or_left() {
    cr!("608.2k", "400.7");
    for name in ["Opalescence", "Glorious Anthem", "Cloudshift"] {
        supported(name);
    }
    // Opalescence makes the Anthem a creature as the spell is cast; it's gone, and the Anthem no
    // creature, as Storm's ability resolves.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Storm, Windrider");
    let opal = t.battlefield(P0, "Opalescence");
    let anthem = t.battlefield(P0, "Glorious Anthem");
    cast_new(&mut t, P0, "Giant Growth", &[e(anthem)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    cast_new(&mut t, P1, "Disenchant", &[e(opal)]);
    t.resolve();
    assert!(!is_creature(&t, anthem));
    t.resolve();
    assert!(has_kw(&t, anthem, KeywordKind::Flying), "{}", t.dump_log());
    // One that left the battlefield and returned is another object.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Storm, Windrider");
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Giant Growth", &[e(bears)]);
    t.settle();
    cast_new(&mut t, P0, "Cloudshift", &[e(bears)]);
    t.settle();
    // (The Cloudshift made Storm's ability trigger as well.)
    assert_eq!(t.stack_len(), 4);
    t.resolve_all();
    let again = t.g.current(bears);
    assert!(t.on_battlefield(bears) && again != bears);
    assert!(!has_kw(&t, again, KeywordKind::Flying));
    assert_eq!(t.pt(again), (2, 2));
}

#[test]
fn dack_faydens_emblem_takes_the_permanents_targeted_as_the_spell_was_cast() {
    cr!("603.2", "608.2k", "115.7d");
    supported("Dack Fayden");
    let mut t = TestGame::new(2);
    let dack = t.battlefield(P0, "Dack Fayden");
    t.g.objects[dack.0 as usize]
        .counters
        .insert("loyalty".into(), 6);
    t.activate(P0, dack, 2, &[]).unwrap();
    t.resolve_all();
    let [bears, giant, elves] =
        ["Grizzly Bears", "Hill Giant", "Llanowar Elves"].map(|n| t.battlefield(P1, n));
    cast_and_redirect(&mut t, "Common Bond", &[bears, giant], &[bears, elves]);
    t.resolve_all();
    let controller = [bears, giant, elves].map(|x| t.obj_now(x).controller);
    assert_eq!(controller, [P0, P0, P1], "{}", t.dump_log());
    assert_eq!([bears, giant, elves].map(|x| plus1(&t, x)), [1, 0, 1]);
}

#[test]
fn loki_takes_the_creature_targeted_as_the_spell_was_cast() {
    cr!("603.2", "608.2k", "115.7d", "115.9c");
    supported("Loki, God of Lies");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Loki, God of Lies");
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P1, n));
    t.g.tap(bears);
    t.g.tap(giant);
    cast_and_redirect(&mut t, "Giant Growth", &[bears], &[giant]);
    t.resolve_all();
    let controller = [bears, giant].map(|x| t.obj_now(x).controller);
    assert_eq!(controller, [P0, P1], "{}", t.dump_log());
    let tapped = [bears, giant].map(|x| t.obj_now(x).tapped);
    assert_eq!(tapped, [false, true]);
    let haste = [bears, giant].map(|x| has_kw(&t, x, KeywordKind::Haste));
    assert_eq!(haste, [true, false]);
    assert_eq!((t.pt(bears), t.pt(giant)), ((2, 2), (6, 6)));
}

const ARCEE: &str = "Arcee, Sharpshooter // Arcee, Acrobatic Coupe";

#[test]
fn arcee_counts_the_creatures_she_was_told_of_as_the_spell_was_cast() {
    cr!("603.2", "608.2i", "115.7d");
    supported(ARCEE);
    // (whose creatures the spell targets first, and then: 0 or 1; the counters put)
    for (first, then, n) in [
        ([0, 0], [0, 0], 2),
        ([0, 0], [0, 1], 2),
        ([0, 1], [0, 0], 1),
        ([0, 1], [1, 1], 1),
    ] {
        let mut t = TestGame::new(2);
        let arcee = enter_transformed(&mut t, P0, ARCEE);
        assert_eq!(name_of(&t, arcee), "Arcee, Acrobatic Coupe");
        let theirs = [P0, P1].map(|p| {
            let names = ["Grizzly Bears", "Hill Giant", "Llanowar Elves", "Craw Wurm"];
            names.map(|n| t.battlefield(p, n))
        });
        let targets = [theirs[first[0]][0], theirs[first[1]][1]];
        let instead = [theirs[then[0]][2], theirs[then[1]][3]];
        cast_and_redirect(&mut t, "Common Bond", &targets, &instead);
        t.resolve();
        assert_eq!(plus1(&t, arcee), n, "{first:?} {then:?} {}", t.dump_log());
        assert_eq!(name_of(&t, arcee), "Arcee, Sharpshooter");
    }
}

#[test]
fn arcee_counts_a_creature_that_left_as_well() {
    // What the effect looks back to is how many there were; it does nothing to them.
    cr!("608.2i", "608.2b");
    let mut t = TestGame::new(2);
    let arcee = enter_transformed(&mut t, P0, ARCEE);
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
    cast_new(&mut t, P0, "Common Bond", &[e(bears), e(giant)]);
    t.settle();
    cast_new(&mut t, P1, "Shock", &[e(bears)]);
    t.resolve();
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!(plus1(&t, arcee), 2, "{}", t.dump_log());
    assert_eq!(name_of(&t, arcee), "Arcee, Sharpshooter");
    t.resolve_all();
    assert_eq!(plus1(&t, giant), 1);
}
