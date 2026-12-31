//! CR 731.2: what a merged permanent is, made of the cards and tokens that represent it.

use crate::merged_permanents_second_look::{cytoshape, main_phase, melded, merged, RATS};
use crate::r614_audit_common::{cast_resolve, obj, supported};
use crate::r730_merging::{mutate_with, soldier_token};
use crate::r731_3_leaving::pile;
use mtg_engine::ability::Ability;
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{Characteristics, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{Color, ColorSet};
use mtg_engine::*;

const AKKI: &str = "Akki Lavarunner";

fn name(t: &TestGame, o: ObjectId) -> String {
    t.obj(o).chars.name.to_string()
}

/// The abilities of `o` whose text begins with `start`.
fn with_text(t: &TestGame, o: ObjectId, start: &str) -> Vec<Ability> {
    let abilities = t.obj(o).chars.abilities.iter();
    let these = abilities.filter(|a| a.text.starts_with(start));
    these.cloned().collect()
}

/// A card or token that merges with `target` without having mutated: no flip card and no
/// double-faced card has mutate.
fn merge_card(t: &mut TestGame, name: &str, target: ObjectId, on_top: bool) {
    let c = t.g.create_card_object(card(name), P0, Zone::Nowhere);
    merge::merge(&mut t.g, c, target, on_top);
    t.settle();
}

/// The faces up of the cards and tokens that represent `o`, topmost first.
fn faces(t: &TestGame, o: ObjectId) -> Vec<FaceState> {
    let cards = merge::represented_by(&t.g, o);
    cards.iter().map(|c| t.obj(*c).face).collect()
}

// --- The permanent and its topmost component -------------------------------------------------

/// `o` is what its topmost component is: represented by `card` (by none if it's a token), with the
/// name `name`; and what is kept as its own characteristics is what it has without other effects.
fn check(t: &TestGame, o: ObjectId, card: Option<&str>, name: &str) {
    let one = t.obj(o);
    let of = one.card.as_ref().map(|c| c.name.to_string());
    assert_eq!(of.as_deref(), card, "{name}");
    assert_eq!(one.is_token(), card.is_none(), "{name}");
    assert_eq!(one.chars.name, name);
    let face = match name {
        "Chittering Host" => FaceState::Melded,
        _ => FaceState::Front,
    };
    assert_eq!(one.face, face, "{name}");
    let values = |c: &Characteristics| {
        let abilities: Vec<u64> = c.abilities.iter().map(|a| a.uid).collect();
        (c.name.clone(), abilities)
    };
    if !one.face_down {
        assert_eq!(values(&one.base), values(&one.copiable));
    }
}

#[test]
fn a_merged_permanent_is_what_its_topmost_component_is() {
    cr!("731.2a", "731.2d", "731.2e", "731.2h", "731.2i", "702.140e");
    let gargoyle = Some("Thraben Gargoyle // Stonewing Antagonizer");
    let akki = Some("Akki Lavarunner // Tok-Tok, Volcano Born");
    let mut t = main_phase();
    // Gemrazer on top, and under; then Dreamtail Heron above both.
    let one = merged(&mut t, P0, "Grizzly Bears", true);
    check(&t, one, Some("Gemrazer"), "Gemrazer");
    let one = merged(&mut t, P0, "Grizzly Bears", false);
    check(&t, one, Some("Grizzly Bears"), "Grizzly Bears");
    mutate_with(&mut t, P0, "Dreamtail Heron", one, true);
    check(&t, one, Some("Dreamtail Heron"), "Dreamtail Heron");
    let has = [KeywordKind::Flying, KeywordKind::Reach].map(|k| t.obj(one).has_keyword(k));
    assert_eq!(has, [true, true]);
    // A token.
    let one = soldier_token(&mut t, P0);
    mutate_with(&mut t, P0, "Gemrazer", one, false);
    check(&t, one, None, "Soldier");
    mutate_with(&mut t, P0, "Dreamtail Heron", one, true);
    check(&t, one, Some("Dreamtail Heron"), "Dreamtail Heron");
    // A melded permanent.
    let one = melded(&mut t, P0, RATS, "Chittering Host");
    mutate_with(&mut t, P0, "Gemrazer", one, false);
    check(&t, one, Some("Chittering Host"), "Chittering Host");
    mutate_with(&mut t, P0, "Dreamtail Heron", one, true);
    check(&t, one, Some("Dreamtail Heron"), "Dreamtail Heron");
    // A double-faced card, merged with its back face up, transforms.
    let one = t.battlefield(P0, "Thraben Gargoyle");
    assert!(dfc::transform(&mut t.g, one));
    mutate_with(&mut t, P0, "Gemrazer", one, false);
    check(&t, one, gargoyle, "Stonewing Antagonizer");
    assert!(dfc::transform(&mut t.g, one));
    t.g.recompute();
    check(&t, one, gargoyle, "Thraben Gargoyle");
    // A flip card flips.
    let one = merged(&mut t, P0, "Akki Lavarunner", false);
    check(&t, one, akki, "Akki Lavarunner");
    assert!(flip::flip(&mut t.g, one));
    t.g.recompute();
    check(&t, one, akki, "Tok-Tok, Volcano Born");
    // A face-down permanent, turned face up.
    let one = t.battlefield(P0, "Hill Giant");
    assert!(facedown::turn_face_down(&mut t.g, one));
    mutate_with(&mut t, P0, "Gemrazer", one, false);
    assert!(t.obj(one).face_down);
    check(&t, one, Some("Hill Giant"), "");
    assert!(facedown::turn_face_up(&mut t.g, one, false));
    check(&t, one, Some("Hill Giant"), "Hill Giant");
}

#[test]
fn a_merged_permanent_has_a_prepare_spell_only_if_its_topmost_component_has() {
    cr!("723.2b", "723.3a", "723.3c", "731.2a");
    ruling!(
        "Skycoach Waypoint",
        "Skycoach Waypoint's last ability won't have any effect on a creature that has no prepare spell or is already prepared."
    );
    supported("Skycoach Waypoint");
    supported("Encouraging Aviator");
    // Encouraging Aviator, a Bird with a prepare spell, Jump: alternative characteristics are no
    // abilities, so with Gemrazer on top the creature hasn't got them.
    let ready = |t: &mut TestGame, one: ObjectId| {
        t.lands(P0, "Wastes", 3);
        let waypoint = t.battlefield(P0, "Skycoach Waypoint");
        t.g.turn.priority = Some(P0);
        t.activate(P0, waypoint, 1, &[obj(one)]).expect("activate");
        t.resolve_all();
    };
    let copies = |t: &TestGame| {
        let exiled = t.g.exile.iter().map(|o| t.obj(*o).chars.name.to_string());
        exiled.collect::<Vec<_>>()
    };
    let mut t = main_phase();
    let one = merged(&mut t, P0, "Encouraging Aviator", false);
    assert_eq!(name(&t, one), "Encouraging Aviator");
    ready(&mut t, one);
    assert!(t.obj(one).prepared.is_some());
    assert_eq!(copies(&t), ["Jump"]);
    // Prepared, it stays so whatever merges with it.
    mutate_with(&mut t, P0, "Dreamtail Heron", one, true);
    assert!(t.obj(one).prepared.is_some());
    assert_eq!(copies(&t), ["Jump"]);
    let mut t = main_phase();
    let one = merged(&mut t, P0, "Encouraging Aviator", true);
    ready(&mut t, one);
    assert!(t.obj(one).prepared.is_none());
    assert!(copies(&t).is_empty());
}

#[test]
fn an_exhaust_ability_of_a_component_was_activated_though_the_permanent_has_lost_it() {
    cr!("702.140e", "702.177a", "702.177b");
    // Elvish Refueler: "During your turn, as long as you haven't activated an exhaust ability this
    // turn, you may activate exhaust abilities as though they haven't been activated. Exhaust —
    // {1}{G}: Put a +1/+1 counter on this creature." Another one is under a Gemrazer.
    let exhaust = |t: &mut TestGame, o: ObjectId| {
        let uid = with_text(t, o, "Exhaust").first().expect("exhaust").uid;
        t.g.players[0].mana_pool.add_type(mana::ManaType::G, 2);
        t.g.turn.priority = Some(P0);
        let done = t.g.activate_ability(P0, o, uid).is_ok();
        t.resolve_all();
        done
    };
    for both in [true, false] {
        let mut t = main_phase();
        let refueler = t.battlefield(P0, "Elvish Refueler");
        let one = merged(&mut t, P0, "Elvish Refueler", true);
        assert!(exhaust(&mut t, refueler));
        t.advance_to(P1, Step::PrecombatMain);
        t.advance_to(P0, Step::PrecombatMain);
        if both {
            assert!(exhaust(&mut t, one));
        }
        cast_resolve(&mut t, P0, "Ovinize", &[obj(one)]);
        assert!(t.obj(one).chars.abilities.is_empty());
        // The Refueler's own may be activated again if no other has been this turn.
        assert_eq!(exhaust(&mut t, refueler), !both);
    }
}

#[test]
fn a_token_component_is_what_the_token_is_itself() {
    cr!("731.2a", "613.2a", "613.7");
    // The Soldier token is a copy of Grizzly Bears until end of turn as Gemrazer merges with it.
    let mut t = main_phase();
    let bears = t.battlefield(P0, "Grizzly Bears");
    let soldier = soldier_token(&mut t, P0);
    cytoshape(&mut t, soldier, bears);
    mutate_with(&mut t, P0, "Gemrazer", soldier, false);
    assert_eq!(
        (name(&t, soldier), t.pt(soldier)),
        ("Grizzly Bears".into(), (2, 2))
    );
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(
        (name(&t, soldier), t.pt(soldier)),
        ("Soldier".into(), (1, 1))
    );
    assert!(t.obj(soldier).has_keyword(KeywordKind::Reach));
}

#[test]
fn a_component_keeps_the_choice_made_for_its_card_before_the_game() {
    cr!("607.2p", "731.3");
    supported("The Prismatic Piper");
    // "If The Prismatic Piper is your commander, choose a color before the game begins. The
    // Prismatic Piper is the chosen color."
    for on_top in [true, false] {
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        t.set_step(P0, Step::PrecombatMain);
        let piper = t.command(P0, "The Prismatic Piper");
        t.g.obj_mut(piper).is_commander = true;
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        opening_hand::before_shuffle_actions(&mut t.g);
        let piper =
            t.g.move_object(piper, Zone::Battlefield, events::MoveCause::Effect, None)
                .expect("the Piper");
        t.settle();
        t.g.obj_mut(piper).summoning_sick = false;
        assert!(t.obj(piper).chars.colors.contains(Color::Blue));
        // (Gemrazer's green is what the ability changes: CR 613.3.)
        mutate_with(&mut t, P0, "Gemrazer", piper, on_top);
        assert_eq!(t.obj(piper).chars.colors, ColorSet::single(Color::Blue));
        // (It stays in the graveyard.)
        t.answer_yes(P0, false);
        cast_resolve(&mut t, P0, "Murder", &[obj(piper)]);
        let card = t.g.find_in_zone(Zone::Graveyard(P0), "The Prismatic Piper");
        assert_eq!(card.len(), 1, "{}", t.dump_log());
        assert!(t.obj(card[0]).chars.colors.contains(Color::Blue));
    }
}

// --- Flip cards ------------------------------------------------------------------------------

#[test]
fn a_component_is_flipped_exactly_if_the_permanent_is() {
    cr!("731.2h", "710.4", "110.5");
    let akki = |on: bool| match on {
        true => FaceState::Flipped,
        false => FaceState::Front,
    };
    // Gemrazer merges with a flipped permanent: its flip card stays flipped.
    for on_top in [true, false] {
        let mut t = main_phase();
        let one = t.battlefield(P0, "Akki Lavarunner");
        assert!(flip::flip(&mut t.g, one));
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        let expected = if on_top {
            "Gemrazer"
        } else {
            "Tok-Tok, Volcano Born"
        };
        assert_eq!(name(&t, one), expected);
        assert!(t.obj(one).has_keyword(KeywordKind::Protection));
        assert!(!t.obj(one).has_keyword(KeywordKind::Haste));
    }
    // A flip card that merges with a permanent is flipped if that is flipped.
    for flipped in [true, false] {
        let mut t = main_phase();
        let one = t.battlefield(P0, "Akki Lavarunner");
        if flipped {
            assert!(flip::flip(&mut t.g, one));
        }
        merge_card(&mut t, "Jushi Apprentice", one, true);
        assert_eq!(faces(&t, one), [akki(flipped), akki(flipped)]);
        let expected = match flipped {
            true => "Tomoya the Revealer",
            false => "Jushi Apprentice",
        };
        assert_eq!(name(&t, one), expected);
        assert!(flip::flip(&mut t.g, one) != flipped);
        t.g.recompute();
        assert_eq!(name(&t, one), "Tomoya the Revealer");
    }
    // As it flips, only its flip cards do: a double-faced one keeps the face it has up.
    let mut t = main_phase();
    let one = t.battlefield(P0, "Thraben Gargoyle");
    assert!(dfc::transform(&mut t.g, one));
    merge_card(&mut t, "Akki Lavarunner", one, false);
    assert!(flip::flip(&mut t.g, one));
    t.g.recompute();
    assert_eq!(faces(&t, one), [FaceState::Back, FaceState::Flipped]);
    assert_eq!(name(&t, one), "Stonewing Antagonizer");
}

#[test]
fn a_face_down_permanent_flips() {
    cr!("110.5", "710.4", "708.8");
    supported("Akki Lavarunner");
    supported("Break Open");
    // Akki Lavarunner: "Whenever this creature deals damage to an opponent, flip it." It's turned
    // face down before that resolves: flipped or not and face up or face down are two things.
    for merged_with in [true, false] {
        let mut t = main_phase();
        let akki = t.battlefield(P0, "Akki Lavarunner");
        if merged_with {
            mutate_with(&mut t, P0, "Gemrazer", akki, false);
        }
        t.g.deal_damage(akki, Entity::Player(P1), 1, false);
        t.settle();
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        let conversion = t.hand(P0, "Cyber Conversion");
        t.g.players[0].mana_pool.add_type(mana::ManaType::U, 2);
        t.g.turn.priority = Some(P0);
        t.cast(P0, conversion).target(akki).go();
        t.resolve();
        assert!(t.obj(akki).face_down);
        t.resolve_all();
        assert!(t.obj(akki).face_down && t.obj(akki).flipped);
        assert_eq!((name(&t, akki), t.pt(akki)), (String::new(), (2, 2)));
        cast_resolve(&mut t, P1, "Break Open", &[obj(akki)]);
        assert_eq!(name(&t, akki), "Tok-Tok, Volcano Born");
        assert_eq!(t.obj(akki).has_keyword(KeywordKind::Reach), merged_with);
    }
}

#[test]
fn a_permanent_that_has_left_doesnt_flip() {
    cr!("400.7", "608.2h", "710.4");
    // Akki Lavarunner is destroyed while "flip it" is on the stack. It was unflipped as it last
    // existed on the battlefield.
    for merged_with in [true, false] {
        let mut t = main_phase();
        let akki = t.battlefield(P0, "Akki Lavarunner");
        if merged_with {
            mutate_with(&mut t, P0, "Gemrazer", akki, false);
        }
        t.g.deal_damage(akki, Entity::Player(P1), 1, false);
        t.settle();
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        t.g.destroy(akki, None);
        t.settle();
        t.resolve_all();
        assert_eq!((name(&t, akki), t.obj(akki).flipped), (AKKI.into(), false));
        assert!(!t.dump_log().contains("flips"), "{}", t.dump_log());
    }
}

// --- Face down -------------------------------------------------------------------------------

/// `one` is turned face down (Ixidron: "As this creature enters, turn all other nontoken creatures
/// face down."), then told to turn face up (Skirk Alarmist: "{T}: Turn target face-down creature
/// you control face up. ..."). Whether it did.
fn turned_down_and_up(t: &mut TestGame, one: ObjectId) -> bool {
    let alarmist = t.battlefield(P0, "Skirk Alarmist");
    let ixidron = t.enter(P0, "Ixidron");
    assert!(t.on_battlefield(ixidron) && t.obj(one).face_down);
    assert!(facedown::turn_face_up(&mut t.g, alarmist, false));
    t.activate(P0, alarmist, 0, &[obj(one)]).expect("activate");
    t.resolve_all();
    !t.obj(one).face_down
}

#[test]
fn an_instant_or_sorcery_card_among_the_components_keeps_the_permanent_face_down() {
    cr!("731.2g", "731.2f", "701.40g");
    supported("Soul Summons");
    supported("Ixidron");
    supported("Skirk Alarmist");
    // Soul Summons: "Manifest the top card of your library. ..." Gemrazer mutates onto it.
    for (top, up) in [("Shock", false), ("Duress", false), ("Hill Giant", true)] {
        let mut t = main_phase();
        t.library_top(P0, top);
        cast_resolve(&mut t, P0, "Soul Summons", &[]);
        let one = *t.g.battlefield.last().expect("the manifested card");
        assert!(t.obj(one).face_down);
        mutate_with(&mut t, P0, "Gemrazer", one, true);
        assert_eq!(name(&t, one), "Gemrazer");
        assert_eq!(turned_down_and_up(&mut t, one), up, "{top}");
        // A token that's a copy of the manifested card isn't an instant or sorcery card.
        let mut t = main_phase();
        t.library_top(P0, top);
        cast_resolve(&mut t, P0, "Soul Summons", &[]);
        let one = *t.g.battlefield.last().expect("the manifested card");
        cast_resolve(&mut t, P0, "Cackling Counterpart", &[obj(one)]);
        let token = *t.g.battlefield.last().expect("the token");
        assert!(t.obj(token).is_token() && !t.obj(token).face_down);
        mutate_with(&mut t, P0, "Gemrazer", token, true);
        assert!(turned_down_and_up(&mut t, token), "{top}");
    }
}

#[test]
fn each_face_down_component_is_revealed_once_as_the_permanent_leaves() {
    cr!("708.9", "731.2e", "731.2f");
    let revealed = |t: &TestGame| {
        let events = t.g.turn_events.iter().chain(&t.g.events);
        let of = |o: &ObjectId| t.obj(*o).card.as_ref().expect("a card").name.to_string();
        let mut cards: Vec<String> = events
            .filter_map(|e| match e {
                Event::Custom { name, obj, .. } if name == facedown::REVEALED => obj.as_ref(),
                _ => None,
            })
            .map(of)
            .collect();
        cards.sort();
        cards
    };
    // Hill Giant face down with a face-up Gemrazer on it or under it, or both face down.
    let giant = vec!["Hill Giant".to_string()];
    let both = vec!["Gemrazer".to_string(), "Hill Giant".to_string()];
    for (on_top, all_down, cards) in [
        (true, false, giant.clone()),
        (false, false, giant),
        (true, true, both.clone()),
        (false, true, both),
    ] {
        let mut t = main_phase();
        let one = t.battlefield(P0, "Hill Giant");
        assert!(facedown::turn_face_down(&mut t.g, one));
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        if all_down {
            // (Face down as its topmost component is: turned face up first if that's the Giant.)
            facedown::turn_face_up(&mut t.g, one, false);
            assert!(facedown::turn_face_down(&mut t.g, one));
        }
        assert!(revealed(&t).is_empty());
        cast_resolve(&mut t, P0, "Murder", &[obj(one)]);
        assert_eq!(revealed(&t), cards, "on top: {on_top}, all: {all_down}");
    }
}

// --- Double-faced cards ----------------------------------------------------------------------

/// Whether the Dire-Strain Demolisher (Burly Breaker's other face) has its back face up in `o`.
fn demolisher(t: &TestGame, o: ObjectId) -> bool {
    let wards = with_text(t, o, "Ward {");
    let [ward] = wards.as_slice() else {
        panic!("{wards:?}");
    };
    let back = ward.text.contains("{3}");
    assert!(back || ward.text.contains("{1}"), "{}", ward.text);
    back
}

#[test]
fn a_component_with_daybound_or_nightbound_turns_with_day_and_night() {
    cr!("702.145b", "702.145c", "702.145e", "702.145f", "731.2i");
    interp!("merged-permanent-has-the-face-up-that-its-component-has");
    supported("Burly Breaker");
    // Burly Breaker: "Ward {1}. Daybound", 6/5. Dire-Strain Demolisher: "Ward {3}. Nightbound", 8/7,
    // a Werewolf that isn't Human, so a creature can mutate onto it at night.
    for on_top in [true, false] {
        let mut t = main_phase();
        t.g.set_day(false);
        let one = t.battlefield(P0, "Burly Breaker");
        t.settle();
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        assert!(demolisher(&t, one));
        for day in [true, false, true] {
            t.g.set_day(day);
            t.settle();
            assert_eq!(demolisher(&t, one), !day, "on top: {on_top}, day: {day}");
            let expected = match (on_top, day) {
                (true, _) => ("Gemrazer", (4, 4)),
                (false, true) => ("Burly Breaker", (6, 5)),
                (false, false) => ("Dire-Strain Demolisher", (8, 7)),
            };
            assert_eq!((name(&t, one).as_str(), t.pt(one)), expected);
        }
    }
    // A Clone of the Demolisher isn't double-faced: day and night pass, and it stays one.
    let mut t = main_phase();
    t.g.set_day(false);
    let demolisher_card = t.battlefield(P0, "Burly Breaker");
    t.settle();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(demolisher_card)]);
    let clone = t.enter(P0, "Clone");
    mutate_with(&mut t, P0, "Gemrazer", clone, true);
    for day in [true, false] {
        t.g.set_day(day);
        t.settle();
        assert!(demolisher(&t, clone));
    }
}

#[test]
fn a_merged_permanent_that_cant_transform_doesnt() {
    cr!("702.145e", "702.26b", "731.2i", "101.2");
    supported("Immerwolf");
    supported("Waxing Moon");
    // Immerwolf: "Non-Human Werewolves you control can't transform." Howlpack of Estwald is one, a
    // Gemrazer on top of it isn't.
    for on_top in [true, false] {
        let mut t = main_phase();
        t.battlefield(P0, "Immerwolf");
        let one = t.battlefield(P0, "Villagers of Estwald");
        assert!(dfc::transform(&mut t.g, one));
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        assert_eq!(dfc::transform(&mut t.g, one), on_top);
    }
    // Waxing Moon: "Transform up to one target Werewolf you control. ..." One with nightbound can't
    // transform except due to its nightbound ability: not into Burly Breaker and, as it's night,
    // back into the non-Human creature that it is, which Cult of the Waxing Moon would see.
    let mut t = main_phase();
    t.g.set_day(false);
    let one = t.battlefield(P0, "Burly Breaker");
    t.settle();
    t.battlefield(P0, "Cult of the Waxing Moon");
    mutate_with(&mut t, P0, "Gemrazer", one, false);
    cast_resolve(&mut t, P0, "Waxing Moon", &[obj(one)]);
    assert!(t.obj(one).has_keyword(KeywordKind::Trample));
    assert_eq!(name(&t, one), "Dire-Strain Demolisher");
    t.resolve_all();
    assert_eq!(wolves(&t), 0, "{}", t.dump_log());
    // Slip Out the Back: "Put a +1/+1 counter on target creature. It phases out." In response to
    // Thraben Gargoyle's "{6}: Transform this creature."
    let mut t = main_phase();
    let one = merged(&mut t, P0, "Thraben Gargoyle", false);
    t.lands(P0, "Island", 7);
    let transform = with_text(&t, one, "{6}")[0].uid;
    t.g.turn.priority = Some(P0);
    t.g.activate_ability(P0, one, transform).expect("activate");
    cast_resolve(&mut t, P0, "Slip Out the Back", &[obj(one)]);
    assert!(t.obj(one).phased_out);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj(one).phased_out);
    assert_eq!(name(&t, one), "Thraben Gargoyle");
    // Destroyed in response: nothing transformed, for Cult of the Waxing Moon.
    let mut t = main_phase();
    t.battlefield(P0, "Cult of the Waxing Moon");
    let one = merged(&mut t, P0, "Thraben Gargoyle", false);
    t.lands(P0, "Island", 6);
    let transform = with_text(&t, one, "{6}")[0].uid;
    t.g.turn.priority = Some(P0);
    t.g.activate_ability(P0, one, transform).expect("activate");
    t.g.destroy(one, None);
    t.settle();
    t.resolve_all();
    assert!(!t.g.is_live(one));
    assert_eq!(wolves(&t), 0, "{}", t.dump_log());
}

#[test]
fn a_double_faced_card_that_isnt_a_permanent_doesnt_transform() {
    cr!("701.27a");
    let mut t = main_phase();
    let gargoyle = "Thraben Gargoyle";
    for card in [
        t.exile(P0, gargoyle),
        t.graveyard(P0, gargoyle),
        t.hand(P0, gargoyle),
        t.command(P0, gargoyle),
    ] {
        assert!(!dfc::transform(&mut t.g, card));
        assert_eq!(t.obj(card).face, FaceState::Front);
    }
    let one = t.battlefield(P0, gargoyle);
    assert!(dfc::transform(&mut t.g, one));
}

#[test]
fn a_face_down_merged_permanent_doesnt_transform() {
    cr!("712.12a", "731.2e", "731.2f", "731.2i");
    supported("Moonmist");
    supported("Maskwood Nexus");
    // Moonmist: "Transform all Humans. ..." With Maskwood Nexus, P0's creatures are Humans, among
    // them a face-down Thraben Gargoyle on top of a Gemrazer.
    for merged_with in [true, false] {
        for face_down in [true, false] {
            let mut t = main_phase();
            let one = t.battlefield(P0, "Thraben Gargoyle");
            if face_down {
                // (As if it had been manifested.)
                t.g.obj_mut(one).face_down = true;
                t.g.dirty = true;
                t.g.recompute();
            }
            if merged_with {
                mutate_with(&mut t, P0, "Gemrazer", one, false);
            }
            assert_eq!(t.obj(one).face_down, face_down);
            t.battlefield(P0, "Maskwood Nexus");
            cast_resolve(&mut t, P0, "Moonmist", &[]);
            let case = format!("{merged_with} {face_down}");
            if face_down {
                assert_eq!(
                    (name(&t, one), t.pt(one)),
                    (String::new(), (2, 2)),
                    "{case}"
                );
                // It's still its front face when it's turned face up.
                assert!(facedown::turn_face_up(&mut t.g, one, false), "{case}");
                t.g.recompute();
                assert_eq!(name(&t, one), "Thraben Gargoyle", "{case}");
            } else {
                assert_eq!(name(&t, one), "Stonewing Antagonizer", "{case}");
            }
        }
    }
}

#[test]
fn a_token_copy_of_a_meld_card_among_the_components_can_be_turned_face_down() {
    cr!("713.7", "731.2j", "707.8a", "708.2");
    supported("Cyber Conversion");
    // Cyber Conversion: "Turn target creature face down. It's a 2/2 Cyberman artifact creature." A
    // meld card can't be turned face down; a token that's a copy of one isn't a meld card.
    for token in [false, true] {
        for on_top in [true, false] {
            let mut t = main_phase();
            let mut rats = t.battlefield(P0, "Graf Rats");
            if token {
                cast_resolve(&mut t, P0, "Cackling Counterpart", &[obj(rats)]);
                let all = t.named_on_battlefield("Graf Rats");
                rats = *all.iter().find(|o| **o != rats).expect("the token");
            }
            t.settle();
            mutate_with(&mut t, P0, "Gemrazer", rats, on_top);
            cast_resolve(&mut t, P0, "Cyber Conversion", &[obj(rats)]);
            assert_eq!(t.obj(rats).face_down, token, "{on_top}: {}", t.dump_log());
        }
    }
}

/// Cult of the Waxing Moon: "Whenever a permanent you control transforms into a non-Human creature,
/// create a 2/2 green Wolf creature token."
fn wolves(t: &TestGame) -> usize {
    t.named_on_battlefield("Wolf Token").len() + t.named_on_battlefield("Wolf").len()
}

#[test]
fn a_merged_permanent_transforms_if_a_component_turns() {
    cr!("731.2i", "701.27d", "701.27e", "701.27g");
    supported("Cult of the Waxing Moon");
    // Two activations of "{6}: Transform this creature.": it transforms once.
    for on_top in [true, false] {
        let mut t = main_phase();
        t.battlefield(P0, "Cult of the Waxing Moon");
        let one = merged(&mut t, P0, "Thraben Gargoyle", on_top);
        t.lands(P0, "Island", 12);
        let transform = with_text(&t, one, "{6}")[0].uid;
        for _ in 0..2 {
            t.g.turn.priority = Some(P0);
            t.g.activate_ability(P0, one, transform).expect("activate");
        }
        t.resolve_all();
        assert!(t.obj(one).has_keyword(KeywordKind::Flying));
        assert_eq!(wolves(&t), 1, "{}", t.dump_log());
    }
    // Two double-faced components turn together.
    let mut t = main_phase();
    t.battlefield(P0, "Cult of the Waxing Moon");
    let one = t.battlefield(P0, "Thraben Gargoyle");
    merge_card(&mut t, "Mystic Skull", one, false);
    assert!(dfc::transform(&mut t.g, one));
    t.resolve_all();
    assert_eq!(faces(&t, one), [FaceState::Back, FaceState::Back]);
    assert_eq!(wolves(&t), 1);
    // Xenograft: "... Each creature you control is the chosen type in addition to its other types."
    // Waxing Moon transforms no Werewolf without a double-faced component, and none into
    // Augmenter Pugilist's other face, a sorcery.
    for (under, turns) in [
        ("Grizzly Bears", false),
        ("Augmenter Pugilist", false),
        ("Thraben Gargoyle", true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Cult of the Waxing Moon");
        let one = merged(&mut t, P0, under, true);
        let xenograft = t.battlefield(P0, "Xenograft");
        t.g.obj_mut(xenograft).choices.creature_type = Some("Werewolf".into());
        t.g.recompute();
        assert!(t.obj(one).chars.has_subtype("Werewolf"), "{}", t.dump_log());
        cast_resolve(&mut t, P0, "Waxing Moon", &[obj(one)]);
        assert_eq!(wolves(&t), usize::from(turns), "{under}");
        let back = faces(&t, one).contains(&FaceState::Back);
        assert_eq!(back, turns, "{under}");
    }
}

#[test]
fn a_merged_permanent_gets_no_new_timestamp_as_it_transforms() {
    cr!("613.7g", "731.2i");
    supported("Imprisoned in the Moon");
    // Mystic Monstrosity: "Lands you control have '{T}: Add one mana of any color.'" Imprisoned in
    // the Moon, which came later: "Enchanted permanent is a colorless land with '{T}: Add {C}' and
    // loses all other card types and abilities."
    for merged_with in [true, false] {
        let mut t = main_phase();
        let one = t.battlefield(P0, "Mystic Skull");
        assert!(dfc::transform(&mut t.g, one));
        if merged_with {
            mutate_with(&mut t, P0, "Gemrazer", one, true);
        }
        let forest = t.battlefield(P0, "Forest");
        let moon = t.battlefield(P0, "Imprisoned in the Moon");
        assert!(t.g.attach(moon, obj(forest)));
        t.g.recompute();
        assert_eq!(t.obj(forest).chars.abilities.len(), 1);
        for _ in 0..2 {
            assert!(dfc::transform(&mut t.g, one));
        }
        t.g.recompute();
        // A double-faced permanent is newer than the Aura now, a merged one isn't.
        let of_the_forest = if merged_with { 1 } else { 2 };
        assert_eq!(t.obj(forest).chars.abilities.len(), of_the_forest);
    }
}

#[test]
fn a_merged_permanent_is_no_transformed_and_no_double_faced_permanent() {
    cr!("701.27h", "731.2i", "707.8a", "712.13");
    supported("Cyber Conversion");
    // Gargantuan Slabhorn: "Other transformed permanents you control have trample and ward {2}."
    for merged_with in [true, false] {
        let mut t = main_phase();
        let slabhorn = t.battlefield(P0, "Invasion of Pyrulea");
        assert!(dfc::transform(&mut t.g, slabhorn));
        let one = t.battlefield(P0, "Thraben Gargoyle");
        assert!(dfc::transform(&mut t.g, one));
        if merged_with {
            mutate_with(&mut t, P0, "Dreamtail Heron", one, false);
        }
        t.g.recompute();
        assert_eq!(name(&t, one), "Stonewing Antagonizer");
        let trample = t.obj(one).has_keyword(KeywordKind::Trample);
        assert_eq!(trample, !merged_with);
    }
    // A token that's a copy of Thraben Gargoyle is a double-faced one: "{6}: Transform this
    // creature." transforms it, and it can't be turned face down. One that's a copy of the merged
    // permanent isn't.
    for merged_with in [true, false] {
        let mut t = main_phase();
        let one = t.battlefield(P0, "Thraben Gargoyle");
        if merged_with {
            mutate_with(&mut t, P0, "Gemrazer", one, false);
        }
        cast_resolve(&mut t, P0, "Cackling Counterpart", &[obj(one)]);
        let token = *t.g.battlefield.last().expect("the token");
        assert_eq!(t.obj(token).has_keyword(KeywordKind::Reach), merged_with);
        t.lands(P0, "Island", 6);
        t.activate(P0, token, 0, &[]).expect("activate");
        t.resolve_all();
        let expected = match merged_with {
            true => "Thraben Gargoyle",
            false => "Stonewing Antagonizer",
        };
        assert_eq!(name(&t, token), expected);
        cast_resolve(&mut t, P0, "Cyber Conversion", &[obj(token)]);
        assert_eq!(t.obj(token).face_down, merged_with);
    }
}

#[test]
fn a_double_faced_token_with_exceptions_keeps_them_under_another_card() {
    cr!("707.9d", "707.8a", "731.2a", "702.140e");
    supported("Sage of Ancient Lore");
    // Soul Separator: "... Create a token that's a copy of that card, except it's 1/1, it's a Spirit
    // in addition to its other types, and it has flying. ..." The token isn't as big as Werewolf of
    // Ancient Hunger's own ability makes it (the number of cards in all players' hands), and
    // neither is the Gemrazer that mutates onto it.
    for on_top in [true, false] {
        let mut t = main_phase();
        let sage = t.graveyard(P0, "Sage of Ancient Lore");
        let separator = t.battlefield(P0, "Soul Separator");
        t.lands(P0, "Island", 5);
        t.activate(P0, separator, 0, &[obj(sage)])
            .expect("activate");
        t.resolve_all();
        let token = t.named_on_battlefield("Sage of Ancient Lore")[0];
        assert!(dfc::transform(&mut t.g, token));
        t.g.recompute();
        assert_eq!(t.pt(token), (1, 1));
        mutate_with(&mut t, P0, "Gemrazer", token, on_top);
        assert_eq!(t.pt(token), if on_top { (4, 4) } else { (1, 1) });
        assert!(t.obj(token).has_keyword(KeywordKind::Vigilance));
    }
}

// --- Commanders ------------------------------------------------------------------------------

#[test]
fn a_merged_permanent_deals_combat_damage_as_each_commander_it_is() {
    cr!("702.124d", "903.3c", "903.10a");
    // Whether P1 has lost after `c` dealt them `n` more combat damage.
    let hit = |t: &mut TestGame, c: ObjectId, n: u32| {
        t.g.players[P1.idx()].life = 40;
        t.g.deal_damage(c, Entity::Player(P1), n, true);
        t.settle();
        t.has_lost(P1)
    };
    // Both of P0's commanders represent one permanent, and P1 has been dealt 20 combat damage by
    // either of them, or none.
    let two = ["Tymna the Weaver", "Thrasios, Triton Hero"];
    for before in [None, Some(two[0]), Some(two[1])] {
        let mut t = main_phase();
        let one = pile(&mut t, &two, &two);
        if let Some(name) = before {
            let dealt = &mut t.g.players[P1.idx()].commander_damage;
            dealt.insert(name.into(), 20);
        }
        assert_eq!(hit(&mut t, one, 1), before.is_some());
        assert!(before.is_some() || !hit(&mut t, one, 19) && hit(&mut t, one, 1));
    }
    // P0's commanders are two cards named Isamaru, Hound of Konda, each counted by itself. One of
    // them is the same commander before Gemrazer merges with it, meanwhile and afterwards.
    let isamaru = "Isamaru, Hound of Konda";
    for on_top in [true, false] {
        let mut t = main_phase();
        let one = pile(&mut t, &[isamaru], &[isamaru]);
        t.g.players[P0.idx()].commander_names.push(isamaru.into());
        assert!(!hit(&mut t, one, 12));
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        assert!(!hit(&mut t, one, 8));
        t.answer_yes(P0, false);
        t.g.destroy(one, None);
        t.settle();
        let card = t.g.find_in_zone(Zone::Graveyard(P0), isamaru)[0];
        let to = Zone::Battlefield;
        let back = t.g.move_object(card, to, events::MoveCause::Effect, None);
        assert!(hit(&mut t, back.expect("Isamaru"), 1), "{on_top}");
    }
}

// --- Rooms -----------------------------------------------------------------------------------

/// A Room with its left door unlocked, a creature as Zur, Eternal Schemer makes it ("{1}{W}:
/// Target non-Aura enchantment you control becomes a creature in addition to its other types and
/// has base power and base toughness each equal to its mana value.").
fn room_creature(t: &mut TestGame, room: &str) -> ObjectId {
    let zur = t.battlefield(P0, "Zur, Eternal Schemer");
    let one = t.battlefield(P0, room);
    assert!(rooms::unlock(&mut t.g, one, 0, P0));
    t.settle();
    t.resolve_all();
    t.lands(P0, "Plains", 2);
    t.activate(P0, zur, 0, &[obj(one)]).expect("activate");
    t.resolve_all();
    assert!(t.obj(one).is_creature(), "{}", t.dump_log());
    one
}

#[test]
fn the_locked_halves_of_a_room_under_other_cards_have_no_text() {
    cr!("709.5", "702.140e", "731.2a", "707.2");
    interp!("locked-halves-of-a-room-beneath-stay-locked");
    supported("Bottomless Pool");
    // Bottomless Pool: "When you unlock this door, return up to one target creature to its owner's
    // hand." Locker Room: "Whenever one or more creatures you control deal combat damage to a
    // player, draw a card."
    let pool = |t: &TestGame, o| with_text(t, o, "When you unlock this door").len();
    let locker = |t: &TestGame, o| with_text(t, o, "Whenever one or more creatures").len();
    for (both, on_top) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut t = main_phase();
        let one = room_creature(&mut t, "Bottomless Pool // Locker Room");
        if both {
            assert!(rooms::unlock(&mut t.g, one, 1, P0));
            t.settle();
        }
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        assert!(t.obj(one).has_keyword(KeywordKind::Reach));
        assert_eq!((pool(&t, one), locker(&t, one)), (1, usize::from(both)));
        // With the Room on top, it's a Room, with the name of each unlocked half.
        let named = match (on_top, both) {
            (true, _) => "Gemrazer",
            (false, true) => "Bottomless Pool // Locker Room",
            (false, false) => "Bottomless Pool",
        };
        assert_eq!(
            (name(&t, one).as_str(), rooms::is_room(&t.g, one)),
            (named, !on_top)
        );
        // A copy of it has neither door unlocked, nor has a copy of the copy.
        let mut of = one;
        for _ in 0..2 {
            cast_resolve(&mut t, P0, "Mythos of Illuna", &[obj(of)]);
            let token = *t.g.battlefield.last().expect("the token");
            assert!(
                t.obj(token).has_keyword(KeywordKind::Reach),
                "{both} {on_top} {of:?}: {}",
                t.dump_log()
            );
            assert_eq!((pool(&t, token), locker(&t, token)), (0, 0));
            of = token;
        }
        // It deals combat damage.
        t.library_top(P0, "Island");
        let hand = t.hand_size(P0);
        t.g.obj_mut(one).summoning_sick = false;
        t.attack(&[(one, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert_eq!(
            t.hand_size(P0) - hand,
            usize::from(both),
            "{}",
            t.dump_log()
        );
    }
}

#[test]
fn a_room_that_was_face_down_until_something_merged_with_it_has_no_text() {
    cr!("701.40a", "709.5", "702.140e", "731.2a", "731.2e");
    interp!("locked-halves-of-a-room-beneath-stay-locked");
    supported("Soul Summons");
    // Soul Summons: "Manifest the top card of your library." It's a Room nobody has seen, with
    // neither door unlocked. Steaming Sauna: "You have no maximum hand size."
    let mut t = main_phase();
    t.library_top(P0, "Roaring Furnace // Steaming Sauna");
    cast_resolve(&mut t, P0, "Soul Summons", &[]);
    let one = *t.g.battlefield.last().expect("the manifested card");
    assert!(t.obj(one).face_down, "{}", t.dump_log());
    mutate_with(&mut t, P0, "Gemrazer", one, true);
    assert!(!t.obj(one).face_down);
    assert_eq!(name(&t, one), "Gemrazer");
    assert_eq!(merge::represented_by(&t.g, one).len(), 2);
    assert_eq!(t.g.player(P0).max_hand_size, Some(7));
    assert!(with_text(&t, one, "When you unlock this door").is_empty());
}

#[test]
fn a_door_unlocked_before_the_room_was_merged_stays_as_new() {
    cr!("613.7", "709.5", "702.140e");
    interp!("room-door-unlock-timestamp");
    ruling!(
        "Roaring Furnace // Steaming Sauna",
        "However, if Null Profusion entered first and then you unlocked Steaming Sauna, you would have no maximum hand size."
    );
    supported("Null Profusion");
    // Steaming Sauna: "You have no maximum hand size." Null Profusion: "Your maximum hand size is
    // two." The Room was on the battlefield before it.
    let mut t = main_phase();
    let one = room_creature(&mut t, "Roaring Furnace // Steaming Sauna");
    t.battlefield(P0, "Null Profusion");
    t.g.recompute();
    let maximum = |t: &TestGame| t.g.player(P0).max_hand_size;
    assert_eq!(maximum(&t), Some(2));
    assert!(rooms::unlock(&mut t.g, one, 1, P0));
    t.settle();
    assert_eq!(maximum(&t), None);
    mutate_with(&mut t, P0, "Gemrazer", one, true);
    assert_eq!(name(&t, one), "Gemrazer");
    assert_eq!(maximum(&t), None);
}

#[test]
fn a_door_of_a_copy_of_a_room_is_as_new_when_unlocked() {
    cr!("613.7", "709.5b", "707.2");
    interp!("room-door-unlock-timestamp");
    // (The same with a copy of the Room: its door is unlocked after Null Profusion entered.)
    let mut t = main_phase();
    let room = t.battlefield(P0, "Roaring Furnace // Steaming Sauna");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(room)]);
    let copy = t.enter(P0, "Copy Enchantment");
    t.battlefield(P0, "Null Profusion");
    t.g.recompute();
    assert_eq!(t.g.player(P0).max_hand_size, Some(2));
    assert!(rooms::unlock(&mut t.g, copy, 1, P0));
    t.settle();
    assert_eq!(name(&t, copy), "Steaming Sauna");
    assert_eq!(t.g.player(P0).max_hand_size, None);
}
