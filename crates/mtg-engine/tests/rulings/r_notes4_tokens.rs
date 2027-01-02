//! Notes on cards of Mystery Booster Commander Edition (item rulings-notes-4): tokens. Tokens
//! that are a card named by an effect, copies of tokens, copies of creatures that died, and the
//! Phyrexian Germs of living weapons.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, block_and_finish, supported, tokens};
use crate::r_s02_common::{create_token, destroy, target_candidates};
use crate::r_s05_common::{enter, move_to, tokens_with_subtype};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control};
use crate::r_s13_common::add;
use crate::r_s25_common::{abilities_from, legendary};
use crate::r_s26_common::{dress_up, fresh, modify_until_eot, mv, new_tokens};
use mtg_engine::ability::Modification;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The token has the characteristics of the card `name`, and is no card.
fn is_the_card(t: &mut TestGame, token: ObjectId, name: &str) {
    supported(name);
    t.g.recompute();
    let card = mtg_engine::card::card(name);
    let (a, b) = (t.obj_now(token).chars.clone(), card.front().chars.clone());
    assert!(t.obj_now(token).is_token());
    assert_eq!(a.name, b.name);
    assert_eq!(a.supertypes, b.supertypes, "{name}");
    assert_eq!(a.card_types, b.card_types, "{name}");
    assert_eq!(a.subtypes, b.subtypes, "{name}");
    assert_eq!(
        format!("{:?}", a.mana_cost),
        format!("{:?}", b.mana_cost),
        "{name}"
    );
    assert!(a.mana_cost.is_some(), "{name}");
    assert_eq!((a.power, a.toughness), (b.power, b.toughness), "{name}");
    let texts = |c: &mtg_engine::object::Characteristics| -> Vec<String> {
        c.abilities.iter().map(|a| a.text.to_string()).collect()
    };
    assert_eq!(texts(&a), texts(&b), "{name}");
    assert!(!a.abilities.is_empty());
}

/// P0's planeswalker `name` has `loyalty` loyalty counters.
fn walker(t: &mut TestGame, name: &str, loyalty: u32) -> ObjectId {
    supported(name);
    let id = t.battlefield(P0, name);
    t.g.objects[id.0 as usize]
        .counters
        .insert(counters::LOYALTY.into(), loyalty);
    id
}

// --- Tokens that are a card named by the effect -----------------------------------------------------

#[test]
fn feroz_creates_the_card_ferozs_ban() {
    cr!("111.3", "111.11", "601.2f", "202.3");
    release_note!("Feroz, Ulgrotha's Warden", "085f6e81");
    let mut t = TestGame::new(2);
    let feroz = walker(&mut t, "Feroz, Ulgrotha's Warden", 7);
    activate_containing(&mut t, P0, feroz, "Feroz's Ban").unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(feroz));
    let ban = tokens(&t, P0);
    assert_eq!(ban.len(), 1);
    is_the_card(&mut t, ban[0], "Feroz's Ban");
    assert_eq!(mv(&mut t, ban[0]), 6);
    // Creature spells cost {2} more, whoever casts them; others don't.
    for p in [P0, P1] {
        t.set_step(p, Step::PrecombatMain);
        let bears = t.hand(p, "Grizzly Bears");
        only_mana(&mut t, p, "GCC");
        assert!(t.cast(p, bears).try_go().is_err());
        only_mana(&mut t, p, "GCCC");
        t.cast(p, bears).go();
        only_mana(&mut t, p, "R");
        let shock = t.hand(p, "Shock");
        t.cast(p, shock).target(P1).go();
        t.resolve_all();
    }
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 2);
}

#[test]
fn greensleeves_creates_the_card_giant_badger() {
    cr!("111.3", "111.11", "509.1i", "509.3a");
    release_note!("Greensleeves", "bd4d7681");
    let mut t = TestGame::new(2);
    let green = walker(&mut t, "Greensleeves", 5);
    activate_containing(&mut t, P0, green, "Giant Badger").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(green, "loyalty"), 7);
    let badger = tokens(&t, P0);
    assert_eq!(badger.len(), 1);
    is_the_card(&mut t, badger[0], "Giant Badger");
    assert_eq!(t.pt(badger[0]), (2, 2));
    // It blocks: +2/+2 until end of turn.
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(&mut t, &[(giant, P0.into())]);
    block_and_finish(&mut t, P0, &[(badger[0], giant)]);
    assert!(!t.on_battlefield(giant) && t.on_battlefield(badger[0]));
    assert_eq!(t.pt(badger[0]), (4, 4));
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.pt(badger[0]), (2, 2));
    // Attacking and being blocked isn't blocking.
    t.g.objects[badger[0].0 as usize].summoning_sick = false;
    let wall = t.battlefield(P1, "Wall of Stone");
    attack_with(&mut t, &[(badger[0], P1.into())]);
    block_and_finish(&mut t, P1, &[(wall, badger[0])]);
    assert_eq!(t.pt(badger[0]), (2, 2));
}

#[test]
fn nivea_creates_the_card_akroma_angel_of_wrath() {
    cr!("111.3", "111.11", "704.5j", "702.16b");
    release_note!("Nivea, Beloved Battlemage", "f3180cbd");
    const AKROMA: &str = "Akroma, Angel of Wrath";
    const NIVEA: &str = "Nivea, Beloved Battlemage";
    supported(NIVEA);
    let mut t = TestGame::new(2);
    let mut made = vec![];
    for n in 0..2 {
        let nivea = t.battlefield(P0, NIVEA);
        only_mana(&mut t, P0, "WWWCCCCC");
        activate_containing(&mut t, P0, nivea, "Akroma").unwrap();
        assert!(!t.on_battlefield(nivea));
        t.resolve_all();
        made = t.named_on_battlefield(AKROMA);
        // The token is legendary, as the card is: the second makes one of them go.
        assert_eq!(made.len(), 1, "{n}");
    }
    let akroma = made[0];
    is_the_card(&mut t, akroma, AKROMA);
    assert!(legendary(&t, akroma));
    assert_eq!(t.pt(akroma), (6, 6));
    for kw in [
        KeywordKind::Flying,
        KeywordKind::FirstStrike,
        KeywordKind::Vigilance,
        KeywordKind::Trample,
        KeywordKind::Haste,
    ] {
        assert!(t.obj_now(akroma).has_keyword(kw), "{kw:?}");
    }
    // Protection from black and from red, not from white.
    for (name, can) in [
        ("Terminate", false),
        ("Shock", false),
        ("Swords to Plowshares", true),
    ] {
        t.battlefield(P0, "Hill Giant");
        rich(&mut t, P1);
        let card = t.hand(P1, name);
        let from = t.asked().len();
        t.cast_with(P1, card, &[]).unwrap();
        let offered = target_candidates(&t, P1, from);
        assert_eq!(offered[0].contains(&e(akroma)), can, "{name}");
        t.resolve_all();
    }
}

#[test]
fn thomil_creates_the_card_lord_of_the_pit() {
    cr!("111.3", "111.11", "603.2b");
    release_note!("Thomil, the Destroyer", "7f703caf");
    let mut t = TestGame::new(2);
    let thomil = walker(&mut t, "Thomil, the Destroyer", 6);
    activate_containing(&mut t, P0, thomil, "Lord of the Pit").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(thomil, "loyalty"), 1);
    let lord = tokens(&t, P0)[0];
    is_the_card(&mut t, lord, "Lord of the Pit");
    assert_eq!(t.pt(lord), (7, 7));
    let bears = t.battlefield(P0, "Grizzly Bears");
    // P0's upkeep: another creature, and once there is none, 7 damage. Not in P1's.
    t.advance_to(P1, Step::Draw);
    assert!(t.on_battlefield(bears));
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(!t.on_battlefield(bears) && t.on_battlefield(lord));
    assert_eq!(t.life(P0), 20);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.on_battlefield(lord));
    assert_eq!((t.life(P0), t.life(P1)), (13, 20));
}

#[test]
fn worzel_creates_ten_of_the_card_scryb_sprites() {
    cr!("111.3", "111.11", "614.1a");
    release_note!("Worzel, the Protector", "583e8707");
    for doubled in [false, true] {
        let mut t = TestGame::new(2);
        let worzel = walker(&mut t, "Worzel, the Protector", 8);
        if doubled {
            t.battlefield(P0, "Anointed Procession");
        }
        activate_containing(&mut t, P0, worzel, "Scryb Sprites").unwrap();
        t.resolve_all();
        let sprites = tokens(&t, P0);
        assert_eq!(sprites.len(), if doubled { 20 } else { 10 });
        for s in sprites {
            is_the_card(&mut t, s, "Scryb Sprites");
            assert_eq!((t.pt(s), mv(&mut t, s)), ((1, 1), 1));
            assert!(t.obj_now(s).has_keyword(KeywordKind::Flying));
        }
    }
}

// --- Chief Magistrate of Mercadia ------------------------------------------------------------------

const MAGISTRATE: &str = "Chief Magistrate of Mercadia";

/// P0 has Chief Magistrate of Mercadia and is the monarch, if `monarch`.
fn magistrate(players: usize, monarch: bool) -> (TestGame, ObjectId) {
    supported(MAGISTRATE);
    let mut t = TestGame::new(players);
    let id = t.battlefield(P0, MAGISTRATE);
    t.g.monarch = Some(if monarch { P0 } else { P1 });
    (t, id)
}

/// Goes to P0's upkeep: the ability is on the stack.
fn goblins_come(t: &mut TestGame, magistrate: ObjectId) {
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(t, magistrate), 1);
}

/// The token is the Goblin of the ability.
fn is_goblin(t: &TestGame, id: ObjectId) -> bool {
    let c = &t.obj_now(id).chars;
    c.has_subtype("Goblin")
        && c.name == "Goblin Token"
        && c.colors == ColorSet::single(Color::Red)
        && c.has_keyword(KeywordKind::Haste)
        && (c.power, c.toughness) == (Some(2), Some(1))
}

#[test]
fn chief_magistrate_copies_each_creature_token_as_it_was_created() {
    cr!("707.2", "111.3", "707.9b", "608.2c");
    release_note!("Chief Magistrate of Mercadia", "b15d32d6");
    let (mut t, id) = magistrate(2, true);
    // A 1/1 token, tapped, with counters, bigger and green and blue now.
    let soldier = create_token(&mut t, P0, "Soldier");
    // A token that is a copy except for what the effect that created it said: an Isamaru that
    // isn't legendary, and that gained haste afterwards.
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    let helm = attach_new(&mut t, P0, "Helm of the Host", e(dog));
    let before = t.g.battlefield.clone();
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let hound = new_tokens(&t, P0, &before)[0];
    assert!(t.obj_now(hound).has_keyword(KeywordKind::Haste));
    move_to(&mut t, helm, Zone::Exile);
    // An embalmed token: white, a Zombie, without a mana cost.
    let cat = t.graveyard(P0, "Sacred Cat");
    t.set_step(P0, Step::PostcombatMain);
    only_mana(&mut t, P0, "W");
    activate_containing(&mut t, P0, cat, "Embalm").unwrap();
    t.resolve_all();
    let mummy = t.named_on_battlefield("Sacred Cat")[0];
    // A Treasure isn't a creature, unless something made it one; the copy is a Treasure.
    create_token(&mut t, P0, "Treasure");
    let living = create_token(&mut t, P0, "Treasure");
    attach_new(&mut t, P0, "Ensoul Artifact", e(living));
    assert_eq!(t.pt(living), (5, 5));
    // P1's token that P0 controls is P0's to copy; P0's that P1 controls isn't.
    let taken = create_token(&mut t, P1, "Elephant");
    give_control(&mut t, taken, P0);
    let given = create_token(&mut t, P0, "Squirrel");
    give_control(&mut t, given, P1);

    goblins_come(&mut t, id);
    dress_up(&mut t, soldier);
    assert_eq!(t.pt(soldier), (6, 6));
    let before = t.g.battlefield.clone();
    t.resolve_all();
    let new = new_tokens(&t, P0, &before);
    // The Goblin, and copies of: the Goblin, the Soldier, Isamaru, the Cat, the living
    // Treasure, the Elephant.
    assert_eq!(new.len(), 7);
    assert!(new.iter().all(|n| fresh(&t, *n)));
    assert_eq!(new.iter().filter(|n| is_goblin(&t, **n)).count(), 2);
    let find = |t: &TestGame, name: &str| -> ObjectId {
        let v: Vec<_> = (new.iter())
            .filter(|n| t.obj_now(**n).chars.name.contains(name))
            .collect();
        assert_eq!(v.len(), 1, "{name}");
        *v[0]
    };
    let copy = find(&t, "Soldier");
    assert_eq!(t.pt(copy), (1, 1));
    assert!(t.obj_now(copy).chars.colors.is_colorless());
    let copy = find(&t, "Isamaru");
    assert!(!legendary(&t, copy));
    assert_eq!(t.pt(copy), (2, 2));
    assert!(
        !t.obj_now(copy).has_keyword(KeywordKind::Haste),
        "gained afterwards"
    );
    let copy = find(&t, "Sacred Cat");
    let c = &t.obj_now(copy).chars;
    assert!(c.has_subtype("Zombie") && c.has_subtype("Cat") && c.mana_cost.is_none());
    assert_eq!(c.colors, ColorSet::single(Color::White));
    assert_eq!(c.colors, t.obj_now(mummy).chars.colors);
    let copy = find(&t, "Treasure");
    assert!(!t.obj_now(copy).is(CardType::Creature));
    let copy = find(&t, "Elephant");
    assert_eq!(t.obj_now(copy).owner, P0);
}

#[test]
fn chief_magistrate_copies_what_a_token_is_a_copy_of() {
    cr!("707.2", "707.2b", "707.3", "708.2", "613.2c");
    release_note!("Chief Magistrate of Mercadia", "65a295c1");
    let (mut t, id) = magistrate(2, true);
    let soldier = create_token(&mut t, P0, "Soldier");
    let elephant = create_token(&mut t, P0, "Elephant");
    let knight = create_token(&mut t, P0, "Knight");
    let giant = t.battlefield(P1, "Hill Giant");
    add(&mut t, giant, counters::PLUS1, 1);
    goblins_come(&mut t, id);
    // In response the Soldier becomes a copy of Hill Giant until end of turn, and the Elephant
    // is turned face down.
    t.answer_choose(P0, &[e(giant)]);
    cast_rich(&mut t, P0, "Cytoshape", &[e(soldier)]);
    t.resolve();
    assert_eq!(t.obj_now(soldier).chars.name, "Hill Giant");
    cast_rich(&mut t, P0, "Cyber Conversion", &[e(elephant)]);
    t.resolve();
    assert!(t.obj_now(elephant).face_down);
    let before = t.g.battlefield.clone();
    t.resolve_all();
    let new = new_tokens(&t, P0, &before);
    assert_eq!(new.len(), 5);
    assert_eq!(new.iter().filter(|n| is_goblin(&t, **n)).count(), 2);
    let giants: Vec<_> = (new.iter().copied())
        .filter(|n| t.obj_now(*n).chars.name == "Hill Giant")
        .collect();
    assert_eq!(giants.len(), 1);
    assert_eq!(t.pt(giants[0]), (3, 3));
    // A copy of the face-down token is the 2/2 Cyberman it is, face up.
    let men: Vec<_> = (new.iter().copied())
        .filter(|n| t.obj_now(*n).chars.has_subtype("Cyberman"))
        .collect();
    assert_eq!(men.len(), 1);
    let c = t.obj_now(men[0]);
    assert!(!c.face_down && c.chars.name.is_empty());
    assert!(c.is(CardType::Artifact) && c.is(CardType::Creature));
    assert_eq!(t.pt(men[0]), (2, 2));
    assert_eq!(
        new.iter()
            .filter(|n| t.obj_now(**n).chars.has_subtype("Knight"))
            .count(),
        1,
        "{knight:?}"
    );
    // The Soldier is itself again next turn; the new token stays a Hill Giant.
    t.advance_to(P1, Step::Upkeep);
    assert_ne!(t.obj_now(soldier).chars.name, "Hill Giant");
    assert_eq!(t.obj_now(giants[0]).chars.name, "Hill Giant");
}

#[test]
fn chief_magistrate_without_the_monarch_and_with_token_doublers() {
    cr!("608.2c", "608.2h", "614.1a", "113.7a");
    // (Monarch as the ability triggers and as it resolves, doubled, Magistrate gone, the
    // Goblins afterwards; there is a Soldier before.)
    for (now, later, doubled, gone, goblins, soldiers) in [
        (false, false, false, false, 1, 1),
        (true, false, false, false, 1, 1),
        (false, true, false, false, 2, 2),
        (true, true, false, true, 2, 2),
        // Two Goblins, two copies of each, and two of the Soldier.
        (true, true, true, false, 6, 3),
    ] {
        let case = format!("{now} {later} {doubled} {gone}");
        let (mut t, id) = magistrate(2, now);
        create_token(&mut t, P0, "Soldier");
        goblins_come(&mut t, id);
        t.g.monarch = Some(if later { P0 } else { P1 });
        if doubled {
            t.battlefield(P0, "Anointed Procession");
        }
        if gone {
            move_to(&mut t, id, Zone::Exile);
        }
        t.resolve_all();
        let all = tokens(&t, P0);
        let g = all.iter().filter(|n| is_goblin(&t, **n)).count();
        assert_eq!((g, all.len() - g), (goblins, soldiers), "{case}");
    }
}

// --- Uugguu, the Omniplasm --------------------------------------------------------------------------

const UUGGUU: &str = "Uugguu, the Omniplasm";

/// `ooze` dies; the tokens Uugguu makes.
fn dies(t: &mut TestGame, uugguu: ObjectId, ooze: ObjectId) -> Vec<ObjectId> {
    let before = t.g.battlefield.clone();
    destroy(t, ooze);
    assert_eq!(waiting(t, uugguu), 1);
    t.resolve();
    new_tokens(t, P0, &before)
}

#[test]
fn uugguus_tokens_are_the_ooze_as_printed() {
    cr!("707.2", "707.9b", "603.6a", "608.2h", "614.12");
    release_note!("Uugguu, the Omniplasm", "01bbe7d9");
    release_note!("Uugguu, the Omniplasm", "45b15d13");
    supported(UUGGUU);
    for exiled in [false, true] {
        let mut t = TestGame::new(2);
        let uugguu = t.battlefield(P0, UUGGUU);
        // Ice Flan (5/4) is tapped, has counters and an Aura, is bigger and green and blue.
        let flan = t.battlefield(P0, "Ice Flan");
        attach_new(&mut t, P0, "Flight", e(flan));
        dress_up(&mut t, flan);
        let others = [
            t.battlefield(P1, "Hill Giant"),
            t.battlefield(P1, "Grizzly Bears"),
        ];
        let before = t.g.battlefield.clone();
        destroy(&mut t, flan);
        assert_eq!(waiting(&t, uugguu), 1);
        if exiled {
            move_to(&mut t, flan, Zone::Exile);
        }
        t.answer_targets(P0, &[e(others[0])]);
        t.answer_targets(P0, &[e(others[1])]);
        t.resolve();
        let made = new_tokens(&t, P0, &before);
        assert_eq!(made.len(), 2, "{exiled}");
        for m in &made {
            assert_eq!(t.obj_now(*m).chars.name, "Ice Flan");
            assert!(fresh(&t, *m));
            assert_eq!(t.pt(*m), (2, 2));
            assert_eq!(
                t.obj_now(*m).chars.colors,
                ColorSet::single(Color::Blue),
                "{exiled}"
            );
            assert!(!t.obj_now(*m).has_keyword(KeywordKind::Flying));
            assert_eq!(mv(&mut t, *m), 6);
            // "When this creature enters, ...".
            assert_eq!(abilities_from(&t, *m).len(), 1);
        }
        t.resolve_all();
        for o in others {
            assert!(tapped(&t, o) && t.counters(o, "stun") == 1);
        }
    }
    // "Enters with" and "as enters": Slurrk (legendary, 0/0) with five counters; Umori's type.
    let mut t = TestGame::new(2);
    let uugguu = t.battlefield(P0, UUGGUU);
    let slurrk = t.battlefield(P0, "Slurrk, All-Ingesting");
    add(&mut t, slurrk, counters::PLUS1, 2);
    let before = t.g.battlefield.clone();
    destroy(&mut t, slurrk);
    t.resolve_all();
    let made = new_tokens(&t, P0, &before);
    assert_eq!(made.len(), 2);
    for m in &made {
        assert!(!legendary(&t, *m));
        assert_eq!((plus1(&t, *m), t.pt(*m)), (5, (7, 7)));
    }
    let umori = t.battlefield(P0, "Umori, the Collector");
    let from = t.asked().len();
    let made = dies(&mut t, uugguu, umori);
    let asked = t.asked()[from..]
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::ChooseOption { .. }))
        .count();
    assert_eq!((made.len(), asked), (2, 2));
    // Aeve counts the Oozes that are there as the two tokens enter, not each other.
    let mut t = TestGame::new(2);
    let uugguu = t.battlefield(P0, UUGGUU);
    let aeve = t.battlefield(P0, "Aeve, Progenitor Ooze");
    let made = dies(&mut t, uugguu, aeve);
    assert_eq!(made.len(), 2);
    for m in &made {
        assert_eq!((plus1(&t, *m), t.pt(*m)), (1, (3, 3)));
    }
    // An X in the mana cost is 0 for a token.
    let mut t = TestGame::new(2);
    let uugguu = t.battlefield(P0, UUGGUU);
    let kinetic = t.hand(P0, "Kinetic Ooze");
    only_mana(&mut t, P0, "GCCC");
    t.cast(P0, kinetic).x(3).go();
    t.resolve_all();
    assert_eq!(plus1(&t, kinetic), 3);
    let made = dies(&mut t, uugguu, kinetic);
    assert_eq!(made.len(), 2);
    for m in &made {
        assert_eq!((plus1(&t, *m), t.pt(*m)), (0, (2, 2)));
    }
}

#[test]
fn uugguus_tokens_are_what_the_ooze_was_a_copy_of() {
    cr!("707.2", "707.3", "707.9b", "603.10a");
    release_note!("Uugguu, the Omniplasm", "5e469c6b");
    // Clone, and Phyrexian Metamorph, which is an artifact too, and so are the tokens.
    for (name, artifact) in [("Clone", false), ("Phyrexian Metamorph", true)] {
        let mut t = TestGame::new(2);
        let uugguu = t.battlefield(P0, UUGGUU);
        let flan = t.battlefield(P1, "Ice Flan");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(flan)]);
        let clone = enter(&mut t, P0, name);
        t.resolve_all();
        assert_eq!(t.obj_now(clone).chars.name, "Ice Flan");
        let made = dies(&mut t, uugguu, clone);
        assert_eq!(made.len(), 2);
        for m in &made {
            assert_eq!(t.obj_now(*m).chars.name, "Ice Flan");
            assert_eq!(t.pt(*m), (2, 2));
            assert_eq!(t.obj_now(*m).is(CardType::Artifact), artifact);
            assert_eq!(abilities_from(&t, *m).len(), 1, "enters");
        }
        assert!(t.in_graveyard(P0, name));
    }
    // An Ooze that is a copy only this turn, and one that is an Ooze only this turn.
    let mut t = TestGame::new(2);
    let uugguu = t.battlefield(P0, UUGGUU);
    let flan = t.battlefield(P1, "Ice Flan");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[e(flan)]);
    cast_rich(&mut t, P0, "Cytoshape", &[e(bears)]);
    t.resolve_all();
    let made = dies(&mut t, uugguu, bears);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|m| t.obj_now(*m).chars.name == "Ice Flan"));
    t.resolve_all();
    let giant = t.battlefield(P0, "Hill Giant");
    modify_until_eot(
        &mut t,
        giant,
        vec![Modification::AddSubtypes(vec!["Ooze".into()])],
    );
    let made = dies(&mut t, uugguu, giant);
    assert_eq!(made.len(), 2);
    for m in made {
        let c = &t.obj_now(m).chars;
        assert!(c.name == "Hill Giant" && !c.has_subtype("Ooze") && c.has_subtype("Giant"));
        assert_eq!(t.pt(m), (2, 2));
    }
}

#[test]
fn uugguu_sees_the_oozes_that_die_with_it() {
    cr!("603.10a", "603.2c", "614.1a");
    let mut t = TestGame::new(2);
    let uugguu = t.battlefield(P0, UUGGUU);
    t.battlefield(P0, "Hecteyes");
    let theirs = t.battlefield(P1, "Gluttonous Slime");
    give_control(&mut t, theirs, P0);
    t.battlefield(P1, "Acidic Slime");
    create_token(&mut t, P0, "Ooze");
    cast_rich(&mut t, P0, "Day of Judgment", &[]);
    t.resolve();
    assert!(!t.on_battlefield(uugguu));
    // Hecteyes and the stolen Slime: not Uugguu, P1's Ooze or the token.
    assert_eq!(waiting(&t, uugguu), 2);
    t.battlefield(P0, "Anointed Procession");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Hecteyes").len(), 4);
    let slimes = t.named_on_battlefield("Gluttonous Slime");
    assert_eq!(slimes.len(), 4);
    assert!(slimes.iter().all(|s| t.obj_now(*s).owner == P0));
}

// --- Ekthi, Contaminator Priest -----------------------------------------------------------------------

const EKTHI: &str = "Ekthi, Contaminator Priest";

fn germs(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    tokens_with_subtype(t, p, "Germ")
}

#[test]
fn ekthi_helps_phyrexian_creatures_not_cards_about_phyrexia() {
    cr!("205.3m", "613.4c");
    release_note!("Ekthi, Contaminator Priest", "51b28dac");
    release_note!("Ekthi, Contaminator Priest", "e1aa527f");
    supported(EKTHI);
    // Cards printed before the creature type came to be have it now, and so do the tokens they
    // create and what they become; a Phyrexian mana symbol doesn't give it.
    for (name, pt, phyrexian) in [
        ("Phyrexian Negator", (5, 5), true),
        ("Priest of Gix", (2, 1), true),
        ("Blightsteel Colossus", (11, 11), true),
        // Phyrexian mana symbols in the cost or the text, of Phyrexians and of others.
        ("Porcelain Legionnaire", (3, 1), true),
        ("Spellskite", (0, 4), true),
        ("Tamiyo's Immobilizer", (0, 0), false),
        ("Birthing Pod", (0, 0), false),
        ("Ajani, Sleeper Agent", (0, 0), false),
        ("Act of Aggression", (0, 0), false),
        ("Grizzly Bears", (2, 2), false),
    ] {
        supported(name);
        let has = mtg_engine::card::card(name)
            .front()
            .chars
            .has_subtype("Phyrexian");
        assert_eq!(has, phyrexian, "{name}");
        let front = mtg_engine::card::card(name);
        if !front.front().chars.card_types.contains(CardType::Creature) {
            continue;
        }
        let mut t = TestGame::new(2);
        let ekthi = t.battlefield(P0, EKTHI);
        let mine = t.battlefield(P0, name);
        let theirs = t.battlefield(P1, name);
        let plus = i32::from(phyrexian);
        assert_eq!(t.pt(mine), (pt.0 + plus, pt.1 + plus), "{name}");
        assert_eq!(t.pt(theirs), pt, "{name}");
        assert_eq!(t.pt(ekthi), (3, 3), "other Phyrexians");
    }
    // Phyrexian Processor's Minion, and Phyrexian Totem and Inkmoth Nexus as creatures.
    let mut t = TestGame::new(2);
    t.battlefield(P0, EKTHI);
    let totem = t.battlefield(P0, "Phyrexian Totem");
    let nexus = t.battlefield(P0, "Inkmoth Nexus");
    for c in [totem, nexus] {
        assert!(!t.obj_now(c).chars.has_subtype("Phyrexian"));
        rich(&mut t, P0);
        activate_containing(&mut t, P0, c, "becomes a").unwrap();
        t.resolve_all();
        assert!(t.obj_now(c).chars.has_subtype("Phyrexian"));
    }
    assert_eq!((t.pt(totem), t.pt(nexus)), ((6, 6), (2, 2)));
    t.answer(P0, DecisionKind::Number, Answer::Number(3));
    let processor = enter(&mut t, P0, "Phyrexian Processor");
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    only_mana(&mut t, P0, "CCCC");
    activate_containing(&mut t, P0, processor, "{4}").unwrap();
    t.resolve_all();
    let minion = tokens(&t, P0)[0];
    assert!(t.obj_now(minion).chars.has_subtype("Phyrexian"));
    assert_eq!(t.pt(minion), (4, 4));
}

#[test]
fn a_germ_lives_by_its_equipment_or_by_ekthi() {
    cr!("702.92a", "704.5f", "603.6a", "613.4c");
    release_note!("Ekthi, Contaminator Priest", "ce868bc9");
    // Ekthi is exiled while the ability waits, or not; the Equipment raises toughness or not.
    for (equipment, pt) in [("Bonesplitter", (2, 0)), ("Vulshok Morningstar", (2, 2))] {
        for gone in [true, false] {
            let case = format!("{equipment} {gone}");
            let mut t = TestGame::new(2);
            let ekthi = t.battlefield(P0, EKTHI);
            // Sees creatures with power 3 or greater enter: no Germ has that as it enters.
            let leader = t.battlefield(P0, "Garruk's Packleader");
            let warden = t.battlefield(P0, "Soul Warden");
            let blade = enter(&mut t, P0, equipment);
            assert_eq!(waiting(&t, blade), 1, "{case}");
            if gone {
                move_to(&mut t, ekthi, Zone::Exile);
            }
            t.resolve();
            assert_eq!(waiting(&t, warden), 1, "a creature entered");
            assert_eq!(waiting(&t, leader), 0, "{case}");
            let plus = i32::from(!gone);
            if pt.1 + plus == 0 {
                // It was there, equipped, and is gone.
                assert!(germs(&t, P0).is_empty(), "{case}");
                assert!(t.on_battlefield(blade) && attached_to(&t, blade).is_none());
                continue;
            }
            let germ = germs(&t, P0)[0];
            assert_eq!(attached_to(&t, blade), Some(e(germ)), "{case}");
            assert_eq!(t.pt(germ), (pt.0 + plus, pt.1 + plus), "{case}");
            let c = &t.obj_now(germ).chars;
            assert!(c.has_subtype("Phyrexian") && c.colors == ColorSet::single(Color::Black));
            // Without the Equipment it dies, unless Ekthi holds it up.
            move_to(&mut t, blade, Zone::Hand(P0));
            assert_eq!(germs(&t, P0).len(), usize::from(!gone), "{case}");
            if !gone {
                assert_eq!(t.pt(germ), (1, 1));
                move_to(&mut t, ekthi, Zone::Hand(P0));
                assert!(germs(&t, P0).is_empty());
            }
        }
    }
    // Batterskull would make it 4/4, 5/5 with Ekthi: it entered as a 0/0 or 1/1 all the same.
    for with_ekthi in [true, false] {
        let mut t = TestGame::new(2);
        let leader = t.battlefield(P0, "Garruk's Packleader");
        let skull = enter(&mut t, P0, "Batterskull");
        if with_ekthi {
            t.battlefield(P0, EKTHI);
        }
        t.resolve();
        assert_eq!(waiting(&t, leader), 0);
        let n = 4 + i32::from(with_ekthi);
        assert_eq!(t.pt(germs(&t, P0)[0]), (n, n));
        assert!(t.on_battlefield(skull));
    }
}

#[test]
fn two_living_weapons_make_two_germs_and_the_first_loses_the_equipment() {
    cr!("702.92a", "113.2c", "704.5f", "301.5c");
    release_note!("Ekthi, Contaminator Priest", "7811a93c");
    for (gone, left) in [(true, 1), (false, 2)] {
        let mut t = TestGame::new(2);
        let ekthi = t.battlefield(P0, EKTHI);
        // Batterskull has living weapon, and Ekthi gives it another instance.
        let skull = enter(&mut t, P0, "Batterskull");
        assert_eq!(waiting(&t, skull), 2);
        t.resolve();
        let first = germs(&t, P0);
        assert_eq!(first.len(), 1);
        assert_eq!(attached_to(&t, skull), Some(e(first[0])));
        if gone {
            move_to(&mut t, ekthi, Zone::Exile);
        }
        t.resolve();
        let now = germs(&t, P0);
        assert_eq!(now.len(), left, "{gone}");
        let second = *now.iter().find(|g| **g != first[0]).unwrap();
        assert_eq!(attached_to(&t, skull), Some(e(second)));
        if gone {
            assert!(!t.on_battlefield(first[0]));
        } else {
            assert_eq!(t.pt(first[0]), (1, 1));
        }
    }
}

#[test]
fn of_two_germs_one_gets_the_equipment() {
    // (Who chooses which one: tests/cr/r301_005c_who_chooses_what_an_attachment_goes_to.rs.)
    cr!("702.92a", "614.1a", "704.5f", "301.5c");
    release_note!("Ekthi, Contaminator Priest", "5c43229e");
    for (gone, left) in [(true, 1), (false, 2)] {
        let mut t = TestGame::new(2);
        let ekthi = t.battlefield(P0, EKTHI);
        t.battlefield(P0, "Doubling Season");
        let star = enter(&mut t, P0, "Vulshok Morningstar");
        if gone {
            move_to(&mut t, ekthi, Zone::Exile);
        }
        t.resolve();
        let now = germs(&t, P0);
        assert_eq!(now.len(), left, "{gone}");
        let Some(Entity::Object(host)) = attached_to(&t, star) else {
            panic!("attached to nothing");
        };
        assert!(now.contains(&host));
        let plus = i32::from(!gone);
        assert_eq!(t.pt(host), (2 + plus, 2 + plus));
    }
}

#[test]
fn ekthis_living_weapon_and_what_happens_to_the_equipment_first() {
    cr!("702.92a", "301.5c", "701.3b", "113.7a", "603.6a");
    // Equipment that is there already, or that P1 puts there, or that P0 takes, makes no Germ.
    let mut t = TestGame::new(2);
    let old = t.battlefield(P0, "Vulshok Morningstar");
    enter(&mut t, P0, EKTHI);
    assert_eq!(t.stack_len(), 0);
    let theirs = enter(&mut t, P1, "Vulshok Morningstar");
    give_control(&mut t, theirs, P0);
    assert_eq!((t.stack_len(), germs(&t, P0).len()), (0, 0));
    assert!(attached_to(&t, old).is_none());
    // The Equipment is gone as the ability resolves: a Germ all the same, and it stays alive
    // (Ekthi). It comes back in response: another object, with its own ability.
    for back in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, EKTHI);
        let star = enter(&mut t, P0, "Vulshok Morningstar");
        move_to(&mut t, star, Zone::Exile);
        if back {
            move_to(&mut t, star, Zone::Battlefield);
            t.resolve();
            assert_eq!(germs(&t, P0).len(), 1);
            let host = germs(&t, P0)[0];
            assert_eq!(attached_to(&t, star), Some(e(host)));
            t.resolve();
            assert_eq!(attached_to(&t, star), Some(e(host)), "the old ability");
        } else {
            t.resolve();
        }
        assert_eq!(germs(&t, P0).len(), 1 + usize::from(back));
    }
    // P1 controls it by then: it's attached to P0's Germ all the same, and P1's to move.
    let mut t = TestGame::new(2);
    t.battlefield(P0, EKTHI);
    let star = enter(&mut t, P0, "Vulshok Morningstar");
    give_control(&mut t, star, P1);
    t.resolve();
    let germ = germs(&t, P0)[0];
    assert_eq!(attached_to(&t, star), Some(e(germ)));
    assert_eq!(t.pt(germ), (3, 3));
    assert_eq!(t.obj_now(star).controller, P1);
    // An Equipment that is a creature can't be attached; the Germ comes anyway.
    let mut t = TestGame::new(2);
    t.battlefield(P0, EKTHI);
    t.battlefield(P0, "March of the Machines");
    let star = enter(&mut t, P0, "Vulshok Morningstar");
    t.resolve_all();
    assert!(t.obj_now(star).is(CardType::Creature));
    assert!(attached_to(&t, star).is_none());
    assert_eq!(t.pt(germs(&t, P0)[0]), (1, 1));
}
