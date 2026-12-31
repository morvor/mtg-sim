//! Linked abilities an object acquires together are linked to one another there and to no other
//! ability it has or had (CR 607.5): not to a cost paid for the ability it was printed with, a
//! choice made for it, or what it stored or noted.

use mtg_engine::ability::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `what` becomes a copy of `of` until end of turn.
fn become_copy(t: &mut TestGame, what: ObjectId, of: ObjectId) {
    let copy = Effect::BecomeCopy {
        what: Sel::Target(0),
        of: Sel::Target(1),
        duration: Duration::EndOfTurn,
    };
    let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
    ctx.targets = vec![vec![what.into()], vec![of.into()]];
    t.g.exec(&copy, &mut ctx);
    t.g.recompute();
}

fn cast_creature(t: &mut TestGame, name: &str, kicked: bool) -> ObjectId {
    let card = t.hand(P0, name);
    t.lands(P0, "Mountain", 5);
    t.cast(P0, card).kicked(kicked).go();
    t.resolve_all();
    t.g.current(card)
}

/// Both creatures were kicked. "If this creature wasn't kicked" of a copied Skizzik is linked to
/// the kicker it was copied with, for which nothing was paid.
#[test]
fn a_kicked_creature_that_becomes_a_copy_of_another_wasnt_kicked() {
    cr!("607.5", "702.33e", "707.2");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let skizzik = cast_creature(&mut t, "Skizzik", true);
    let kavu = cast_creature(&mut t, "Pouncing Kavu", true);
    become_copy(&mut t, kavu, skizzik);
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.on_battlefield(kavu));
    assert!(t.on_battlefield(skizzik));
}

/// The same for a text box another creature had.
#[test]
fn a_kicked_creature_with_anothers_text_box_wasnt_kicked() {
    cr!("607.5", "612.5", "702.33e");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let skizzik = cast_creature(&mut t, "Skizzik", true);
    let kavu = cast_creature(&mut t, "Pouncing Kavu", true);
    t.answer_targets(P0, &[skizzik.into(), kavu.into()]);
    t.enter(P0, "Exchange of Words");
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.on_battlefield(kavu));
    assert!(t.on_battlefield(skizzik));
}

/// Mana values were noted for the ability the creature was printed with; the copied one has its
/// own notes.
#[test]
fn a_copied_ability_has_noted_nothing_yet() {
    cr!("607.5", "607.2");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bells = [P0, P1].map(|p| t.battlefield(p, "Bell Borca, Spectral Sergeant"));
    let giant = t.battlefield(P1, "Hill Giant");
    let swords = t.hand(P0, "Swords to Plowshares");
    t.lands(P0, "Plains", 1);
    t.cast(P0, swords).target(giant).go();
    t.resolve_all();
    assert_eq!(bells.map(|b| t.pt(b)), [(4, 5), (4, 5)]);
    become_copy(&mut t, bells[0], bells[1]);
    assert_eq!(bells.map(|b| t.pt(b)), [(0, 5), (4, 5)]);
}

/// A copy of Ashling's Prerogative for which nobody chose odd or even: there's no creature with or
/// without mana value of the chosen quality (CR 607.5a).
#[test]
fn a_copied_choice_nobody_made_is_undefined() {
    cr!("607.5", "607.5a");
    let mut t = TestGame::new(2);
    t.answer(P0, DecisionKind::Option, Answer::Text("odd".into()));
    let prerogative = t.enter(P0, "Ashling's Prerogative");
    let anthem = t.battlefield(P0, "Glorious Anthem");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Trained Armodon");
    let haste = |t: &TestGame, o| t.obj_now(o).chars.has_keyword(KeywordKind::Haste);
    let quick = [bears, giant].map(|o| haste(&t, o));
    assert_ne!(quick[0], quick[1]);
    become_copy(&mut t, anthem, prerogative);
    assert_eq!([bears, giant].map(|o| haste(&t, o)), quick);
    t.g.destroy(prerogative, None);
    t.g.recompute();
    assert_eq!([bears, giant].map(|o| haste(&t, o)), [false, false]);
    let late = [t.enter(P0, "Grizzly Bears"), t.enter(P0, "Trained Armodon")];
    assert_eq!(late.map(|o| t.obj_now(o).tapped), [false, false]);
}

/// "Return Sakashima the Impostor to its owner's hand", in the ability its effect gives the copy
/// it enters as, is that Sakashima, also where the ability was copied on (CR 201.5a).
#[test]
fn a_copy_of_a_granted_ability_names_the_object_that_granted_it() {
    cr!("201.5a", "707.9a");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[bears.into()]);
    let sakashima = t.enter(P0, "Sakashima the Impostor");
    let other = t.battlefield(P0, "Hill Giant");
    become_copy(&mut t, other, sakashima);
    // (The legend rule isn't what is asked about.)
    let abilities = |t: &TestGame, o| t.obj_now(o).chars.abilities.len();
    assert_eq!(abilities(&t, other), abilities(&t, sakashima));
    t.battlefield(P0, "Mirror Gallery");
    t.lands(P0, "Island", 4);
    t.activate(P0, other, 0, &[]).unwrap();
    t.advance_to(P1, Step::Upkeep);
    assert!(t.on_battlefield(other));
    assert_eq!(t.zone(sakashima), Zone::Hand(P0));
}

/// Call to Arms is sacrificed "when the chosen color isn't the most common" one, which says
/// nothing of a permanent that becomes a copy of it and for which no color was chosen.
#[test]
fn a_state_trigger_about_a_choice_nobody_made_doesnt_trigger() {
    cr!("607.5a", "603.8");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Savannah Lions");
    // (White.)
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    let call = t.enter(P0, "Call to Arms");
    let anthem = t.battlefield(P0, "Glorious Anthem");
    become_copy(&mut t, anthem, call);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    // It does of the one whose color stops being the most common.
    t.battlefield(P1, "Grizzly Bears");
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

/// "Landwalk of the chosen type", with no type chosen, is no ability the creature has.
#[test]
fn landwalk_of_a_type_nobody_chose_is_no_ability() {
    cr!("607.5a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Muraganda Petroglyphs");
    let bears = t.battlefield(P0, "Hill Giant");
    let holy = t.battlefield(P0, "Holy Strength");
    t.g.attach(holy, bears.into());
    let other = t.battlefield(P0, "Trained Armodon");
    let cloak = t.battlefield(P0, "Traveler's Cloak");
    t.g.attach(cloak, other.into());
    become_copy(&mut t, holy, cloak);
    t.g.recompute();
    assert!(!t.obj_now(bears).chars.has_keyword(KeywordKind::Landwalk));
    assert_eq!(t.pt(bears), (5, 5));
}
