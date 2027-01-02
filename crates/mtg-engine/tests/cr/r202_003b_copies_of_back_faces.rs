//! CR 202.3b–c: a permanent that's a copy of the back face of a nonmodal double-faced permanent
//! or of a melded permanent has mana value 0, "even if" it's itself double-faced or melded,
//! whatever makes it a copy: a resolved spell or ability, a static ability ("Enchanted creature
//! is a copy of the chosen creature") or an effect applied as it enters.

use crate::r613_audit_common::cast_resolve;
use crate::r730_merging::mutate_with;
use mtg_engine::card::card;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Supertype;
use mtg_engine::*;

/// The card `name`, on the battlefield with its back face up.
fn transformed(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    assert!(mtg_engine::dfc::transform(&mut t.g, id));
    t.g.recompute();
    id
}

/// Casts Metamorphic Alteration on `host`, choosing `chosen` as it enters.
fn alter(t: &mut TestGame, host: ObjectId, chosen: ObjectId) -> ObjectId {
    t.answer_choose(P0, &[chosen.into()]);
    cast_resolve(t, P0, "Metamorphic Alteration", &[host.into()])
}

/// The permanent's name and mana value.
fn of(t: &TestGame, id: ObjectId) -> (String, u32) {
    let name = t.obj(id).chars.name.to_string();
    (name, t.g.mana_value_of(id))
}

fn is(name: &str, mana_value: u32) -> (String, u32) {
    (name.into(), mana_value)
}

#[test]
fn a_static_ability_makes_a_permanent_a_copy_of_a_back_face() {
    cr!("202.3a", "202.3b", "712.6d", "613.2a", "707.2");
    cr_example!("202.3b", "Insectile Aberration is the back face");
    // Enchanted: Insectile Aberration (front face: {U}), a Huntmaster of the Fells with its
    // front face up, whose own back face is what it copies, and a card with one face.
    for (host, back_up, alone) in [
        ("Delver of Secrets", true, is("Insectile Aberration", 1)),
        (
            "Huntmaster of the Fells",
            false,
            is("Huntmaster of the Fells", 4),
        ),
        ("Grizzly Bears", false, is("Grizzly Bears", 2)),
    ] {
        let mut t = TestGame::new(2);
        let ravager = transformed(&mut t, P1, "Huntmaster of the Fells");
        assert_eq!(of(&t, ravager), is("Ravager of the Fells", 4));
        let host = if back_up {
            transformed(&mut t, P0, host)
        } else {
            t.battlefield(P0, host)
        };
        assert_eq!(of(&t, host), alone);
        let aura = alter(&mut t, host, ravager);
        assert_eq!(of(&t, host), is("Ravager of the Fells", 0));
        t.g.destroy(aura, None);
        t.settle();
        assert_eq!(of(&t, host), alone);
        // A copy of a card with a mana cost has that one's, and one of a land creature none.
        let giant = t.battlefield(P1, "Hill Giant");
        let aura = alter(&mut t, host, giant);
        assert_eq!(of(&t, host), is("Hill Giant", 4));
        t.g.destroy(aura, None);
        let arbor = t.battlefield(P1, "Dryad Arbor");
        alter(&mut t, host, arbor);
        assert_eq!(of(&t, host), is("Dryad Arbor", 0));
    }
}

#[test]
fn a_static_ability_makes_a_permanent_a_copy_of_a_melded_one() {
    cr!("202.3b", "202.3c", "713.5c", "613.2a");
    let mut t = TestGame::new(2);
    let parts = ["Graf Rats", "Midnight Scavengers"].map(|c| t.exile(P0, c));
    let whole = card("Chittering Host");
    let host = merge::meld(&mut t.g, parts[0], parts[1], whole, P0).expect("meld");
    let parts = ["Hanweir Garrison", "Hanweir Battlements"].map(|c| t.exile(P1, c));
    let whole = card("Hanweir, the Writhing Township");
    let hanweir = merge::meld(&mut t.g, parts[0], parts[1], whole, P1).expect("meld");
    let aberration = transformed(&mut t, P0, "Delver of Secrets");
    assert_eq!(of(&t, host), is("Chittering Host", 7));
    // {2}{R} and a land.
    assert_eq!(of(&t, hanweir), is("Hanweir, the Writhing Township", 3));
    // "Even if that copy is represented by two other meld cards."
    for copy in [host, aberration] {
        alter(&mut t, copy, hanweir);
        assert_eq!(of(&t, copy), is("Hanweir, the Writhing Township", 0));
    }
}

/// Birthing Pod looks for 1 plus the mana value the sacrificed creature had as it last existed
/// on the battlefield (608.2h), where it was still a copy.
#[test]
fn a_copy_of_a_back_face_that_has_left_had_mana_value_0() {
    cr!("202.3b", "608.2h", "701.23a");
    for (copies_by, finds) in [
        (None, "Grizzly Bears"),
        (Some("Metamorphic Alteration"), "Llanowar Elves"),
        (Some("Mirrorweave"), "Llanowar Elves"),
    ] {
        let mut t = TestGame::new(2);
        let pod = t.battlefield(P0, "Birthing Pod");
        let ravager = transformed(&mut t, P1, "Huntmaster of the Fells");
        let aberration = transformed(&mut t, P0, "Delver of Secrets");
        match copies_by {
            Some("Mirrorweave") => {
                cast_resolve(&mut t, P0, "Mirrorweave", &[ravager.into()]);
            }
            Some(_) => {
                alter(&mut t, aberration, ravager);
            }
            None => {}
        }
        for name in ["Hill Giant", "Grizzly Bears", "Llanowar Elves"] {
            t.library_top(P0, name);
        }
        t.lands(P0, "Forest", 2);
        t.answer_choose(P0, &[aberration.into()]);
        t.activate(P0, pod, 0, &[]).expect("activate");
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Delver of Secrets"));
        for name in ["Hill Giant", "Grizzly Bears", "Llanowar Elves"] {
            let found = t.named_on_battlefield(name).len();
            assert_eq!(found, usize::from(name == finds), "{copies_by:?}: {name}");
        }
    }
}

/// "Nontoken creatures you control enter as a copy of enchanted creature." (Infinite Reflection)
#[test]
fn a_double_faced_card_that_enters_as_a_copy_of_a_back_face_has_mana_value_0() {
    cr!("202.3b", "614.1c", "707.2");
    let mut t = TestGame::new(2);
    let ravager = transformed(&mut t, P0, "Huntmaster of the Fells");
    cast_resolve(&mut t, P0, "Infinite Reflection", &[ravager.into()]);
    let front = t.enter(P0, "Delver of Secrets");
    assert_eq!(of(&t, front), is("Ravager of the Fells", 0));
    assert_eq!(of(&t, ravager), is("Ravager of the Fells", 4));
}

/// "Each other Vehicle and creature you control enters with an additional +1/+1 counter on it if
/// its mana value is 4 or less. Otherwise, it enters with three ..." (Thunderous Velocipede) asks
/// it of the permanent as it would exist on the battlefield.
#[test]
fn a_copy_of_a_back_face_has_mana_value_0_as_it_enters() {
    cr!("614.12", "202.3b", "707.8a");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderous Velocipede");
    let arsonists = t.enter(P0, "Gatstaf Arsonists");
    assert_eq!(t.counters(arsonists, "+1/+1"), 3);
    let ravagers = transformed(&mut t, P0, "Gatstaf Arsonists");
    assert_eq!(of(&t, ravagers), is("Gatstaf Ravagers", 5));
    cast_resolve(&mut t, P0, "Cackling Counterpart", &[ravagers.into()]);
    let token = new_token(&t, &[]);
    assert_eq!(of(&t, token), is("Gatstaf Ravagers", 5));
    assert_eq!(t.counters(token, "+1/+1"), 3);
    // The card has the same two faces, but is a copy of the back one.
    cast_resolve(&mut t, P0, "Infinite Reflection", &[ravagers.into()]);
    let copy = t.enter(P0, "Gatstaf Arsonists");
    assert_eq!(of(&t, copy), is("Gatstaf Ravagers", 0));
    assert_eq!(t.counters(copy, "+1/+1"), 1);
}

/// What's merged with a copy has its own timestamp (731.2a): on top, it's what the permanent's
/// mana value comes from until a later copy effect.
#[test]
fn a_merged_permanent_that_is_a_copy_of_a_back_face_has_mana_value_0() {
    cr!("202.3b", "731.2a", "613.2a");
    for (copied_first, on_top, mana_value) in [
        (true, false, 0),
        (true, true, 4),
        (false, false, 0),
        (false, true, 0),
    ] {
        let mut t = TestGame::new(2);
        let ravager = transformed(&mut t, P1, "Huntmaster of the Fells");
        // (Gemrazer's mutate ability can't target a Human.)
        let host = transformed(&mut t, P0, "Thraben Gargoyle");
        assert_eq!(of(&t, host), is("Stonewing Antagonizer", 1));
        if copied_first {
            alter(&mut t, host, ravager);
        }
        mutate_with(&mut t, P0, "Gemrazer", host, on_top);
        if !copied_first {
            alter(&mut t, host, ravager);
        }
        let copies = !(copied_first && on_top);
        let name = if copies {
            "Ravager of the Fells"
        } else {
            "Gemrazer"
        };
        assert_eq!(
            of(&t, host),
            is(name, mana_value),
            "{copied_first} {on_top}"
        );
    }
}

/// A merged permanent with a double-faced card on top, back face up: it isn't a double-faced
/// permanent (731.2i), and a token copy of it has one face.
#[test]
fn a_merged_permanent_with_a_back_face_on_top_has_that_cards_front_faces_mana_value() {
    cr!("731.2a", "731.2i", "202.3b", "707.8a");
    interp!("merged-permanent-with-a-back-face-on-top-has-the-front-faces-mana-value");
    let mut t = TestGame::new(2);
    let host = transformed(&mut t, P0, "Thraben Gargoyle");
    mutate_with(&mut t, P0, "Gemrazer", host, false);
    assert_eq!(of(&t, host), is("Stonewing Antagonizer", 1));
    cast_resolve(&mut t, P0, "Cackling Counterpart", &[host.into()]);
    let token = new_token(&t, &[]);
    assert_eq!(of(&t, token), is("Stonewing Antagonizer", 0));
    assert!(!mtg_engine::dfc::transform(&mut t.g, token));
}

/// The only token on the battlefield that isn't in `known`.
fn new_token(t: &TestGame, known: &[ObjectId]) -> ObjectId {
    let is_new = |o: &ObjectId| t.obj(*o).is_token() && !known.contains(o);
    let new: Vec<ObjectId> = t.g.battlefield.iter().copied().filter(is_new).collect();
    assert_eq!(new.len(), 1, "{}", t.dump_log());
    new[0]
}

/// A token created as a copy of a transformed permanent has both of its faces, and so has one
/// that populates it; what becomes a copy of the face it has up is a copy of a back face.
#[test]
fn a_double_faced_token_and_what_copies_it() {
    cr!("202.3b", "707.8a", "701.36a", "712.6d");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    let mut t = TestGame::new(2);
    let aberration = transformed(&mut t, P0, "Delver of Secrets");
    cast_resolve(&mut t, P0, "Cackling Counterpart", &[aberration.into()]);
    let token = new_token(&t, &[]);
    assert_eq!(of(&t, token), is("Insectile Aberration", 1));
    cast_resolve(&mut t, P0, "Rootborn Defenses", &[]);
    let populated = new_token(&t, &[token]);
    assert_eq!(of(&t, populated), is("Insectile Aberration", 1));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[token.into()]);
    let clone = t.enter(P0, "Clone");
    assert_eq!(of(&t, clone), is("Insectile Aberration", 0));
    // The token is a double-faced permanent, and a copy of another one's back face while the
    // Aura is on it; transforming doesn't change what it copies.
    let ravager = transformed(&mut t, P1, "Huntmaster of the Fells");
    let aura = alter(&mut t, token, ravager);
    assert_eq!(of(&t, token), is("Ravager of the Fells", 0));
    // A token copy of it then has Ravager of the Fells on both faces, and no mana cost.
    cast_resolve(&mut t, P0, "Cackling Counterpart", &[token.into()]);
    let copy = new_token(&t, &[token, populated]);
    assert_eq!(of(&t, copy), is("Ravager of the Fells", 0));
    for id in [token, copy] {
        assert!(mtg_engine::dfc::transform(&mut t.g, id));
        t.g.recompute();
        assert_eq!(of(&t, id), is("Ravager of the Fells", 0));
    }
    t.g.destroy(aura, None);
    t.settle();
    assert_eq!(of(&t, token), is("Delver of Secrets", 1));
}

/// A token copy of a melded permanent isn't double-faced, as the permanent isn't (202.3c); one of
/// what a Siege became is.
#[test]
fn token_copies_of_a_melded_permanent_and_of_a_sieges_back_face() {
    cr!("202.3b", "202.3c", "707.8a", "713.5c");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    let mut t = TestGame::new(2);
    let parts = ["Graf Rats", "Midnight Scavengers"].map(|c| t.exile(P0, c));
    let whole = card("Chittering Host");
    let host = merge::meld(&mut t.g, parts[0], parts[1], whole, P0).expect("meld");
    assert_eq!(of(&t, host), is("Chittering Host", 7));
    cast_resolve(&mut t, P0, "Cackling Counterpart", &[host.into()]);
    let token = new_token(&t, &[]);
    assert_eq!(of(&t, token), is("Chittering Host", 0));
    let siege = transformed(&mut t, P0, "Invasion of Zendikar");
    assert_eq!(of(&t, siege), is("Awakened Skyclave", 4));
    cast_resolve(&mut t, P0, "Cackling Counterpart", &[siege.into()]);
    let skyclave = new_token(&t, &[token]);
    assert_eq!(of(&t, skyclave), is("Awakened Skyclave", 4));
}

/// "Copy target creature spell you control, except it isn't legendary if the spell is legendary."
/// (Double Major): an exception to both faces of the copy, not a copy of the back face alone.
#[test]
fn a_copied_disturb_spell_that_isnt_legendary_has_its_front_faces_mana_value() {
    cr!("707.10g", "707.9b", "712.6b", "202.3b");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    let mut t = TestGame::new(2);
    for land in ["Plains", "Island", "Forest"] {
        t.lands(P0, land, 4);
    }
    let dennick = t.graveyard(P0, "Dennick, Pious Apprentice // Dennick, Pious Apparition");
    let disturb = CastMethod::Keyword(KeywordKind::Disturb);
    let spell = t.cast(P0, dennick).method(disturb).go();
    assert_eq!(of(&t, spell), is("Dennick, Pious Apparition", 2));
    let major = t.hand(P0, "Double Major");
    t.cast(P0, major).target(spell).go();
    t.resolve();
    let copy = *t.g.stack.last().expect("the copy");
    assert_ne!(copy, spell);
    let legendary = |t: &TestGame, id| t.obj(id).chars.supertypes.contains(Supertype::Legendary);
    assert_eq!(of(&t, copy), is("Dennick, Pious Apparition", 2));
    assert!(legendary(&t, spell) && !legendary(&t, copy));
    t.resolve_all();
    let token = new_token(&t, &[]);
    assert_eq!(of(&t, token), is("Dennick, Pious Apparition", 2));
    assert_eq!(t.named_on_battlefield("Dennick, Pious Apparition").len(), 2);
    assert!(mtg_engine::dfc::transform(&mut t.g, token));
    t.g.recompute();
    assert_eq!(of(&t, token), is("Dennick, Pious Apprentice", 2));
    assert!(!legendary(&t, token));
}

/// "... the player puts it onto the stack as a copy of the original spell." (Ertai's Meddling):
/// the card, double-faced itself, is a copy of the back face the spell had up, and so is the
/// permanent it becomes.
#[test]
fn a_card_put_onto_the_stack_as_a_copy_of_a_back_face_has_mana_value_0() {
    cr!("202.3b", "707.2", "400.7a", "701.27a");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 2);
    let veteran = t.graveyard(P1, "Lunarch Veteran // Luminous Phantom");
    let disturb = CastMethod::Keyword(KeywordKind::Disturb);
    let spell = t.cast(P1, veteran).method(disturb).go();
    assert_eq!(of(&t, spell), is("Luminous Phantom", 1));
    t.lands(P0, "Island", 2);
    let meddling = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, meddling).x(1).target(spell).go();
    t.resolve();
    assert!(t.in_exile("Lunarch Veteran"));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    t.resolve();
    let spell = *t.g.stack.last().expect("put back");
    assert_eq!(of(&t, spell), is("Luminous Phantom", 0));
    t.resolve_all();
    let phantom = t.g.current(spell);
    assert!(t.on_battlefield(phantom));
    assert_eq!(of(&t, phantom), is("Luminous Phantom", 0));
    // (Turned over, the card is still a copy of Luminous Phantom.)
    assert!(mtg_engine::dfc::transform(&mut t.g, phantom));
    t.g.recompute();
    assert_eq!(of(&t, phantom), is("Luminous Phantom", 0));
}
