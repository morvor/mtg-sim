//! What the exceptions of a copy effect ("except it's 1/1") made of a copy is part of its
//! copiable values, so a copy of that copy has it too (CR 707.3, 707.9b; the rulings "copies the
//! original characteristics of that token as stated by the effect that created that token").
//! That goes for what a copy has besides the values in use as well: both faces of a double-faced
//! token (CR 707.8a) and of a copy of a double-faced spell (CR 707.10g), and both sides of a flip
//! card (CR 710.1c); while a mutating spell's copy changes only the component it becomes (CR
//! 731.2a). (Rooms: `room_copies_with_exceptions.rs`; every card:
//! `properties/copies_of_copies.rs`.)

use crate::r_p212_common::back_face;
use crate::r_s01_common::{attack_with, give_mana_for, supported, tokens};
use crate::r_s04_common::run_with;
use crate::r_s06_common::attach_new;
use crate::r_s17_common::transform;
use crate::r_s26_common::new_tokens;
use mtg_engine::ability::{Effect, Sel};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const BAT: &str = "Screeching Bat // Stalking Vampire";
const SERAH: &str = "Serah Farron // Crystallized Serah";
const MAP: &str = "Treasure Map // Treasure Cove";
const RAT: &str = "Nezumi Graverobber // Nighteyes the Desecrator";
const COUNTERPART: &str = "Cackling Counterpart";

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The one token `P0` has gained since they had `before`.
fn new_token(t: &TestGame, before: &[ObjectId]) -> ObjectId {
    let v = new_tokens(t, P0, before);
    assert_eq!(v.len(), 1);
    v[0]
}

/// `P0` casts `spell` with the target, and everything on the stack resolves.
fn cast_on(t: &mut TestGame, spell: &str, target: ObjectId) {
    supported(spell);
    give_mana_for(t, P0, spell);
    let card = t.hand(P0, spell);
    t.cast(P0, card).target(target).go();
    t.resolve_all();
}

/// `P0`'s Mirrorweave: "Each other creature becomes a copy of target nonlegendary creature until
/// end of turn." ({2}{W/U}{W/U})
fn mirrorweave(t: &mut TestGame, target: ObjectId) {
    t.lands(P0, "Island", 2);
    cast_on(t, "Mirrorweave", target);
}

/// The token Cackling Counterpart makes: "Create a token that's a copy of target creature you
/// control."
fn counterpart(t: &mut TestGame, on: ObjectId) -> ObjectId {
    let before = tokens(t, P0);
    cast_on(t, COUNTERPART, on);
    new_token(t, &before)
}

/// The token Endless Evil makes in `P0`'s upkeep: "a copy of enchanted creature, except the
/// token is 1/1".
fn one_one_copy(t: &mut TestGame, on: ObjectId) -> ObjectId {
    supported("Endless Evil");
    let before = tokens(t, P0);
    let aura = attach_new(t, P0, "Endless Evil", on);
    t.set_step(P0, Step::Untap);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let token = new_token(t, &before);
    // (It makes no more of them.)
    leaves(t, aura);
    token
}

fn leaves(t: &mut TestGame, id: ObjectId) {
    let exile = Effect::Exile {
        what: Sel::Target(0),
        face_down: false,
        link: false,
    };
    run_with(t, P0, exile, &[obj(id)]);
    assert!(!t.on_battlefield(id));
}

/// The object's name, and its power and toughness.
fn seen(t: &TestGame, id: ObjectId) -> (String, (i32, i32)) {
    (t.obj_now(id).chars.name.to_string(), t.pt(id))
}

fn is(name: &str, p: i32, q: i32) -> (String, (i32, i32)) {
    (name.to_string(), (p, q))
}

fn has_types(t: &TestGame, id: ObjectId, subtypes: &[&str]) -> bool {
    let c = &t.obj_now(id).chars;
    subtypes.iter().all(|s| c.has_subtype(s))
}

#[test]
fn a_copy_of_a_one_one_double_faced_token_is_one_one_with_either_face_up() {
    cr!("707.3", "707.8a", "707.9b");
    ruling!(
        "Cackling Counterpart",
        "copies the original characteristics of that token as stated by the effect that created the token"
    );
    supported(BAT);
    let mut t = TestGame::new(2);
    // A 2/2 that transforms into a 5/5, and a 1/1 token copy of it.
    let bat = t.battlefield(P0, BAT);
    let first = one_one_copy(&mut t, bat);
    let second = counterpart(&mut t, first);
    for token in [first, second] {
        assert_eq!(seen(&t, token), is("Screeching Bat", 1, 1));
        transform(&mut t, token);
        assert_eq!(seen(&t, token), is("Stalking Vampire", 1, 1));
    }
    // A copy of the transformed token has its back face up, and a 1/1 front face.
    let third = counterpart(&mut t, second);
    assert_eq!(seen(&t, third), is("Stalking Vampire", 1, 1));
    transform(&mut t, third);
    assert_eq!(seen(&t, third), is("Screeching Bat", 1, 1));
    transform(&mut t, bat);
    assert_eq!(seen(&t, bat), is("Stalking Vampire", 5, 5));
}

#[test]
fn the_exceptions_of_each_copy_effect_add_up_on_both_faces() {
    cr!("707.3", "707.8a", "707.9b");
    ruling!(
        "The Jolly Balloon Man",
        "copies the original characteristics of that token as stated by the effect that created that token, with the stated exceptions"
    );
    for name in [MAP, "Mishra, Eminent One", "The Jolly Balloon Man"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let map = t.battlefield(P0, MAP);
    t.battlefield(P0, "Mishra, Eminent One");
    let balloon_man = t.battlefield(P0, "The Jolly Balloon Man");
    // "Create a token that's a copy of target noncreature artifact you control, except its name
    // is Mishra's Warform and it's a 4/4 Construct artifact creature in addition to its other
    // types."
    t.answer_targets(P0, &[obj(map)]);
    t.set_step(P0, Step::PrecombatMain);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let warform = new_token(&t, &[]);
    assert_eq!(seen(&t, warform), is("Mishra's Warform", 4, 4));
    // "Create a token that's a copy of another target creature you control, except it's a 1/1
    // red Balloon creature in addition to its other colors and types and it has flying and
    // haste."
    t.advance_to(P0, Step::PostcombatMain);
    t.lands(P0, "Wastes", 1);
    t.activate(P0, balloon_man, 0, &[obj(warform)]).unwrap();
    t.resolve_all();
    let balloon = new_token(&t, &[warform]);
    for land in [false, true] {
        assert_eq!(seen(&t, warform), is("Mishra's Warform", 4, 4));
        assert_eq!(seen(&t, balloon), is("Mishra's Warform", 1, 1));
        assert!(has_types(&t, balloon, &["Construct", "Balloon"]));
        let o = t.obj_now(balloon);
        assert!(o.is(CardType::Artifact) && o.is_creature());
        assert_eq!(o.chars.colors, ColorSet::single(Color::Red));
        assert!(o.has_keyword(KeywordKind::Flying) && o.has_keyword(KeywordKind::Haste));
        // The rest is Treasure Map's, or Treasure Cove's.
        for id in [warform, balloon] {
            let o = t.obj_now(id);
            assert_eq!(o.is(CardType::Land), land);
            let scries = o.chars.abilities.iter().any(|a| a.text.contains("Scry"));
            assert_eq!(scries, !land);
            transform(&mut t, id);
        }
    }
}

#[test]
fn a_copy_of_a_double_faced_token_that_died_has_its_exceptions_too() {
    cr!("707.3", "707.8a", "608.2h", "707.9b");
    ruling!(
        "Ratadrabik of Urborg",
        "copies the original characteristics of that token as stated by the effect that created that token, with the exceptions noted above"
    );
    ruling!(
        "Ratadrabik of Urborg",
        "The token copies the creature as it last existed on the battlefield before it died"
    );
    for name in [SERAH, "The Jolly Balloon Man", "Ratadrabik of Urborg"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let serah = t.battlefield(P0, SERAH);
    let balloon_man = t.battlefield(P0, "The Jolly Balloon Man");
    t.battlefield(P0, "Ratadrabik of Urborg");
    t.lands(P0, "Wastes", 1);
    // A 1/1 red Balloon in addition to its other colors and types, with flying and haste: one
    // of two legendary Serah Farrons, so it dies.
    t.answer_choose(P0, &[obj(serah)]);
    t.activate(P0, balloon_man, 0, &[obj(serah)]).unwrap();
    t.resolve();
    // "Whenever another legendary creature you control dies, create a token that's a copy of
    // that creature, except it's not legendary and it's a 2/2 black Zombie in addition to its
    // other colors and types."
    assert_eq!((t.stack_len(), tokens(&t, P0).len()), (1, 0));
    assert!(t.on_battlefield(serah));
    t.resolve_all();
    let zombie = new_token(&t, &[]);
    let mut colors = ColorSet::NONE;
    for c in [Color::Red, Color::Black] {
        colors = colors.union(ColorSet::single(c));
    }
    for name in ["Serah Farron", "Crystallized Serah"] {
        assert_eq!(seen(&t, zombie), is(name, 2, 2));
        assert!(has_types(&t, zombie, &["Balloon", "Zombie"]));
        let c = &t.obj_now(zombie).chars;
        assert!(c.is_creature() && !c.is_legendary());
        assert_eq!(c.colors.union(colors), c.colors);
        assert!(c.has_keyword(KeywordKind::Flying) && c.has_keyword(KeywordKind::Haste));
        transform(&mut t, zombie);
    }
}

#[test]
fn a_copy_of_a_phased_out_double_faced_token_has_its_exceptions_too() {
    cr!("707.3", "707.8a", "702.26b", "608.2h", "702.116a");
    supported("Blade of Selves");
    supported("Slip Out the Back");
    let mut t = TestGame::new(3);
    let bat = t.battlefield(P0, BAT);
    let token = one_one_copy(&mut t, bat);
    attach_new(&mut t, P0, "Blade of Selves", token);
    t.g.objects[token.0 as usize].summoning_sick = false;
    // Myriad: "for each opponent other than defending player, you may create a token that's a
    // copy of this creature that's tapped and attacking that player ...". It has phased out by
    // then: the copy is of what it was.
    attack_with(&mut t, &[(token, Entity::Player(P1))]);
    assert_eq!(t.stack_len(), 1);
    t.answer_yes(P0, true);
    let before = tokens(&t, P0);
    cast_on(&mut t, "Slip Out the Back", token);
    assert!(t.obj_now(token).phased_out);
    let copy = new_token(&t, &before);
    assert_eq!(seen(&t, copy), is("Screeching Bat", 1, 1));
    transform(&mut t, copy);
    assert_eq!(seen(&t, copy), is("Stalking Vampire", 1, 1));
}

#[test]
fn a_copy_of_a_double_faced_permanent_that_entered_as_a_dinosaur_is_one_on_both_faces() {
    cr!("707.2", "613.2a", "707.8a");
    supported("Displaced Dinosaurs");
    supported(MAP);
    let mut t = TestGame::new(2);
    // "As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in
    // addition to its other types."
    let dinosaurs = t.battlefield(P0, "Displaced Dinosaurs");
    let map = t.enter(P0, MAP);
    leaves(&mut t, dinosaurs);
    let token = counterpart(&mut t, map);
    for name in ["Treasure Map", "Treasure Cove"] {
        for id in [map, token] {
            assert_eq!(seen(&t, id), is(name, 7, 7));
            assert!(has_types(&t, id, &["Dinosaur"]));
            assert!(t.obj_now(id).is_creature());
            transform(&mut t, id);
        }
    }
    // Endless Evil's is 1/1, and still a Dinosaur.
    let small = one_one_copy(&mut t, map);
    for name in ["Treasure Map", "Treasure Cove"] {
        assert_eq!(seen(&t, small), is(name, 1, 1));
        assert!(has_types(&t, small, &["Dinosaur"]));
        transform(&mut t, small);
    }
}

#[test]
fn the_token_a_copied_double_faced_spell_becomes_has_the_exceptions_on_both_faces() {
    cr!("707.10g", "707.9b", "707.3", "608.3f");
    supported("Donal, Herald of Wings");
    let mut t = TestGame::new(2);
    // "Whenever you cast a nonlegendary creature spell with flying, you may copy it, except
    // the copy is a 1/1 Spirit in addition to its other types."
    t.battlefield(P0, "Donal, Herald of Wings");
    give_mana_for(&mut t, P0, BAT);
    let bat = t.hand(P0, BAT);
    t.answer_yes(P0, true);
    t.cast(P0, bat).go();
    t.resolve_all();
    let token = new_token(&t, &[]);
    let copy = counterpart(&mut t, token);
    for id in [token, copy] {
        for (name, subtype) in [("Screeching Bat", "Bat"), ("Stalking Vampire", "Vampire")] {
            assert_eq!(seen(&t, id), is(name, 1, 1));
            assert!(has_types(&t, id, &[subtype, "Spirit"]));
            transform(&mut t, id);
        }
    }
}

#[test]
fn double_majors_copy_isnt_legendary_with_either_face_up() {
    cr!("707.10g", "707.9b", "707.3", "704.5j");
    supported("Double Major");
    supported(SERAH);
    let mut t = TestGame::new(2);
    give_mana_for(&mut t, P0, SERAH);
    let serah = t.hand(P0, SERAH);
    let serah = t.cast(P0, serah).go();
    // "Copy target creature spell you control, except it isn't legendary if the spell is
    // legendary."
    cast_on(&mut t, "Double Major", serah);
    let token = new_token(&t, &[]);
    let copy = counterpart(&mut t, token);
    for id in [token, copy] {
        for name in ["Serah Farron", "Crystallized Serah"] {
            let c = &t.obj_now(id).chars;
            assert_eq!(c.name, name);
            assert!(!c.is_legendary(), "{name}");
            transform(&mut t, id);
        }
    }
    // The card itself is legendary.
    assert!(t.on_battlefield(serah));
    assert!(t.obj_now(serah).chars.is_legendary());
}

#[test]
fn a_copy_of_forks_copy_is_red_too() {
    cr!("707.3", "707.9b", "707.10");
    ruling!(
        "Fork",
        "will be red rather than whatever color that mana cost would have made it"
    );
    supported("Fork");
    supported("Twincast");
    let mut t = TestGame::new(2);
    give_mana_for(&mut t, P0, "Ancestral Recall");
    let recall = t.hand(P0, "Ancestral Recall");
    let recall = t.cast(P0, recall).target(P0).go();
    let mut copies = vec![recall];
    for spell in ["Fork", "Twincast", "Twincast"] {
        give_mana_for(&mut t, P0, spell);
        let card = t.hand(P0, spell);
        let of = *copies.last().unwrap();
        t.cast(P0, card).target(obj(of)).go();
        t.resolve();
        copies.push(*t.g.stack.last().unwrap());
    }
    let color = |id: ObjectId| t.obj(id).chars.colors;
    assert_eq!(color(recall), ColorSet::single(Color::Blue));
    for copy in &copies[1..] {
        let o = t.obj(*copy);
        assert_eq!(o.kind, ObjKind::SpellCopy);
        assert_eq!(o.chars.name, "Ancestral Recall");
        assert_eq!(color(*copy), ColorSet::single(Color::Red));
    }
}

/// `P0` flips the Nezumi Graverobber: "{1}{B}: Exile target card from an opponent's graveyard.
/// If no cards are in that graveyard, flip this creature."
fn flip(t: &mut TestGame, rat: ObjectId) {
    let card = t.graveyard(P1, "Island");
    t.lands(P0, "Swamp", 2);
    t.activate(P0, rat, 0, &[obj(card)]).unwrap();
    t.resolve_all();
}

#[test]
fn a_copy_of_a_one_one_copy_of_a_flip_card_is_one_one_flipped_or_not() {
    cr!("707.3", "707.9b", "710.1c");
    ruling!(
        "Endless Evil",
        "If the copied creature is a token, the new token that's created copies the original characteristics of that token, with the exceptions noted above."
    );
    supported(RAT);
    supported("Mirror Gallery");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    // A 2/1 that flips into the legendary 4/2 Nighteyes the Desecrator.
    let rat = t.battlefield(P0, RAT);
    let first = one_one_copy(&mut t, rat);
    let second = counterpart(&mut t, first);
    flip(&mut t, second);
    assert_eq!(seen(&t, second), is("Nighteyes the Desecrator", 1, 1));
    // A copy of the flipped one isn't flipped (its status isn't copied), and flips as well.
    let third = counterpart(&mut t, second);
    assert_eq!(seen(&t, third), is("Nezumi Graverobber", 1, 1));
    for id in [first, third] {
        flip(&mut t, id);
        assert_eq!(seen(&t, id), is("Nighteyes the Desecrator", 1, 1));
    }
    flip(&mut t, rat);
    assert_eq!(seen(&t, rat), is("Nighteyes the Desecrator", 4, 2));
}

#[test]
fn a_creature_that_becomes_a_copy_of_the_one_one_flip_card_flips_into_a_one_one() {
    cr!("707.3", "707.9b", "710.1c");
    ruling!(
        "Mirrorweave",
        "each other creature copies the original characteristics of that token as stated by the effect that put it onto the battlefield"
    );
    supported(RAT);
    let mut t = TestGame::new(2);
    let rat = t.battlefield(P0, RAT);
    let token = one_one_copy(&mut t, rat);
    let bears = t.battlefield(P0, "Grizzly Bears");
    mirrorweave(&mut t, token);
    assert_eq!(seen(&t, bears), is("Nezumi Graverobber", 1, 1));
    flip(&mut t, bears);
    assert_eq!(seen(&t, bears), is("Nighteyes the Desecrator", 1, 1));
}

#[test]
fn a_token_copy_of_a_transformed_permanent_is_transformed_whatever_that_is_a_copy_of() {
    cr!("707.8a", "701.27h");
    ruling!(
        "Mutagen Connoisseur",
        "A \"transformed permanent\" is a double-faced permanent with its back face up"
    );
    supported("Mutagen Connoisseur");
    let mut t = TestGame::new(2);
    // Stalking Vampire, the back face of Screeching Bat, becomes a copy of Grizzly Bears.
    let vampire = back_face(&mut t, P0, BAT);
    let bears = t.battlefield(P0, "Grizzly Bears");
    mirrorweave(&mut t, bears);
    // "This creature gets +1/+0 for each transformed permanent you control." (0/5)
    let connoisseur = t.battlefield(P0, "Mutagen Connoisseur");
    assert_eq!(t.pt(connoisseur), (1, 5));
    let token = counterpart(&mut t, vampire);
    assert_eq!(seen(&t, token), is("Grizzly Bears", 2, 2));
    assert_eq!(t.obj_now(token).face, FaceState::Back);
    assert_eq!(t.pt(connoisseur), (2, 5));
    // A copy of the Bears, single-faced, isn't.
    let token = counterpart(&mut t, bears);
    assert_eq!(seen(&t, token), is("Grizzly Bears", 2, 2));
    assert_eq!(t.pt(connoisseur), (2, 5));
}

/// `P0` casts `spell` for its mutate cost with this mana, targeting the creature. It'll be put
/// on top of or under it as it resolves, and so will a copy of it.
fn cast_mutating(t: &mut TestGame, spell: &str, mana: &[(&str, usize)], on: ObjectId) {
    supported(spell);
    for (land, n) in mana {
        t.lands(P0, land, *n);
    }
    let card = t.hand(P0, spell);
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    t.cast(P0, card).method(mutate).target(on).go();
}

#[test]
fn a_mutating_spells_excepted_copy_changes_only_its_own_part_of_the_creature() {
    cr!("731.2a", "702.140c", "702.140e", "707.9b");
    supported("Donal, Herald of Wings");
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Island");
        t.battlefield(P0, "Donal, Herald of Wings");
        // 4/4, flying and vigilance.
        let angel = t.battlefield(P0, "Serra Angel");
        // Donal's copy of the 3/4 Heron with flying is "a 1/1 Spirit in addition to its other
        // types", and resolves first.
        t.answer_yes(P0, true);
        cast_mutating(&mut t, "Dreamtail Heron", &[("Island", 4)], angel);
        t.resolve();
        let place = Answer::Index(if on_top { 0 } else { 1 });
        t.answer(P0, DecisionKind::Option, place);
        t.resolve();
        if on_top {
            assert_eq!(seen(&t, angel), is("Dreamtail Heron", 1, 1));
            assert!(has_types(&t, angel, &["Elemental", "Bird", "Spirit"]));
        } else {
            assert_eq!(seen(&t, angel), is("Serra Angel", 4, 4));
            assert_eq!(t.obj_now(angel).chars.subtypes.len(), 1);
        }
        // It has all abilities of both.
        let o = t.obj_now(angel);
        assert!(o.has_keyword(KeywordKind::Flying) && o.has_keyword(KeywordKind::Vigilance));
        let draws = |a: &mtg_engine::ability::Ability| a.text.contains("draw a card");
        assert_eq!(o.chars.abilities.iter().filter(|a| draws(a)).count(), 1);
    }
}

#[test]
fn a_token_copy_of_a_merged_permanent_isnt_double_faced() {
    cr!("731.2i", "731.2j", "707.8a", "701.27d");
    supported("Gemrazer");
    supported("Mutagen Connoisseur");
    let mut t = TestGame::new(2);
    // Gemrazer (reach, trample) goes under the Bat.
    let bat = t.battlefield(P0, BAT);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    cast_mutating(&mut t, "Gemrazer", &[("Forest", 2), ("Wastes", 1)], bat);
    t.resolve_all();
    let token = counterpart(&mut t, bat);
    for id in [bat, token] {
        assert_eq!(seen(&t, id), is("Screeching Bat", 2, 2));
        assert!(t.obj_now(id).has_keyword(KeywordKind::Trample));
    }
    // The merged permanent isn't double-faced, but its double-faced component turns over. The
    // token has no other face: it doesn't transform (Mutagen Connoisseur, a 0/5, gets +1/+0 for
    // each transformed permanent) ...
    let connoisseur = t.battlefield(P0, "Mutagen Connoisseur");
    transform(&mut t, bat);
    transform(&mut t, token);
    assert_eq!(seen(&t, bat), is("Stalking Vampire", 5, 5));
    assert_eq!(seen(&t, token), is("Screeching Bat", 2, 2));
    assert_eq!(t.pt(connoisseur), (0, 5));
    // ... and it can be turned face down, which the other can't.
    for id in [bat, token] {
        cast_on(&mut t, "Cyber Conversion", id);
    }
    assert_eq!(seen(&t, bat), is("Stalking Vampire", 5, 5));
    assert_eq!(seen(&t, token), is("", 2, 2));
    assert!(has_types(&t, token, &["Cyberman"]));
}
