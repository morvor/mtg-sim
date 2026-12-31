//! Rulings item rulings-oct26-4 — permanents and tokens that are copies: Giant Space Amoeba,
//! Shore Leave Planet, Colossal Clone Master, Jurati, Cordial Queen and Reg Barclay.

use crate::r_oct26_1_common::{e, named, plus1};
use crate::r_oct26_2_common::named_lands;
use crate::r_oct26_3_common::{dies, siege, FOE};
use crate::r_oct26_4_common::could_attack;
use crate::r_p020_common::{entered_as_riftwatcher, RIFTWATCHER};
use crate::r_p021_common::{assert_printed, dressed_giant, red};
use crate::r_p023_common::{assert_wolf, dressed_wolf, enter_copying};
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s04_common::{add_mana, spell_targets};
use crate::r_s06_common::{attach_new, give_control, has_kw};
use crate::r_s08_common::is_tapped;
use crate::r_s17_common::{become_copy, token_copy};
use crate::r_s25_common::{abilities_from, cast_new, legendary, name_now, targets_of};
use crate::r_s26_common::{dress_up, fresh, new_tokens};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn blue() -> ColorSet {
    ColorSet::single(Color::Blue)
}

fn white() -> ColorSet {
    ColorSet::single(Color::White)
}

fn is(t: &TestGame, id: ObjectId, ty: CardType) -> bool {
    t.obj_now(id).is(ty)
}

fn has_type(t: &TestGame, id: ObjectId, s: &str) -> bool {
    t.obj_now(id).chars.has_subtype(s)
}

// ---------------------------------------------------------------------------------------
// Giant Space Amoeba: "Whenever this creature attacks, target creature defending player
// controls gets -3/-0 until end of turn, then create a token that's a copy of this creature."
// ---------------------------------------------------------------------------------------

const AMOEBA: &str = "Giant Space Amoeba";

/// P0's Amoeba attacks P1, who controls a Hill Giant, the target of its ability on the stack.
fn amoeba_attacks() -> (TestGame, ObjectId, ObjectId) {
    supported(AMOEBA);
    let mut t = TestGame::new(2);
    let amoeba = t.battlefield(P0, AMOEBA);
    let giant = t.battlefield(P1, "Hill Giant");
    attack_with(&mut t, &[(amoeba, FOE)]);
    let ability = abilities_from(&t, amoeba);
    assert_eq!(ability.len(), 1);
    assert_eq!(targets_of(&t, ability[0]), vec![e(giant)]);
    (t, amoeba, giant)
}

fn assert_amoeba(t: &TestGame, id: ObjectId) {
    assert_printed(t, id, AMOEBA, blue(), Some((3, 3)), true);
    assert!(has_kw(t, id, KeywordKind::Flying) && has_type(t, id, "Germ"));
    assert!(t.obj_now(id).is_token());
}

#[test]
fn the_amoebas_token_is_an_amoeba_that_makes_amoebas() {
    cr!("707.2", "707.2a", "508.1m");
    ruling!(
        "Giant Space Amoeba",
        "The token copy will have Giant Space Amoeba's abilities, including the ability that creates token copies of itself."
    );
    ruling!(
        "Giant Space Amoeba",
        "The token doesn't copy whether Giant Space Amoeba is tapped or untapped, whether it has any counters on it or Auras attached to it, or any non-copy effects that have changed its types, color, and so on."
    );
    let (mut t, amoeba, giant) = amoeba_attacks();
    assert!(is_tapped(&t, amoeba));
    dress_up(&mut t, amoeba);
    attach_new(&mut t, P0, "Unholy Strength", e(amoeba));
    t.resolve_all();
    assert_eq!(t.pt(giant), (0, 3));
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_amoeba(&t, made[0]);
    // It didn't enter attacking, and has been under P0's control since the next turn began.
    assert!(!crate::r_s10_common::attacking(&t, made[0]));
    t.advance_to(P0, Step::Upkeep);
    let before = t.g.battlefield.clone();
    t.advance_to(P0, Step::PrecombatMain);
    attack_with(&mut t, &[(amoeba, FOE), (made[0], FOE)]);
    assert_eq!(abilities_from(&t, made[0]).len(), 1);
    t.resolve_all();
    let new = new_tokens(&t, P0, &before);
    assert_eq!(new.len(), 2);
    for id in new {
        assert_amoeba(&t, id);
    }
    // Two abilities on the same Giant: -6/-0.
    assert_eq!(t.pt(giant), (-3, 3));
}

#[test]
fn an_amoeba_that_left_is_copied_as_it_last_existed() {
    cr!("608.2h", "707.2");
    ruling!(
        "Giant Space Amoeba",
        "If Giant Space Amoeba leaves the battlefield before its last ability resolves, the token will still enter as a copy of Giant Space Amoeba, using its copiable values from when it was last on the battlefield."
    );
    let (mut t, amoeba, _) = amoeba_attacks();
    dress_up(&mut t, amoeba);
    dies(&mut t, amoeba);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_amoeba(&t, made[0]);
    // A Clone that was an Amoeba on the battlefield: the token isn't a Clone.
    let mut t = TestGame::new(2);
    let original = t.battlefield(P1, AMOEBA);
    let clone = enter_copying(&mut t, P0, "Clone", original);
    t.g.objects[clone.0 as usize].summoning_sick = false;
    attack_with(&mut t, &[(clone, FOE)]);
    dies(&mut t, clone);
    assert_eq!(name_now(&t, clone), "Clone");
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_amoeba(&t, made[0]);
    // An Amoeba that had become a copy of a Serra Angel until end of turn when it died.
    let (mut t, amoeba, _) = amoeba_attacks();
    let angel = t.battlefield(P0, "Serra Angel");
    cytoshape(&mut t, amoeba, angel);
    dies(&mut t, amoeba);
    assert_eq!(name_now(&t, amoeba), AMOEBA);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_printed(&t, made[0], "Serra Angel", white(), Some((4, 4)), true);
}

/// P0's Cytoshape: `id` becomes a copy of `of` until end of turn; it resolves alone.
fn cytoshape(t: &mut TestGame, id: ObjectId, of: ObjectId) {
    t.answer_targets(P0, &[e(id)]);
    t.answer_choose(P0, &[e(of)]);
    cast_new(t, P0, "Cytoshape", &[]);
    t.resolve();
    assert_eq!(name_now(t, id), name_now(t, of));
}

#[test]
fn an_amoeba_that_became_something_else_is_copied_as_that() {
    cr!("608.2h", "707.2", "707.2b");
    ruling!(
        "Giant Space Amoeba",
        "In the unusual case where Giant Space Amoeba becomes a copy of something else while its last ability is on the stack but before it resolves, the token will enter as a copy of whatever Giant Space Amoeba is copying."
    );
    let (mut t, amoeba, giant) = amoeba_attacks();
    let angel = t.battlefield(P0, "Serra Angel");
    cytoshape(&mut t, amoeba, angel);
    t.resolve_all();
    assert_eq!(t.pt(giant), (0, 3));
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_printed(&t, made[0], "Serra Angel", white(), Some((4, 4)), true);
    // Only the Amoeba stops being an Angel as the turn ends.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(name_now(&t, amoeba), AMOEBA);
    assert_eq!(name_now(&t, made[0]), "Serra Angel");
}

#[test]
fn no_creature_to_target_means_no_token() {
    cr!("603.3d", "508.5", "115.1d");
    ruling!(
        "Giant Space Amoeba",
        "If the defending player doesn't control any creatures, Giant Space Amoeba's triggered ability won't be put onto the stack. None of its effects will happen, and you won't create a token copy of it."
    );
    supported(AMOEBA);
    // Whom or what of P1's the Amoeba attacks; whether P1 has a creature. (P0 and P2 have.)
    #[derive(Clone, Copy, Debug)]
    enum At {
        Player,
        Planeswalker,
        /// A battle P1 protects, whoever controls it.
        Battle,
    }
    for at in [At::Player, At::Planeswalker, At::Battle] {
        for creature in [false, true] {
            let mut t = TestGame::new(3);
            let amoeba = t.battlefield(P0, AMOEBA);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P2, "Craw Wurm");
            let mut giant = None;
            if creature {
                giant = Some(t.battlefield(P1, "Hill Giant"));
            }
            let what = match at {
                At::Player => FOE,
                At::Planeswalker => {
                    let garruk = t.battlefield(P1, "Garruk Wildspeaker");
                    t.g.objects[garruk.0 as usize]
                        .counters
                        .insert("loyalty".into(), 3);
                    t.g.dirty = true;
                    e(garruk)
                }
                At::Battle => {
                    let battle = siege(&mut t, P0, P1);
                    t.g.objects[battle.0 as usize]
                        .counters
                        .insert("defense".into(), 3);
                    t.g.dirty = true;
                    e(battle)
                }
            };
            attack_with(&mut t, &[(amoeba, what)]);
            let ability = abilities_from(&t, amoeba);
            assert_eq!(ability.len(), usize::from(creature), "{at:?}");
            if let Some(giant) = giant {
                assert_eq!(targets_of(&t, ability[0]), vec![e(giant)]);
            }
            t.resolve_all();
            assert_eq!(tokens(&t, P0).len(), usize::from(creature), "{at:?}");
        }
    }
}

#[test]
fn an_illegal_target_means_no_token() {
    cr!("608.2b", "115.6");
    ruling!(
        "Giant Space Amoeba",
        "Similarly, if the ability does trigger, but the target creature is an illegal target as the ability tries to resolve, the ability won't resolve and none of its effects will happen. You won't create a token copy in that case either."
    );
    // The Giant dies, gains hexproof, or changes sides ("defending player controls").
    let (mut t, _, giant) = amoeba_attacks();
    dies(&mut t, giant);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    let (mut t, _, giant) = amoeba_attacks();
    cast_new(&mut t, P1, "Ranger's Guile", &[e(giant)]);
    t.resolve_all();
    assert_eq!(t.pt(giant), (4, 4));
    assert!(tokens(&t, P0).is_empty());
    let (mut t, _, giant) = amoeba_attacks();
    give_control(&mut t, giant, P0);
    t.resolve_all();
    assert_eq!(t.pt(giant), (3, 3));
    assert!(tokens(&t, P0).is_empty());
}

#[test]
fn the_amoebas_ability_after_its_controller_changes() {
    cr!("508.5", "603.3a");
    // P1 takes the attacking Amoeba in response: it's removed from combat, the Giant is still a
    // creature the defending player controls (the player it was attacking), and P0, who controls
    // the ability, creates the token.
    let (mut t, amoeba, giant) = amoeba_attacks();
    give_control(&mut t, amoeba, P1);
    t.resolve_all();
    assert_eq!(t.pt(giant), (0, 3));
    assert_eq!(named(&t, P0, AMOEBA).len(), 1);
    assert_eq!(tokens(&t, P1).len(), 0);
}

// ---------------------------------------------------------------------------------------
// Shore Leave Planet: "{4}{U}: This land becomes a copy of target creature you control until
// end of turn, except it isn't legendary and it's a Robot artifact in addition to its other
// types."
// ---------------------------------------------------------------------------------------

const PLANET: &str = "Shore Leave Planet";

/// P0's Planet becomes a copy of `of`; the ability resolves, and what it causes.
fn shore_leave(t: &mut TestGame, planet: ObjectId, of: ObjectId) {
    add_mana(t, P0, ManaType::U, 5);
    // The first activated ability is "{T}: Add {U}."
    t.activate(P0, planet, 1, &[e(of)]).unwrap();
    t.resolve_all();
}

/// `id` has the exceptions: not legendary, an artifact and a Robot besides the creature types,
/// and no longer a land.
fn assert_robot(t: &TestGame, id: ObjectId) {
    assert!(!legendary(t, id));
    assert!(is(t, id, CardType::Artifact) && is(t, id, CardType::Creature));
    assert!(!is(t, id, CardType::Land) && !has_type(t, id, "Planet"));
    assert!(has_type(t, id, "Robot"));
}

fn is_planet(t: &TestGame, id: ObjectId) -> bool {
    name_now(t, id) == PLANET && is(t, id, CardType::Land) && !is(t, id, CardType::Creature)
}

#[test]
fn shore_leave_planet_copies_whats_printed_until_end_of_turn() {
    cr!("707.2", "707.9b", "514.2");
    ruling!(
        "Shore Leave Planet",
        "Shore Leave Planet copies exactly what was printed on the original creature and nothing else, with the listed exceptions (unless that creature is copying something else or is a token; see below). It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it or Auras and Equipment attached to it, or any non-copy effects that have changed its power, toughness, types, color, and so on."
    );
    supported(PLANET);
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let giant = dressed_giant(&mut t, P0);
    shore_leave(&mut t, planet, giant);
    assert_printed(&t, planet, "Hill Giant", red(), Some((3, 3)), true);
    assert!(has_type(&t, planet, "Giant"));
    assert_robot(&t, planet);
    // Its own abilities are gone, {T}: Add {U} included.
    assert_eq!(t.obj_now(planet).chars.abilities.len(), 0);
    t.advance_to(P1, Step::Upkeep);
    assert!(is_planet(&t, planet));
    assert!(!has_type(&t, planet, "Robot") && !is(&t, planet, CardType::Artifact));
    // A legendary creature: the copy isn't legendary, so both stay (CR 704.5j).
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    shore_leave(&mut t, planet, isamaru);
    let name = "Isamaru, Hound of Konda";
    assert_printed(&t, planet, name, white(), Some((2, 2)), true);
    assert_robot(&t, planet);
    assert!(t.on_battlefield(isamaru) && legendary(&t, isamaru));
    // Tapped for mana before: it stays tapped, with the counters it had.
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.tap(planet);
    crate::r_s29_common::put_counters(&mut t, planet, counters::PLUS1, 1);
    shore_leave(&mut t, planet, giant);
    assert!(is_tapped(&t, planet));
    assert_eq!(t.pt(planet), (4, 4));
}

#[test]
fn shore_leave_planet_copies_tokens_and_copies() {
    cr!("111.3", "707.2", "707.3", "707.9a", "707.9b");
    ruling!(
        "Shore Leave Planet",
        "If the copied creature is a token, then Shore Leave Planet copies the original characteristics of that token as stated by the effect that created that token, with the listed exceptions."
    );
    ruling!(
        "Shore Leave Planet",
        "If the copied creature is copying something else, then Shore Leave Planet becomes a copy of whatever that creature copied (with the listed exceptions)."
    );
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let wolf = dressed_wolf(&mut t, P0);
    shore_leave(&mut t, planet, wolf);
    assert_wolf(&t, planet, false, true);
    assert_robot(&t, planet);
    assert_eq!(plus1(&t, planet), 0);
    // Grizzly Bears that are a Serra Angel.
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let angel = t.battlefield(P1, "Serra Angel");
    let bears = t.battlefield(P0, "Grizzly Bears");
    become_copy(&mut t, bears, angel);
    dress_up(&mut t, bears);
    shore_leave(&mut t, planet, bears);
    assert_printed(&t, planet, "Serra Angel", white(), Some((4, 4)), true);
    assert_robot(&t, planet);
    assert!(has_type(&t, planet, "Angel") && has_kw(&t, planet, KeywordKind::Vigilance));
    // One Planet copies another that's a creature: with both sets of exceptions, which are the
    // same; it stays one after the first Planet is a land again only as long as its own effect
    // lasts, this turn.
    let mut t = TestGame::new(2);
    let one = t.battlefield(P0, PLANET);
    let two = t.battlefield(P0, PLANET);
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    shore_leave(&mut t, one, isamaru);
    shore_leave(&mut t, two, one);
    for id in [one, two] {
        assert_eq!(name_now(&t, id), "Isamaru, Hound of Konda");
        assert_robot(&t, id);
        assert!(has_type(&t, id, "Dog"));
    }
    t.advance_to(P1, Step::Upkeep);
    assert!(is_planet(&t, one) && is_planet(&t, two));
    // A Clone of the Planet that's a creature, and a token copy, keep the exceptions after the
    // Planet's effect has ended.
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    shore_leave(&mut t, planet, isamaru);
    let clone = enter_copying(&mut t, P0, "Clone", planet);
    let token = token_copy(&mut t, P0, planet)[0];
    t.advance_to(P1, Step::Upkeep);
    assert!(is_planet(&t, planet));
    for id in [clone, token] {
        assert_eq!(name_now(&t, id), "Isamaru, Hound of Konda");
        assert_robot(&t, id);
        assert_eq!(t.pt(id), (2, 2));
    }
}

#[test]
fn shore_leave_planet_doesnt_enter() {
    cr!("603.6a", "614.12", "302.6", "707.4");
    ruling!(
        "Shore Leave Planet",
        "Because Shore Leave Planet isn't entering the battlefield when it becomes a copy of another creature, any \"When [this creature] enters\" or \"[This creature] enters with\" abilities of the copied creature won't apply."
    );
    // Aven Riftwatcher: "Vanishing 3" (enters with three time counters), "When this creature
    // enters or leaves the battlefield, you gain 2 life."
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let bird = t.battlefield(P0, RIFTWATCHER);
    shore_leave(&mut t, planet, bird);
    assert_eq!(name_now(&t, planet), RIFTWATCHER);
    assert_eq!(t.counters(planet, counters::TIME), 0);
    assert_eq!(t.life(P0), 20);
    // It leaves as one, though.
    dies(&mut t, planet);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // Becoming a land again isn't leaving.
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let bird = t.battlefield(P0, RIFTWATCHER);
    shore_leave(&mut t, planet, bird);
    t.advance_to(P1, Step::Upkeep);
    assert!(is_planet(&t, planet));
    assert_eq!(t.life(P0), 20);
    // It can attack only if it has been under P0's control since the turn began.
    for sick in [false, true] {
        let mut t = TestGame::new(2);
        let planet = if sick {
            t.battlefield_sick(P0, PLANET)
        } else {
            t.battlefield(P0, PLANET)
        };
        let giant = t.battlefield(P0, "Hill Giant");
        shore_leave(&mut t, planet, giant);
        assert_eq!(could_attack(&mut t, planet), !sick);
    }
}

#[test]
fn a_planet_that_is_an_amoeba_attacks() {
    cr!("508.1m", "608.2h", "707.9a");
    // The token is a copy of the Planet as it is: an Amoeba that's a Robot artifact, for good.
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let amoeba = t.battlefield(P0, AMOEBA);
    t.battlefield(P1, "Hill Giant");
    shore_leave(&mut t, planet, amoeba);
    attack_with(&mut t, &[(planet, FOE)]);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    t.advance_to(P1, Step::Upkeep);
    assert!(is_planet(&t, planet));
    assert_amoeba(&t, made[0]);
    assert_robot(&t, made[0]);
}

#[test]
fn a_planet_whose_target_is_gone_stays_a_land() {
    cr!("608.2b");
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let giant = t.battlefield(P0, "Hill Giant");
    add_mana(&mut t, P0, ManaType::U, 5);
    t.activate(P0, planet, 1, &[e(giant)]).unwrap();
    give_control(&mut t, giant, P1);
    t.resolve_all();
    assert!(is_planet(&t, planet));
}

// ---------------------------------------------------------------------------------------
// Colossal Clone Master: "You may have this creature enter as a copy of any creature on the
// battlefield, except it isn't legendary and it has "This creature's power and toughness are
// each equal to the number of differently named lands you control.""
// ---------------------------------------------------------------------------------------

const MASTER: &str = "Colossal Clone Master";

#[test]
fn colossal_clone_master_copies_whats_printed() {
    cr!("707.2", "707.9a", "604.3", "613.4a");
    ruling!(
        "Colossal Clone Master",
        "Colossal Clone Master copies exactly what was printed on the original creature and nothing else, with the listed exceptions (unless that creature is copying something else or is a token; see below). It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it or Auras and Equipment attached to it, or any non-copy effects that have changed its power, toughness, types, color, and so on."
    );
    supported(MASTER);
    let mut t = TestGame::new(2);
    let lands = named_lands(&mut t, P0, 5);
    // (P1's lands, and a second land of the same name, don't count.)
    t.lands(P1, "Swamp", 1);
    t.battlefield(P0, "Andoria");
    let giant = dressed_giant(&mut t, P1);
    let copy = enter_copying(&mut t, P0, MASTER, giant);
    assert_printed(&t, copy, "Hill Giant", red(), Some((5, 5)), true);
    // It counts all the time, and P1's lands if P1 controls it.
    dies(&mut t, lands[4]);
    assert_eq!(t.pt(copy), (4, 4));
    give_control(&mut t, copy, P1);
    assert_eq!(t.pt(copy), (1, 1));
    // The ability defines its power everywhere, but only while it's a copy: in the graveyard
    // it's a 0/0 card again.
    give_control(&mut t, copy, P0);
    dies(&mut t, copy);
    assert_eq!(name_now(&t, copy), MASTER);
    assert_eq!(t.pt(copy), (0, 0));
    // A legendary creature: the copy isn't legendary.
    let mut t = TestGame::new(2);
    named_lands(&mut t, P0, 3);
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    let copy = enter_copying(&mut t, P0, MASTER, isamaru);
    assert!(!legendary(&t, copy) && legendary(&t, isamaru));
    assert_eq!((t.pt(copy), t.pt(isamaru)), ((3, 3), (2, 2)));
    // Without lands, the copy is a 0/0 and dies, as does a Master that copies nothing.
    for copies in [true, false] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        named_lands(&mut t, P0, if copies { 0 } else { 5 });
        if copies {
            t.answer_choose(P0, &[e(giant)]);
        } else {
            t.answer(P0, DecisionKind::YesNo, Answer::Bool(false));
            t.answer_choose(P0, &[]);
        }
        let id = t.enter(P0, MASTER);
        t.settle();
        assert!(!t.on_battlefield(id), "{copies}");
        assert!(t.in_graveyard(P0, MASTER));
    }
}

#[test]
fn colossal_clone_master_copies_tokens_and_copies() {
    cr!("111.3", "707.2", "707.3", "707.9a");
    ruling!(
        "Colossal Clone Master",
        "If the copied creature is a token, then Colossal Clone Master copies the original characteristics of that token as stated by the effect that created that token, with the listed exceptions."
    );
    ruling!(
        "Colossal Clone Master",
        "If the copied creature is copying something else, then Colossal Clone Master enters as a copy of whatever that permanent copied (with the listed exceptions)."
    );
    let mut t = TestGame::new(2);
    named_lands(&mut t, P0, 6);
    let wolf = dressed_wolf(&mut t, P1);
    let copy = enter_copying(&mut t, P0, MASTER, wolf);
    assert_wolf(&t, copy, false, false);
    assert_eq!(t.pt(copy), (6, 6));
    assert!(fresh(&t, copy));
    let angel = t.battlefield(P1, "Serra Angel");
    let bears = t.battlefield(P1, "Grizzly Bears");
    become_copy(&mut t, bears, angel);
    dress_up(&mut t, bears);
    let copy = enter_copying(&mut t, P0, MASTER, bears);
    assert_printed(&t, copy, "Serra Angel", white(), Some((6, 6)), true);
    assert!(has_kw(&t, copy, KeywordKind::Flying));
    // The exceptions are part of what is copied: P1's Clone of the Master's Angel counts P1's
    // lands, isn't an Angel with 4/4, and a Planet that copies it does so too.
    named_lands(&mut t, P1, 2);
    let clone = enter_copying(&mut t, P1, "Clone", copy);
    assert_printed(&t, clone, "Serra Angel", white(), Some((2, 2)), true);
    let planet = t.battlefield(P0, PLANET);
    shore_leave(&mut t, planet, copy);
    // (The Planet was a seventh name; now it isn't a land.)
    assert_eq!((t.pt(planet), t.pt(copy)), ((6, 6), (6, 6)));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(copy), (7, 7));
}

#[test]
fn colossal_clone_master_enters_as_the_copy() {
    cr!("614.12", "614.12a", "603.6a", "707.5");
    ruling!(
        "Colossal Clone Master",
        "Any \"When [this creature] enters\" abilities of the copied creature will trigger when Colossal Clone Master enters. Any \"As [this creature] enters\" or \"[This creature] enters with\" abilities of the chosen creature will also work."
    );
    let mut t = TestGame::new(2);
    named_lands(&mut t, P0, 4);
    let bird = t.battlefield(P1, RIFTWATCHER);
    let copy = enter_copying(&mut t, P0, MASTER, bird);
    entered_as_riftwatcher(&t, copy);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.pt(copy), (4, 4));
    // "As this creature enters, choose a color." (Voice of All: protection from it.)
    let mut t = TestGame::new(2);
    named_lands(&mut t, P0, 4);
    let voice = t.battlefield(P1, "Voice of All");
    t.answer_choose(P0, &[e(voice)]);
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    let copy = cast_new(&mut t, P0, MASTER, &[]);
    t.resolve_all();
    let copy = t.g.current(copy);
    assert_eq!(name_now(&t, copy), "Voice of All");
    assert_eq!(t.obj_now(copy).choices.color, Some(Color::Red));
    for (spell, can) in [("Lightning Bolt", false), ("Murder", true)] {
        assert_eq!(spell_targets(&mut t, P1, spell).contains(&e(copy)), can);
    }
}

// ---------------------------------------------------------------------------------------
// Jurati, Cordial Queen: "Whenever one or more artifact creatures you control deal combat
// damage to a player, create a token that's a copy of target artifact token you control."
// ---------------------------------------------------------------------------------------

const JURATI: &str = "Jurati, Cordial Queen";

/// P0's Jurati deals combat damage to P1, and her ability copies the token `of`. Returns the
/// new tokens.
fn jurati_copies(t: &mut TestGame, of: ObjectId) -> Vec<ObjectId> {
    supported(JURATI);
    let jurati = t.battlefield(P0, JURATI);
    attack_with(t, &[(jurati, FOE)]);
    t.answer_targets(P0, &[e(of)]);
    let before = t.g.battlefield.clone();
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    let ability = abilities_from(t, jurati);
    assert_eq!(ability.len(), 1);
    assert_eq!(targets_of(t, ability[0]), vec![e(of)]);
    t.resolve_all();
    new_tokens(t, P0, &before)
}

/// P0's 1/1 colorless Borg artifact creature token, from Stratagem Emulator.
fn borg_token(t: &mut TestGame) -> ObjectId {
    let before = t.g.battlefield.clone();
    let id = t.battlefield(P0, "Stratagem Emulator");
    crate::r_s26_common::modify_until_eot(
        t,
        id,
        vec![mtg_engine::ability::Modification::ModifyPT(
            mtg_engine::ability::Value::c(-1),
            mtg_engine::ability::Value::c(0),
        )],
    );
    dies(t, id);
    t.resolve_all();
    let made = new_tokens(t, P0, &before);
    assert_eq!(made.len(), 1);
    made[0]
}

#[test]
fn jurati_copies_what_the_creating_effect_said() {
    cr!("111.3", "707.2");
    ruling!(
        "Jurati, Cordial Queen",
        "The token copies the original characteristics of the target token as stated by the effect that created it (unless that token is copying something else; see below). It doesn't copy whether that token is tapped or untapped, whether it has any counters on it, or any Auras or Equipment attached to it, or any non-copy effects that have changed its types, color, power and toughness, and so on."
    );
    let mut t = TestGame::new(2);
    let borg = borg_token(&mut t);
    crate::r_p021_common::dress(&mut t, P0, borg);
    assert_eq!(t.pt(borg), (8, 6));
    let made = jurati_copies(&mut t, borg);
    assert_eq!(made.len(), 1);
    let name = name_now(&t, borg);
    assert_printed(&t, made[0], &name, ColorSet::NONE, Some((1, 1)), true);
    assert!(is(&t, made[0], CardType::Artifact) && is(&t, made[0], CardType::Creature));
    assert!(has_type(&t, made[0], "Borg"));
}

#[test]
fn juratis_token_enters_as_what_the_token_is() {
    cr!("603.6a", "614.12", "707.2", "707.5");
    ruling!(
        "Jurati, Cordial Queen",
        "If the target token had any \"When [this artifact] enters\" abilities, the new token also has those abilities, and they'll trigger when it's created. Similarly, any \"As [this artifact] enters\" or \"[This artifact] enters with\" abilities that the token has copied will also work."
    );
    // A token that's a copy of Filigree Familiar ("When this creature enters, you gain 2
    // life."), one of Triskelion ("enters with three +1/+1 counters"), and one of Adaptive
    // Automaton ("As this creature enters, choose a creature type.").
    let mut t = TestGame::new(2);
    let fox = t.battlefield(P1, "Filigree Familiar");
    let token = token_copy(&mut t, P0, fox)[0];
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    let made = jurati_copies(&mut t, token);
    assert_eq!(made.len(), 1);
    assert_eq!(name_now(&t, made[0]), "Filigree Familiar");
    assert_eq!(t.life(P0), 24);
    let mut t = TestGame::new(2);
    let trike = t.battlefield(P1, "Triskelion");
    let token = token_copy(&mut t, P0, trike)[0];
    crate::r_s29_common::put_counters(&mut t, token, counters::PLUS1, 2);
    assert_eq!(plus1(&t, token), 5);
    let made = jurati_copies(&mut t, token);
    assert_eq!(plus1(&t, made[0]), 3);
    assert_eq!(t.pt(made[0]), (4, 4));
    let mut t = TestGame::new(2);
    let robot = t.battlefield(P1, "Adaptive Automaton");
    let token = token_copy(&mut t, P0, robot)[0];
    let from = t.asked().len();
    let made = jurati_copies(&mut t, token);
    assert_eq!(name_now(&t, made[0]), "Adaptive Automaton");
    let kinds = |(p, d): &(PlayerId, mtg_engine::decision::Decision)| {
        *p == P0 && format!("{d:?}").contains("creature type")
    };
    assert_eq!(t.offered_since(from).iter().filter(|x| kinds(x)).count(), 1);
}

#[test]
fn juratis_ability_needs_an_artifact_token() {
    cr!("603.3d", "510.3a");
    // Two artifact creatures connect at once: one ability. A Wolf token isn't an artifact, a
    // Sol Ring isn't a token, and P1's Borg isn't P0's: no target, nothing on the stack.
    supported(JURATI);
    for have in [false, true] {
        let mut t = TestGame::new(2);
        let jurati = t.battlefield(P0, JURATI);
        let memnite = t.battlefield(P0, "Memnite");
        t.battlefield(P0, "Sol Ring");
        let wolf = crate::r_p023_common::wolf_token(&mut t, P0);
        if have {
            borg_token(&mut t);
        }
        attack_with(&mut t, &[(jurati, FOE), (memnite, FOE), (wolf, FOE)]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(abilities_from(&t, jurati).len(), usize::from(have));
    }
}

// ---------------------------------------------------------------------------------------
// Reg Barclay, Fidgety Fantasist: "Seek out — Whenever you draw your second card each turn,
// create a token that's a copy of another target creature you control, except it isn't
// legendary, it's an Illusion artifact in addition to its other types, and it has haste.
// Exile that token at the beginning of the next end step."
// ---------------------------------------------------------------------------------------

const REG: &str = "Reg Barclay, Fidgety Fantasist";

/// P0 draws two cards with Reg Barclay, whose ability copies `of`. Returns the new token.
fn reg_copies(t: &mut TestGame, of: ObjectId) -> ObjectId {
    let before = t.g.battlefield.clone();
    t.answer_targets(P0, &[e(of)]);
    t.g.draw_cards(P0, 2);
    t.g.flush_events();
    t.resolve_all();
    let made = new_tokens(t, P0, &before);
    assert_eq!(made.len(), 1);
    made[0]
}

#[test]
fn reg_barclay_copies_whats_printed() {
    cr!("707.2", "707.9a", "707.9b", "603.7");
    ruling!(
        "Reg Barclay, Fidgety Fantasist",
        "The token created by Reg Barclay's ability copies exactly what was printed on the original creature and nothing else, with the listed exceptions (unless that creature is copying something else or is a token; see below). It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it or Auras and Equipment attached to it, or any non-copy effects that have changed its power, toughness, types, color, and so on."
    );
    supported(REG);
    let mut t = TestGame::new(2);
    t.battlefield(P0, REG);
    let giant = dressed_giant(&mut t, P0);
    let token = reg_copies(&mut t, giant);
    assert_printed(&t, token, "Hill Giant", red(), Some((3, 3)), true);
    assert!(has_type(&t, token, "Giant") && has_type(&t, token, "Illusion"));
    assert!(is(&t, token, CardType::Artifact) && is(&t, token, CardType::Creature));
    assert!(has_kw(&t, token, KeywordKind::Haste) && !has_kw(&t, giant, KeywordKind::Haste));
    // It's an artifact token: Jurati copies it, haste and Illusion included; only the token
    // Reg Barclay's ability created is exiled as the end step begins.
    let copy = jurati_copies(&mut t, token)[0];
    assert!(has_kw(&t, copy, KeywordKind::Haste) && has_type(&t, copy, "Illusion"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(token));
    assert!(t.on_battlefield(copy));
    // A legendary creature.
    let mut t = TestGame::new(2);
    t.battlefield(P0, REG);
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    let token = reg_copies(&mut t, isamaru);
    assert!(!legendary(&t, token) && t.on_battlefield(isamaru));
}
