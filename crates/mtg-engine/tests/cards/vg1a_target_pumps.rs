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
    let b = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    target_effect(t, P0, src, text, b, d, kws);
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
    cr!("602.2", "115.1", "611.2a", "514.2");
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
            on_bears(&mut t, s, "forestwalk", (0, 0), &[K::Landwalk]);
        }),
        ("Scarwood Hag", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scarwood Hag");
            pay(&mut t, P0, "GGGG");
            on_bears(&mut t, s, "gains forestwalk", (0, 0), &[K::Landwalk]);
        }),
        ("Weatherseed Elf", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Weatherseed Elf");
            on_bears(&mut t, s, "forestwalk", (0, 0), &[K::Landwalk]);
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
            assert!(t.obj_now(b).has_keyword(K::Landwalk));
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
            on_bears(&mut t, s, "protection", (0, 0), &[K::Protection]);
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
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Protection));
        }),
        ("Pale Wayfarer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pale Wayfarer");
            t.g.tap(s);
            pay(&mut t, P0, "2WW");
            let g = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "protection", &[Entity::Object(g)]).unwrap();
            assert!(!t.obj_now(s).tapped, "{{Q}}");
            t.resolve_all();
            assert!(
                t.obj_now(g).has_keyword(K::Protection),
                "its controller chose a color"
            );
            next_turn(&mut t);
            assert!(!t.obj_now(g).has_keyword(K::Protection));
        }),
        ("Stormscape Master", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stormscape Master");
            pay(&mut t, P0, "WW");
            on_bears(&mut t, s, "protection", (0, 0), &[K::Protection]);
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
            on_bears(&mut t, s, "swampwalk", (0, 0), &[K::Landwalk]);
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
