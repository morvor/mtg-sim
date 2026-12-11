//! verified-gap-1 (half A): activated abilities that give a target creature +N/+M and/or
//! keywords until end of turn (or for as long as their source stays tapped), one row per
//! real card, over many kinds of cost and activation restriction (CR 602.2, 602.5,
//! 115.1, 611.2a, 514.2). Each row checks the target choice offered only creatures, the
//! cost was paid, and the effect and its duration.

use super::structure_activated_2::{act, next_turn, target_choices};
use super::vg1a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// The last target choice asked of `p` offered only creatures, among them `target`.
pub fn creatures_offered(t: &TestGame, p: PlayerId, target: ObjectId) {
    let c = target_choices(t, p).pop().expect("a target choice");
    assert!(c.contains(&Entity::Object(target)), "{target:?} offered");
    for e in c {
        match e {
            Entity::Object(o) => assert!(
                t.obj_now(o).chars.is(CardType::Creature),
                "only creatures are offered, not {}",
                t.obj_now(o).chars.name
            ),
            Entity::Player(_) => panic!("a player was offered"),
        }
    }
}

/// Activates `src`'s ability containing `text` for `p` targeting `target` (its cost
/// already payable), and checks that `target` gets `d` and gains `kws` until end of turn.
pub fn target_effect(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    d: (i32, i32),
    kws: &[K],
) {
    target_effect_and(t, p, src, text, target, d, kws, |_, _| {});
}

/// `target_effect`, running `check` on `target` while the effect lasts.
#[allow(clippy::too_many_arguments)]
pub fn target_effect_and(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    d: (i32, i32),
    kws: &[K],
    check: fn(&mut TestGame, ObjectId),
) {
    // A land on the battlefield that must not be offered.
    t.battlefield(P1, "Wastes");
    act(t, p, src, text, &[Entity::Object(target)]).expect("activating");
    creatures_offered(t, p, target);
    let before = t.pt(target);
    t.resolve_all();
    assert_eq!(t.pt(target), (before.0 + d.0, before.1 + d.1), "the pump");
    for k in kws {
        assert!(t.obj_now(target).has_keyword(*k), "gains {k:?}");
    }
    check(t, target);
    next_turn(t);
    assert_eq!(t.pt(target), before, "until end of turn");
    for k in kws {
        assert!(
            !t.obj_now(target).has_keyword(*k),
            "{k:?} until end of turn"
        );
    }
}

/// `target_effect` for P0 on a Grizzly Bears of P0's, with an opponent's Hill Giant also
/// on the battlefield (offered too).
fn on_bears(t: &mut TestGame, src: ObjectId, text: &str, d: (i32, i32), kws: &[K]) -> ObjectId {
    on_bears_and(t, src, text, d, kws, |_, _| {})
}

/// `on_bears`, running `check` on the Bears while the effect lasts.
fn on_bears_and(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    d: (i32, i32),
    kws: &[K],
    check: fn(&mut TestGame, ObjectId),
) -> ObjectId {
    let b = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    target_effect_and(t, P0, src, text, b, d, kws, check);
    b
}

/// `target_effect` for P0 on an opponent's Craw Wurm (6/4).
fn on_wurm(t: &mut TestGame, src: ObjectId, text: &str, d: (i32, i32), kws: &[K]) -> ObjectId {
    let w = t.battlefield(P1, "Craw Wurm");
    t.battlefield(P0, "Grizzly Bears");
    target_effect(t, P0, src, text, w, d, kws);
    w
}

/// "for as long as ~ remains tapped": the effect lasts past the turn while the source
/// stays tapped and ends when it untaps.
fn while_tapped(card: &str, cost: &str, d: (i32, i32)) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, card);
    pay(&mut t, P0, cost);
    let b = t.battlefield(P0, "Craw Wurm");
    act(&mut t, P0, s, "remains tapped", &[Entity::Object(b)]).unwrap();
    creatures_offered(&t, P0, b);
    assert!(t.obj_now(s).tapped);
    t.resolve_all();
    assert_eq!(t.pt(b), (6 + d.0, 4 + d.1));
    next_turn(&mut t);
    assert_eq!(t.pt(b), (6 + d.0, 4 + d.1), "still tapped");
    t.g.untap(s);
    t.g.recompute();
    assert_eq!(t.pt(b), (6, 4), "ends when it untaps");
}

#[test]
fn vg1a_target_creature_keyword_grants() {
    cr!("602.2", "115.1", "611.2a", "514.2", "602.1b", "602.5d", "702.14a", "702.16a");
    let rows: &[Row] = &[
        ("Helm of Chatzuk", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Helm of Chatzuk");
            let l = pay(&mut t, P0, "1");
            on_bears(&mut t, s, "banding", (0, 0), &[K::Banding]);
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped);
        }),
        ("Baton of Morale", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Baton of Morale");
            pay(&mut t, P0, "2");
            on_wurm(&mut t, s, "banding", (0, 0), &[K::Banding]);
        }),
        ("Vial of Poison", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vial of Poison");
            pay(&mut t, P0, "1");
            on_bears(&mut t, s, "deathtouch", (0, 0), &[K::Deathtouch]);
            assert!(t.in_graveyard(P0, "Vial of Poison"));
        }),
        ("Hired Muscle // Scarmaker", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hired Muscle");
            assert!(mtg_engine::flip::flip(&mut t.g, s));
            t.g.recompute();
            add_counters(&mut t, s, "ki", 1);
            on_bears(&mut t, s, "fear", (0, 0), &[K::Fear]);
            assert_eq!(t.counters(s, "ki"), 0);
        }),
        ("Spurred Wolverine", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spurred Wolverine");
            let beast = t.battlefield(P0, "Krosan Tusker");
            t.answer_choose(P0, &[Entity::Object(s), Entity::Object(beast)]);
            on_bears(&mut t, s, "first strike", (0, 0), &[K::FirstStrike]);
            assert!(t.obj_now(beast).tapped, "tapped two Beasts");
        }),
        ("Shinen of Stars' Light", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Shinen of Stars' Light");
            pay(&mut t, P0, "1W");
            on_bears(&mut t, s, "discard ~", (0, 0), &[K::FirstStrike]);
            assert!(t.in_graveyard(P0, "Shinen of Stars' Light"), "discarded");
        }),
        ("Disciple of Kangee", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Disciple of Kangee");
            pay(&mut t, P0, "U");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "flying", &[Entity::Object(b)]).unwrap();
            creatures_offered(&t, P0, b);
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Flying));
            assert!(t.obj_now(b).chars.colors.contains(Color::Blue));
            assert!(
                !t.obj_now(b).chars.colors.contains(Color::Green),
                "becomes blue"
            );
            next_turn(&mut t);
            assert!(t.obj_now(b).chars.colors.contains(Color::Green));
            assert!(!t.obj_now(b).has_keyword(K::Flying));
        }),
        ("Ajani, Caller of the Pride", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ajani, Caller of the Pride");
            on_bears(&mut t, s, "-3:", (0, 0), &[K::Flying, K::DoubleStrike]);
            assert_eq!(t.counters(s, "loyalty"), 1);
        }),
        ("Crookclaw Elder", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crookclaw Elder");
            let w = t.battlefield(P0, "Prodigal Sorcerer");
            t.answer_choose(P0, &[Entity::Object(s), Entity::Object(w)]);
            on_bears(&mut t, s, "wizards", (0, 0), &[K::Flying]);
            assert!(t.obj_now(w).tapped, "tapped two Wizards");
        }),
        ("Stonerise Spirit", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stonerise Spirit");
            pay(&mut t, P0, "4");
            t.graveyard(P0, "Doom Blade");
            on_bears(&mut t, s, "flying", (0, 0), &[K::Flying]);
            assert!(t.in_exile("Doom Blade"));
        }),
        ("Merrow Levitator", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Merrow Levitator");
            on_wurm(&mut t, s, "flying", (0, 0), &[K::Flying]);
        }),
        ("Shinen of Flight's Wings", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Shinen of Flight's Wings");
            pay(&mut t, P0, "U");
            on_bears(&mut t, s, "discard ~", (0, 0), &[K::Flying]);
            assert!(t.in_graveyard(P0, "Shinen of Flight's Wings"));
        }),
        ("Balloon Peddler", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Balloon Peddler");
            pay(&mut t, P0, "U");
            t.hand(P0, "Forest");
            on_bears(&mut t, s, "flying", (0, 0), &[K::Flying]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Atmosphere Surgeon", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Atmosphere Surgeon");
            add_counters(&mut t, s, "oil", 1);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                act(&mut t, P0, s, "flying", &[Entity::Object(b)]).is_err(),
                "sorcery"
            );
            t.clear_answers();
            t.set_step(P0, Step::PrecombatMain);
            target_effect(&mut t, P0, s, "flying", b, (0, 0), &[K::Flying]);
            assert_eq!(t.counters(s, "oil"), 0);
        }),
        ("Sailmonger", || {
            // Any player may activate it: P1 gives its own Hill Giant flying.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sailmonger");
            let g = t.battlefield(P1, "Hill Giant");
            t.lands(P1, "Wastes", 2);
            target_effect(&mut t, P1, s, "flying", g, (0, 0), &[K::Flying]);
        }),
        ("Unseen Walker", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Unseen Walker");
            pay(&mut t, P0, "1GG");
            on_bears_and(&mut t, s, "forestwalk", (0, 0), &[K::Landwalk], |t, b| {
                assert_eq!(walks(t, b), vec!["forestwalk"]);
            });
        }),
        ("Scarwood Hag", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scarwood Hag");
            pay(&mut t, P0, "GGGG");
            on_bears_and(
                &mut t,
                s,
                "gains forestwalk",
                (0, 0),
                &[K::Landwalk],
                |t, b| {
                    assert_eq!(walks(t, b), vec!["forestwalk"]);
                },
            );
        }),
        ("Weatherseed Elf", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Weatherseed Elf");
            on_bears_and(&mut t, s, "forestwalk", (0, 0), &[K::Landwalk], |t, b| {
                assert_eq!(walks(t, b), vec!["forestwalk"]);
            });
        }),
        ("Amonkhet Raceway", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Amonkhet Raceway");
            t.g.players[0].speed = Some(3);
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "haste", &[Entity::Object(b)]).is_err(),
                "speed 3"
            );
            t.clear_answers();
            t.g.players[0].speed = Some(4);
            target_effect(&mut t, P0, s, "haste", b, (0, 0), &[K::Haste]);
        }),
        ("Spontaneous Artist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spontaneous Artist");
            t.g.players[0].counters.insert("energy".into(), 1);
            on_bears(&mut t, s, "haste", (0, 0), &[K::Haste]);
            assert_eq!(
                t.g.player(P0).counters.get("energy").copied().unwrap_or(0),
                0
            );
        }),
        ("Need for Speed", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Need for Speed");
            let l = t.battlefield(P0, "Mountain");
            on_bears(&mut t, s, "haste", (0, 0), &[K::Haste]);
            assert!(!t.on_battlefield(l));
        }),
        ("Whip Sergeant", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Whip Sergeant");
            pay(&mut t, P0, "R");
            on_wurm(&mut t, s, "haste", (0, 0), &[K::Haste]);
        }),
        ("Shinen of Fury's Fire", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Shinen of Fury's Fire");
            pay(&mut t, P0, "R");
            on_bears(&mut t, s, "discard ~", (0, 0), &[K::Haste]);
            assert!(t.in_graveyard(P0, "Shinen of Fury's Fire"));
        }),
        ("Burdened Stoneback", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Burdened Stoneback");
            add_counters(&mut t, s, "-1/-1", 2);
            pay(&mut t, P0, "1W");
            on_bears(&mut t, s, "indestructible", (0, 0), &[K::Indestructible]);
            assert_eq!(t.counters(s, "-1/-1"), 1);
        }),
        ("Sandals of Abdallah", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sandals of Abdallah");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "islandwalk", &[Entity::Object(b)]).unwrap();
            creatures_offered(&t, P0, b);
            t.resolve_all();
            assert_eq!(walks(&t, b), vec!["islandwalk"]);
            // When that creature dies this turn, destroy the Sandals.
            t.lands(P1, "Mountain", 1);
            let bolt = t.hand(P1, "Lightning Bolt");
            t.cast(P1, bolt).target(b).go();
            t.resolve_all();
            assert!(!t.on_battlefield(b));
            assert!(t.in_graveyard(P0, "Sandals of Abdallah"));
        }),
        ("Stirring Bard", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stirring Bard");
            on_bears(&mut t, s, "menace", (0, 0), &[K::Menace, K::Haste]);
        }),
        ("Tower of the Magistrate", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tower of the Magistrate");
            pay(&mut t, P0, "1");
            on_bears_and(&mut t, s, "protection", (0, 0), &[K::Protection], |t, b| {
                protection(t, b, &["Ornithopter"], &["Raging Goblin"]);
            });
        }),
        ("Crimson Acolyte", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crimson Acolyte");
            pay(&mut t, P0, "W");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "protection", &[Entity::Object(b)]).unwrap();
            t.resolve_all();
            t.lands(P1, "Mountain", 1);
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(P0).go();
            let c = target_choices(&t, P1).pop().unwrap();
            assert!(!c.contains(&Entity::Object(b)), "protection from red");
            t.resolve_all();
            protection(&mut t, b, &["Raging Goblin"], &["Grizzly Bears"]);
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Protection));
        }),
        ("Pale Wayfarer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pale Wayfarer");
            t.g.tap(s);
            pay(&mut t, P0, "2WW");
            let g = t.battlefield(P1, "Hill Giant");
            // The creature's controller (P1) chooses the color: red.
            option(&mut t, P1, 3);
            act(&mut t, P0, s, "protection", &[Entity::Object(g)]).unwrap();
            assert!(!t.obj_now(s).tapped, "{{Q}}");
            t.resolve_all();
            assert!(options_asked(&t, P0).is_empty(), "P0 didn't choose");
            assert_eq!(options_asked(&t, P1).len(), 1, "its controller chose");
            protection(&mut t, g, &["Raging Goblin"], &["Savannah Lions"]);
            next_turn(&mut t);
            assert!(!t.obj_now(g).has_keyword(K::Protection));
        }),
        ("Stormscape Master", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stormscape Master");
            pay(&mut t, P0, "WW");
            color(&mut t, P0, mtg_engine::mana::ManaType::B);
            on_bears_and(&mut t, s, "protection", (0, 0), &[K::Protection], |t, b| {
                protection(t, b, &["Drudge Skeletons"], &["Raging Goblin"]);
            });
        }),
        ("Spirit en-Dal", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Spirit en-Dal");
            pay(&mut t, P0, "1W");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "forecast", &[Entity::Object(b)]).is_err(),
                "main phase"
            );
            t.clear_answers();
            t.set_step(P0, Step::Upkeep);
            target_effect(&mut t, P0, s, "forecast", b, (0, 0), &[K::Shadow]);
            assert!(t.in_hand(P0, "Spirit en-Dal"), "revealed, not discarded");
        }),
        ("Dauthi Trapper", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dauthi Trapper");
            on_wurm(&mut t, s, "shadow", (0, 0), &[K::Shadow]);
        }),
        ("Restless Bones", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Restless Bones");
            pay(&mut t, P0, "3B");
            on_bears_and(&mut t, s, "swampwalk", (0, 0), &[K::Landwalk], |t, b| {
                assert_eq!(walks(t, b), vec!["swampwalk"]);
            });
        }),
        ("Greenbelt Guardian", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Greenbelt Guardian");
            pay(&mut t, P0, "G");
            on_bears(&mut t, s, "trample", (0, 0), &[K::Trample]);
        }),
        ("Serra Paladin", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Serra Paladin");
            pay(&mut t, P0, "1WW");
            on_bears(&mut t, s, "vigilance", (0, 0), &[K::Vigilance]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg1a_target_creature_pumps() {
    cr!("602.2", "115.1", "611.2a", "514.2", "611.2b");
    let rows: &[Row] = &[
        ("Civic Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Civic Guildmage");
            pay(&mut t, P0, "G");
            on_bears(&mut t, s, "+0/+1", (0, 1), &[]);
        }),
        ("Scale of Chiss-Goria", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scale of Chiss-Goria");
            on_bears(&mut t, s, "+0/+1", (0, 1), &[]);
        }),
        ("Spirit Shield", || {
            while_tapped("Spirit Shield", "2", (0, 2))
        }),
        ("Tawnos's Weaponry", || {
            while_tapped("Tawnos's Weaponry", "2", (1, 1))
        }),
        ("Flowstone Armor", || {
            while_tapped("Flowstone Armor", "3", (1, -1))
        }),
        ("Zelyon Sword", || while_tapped("Zelyon Sword", "3", (2, 0))),
        ("Pang Tong, \"Young Phoenix\"", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pang Tong, \"Young Phoenix\"");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                act(&mut t, P0, s, "+0/+2", &[Entity::Object(b)]).is_err(),
                "your turn"
            );
            t.clear_answers();
            t.set_step(P0, Step::PrecombatMain);
            target_effect(&mut t, P0, s, "+0/+2", b, (0, 2), &[]);
        }),
        ("Shield Mate", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shield Mate");
            on_bears(&mut t, s, "+0/+4", (0, 4), &[]);
            assert!(t.in_graveyard(P0, "Shield Mate"));
        }),
        ("Tooth of Chiss-Goria", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tooth of Chiss-Goria");
            on_bears(&mut t, s, "+1/+0", (1, 0), &[]);
        }),
        ("Starnheim Memento", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Starnheim Memento");
            pay(&mut t, P0, "1W");
            on_bears(&mut t, s, "+1/+1", (1, 1), &[K::Flying]);
        }),
        ("Power Matrix", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Power Matrix");
            on_bears(
                &mut t,
                s,
                "+1/+1",
                (1, 1),
                &[K::Flying, K::FirstStrike, K::Trample],
            );
        }),
        ("Korozda Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Korozda Guildmage");
            pay(&mut t, P0, "1BG");
            on_bears(&mut t, s, "intimidate", (1, 1), &[K::Intimidate]);
        }),
        ("Skarrg, the Rage Pits", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skarrg, the Rage Pits");
            pay(&mut t, P0, "RG");
            on_bears(&mut t, s, "trample", (1, 1), &[K::Trample]);
        }),
        ("Power Armor", || {
            ruling!(
                "Power Armor",
                "count the number of basic land types among lands you control, not how many lands"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Power Armor");
            pay(&mut t, P0, "3");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Watery Grave");
            t.battlefield(P1, "Mountain");
            // Basic land types among lands you control: Forest, Island, Swamp.
            on_bears(&mut t, s, "basic land type", (3, 3), &[]);
        }),
        ("Sustenance", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sustenance");
            pay(&mut t, P0, "1");
            let l = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(l)]);
            on_bears(&mut t, s, "+1/+1", (1, 1), &[]);
            assert!(!t.on_battlefield(l));
        }),
        ("Revelsong Horn", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Revelsong Horn");
            pay(&mut t, P0, "1");
            let e = t.battlefield(P0, "Elvish Mystic");
            t.answer_choose(P0, &[Entity::Object(e)]);
            on_bears(&mut t, s, "+1/+1", (1, 1), &[]);
            assert!(t.obj_now(e).tapped);
        }),
        ("Brave-Kin Duo", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brave-Kin Duo");
            pay(&mut t, P0, "1");
            on_bears(&mut t, s, "+1/+1", (1, 1), &[]);
        }),
        ("Flowstone Channeler", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flowstone Channeler");
            pay(&mut t, P0, "1R");
            t.hand(P0, "Forest");
            on_wurm(&mut t, s, "+1/-1", (1, -1), &[K::Haste]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Flowstone Overseer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flowstone Overseer");
            pay(&mut t, P0, "RR");
            on_wurm(&mut t, s, "+1/-1", (1, -1), &[]);
        }),
    ];
    run_rows(rows);
}

/// Queues `p`'s choice of X.
fn x(t: &mut TestGame, p: PlayerId, n: i64) {
    t.answer(p, DecisionKind::X, mtg_engine::decision::Answer::Number(n));
}

/// Fills `p`'s graveyard with `n` cards (for threshold).
fn yard(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.graveyard(p, "Doom Blade");
    }
}

#[test]
fn vg1a_target_creature_pumps_2() {
    cr!("602.2", "115.1", "611.2a", "514.2", "602.1b", "107.3a", "606.3", "606.4", "606.6");
    let rows: &[Row] = &[
        ("Vivien, Nature's Avenger", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vivien, Nature's Avenger");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "-6:", &[Entity::Object(b)]).is_err(),
                "loyalty 3"
            );
            t.clear_answers();
            add_counters(&mut t, s, "loyalty", 4);
            target_effect(&mut t, P0, s, "-6:", b, (10, 10), &[K::Trample]);
            assert_eq!(t.counters(s, "loyalty"), 1);
        }),
        ("The Royal Scions", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Royal Scions");
            on_bears(&mut t, s, "+2/+0", (2, 0), &[K::FirstStrike, K::Trample]);
            assert_eq!(t.counters(s, "loyalty"), 6);
        }),
        ("Slayers' Stronghold", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slayers' Stronghold");
            pay(&mut t, P0, "RW");
            on_bears(&mut t, s, "+2/+0", (2, 0), &[K::Vigilance, K::Haste]);
        }),
        ("Agent of Shauku", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Agent of Shauku");
            pay(&mut t, P0, "1B");
            let l = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(l)]);
            on_bears(&mut t, s, "+2/+0", (2, 0), &[]);
            assert!(!t.on_battlefield(l));
        }),
        ("Budoka Pupil // Ichiga, Who Topples Oaks", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Budoka Pupil");
            assert!(mtg_engine::flip::flip(&mut t.g, s));
            t.g.recompute();
            add_counters(&mut t, s, "ki", 2);
            on_wurm(&mut t, s, "+2/+2", (2, 2), &[]);
            assert_eq!(t.counters(s, "ki"), 1);
        }),
        ("Elven Lyre", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elven Lyre");
            pay(&mut t, P0, "1");
            on_bears(&mut t, s, "+2/+2", (2, 2), &[]);
            assert!(t.in_graveyard(P0, "Elven Lyre"));
        }),
        ("Coral Helm", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Coral Helm");
            pay(&mut t, P0, "3");
            t.hand(P0, "Forest");
            on_bears(&mut t, s, "+2/+2", (2, 2), &[]);
            assert!(t.in_graveyard(P0, "Forest") && t.hand_size(P0) == 0);
        }),
        ("Deepwood Drummer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deepwood Drummer");
            pay(&mut t, P0, "G");
            t.hand(P0, "Forest");
            on_bears(&mut t, s, "+2/+2", (2, 2), &[]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Predation Steward", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Predation Steward");
            add_counters(&mut t, s, "oil", 2);
            pay(&mut t, P0, "2G");
            on_bears(&mut t, s, "+2/+2", (2, 2), &[]);
            assert_eq!(t.counters(s, "oil"), 1);
        }),
        ("Stern Marshal", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stern Marshal");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::DeclareAttackers);
            assert!(
                act(&mut t, P0, s, "+2/+2", &[Entity::Object(b)]).is_err(),
                "after attackers are declared"
            );
            t.clear_answers();
            t.set_step(P0, Step::BeginningOfCombat);
            target_effect(&mut t, P0, s, "+2/+2", b, (2, 2), &[]);
        }),
        ("Drooling Groodion", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drooling Groodion");
            pay(&mut t, P0, "2BG");
            let fodder = t.battlefield(P0, "Elvish Mystic");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_choose(P0, &[Entity::Object(fodder)]);
            act(
                &mut t,
                P0,
                s,
                "+2/+2",
                &[Entity::Object(b), Entity::Object(w)],
            )
            .unwrap();
            assert!(!t.on_battlefield(fodder));
            t.resolve_all();
            assert_eq!(t.pt(b), (4, 4));
            assert_eq!(t.pt(w), (4, 2), "another target creature gets -2/-2");
            next_turn(&mut t);
            assert_eq!((t.pt(b), t.pt(w)), ((2, 2), (6, 4)));
        }),
        ("Kjeldoran Elite Guard", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kjeldoran Elite Guard");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "+2/+2", &[Entity::Object(b)]).is_err(),
                "not in combat"
            );
            t.clear_answers();
            t.set_step(P0, Step::BeginningOfCombat);
            act(&mut t, P0, s, "+2/+2", &[Entity::Object(b)]).unwrap();
            creatures_offered(&t, P0, b);
            t.resolve_all();
            assert_eq!(t.pt(b), (4, 4));
            // When that creature leaves the battlefield this turn, sacrifice the Guard.
            t.lands(P1, "Swamp", 2);
            let db = t.hand(P1, "Doom Blade");
            t.cast(P1, db).target(b).go();
            t.resolve_all();
            assert!(!t.on_battlefield(b));
            assert!(t.in_graveyard(P0, "Kjeldoran Elite Guard"));
        }),
        ("Trigon of Rage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trigon of Rage");
            pay(&mut t, P0, "2");
            assert!(
                act(&mut t, P0, s, "+3/+0", &[]).is_err(),
                "no charge counter"
            );
            t.clear_answers();
            add_counters(&mut t, s, "charge", 1);
            on_bears(&mut t, s, "+3/+0", (3, 0), &[]);
            assert_eq!(t.counters(s, "charge"), 0);
        }),
        ("Ironhoof Boar", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Ironhoof Boar");
            pay(&mut t, P0, "1R");
            on_bears(&mut t, s, "+3/+1", (3, 1), &[K::Trample]);
            assert!(t.in_graveyard(P0, "Ironhoof Boar"));
        }),
        ("Elspeth, Knight-Errant", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elspeth, Knight-Errant");
            on_bears_and(&mut t, s, "+3/+3", (3, 3), &[K::Flying], |t, _| {
                let s = t.named_on_battlefield("Elspeth, Knight-Errant")[0];
                assert!(
                    act(t, P0, s, "soldier", &[]).is_err(),
                    "one loyalty ability of a permanent each turn"
                );
                t.clear_answers();
            });
            assert_eq!(t.counters(s, "loyalty"), 5);
        }),
        ("Llanowar Augur", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Llanowar Augur");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "+3/+3", &[Entity::Object(b)]).is_err(),
                "not upkeep"
            );
            t.clear_answers();
            t.set_step(P0, Step::Upkeep);
            target_effect(&mut t, P0, s, "+3/+3", b, (3, 3), &[K::Trample]);
            assert!(t.in_graveyard(P0, "Llanowar Augur"));
        }),
        ("Ambush Commander", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ambush Commander");
            pay(&mut t, P0, "1G");
            let e = t.battlefield(P0, "Elvish Mystic");
            t.answer_choose(P0, &[Entity::Object(e)]);
            on_wurm(&mut t, s, "+3/+3", (3, 3), &[]);
            assert!(!t.on_battlefield(e) && t.on_battlefield(s));
        }),
        ("Centaur Garden", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Centaur Garden");
            pay(&mut t, P0, "G");
            yard(&mut t, P0, 6);
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "+3/+3", &[Entity::Object(b)]).is_err(),
                "six cards"
            );
            t.clear_answers();
            yard(&mut t, P0, 1);
            target_effect(&mut t, P0, s, "+3/+3", b, (3, 3), &[]);
            assert!(t.in_graveyard(P0, "Centaur Garden"));
        }),
        ("Seedcradle Witch", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seedcradle Witch");
            pay(&mut t, P0, "2GW");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            act(&mut t, P0, s, "+3/+3", &[Entity::Object(b)]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(b), (5, 5));
            assert!(!t.obj_now(b).tapped, "untap that creature");
        }),
        ("Ghost-Lit Nourisher", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Ghost-Lit Nourisher");
            pay(&mut t, P0, "3G");
            on_bears(&mut t, s, "+4/+4", (4, 4), &[]);
            assert!(t.in_graveyard(P0, "Ghost-Lit Nourisher"));
        }),
        ("Ixalli's Keeper", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ixalli's Keeper");
            pay(&mut t, P0, "7G");
            on_bears(&mut t, s, "+5/+5", (5, 5), &[K::Trample]);
            assert!(t.in_graveyard(P0, "Ixalli's Keeper"));
        }),
        ("Nissa, Genesis Mage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nissa, Genesis Mage");
            on_bears(&mut t, s, "+5/+5", (5, 5), &[]);
            assert_eq!(t.counters(s, "loyalty"), 2);
        }),
        ("Kessig Wolf Run", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kessig Wolf Run");
            let l = pay(&mut t, P0, "2RG");
            x(&mut t, P0, 2);
            on_bears(&mut t, s, "+x/+0", (2, 0), &[K::Trample]);
            assert!(all_tapped(&t, &l));
        }),
        ("Wine of Blood and Iron", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wine of Blood and Iron");
            pay(&mut t, P0, "4");
            on_wurm(&mut t, s, "+x/+0", (6, 0), &[]);
            assert!(
                t.in_graveyard(P0, "Wine of Blood and Iron"),
                "sacrificed at end step"
            );
        }),
        ("Pia, Determined Rebuilder", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pia, Determined Rebuilder");
            pay(&mut t, P0, "5R");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Memnite");
            on_bears(&mut t, s, "+x/+0", (2, 0), &[]);
        }),
        ("Cackling Witch", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cackling Witch");
            pay(&mut t, P0, "3B");
            t.hand(P0, "Forest");
            x(&mut t, P0, 3);
            on_bears(&mut t, s, "+x/+0", (3, 0), &[]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Secluded Starforge", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Secluded Starforge");
            pay(&mut t, P0, "2");
            let a = t.battlefield(P0, "Ornithopter");
            let b2 = t.battlefield(P0, "Memnite");
            x(&mut t, P0, 2);
            t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b2)]);
            on_bears(&mut t, s, "+x/+0", (2, 0), &[]);
            assert!(t.obj_now(a).tapped && t.obj_now(b2).tapped);
        }),
        ("Basilisk Gate", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Basilisk Gate");
            pay(&mut t, P0, "2");
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Gruul Guildgate");
            on_bears(&mut t, s, "+x/+x", (2, 2), &[]);
        }),
        ("Viridian Lorebearers", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Viridian Lorebearers");
            pay(&mut t, P0, "3G");
            t.battlefield(P1, "Ornithopter");
            t.battlefield(P1, "Mind Stone");
            t.battlefield(P0, "Memnite");
            on_bears(&mut t, s, "+x/+x", (2, 2), &[]);
        }),
        ("War Dance", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "War Dance");
            add_counters(&mut t, s, "verse", 3);
            on_bears(&mut t, s, "+x/+x", (3, 3), &[]);
            assert!(t.in_graveyard(P0, "War Dance"));
        }),
        ("Auriok Bladewarden", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Auriok Bladewarden");
            add_counters(&mut t, s, "+1/+1", 1);
            on_bears(&mut t, s, "+x/+x", (2, 2), &[]);
        }),
        ("Ghosts of the Damned", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ghosts of the Damned");
            on_wurm(&mut t, s, "-1/-0", (-1, 0), &[]);
        }),
        ("Kuro, Pitlord", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kuro, Pitlord");
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert_eq!(t.life(P0), 19);
        }),
        ("Deathspore Thallid", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deathspore Thallid");
            t.lands(P0, "Forest", 2);
            let m = t.hand(P0, "Saproling Migration");
            t.answer(
                P0,
                DecisionKind::OptionalCost,
                mtg_engine::decision::Answer::Bool(false),
            );
            t.cast(P0, m).go();
            t.resolve_all();
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert_eq!(
                super::structure_seed_common::count_subtype(&t, P0, "Saproling"),
                1
            );
        }),
        ("Phyrexian Plaguelord", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Phyrexian Plaguelord");
            let e = t.battlefield(P0, "Elvish Mystic");
            t.answer_choose(P0, &[Entity::Object(e)]);
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert!(!t.on_battlefield(e) && t.on_battlefield(s));
        }),
        ("Scuttling Death", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scuttling Death");
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert!(t.in_graveyard(P0, "Scuttling Death"));
        }),
        ("Korozda Gorgon", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Korozda Gorgon");
            pay(&mut t, P0, "2");
            let e = t.battlefield(P0, "Elvish Mystic");
            add_counters(&mut t, e, "+1/+1", 1);
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert_eq!(t.counters(e, "+1/+1"), 0);
        }),
        ("Drakestown Forgotten", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drakestown Forgotten");
            add_counters(&mut t, s, "+1/+1", 2);
            pay(&mut t, P0, "2B");
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert_eq!(t.counters(s, "+1/+1"), 1);
        }),
        ("Nim Replica", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nim Replica");
            pay(&mut t, P0, "2B");
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert!(t.in_graveyard(P0, "Nim Replica"));
        }),
        ("Plague Witch", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Plague Witch");
            pay(&mut t, P0, "B");
            t.hand(P0, "Forest");
            on_wurm(&mut t, s, "-1/-1", (-1, -1), &[]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Cabal Trainee", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Trainee");
            on_wurm(&mut t, s, "-2/-0", (-2, 0), &[]);
            assert!(t.in_graveyard(P0, "Cabal Trainee"));
        }),
        ("Merrow Grimeblotter", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Merrow Grimeblotter");
            t.g.tap(s);
            pay(&mut t, P0, "1B");
            on_wurm(&mut t, s, "-2/-0", (-2, 0), &[]);
        }),
        ("Harvester of Misery", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Harvester of Misery");
            pay(&mut t, P0, "1B");
            on_wurm(&mut t, s, "-2/-2", (-2, -2), &[]);
            assert!(t.in_graveyard(P0, "Harvester of Misery"));
        }),
        ("Cabal Patriarch", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Patriarch");
            pay(&mut t, P0, "2B");
            t.graveyard(P0, "Doom Blade");
            let w = t.battlefield(P1, "Craw Wurm");
            assert!(
                act(&mut t, P0, s, "exile a creature card", &[Entity::Object(w)]).is_err(),
                "no creature card in your graveyard"
            );
            t.clear_answers();
            t.graveyard(P0, "Grizzly Bears");
            target_effect(&mut t, P0, s, "exile a creature card", w, (-2, -2), &[]);
            assert!(t.in_exile("Grizzly Bears"));
        }),
        ("Rakdos Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rakdos Guildmage");
            pay(&mut t, P0, "3B");
            t.hand(P0, "Forest");
            on_wurm(&mut t, s, "-2/-2", (-2, -2), &[]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Gnarlbark Elm", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gnarlbark Elm");
            add_counters(&mut t, s, "-1/-1", 2);
            pay(&mut t, P0, "2B");
            on_wurm(&mut t, s, "-2/-2", (-2, -2), &[]);
            assert_eq!(t.counters(s, "-1/-1"), 0);
            assert_eq!(t.pt(s), (3, 4));
        }),
        ("Cabal Torturer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Torturer");
            pay(&mut t, P0, "3BB");
            yard(&mut t, P0, 7);
            on_wurm(&mut t, s, "seven or more", (-2, -2), &[]);
        }),
        ("Cabal Pit", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Pit");
            pay(&mut t, P0, "B");
            yard(&mut t, P0, 7);
            on_wurm(&mut t, s, "-2/-2", (-2, -2), &[]);
            assert!(t.in_graveyard(P0, "Cabal Pit"));
        }),
        ("Bog Naughty", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bog Naughty");
            pay(&mut t, P0, "2B");
            let f = t.battlefield(P0, "Vegetation Abomination");
            on_wurm(&mut t, s, "-3/-3", (-3, -3), &[]);
            assert!(!t.on_battlefield(f), "sacrificed a Food");
        }),
        ("Bloodtallow Candle", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodtallow Candle");
            pay(&mut t, P0, "6");
            let w = t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "-5/-5", &[Entity::Object(w)]).unwrap();
            creatures_offered(&t, P0, w);
            assert!(t.in_graveyard(P0, "Bloodtallow Candle"));
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Craw Wurm"), "-5/-5 kills a 6/4");
        }),
        ("Belbe's Armor", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Belbe's Armor");
            pay(&mut t, P0, "2");
            x(&mut t, P0, 2);
            on_wurm(&mut t, s, "-x/+x", (-2, 2), &[]);
        }),
        ("Bloodthirsty Ogre", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodthirsty Ogre");
            add_counters(&mut t, s, "devotion", 2);
            let w = t.battlefield(P1, "Craw Wurm");
            assert!(
                act(&mut t, P0, s, "-x/-x", &[Entity::Object(w)]).is_err(),
                "no Demon"
            );
            t.clear_answers();
            t.battlefield(P0, "Kuro, Pitlord");
            target_effect(&mut t, P0, s, "-x/-x", w, (-2, -2), &[]);
        }),
        ("Skullmane Baku", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skullmane Baku");
            add_counters(&mut t, s, "ki", 3);
            pay(&mut t, P0, "1");
            x(&mut t, P0, 2);
            on_wurm(&mut t, s, "-x/-x", (-2, -2), &[]);
            assert_eq!(t.counters(s, "ki"), 1);
        }),
        ("Infused Arrows", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Infused Arrows");
            add_counters(&mut t, s, "charge", 3);
            x(&mut t, P0, 3);
            on_wurm(&mut t, s, "-x/-x", (-3, -3), &[]);
            assert_eq!(t.counters(s, "charge"), 0);
        }),
        ("Necropolis Fiend", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Necropolis Fiend");
            pay(&mut t, P0, "2");
            yard(&mut t, P0, 3);
            x(&mut t, P0, 2);
            on_wurm(&mut t, s, "-x/-x", (-2, -2), &[]);
            assert_eq!(t.graveyard_size(P0), 1, "exiled two");
        }),
        ("Grim Hireling", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grim Hireling");
            pay(&mut t, P0, "B");
            let a = t.battlefield(P0, "Glittering Stockpile");
            let b2 = t.battlefield(P0, "Glittering Stockpile");
            x(&mut t, P0, 2);
            t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b2)]);
            on_wurm(&mut t, s, "-x/-x", (-2, -2), &[]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b2));
        }),
    ];
    run_rows(rows);
}
