//! verified-gap-2 (chunk A): activated abilities of a creature that pump or grant
//! keywords to itself ("~ gets +N/+M and gains <keyword> until end of turn"), one row per
//! real card, over their costs (sacrificing a kind of permanent, tapping untapped
//! creatures of a type, energy, {0}), activation restrictions ("Activate only once each
//! turn", "only as a sorcery", "only if ~ is blocked", delirium, formidable), amounts
//! that count something (lands, cards in hand, basic land types, the sacrificed
//! creature's power or enchantment's mana value), reveal-and-check abilities, and riders
//! (can attack as though it didn't have defender, can't be blocked, sacrifice it at the
//! next end step, tap it). Each row checks the cost was paid, the effect, and its end
//! (CR 602.2, 118.3, 611.2a, 514.2).

use super::vg1b_common::last_offered;
use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A creature with defender that an effect lets attack this turn: it couldn't before.
fn attacks_despite_defender(t: &mut TestGame, src: ObjectId, text: &str, d: (i32, i32)) {
    assert!(t.obj_now(src).has_keyword(K::Defender));
    assert!(!t.g.can_attack(src), "defender");
    let before = t.pt(src);
    act(t, P0, src, text, &[]).expect("activating");
    t.resolve_all();
    assert_eq!(t.pt(src), (before.0 + d.0, before.1 + d.1));
    assert!(
        t.g.can_attack(src),
        "can attack as though it didn't have defender"
    );
}

#[test]
fn vg2a_self_pumps_with_keywords() {
    cr!("602.2", "118.3", "611.2a", "514.2");
    let rows: &[Row] = &[
        ("Mistform Stalker", || {
            // "{2}{U}{U}: ~ gets +2/+2 and gains flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mistform Stalker");
            let l = pay(&mut t, P0, "2UU");
            pump_self(&mut t, s, "flying", (2, 2), &[K::Flying]);
            assert!(all_tapped(&t, &l));
        }),
        ("Glintwing Invoker", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glintwing Invoker");
            pay(&mut t, P0, "6U");
            assert!(
                refused(&mut t, P0, s, "flying", &[]),
                "{{7}}{{U}} needs eight"
            );
            pay(&mut t, P0, "1");
            pump_self(&mut t, s, "flying", (3, 3), &[K::Flying]);
        }),
        ("Miner's Bane", || {
            // "{2}{R}: ~ gets +1/+0 and gains trample until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Miner's Bane");
            pay(&mut t, P0, "2R");
            pump_self(&mut t, s, "trample", (1, 0), &[K::Trample]);
        }),
        ("Firehoof Cavalry", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Firehoof Cavalry");
            pay(&mut t, P0, "3R");
            pump_self(&mut t, s, "trample", (2, 0), &[K::Trample]);
        }),
        ("Knight of the Ebon Legion", || {
            // "{2}{B}: ~ gets +3/+3 and gains deathtouch until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Knight of the Ebon Legion");
            pay(&mut t, P0, "2B");
            pump_self(&mut t, s, "deathtouch", (3, 3), &[K::Deathtouch]);
        }),
        ("Fangblade Brigand // Fangblade Eviscerator", || {
            // "{1}{R}: ~ gets +1/+0 and gains first strike until end of turn." No spells
            // were cast this turn, so it's night next turn and it becomes a 4/5 Fangblade
            // Eviscerator (daybound, CR 702.145): without the pump or first strike.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fangblade Brigand");
            pay(&mut t, P0, "1R");
            act(&mut t, P0, s, "first strike", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 4));
            assert!(t.obj_now(s).has_keyword(K::FirstStrike));
            next_turn(&mut t);
            assert_eq!(t.obj_now(s).chars.name, "Fangblade Eviscerator");
            assert_eq!(t.pt(s), (4, 5), "the pump ended");
            assert!(!t.obj_now(s).has_keyword(K::FirstStrike));
        }),
        ("Flowstone Thopter", || {
            // "{1}: ~ gets +1/-1 and gains flying until end of turn." (it has no flying
            // of its own)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flowstone Thopter");
            pay(&mut t, P0, "1");
            pump_self(&mut t, s, "+1/-1", (1, -1), &[K::Flying]);
        }),
        ("Hopping Automaton", || {
            // "{0}: ~ gets -1/-1 and gains flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hopping Automaton");
            pump_self(&mut t, s, "flying", (-1, -1), &[K::Flying]);
        }),
        ("Leaping Lizard", || {
            // "{1}{G}: ~ gets -0/-1 and gains flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Leaping Lizard");
            pay(&mut t, P0, "1G");
            pump_self(&mut t, s, "flying", (0, -1), &[K::Flying]);
        }),
        ("Hyalopterous Lemure", || {
            // "{0}: ~ gets -1/-0 and gains flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hyalopterous Lemure");
            pump_self(&mut t, s, "flying", (-1, 0), &[K::Flying]);
        }),
        ("Viscid Lemures", || {
            // "{0}: ~ gets -1/-0 and gains swampwalk until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Viscid Lemures");
            pump_self_and(&mut t, s, "swampwalk", (-1, 0), &[K::Landwalk], |t, s| {
                assert_eq!(walks(t, s), vec!["swampwalk"]);
            });
        }),
        ("Veldrane of Sengir", || {
            // "{1}{B}{B}: Veldrane gets -3/-0 and gains forestwalk until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Veldrane of Sengir");
            pay(&mut t, P0, "1BB");
            pump_self_and(&mut t, s, "forestwalk", (-3, 0), &[K::Landwalk], |t, s| {
                assert_eq!(walks(t, s), vec!["forestwalk"]);
            });
        }),
        ("Xathrid Slyblade", || {
            // "{3}{B}: Until end of turn, ~ loses hexproof and gains first strike and
            // deathtouch."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Xathrid Slyblade");
            pay(&mut t, P0, "3B");
            assert!(t.obj_now(s).has_keyword(K::Hexproof));
            pump_self_and(
                &mut t,
                s,
                "deathtouch",
                (0, 0),
                &[K::FirstStrike, K::Deathtouch],
                |t, s| assert!(!t.obj_now(s).has_keyword(K::Hexproof), "loses hexproof"),
            );
            assert!(t.obj_now(s).has_keyword(K::Hexproof), "until end of turn");
        }),
        ("Lightning Wolf", || {
            // "{1}{R}: ~ gains first strike until end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lightning Wolf");
            pay(&mut t, P0, "1R");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(refused(&mut t, P0, s, "first strike", &[]), "sorcery");
            t.set_step(P0, Step::PrecombatMain);
            pump_self(&mut t, s, "first strike", (0, 0), &[K::FirstStrike]);
        }),
        ("Dire Wolf Prowler", || {
            // "{1}{G}: ~ gets +2/+2 and gains haste until end of turn. Activate only once
            // each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield_sick(P0, "Dire Wolf Prowler");
            pay(&mut t, P0, "1G1G");
            act(&mut t, P0, s, "haste", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 4));
            assert!(t.obj_now(s).has_keyword(K::Haste) && t.g.can_attack(s));
            assert!(refused(&mut t, P0, s, "haste", &[]), "once each turn");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 2));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_self_pumps_with_sacrifice_and_tap_costs() {
    cr!("602.2", "118.3", "611.2a", "514.2", "701.21a", "602.5");
    let rows: &[Row] = &[
        ("Megatog", || {
            // "Sacrifice an artifact: ~ gets +3/+3 and gains trample until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Megatog");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "trample", &[]), "no artifact");
            let a = t.battlefield(P0, "Mind Stone");
            pump_self(&mut t, s, "trample", (3, 3), &[K::Trample]);
            assert!(!t.on_battlefield(a) && t.on_battlefield(b));
        }),
        ("Krark-Clan Grunt", || {
            // "Sacrifice an artifact: ~ gets +1/+0 and gains first strike until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krark-Clan Grunt");
            let theirs = t.battlefield(P1, "Mind Stone");
            assert!(refused(&mut t, P0, s, "first strike", &[]), "only yours");
            let a = t.battlefield(P0, "Ornithopter");
            pump_self(&mut t, s, "first strike", (1, 0), &[K::FirstStrike]);
            assert!(!t.on_battlefield(a) && t.on_battlefield(theirs));
        }),
        ("Dai Li Censor", || {
            // "{1}, Sacrifice another creature: ~ gets +2/+2 until end of turn. Activate
            // only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dai Li Censor");
            pay(&mut t, P0, "1");
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "another creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            let b2 = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "1");
            t.answer_choose(P0, &[Entity::Object(b)]);
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 3));
            assert!(!t.on_battlefield(b) && t.on_battlefield(b2));
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "once each turn");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 1));
        }),
        ("Sepulcher Ghoul", || {
            // "Sacrifice another creature: ~ gets +2/+2 until end of turn. Activate only
            // once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sepulcher Ghoul");
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "another creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(b)]);
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 3));
            assert!(!t.on_battlefield(b));
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "once each turn");
        }),
        ("Cutthroat Centurion", || {
            // "Sacrifice another artifact or creature: ~ gets +2/+2 until end of turn.
            // Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cutthroat Centurion");
            t.battlefield(P0, "Bitter Reunion");
            assert!(
                refused(&mut t, P0, s, "+2/+2", &[]),
                "an enchantment won't do"
            );
            let a = t.battlefield(P0, "Mind Stone");
            t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(a)]);
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 4));
            assert!(!t.on_battlefield(a), "sacrificed the artifact");
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "once each turn");
        }),
        ("Fault Riders", || {
            // "Sacrifice a land: ~ gets +2/+0 and gains first strike until end of turn.
            // Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fault Riders");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Mountain");
            assert!(
                refused(&mut t, P0, s, "first strike", &[]),
                "no land of yours"
            );
            let l = t.battlefield(P0, "Mountain");
            t.battlefield(P0, "Mountain");
            t.answer_choose(P0, &[Entity::Object(l)]);
            act(&mut t, P0, s, "first strike", &[]).unwrap();
            assert!(!t.on_battlefield(l) && t.on_battlefield(b));
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 2));
            assert!(t.obj_now(s).has_keyword(K::FirstStrike));
            assert_eq!(
                t.named_on_battlefield("Mountain").len(),
                2,
                "sacrificed a land"
            );
            assert!(
                refused(&mut t, P0, s, "first strike", &[]),
                "once each turn"
            );
        }),
        ("Thallid Devourer", || {
            // "Sacrifice a Saproling: ~ gets +1/+2 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thallid Devourer");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "+1/+2", &[]), "no Saproling");
            let sap = t.battlefield(P0, "Shroofus Sproutsire");
            pump_self(&mut t, s, "+1/+2", (1, 2), &[]);
            assert!(!t.on_battlefield(sap) && t.on_battlefield(b));
        }),
        ("Clickslither", || {
            // "Sacrifice a Goblin: ~ gets +2/+2 and gains trample until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Clickslither");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "trample", &[]), "no Goblin");
            let g = t.battlefield(P0, "Goblin Hero");
            pump_self(&mut t, s, "trample", (2, 2), &[K::Trample]);
            assert!(!t.on_battlefield(g) && t.on_battlefield(b));
        }),
        ("Seething Pathblazer", || {
            // "Sacrifice an Elemental: ~ gets +2/+0 and gains first strike until end of
            // turn." (it's an Elemental itself: sacrifice the other one)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seething Pathblazer");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, "Water Elemental");
            let theirs = t.battlefield(P1, "Water Elemental");
            t.answer_choose(P0, &[Entity::Object(e)]);
            act(&mut t, P0, s, "first strike", &[]).unwrap();
            let c = last_offered(&t);
            assert!(c.contains(&Entity::Object(e)) && c.contains(&Entity::Object(s)));
            assert!(!c.contains(&Entity::Object(b)) && !c.contains(&Entity::Object(theirs)));
            assert!(!t.on_battlefield(e) && t.on_battlefield(b));
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 2));
            assert!(t.obj_now(s).has_keyword(K::FirstStrike));
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 2));
            assert!(!t.obj_now(s).has_keyword(K::FirstStrike));
        }),
        ("Skophos Warleader", || {
            // "{R}, Sacrifice another creature or an enchantment: ~ gets +1/+0 and gains
            // menace until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skophos Warleader");
            pay(&mut t, P0, "R");
            t.battlefield(P0, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "menace", &[]),
                "an artifact won't do"
            );
            let e = t.battlefield(P0, "Bitter Reunion");
            pump_self(&mut t, s, "menace", (1, 0), &[K::Menace]);
            assert!(!t.on_battlefield(e), "sacrificed the enchantment");
        }),
        ("Popular Egotist", || {
            // "{1}{B}, Sacrifice another creature or enchantment: ~ gains indestructible
            // until end of turn. Tap it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Popular Egotist");
            pay(&mut t, P0, "1B");
            t.battlefield(P0, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "indestructible", &[]),
                "an artifact won't do, nor the Egotist itself"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "indestructible", &[]).unwrap();
            assert!(!t.on_battlefield(b));
            assert!(!t.obj_now(s).tapped, "tapping isn't a cost");
            t.resolve_all();
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
            assert!(t.obj_now(s).tapped, "tapped on resolution");
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Indestructible));
        }),
        ("Prosperity Tycoon", || {
            // "{2}, Sacrifice a token: ~ gains indestructible until end of turn. Tap it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Prosperity Tycoon");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "indestructible", &[]),
                "a nontoken won't do"
            );
            let tok = token(&mut t, P0, "Grizzly Bears");
            act(&mut t, P0, s, "indestructible", &[]).unwrap();
            assert!(!t.on_battlefield(tok) && t.on_battlefield(b));
            t.resolve_all();
            assert!(t.obj_now(s).has_keyword(K::Indestructible) && t.obj_now(s).tapped);
            t.g.destroy(s, None);
            t.settle();
            assert!(t.on_battlefield(s));
        }),
        ("Cloudgoat Ranger", || {
            // "Tap three untapped Kithkin you control: ~ gets +2/+0 and gains flying until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cloudgoat Ranger");
            let k: Vec<_> = (0..2)
                .map(|_| t.battlefield(P0, "Kithkin Shielddare"))
                .collect();
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Kithkin Shielddare");
            assert!(
                refused(&mut t, P0, s, "flying", &[]),
                "two Kithkin of yours"
            );
            let k3 = t.battlefield(P0, "Burrenton Bombardier");
            pump_self(&mut t, s, "flying", (2, 0), &[K::Flying]);
            assert!(all_tapped(&t, &k) && t.obj_now(k3).tapped);
            assert!(!t.obj_now(b).tapped && !t.obj_now(s).tapped);
        }),
        ("Kithkeeper", || {
            // "Tap three untapped creatures you control: ~ gets +3/+0 and gains flying
            // until end of turn." (it may tap itself)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kithkeeper");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Mind Stone");
            assert!(refused(&mut t, P0, s, "flying", &[]), "two creatures");
            let b2 = t.battlefield(P0, "Savannah Lions");
            t.answer_choose(
                P0,
                &[Entity::Object(s), Entity::Object(b), Entity::Object(b2)],
            );
            pump_self(&mut t, s, "flying", (3, 0), &[K::Flying]);
            assert!(t.obj_now(b).tapped && t.obj_now(b2).tapped && t.obj_now(s).tapped);
        }),
        ("Atogatog", || {
            // "Sacrifice an Atog creature: Atogatog gets +X/+X until end of turn, where X
            // is the sacrificed creature's power."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Atogatog");
            let b = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P0, "Thaumatog");
            add_counters(&mut t, a, "+1/+1", 2);
            t.answer_choose(P0, &[Entity::Object(a)]);
            act(&mut t, P0, s, "+x/+x", &[]).unwrap();
            // Atogs only (Atogatog is one too), not the Bears.
            let c = last_offered(&t);
            assert!(c.contains(&Entity::Object(a)) && c.contains(&Entity::Object(s)));
            assert!(!c.contains(&Entity::Object(b)));
            assert!(!t.on_battlefield(a));
            t.resolve_all();
            assert_eq!(t.pt(s), (8, 8), "the sacrificed Atog's power, 3");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (5, 5));
        }),
        ("Demon of Fate's Design", || {
            // "{2}{B}, Sacrifice another enchantment: ~ gets +X/+0 until end of turn, where
            // X is the sacrificed enchantment's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Demon of Fate's Design");
            pay(&mut t, P0, "2B");
            t.battlefield(P0, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "+x/+0", &[]),
                "the Demon is the only enchantment: another one is needed"
            );
            let e = t.battlefield(P0, "Mardu Ascendancy");
            pump_self(&mut t, s, "+x/+0", (3, 0), &[]);
            assert!(!t.on_battlefield(e) && t.on_battlefield(s));
        }),
        ("Hollow Scavenger // Bakery Raid", || {
            // "{1}, Sacrifice a Food: ~ gets +2/+2 until end of turn. Activate only once
            // each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hollow Scavenger");
            pay(&mut t, P0, "11");
            t.battlefield(P0, "Mind Stone");
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "no Food");
            let f = t.battlefield(P0, "Nutrient Block");
            t.battlefield(P0, "Nutrient Block");
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (5, 4));
            assert_eq!(t.named_on_battlefield("Nutrient Block").len(), 1);
            let _ = f;
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "once each turn");
        }),
        ("Reaper of Flight Moonsilver", || {
            // "Delirium — Sacrifice another creature: ~ gets +2/+1 until end of turn.
            // Activate only if there are four or more card types among cards in your
            // graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Reaper of Flight Moonsilver");
            t.battlefield(P0, "Grizzly Bears");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Mind Stone");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Divination");
            assert!(refused(&mut t, P0, s, "+2/+1", &[]), "three card types");
            t.graveyard(P0, "Divination");
            pump_self(&mut t, s, "+2/+1", (2, 1), &[]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_self_pumps_counting() {
    cr!("602.2", "611.2a", "514.2", "305.6");
    let rows: &[Row] = &[
        ("Radha, Heart of Keld", || {
            // "{4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of
            // lands you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Radha, Heart of Keld");
            pay(&mut t, P0, "4RG");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Forest");
            pump_self(&mut t, s, "+x/+x", (7, 7), &[]);
        }),
        ("Kitsune Loreweaver", || {
            // "{1}{W}: ~ gets +0/+X until end of turn, where X is the number of cards in
            // your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kitsune Loreweaver");
            pay(&mut t, P0, "1W");
            for _ in 0..3 {
                t.hand(P0, "Grizzly Bears");
            }
            t.hand(P1, "Grizzly Bears");
            pump_self(&mut t, s, "+0/+x", (0, 3), &[]);
        }),
        ("Sokenzan Spellblade", || {
            // "{1}{R}: ~ gets +X/+0 until end of turn, where X is the number of cards in
            // your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sokenzan Spellblade");
            pay(&mut t, P0, "1R");
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            pump_self(&mut t, s, "+x/+0", (2, 0), &[]);
        }),
        ("Wandering Goblins", || {
            // "Domain — {3}: ~ gets +1/+0 until end of turn for each basic land type among
            // lands you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wandering Goblins");
            t.lands(P0, "Mountain", 2);
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Wastes");
            t.battlefield(P1, "Island");
            pump_self(&mut t, s, "+1/+0", (2, 0), &[]);
        }),
        ("Sunbathing Rootwalla", || {
            // "Domain — {3}{G}: Until end of turn, ~ gets +1/+1 for each basic land type
            // among lands you control. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sunbathing Rootwalla");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 5);
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (5, 5), "three basic land types");
            // Enough untapped mana for a second activation: only the limit stops it.
            t.lands(P0, "Forest", 1);
            t.lands(P0, "Wastes", 3);
            assert!(refused(&mut t, P0, s, "+1/+1", &[]), "once each turn");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 2));
        }),
        ("Radha's Firebrand", || {
            // "Domain — {5}{R}: ~ gets +2/+2 until end of turn. This ability costs {1} less
            // to activate for each basic land type among lands you control. Activate only
            // once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Radha's Firebrand");
            // Mountain, Forest, Island: {5}{R} less {3} is {2}{R}, three lands.
            t.battlefield(P0, "Mountain");
            t.battlefield(P0, "Forest");
            let i = t.battlefield(P0, "Island");
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            assert!(t.obj_now(i).tapped);
            t.resolve_all();
            assert_eq!(t.pt(s), (5, 3));
            // Enough untapped mana ({2}{R}) for a second activation: only the limit
            // stops it.
            t.lands(P0, "Mountain", 3);
            assert!(refused(&mut t, P0, s, "+2/+2", &[]), "once each turn");
        }),
        ("Iron Man Armor", || {
            // "{2}: If ~ isn't a creature, it becomes a 0/0 Construct Hero artifact
            // creature with flying and 'This creature gets +1/+1 for each artifact you
            // control' until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Iron Man Armor");
            pay(&mut t, P0, "2");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "construct", &[]).unwrap();
            t.resolve_all();
            let o = t.obj_now(s);
            assert!(o.is_creature() && o.chars.has_subtype("Construct"));
            assert!(o.has_keyword(K::Flying));
            assert_eq!(t.pt(s), (2, 2), "two artifacts you control");
            next_turn(&mut t);
            assert!(!t.obj_now(s).is_creature());
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_self_pumps_with_riders() {
    cr!("602.2", "611.2a", "514.2", "702.3b", "603.7a", "602.5");
    let rows: &[Row] = &[
        ("Mobile Fort", || {
            // "{3}: ~ gets +3/-1 until end of turn and can attack this turn as though it
            // didn't have defender. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mobile Fort");
            pay(&mut t, P0, "33");
            attacks_despite_defender(&mut t, s, "+3/-1", (3, -1));
            assert!(refused(&mut t, P0, s, "+3/-1", &[]), "once each turn");
            t.attack(&[(s, Entity::Player(P1))], &[]);
            assert_eq!(t.life(P1), 17);
        }),
        ("Walking Wall", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Walking Wall");
            pay(&mut t, P0, "3");
            attacks_despite_defender(&mut t, s, "+3/-1", (3, -1));
            next_turn(&mut t);
            assert_eq!(t.pt(s), (0, 6));
            assert!(!t.g.can_attack(s));
        }),
        ("Roving Keep", || {
            // "{7}: ~ gets +2/+0 and gains trample until end of turn. It can attack this
            // turn as though it didn't have defender."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Roving Keep");
            pay(&mut t, P0, "7");
            attacks_despite_defender(&mut t, s, "trample", (2, 0));
            assert!(t.obj_now(s).has_keyword(K::Trample));
        }),
        ("Hightide Hermit", || {
            // "Pay {E}{E}: ~ can attack this turn as though it didn't have defender."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hightide Hermit");
            set_energy(&mut t, P0, 1);
            assert!(refused(&mut t, P0, s, "defender", &[]), "one energy");
            set_energy(&mut t, P0, 3);
            attacks_despite_defender(&mut t, s, "defender", (0, 0));
            assert_eq!(energy(&t, P0), 1);
        }),
        ("Glade Watcher", || {
            // "Formidable — {G}: ~ can attack this turn as though it didn't have defender.
            // Activate only if creatures you control have total power 8 or greater."
            ruling!(
                "Glade Watcher",
                "Once you activate these abilities, it doesn't matter what happens to the total power of creatures you control."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glade Watcher");
            pay(&mut t, P0, "G");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Craw Wurm");
            assert!(refused(&mut t, P0, s, "defender", &[]), "total power 6");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "defender", &[]).unwrap();
            // The total power drops to 6 before the ability resolves: it still does.
            t.g.destroy(b, None);
            t.resolve_all();
            assert!(
                t.g.can_attack(s),
                "can attack as though it didn't have defender"
            );
        }),
        ("Vectis Agents", || {
            // "{U}{B}: ~ gets -2/-0 until end of turn and can't be blocked this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vectis Agents");
            pay(&mut t, P0, "UB");
            let g = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "-2/-0", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (2, 3));
            t.attack(&[(s, Entity::Player(P1))], &[(g, s)]);
            assert_eq!(t.life(P1), 18, "couldn't be blocked");
        }),
        ("Deathknell Kami", || {
            // "{2}: ~ gets +1/+1 until end of turn. Sacrifice it at the beginning of the
            // next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deathknell Kami");
            pay(&mut t, P0, "22");
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            act(&mut t, P0, s, "+1/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (2, 3));
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(s), "sacrificed at the end step");
        }),
        ("Pyric Salamander", || {
            // "{R}: ~ gets +1/+0 until end of turn. Sacrifice ~ at the beginning of the
            // next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pyric Salamander");
            pay(&mut t, P0, "R");
            act(&mut t, P0, s, "+1/+0", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (2, 1));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(t.on_battlefield(s), "not yet");
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(s), "sacrificed at the end step");
        }),
        ("Cinder Crawler", || {
            // "{R}: ~ gets +1/+0 until end of turn. Activate only if ~ is blocked."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cinder Crawler");
            pay(&mut t, P0, "RR");
            let g = t.battlefield(P1, "Craw Wurm");
            assert!(refused(&mut t, P0, s, "+1/+0", &[]), "not blocked");
            attacking(&mut t, &[s]);
            assert!(
                refused(&mut t, P0, s, "+1/+0", &[]),
                "attacking, not yet blocked"
            );
            t.clear_answers();
            block(&mut t, P1, &[(g, s)]);
            t.advance_to(P0, Step::DeclareBlockers);
            t.resolve_all();
            act(&mut t, P0, s, "+1/+0", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (2, 2));
        }),
        ("Chronatog Totem", || {
            // "{0}: ~ gets +3/+3 until end of turn. You skip your next turn. Activate only
            // once each turn and only if ~ is a creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chronatog Totem");
            pay(&mut t, P0, "1U");
            assert!(refused(&mut t, P0, s, "+3/+3", &[]), "not a creature");
            act(&mut t, P0, s, "atog", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (1, 2));
            act(&mut t, P0, s, "+3/+3", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (4, 5));
            assert!(refused(&mut t, P0, s, "+3/+3", &[]), "once each turn");
            // P0's next turn is skipped: P1 takes two turns in a row.
            t.advance_to(P1, Step::Draw);
            let n = t.g.turn.number;
            t.advance_to_step(Step::Upkeep);
            assert_eq!(t.g.turn.active, P1, "P0 skipped its turn");
            assert!(t.g.turn.number > n, "a later turn");
            assert!(!t.obj_now(s).is_creature(), "the animation and pump ended");
        }),
        ("Multiform Wonder", || {
            // "Pay {E}: ~ gets +2/-2 or -2/+2 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Multiform Wonder");
            set_energy(&mut t, P0, 2);
            option(&mut t, P0, 1);
            act(&mut t, P0, s, "+2/-2", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (1, 5), "-2/+2 chosen");
            option(&mut t, P0, 0);
            act(&mut t, P0, s, "+2/-2", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (3, 3), "then +2/-2");
            assert_eq!(energy(&t, P0), 0);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_reveal_top_card_pumps() {
    cr!("602.2", "701.20a", "611.2a", "514.2", "608.2c");
    // The Deceivers: "{2}: Reveal the top card of your library. If it's a land card, ~
    // gets ... until end of turn. Activate only once each turn."
    fn deceiver(card: &str, d: (i32, i32), kws: &[K]) {
        // A land on top: the pump.
        let mut t = TestGame::new(2);
        let s = t.battlefield(P0, card);
        pay(&mut t, P0, "22");
        t.library_top(P0, "Forest");
        let before = t.pt(s);
        act(&mut t, P0, s, "reveal", &[]).unwrap();
        t.resolve_all();
        assert_eq!(
            t.pt(s),
            (before.0 + d.0, before.1 + d.1),
            "a land: the pump"
        );
        assert!(has_all(&t, s, kws));
        assert!(refused(&mut t, P0, s, "reveal", &[]), "once each turn");
        next_turn(&mut t);
        assert_eq!(t.pt(s), before);
        // A nonland on top: nothing.
        let mut t = TestGame::new(2);
        let s = t.battlefield(P0, card);
        pay(&mut t, P0, "2");
        t.library_top(P0, "Grizzly Bears");
        act(&mut t, P0, s, "reveal", &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.pt(s), before, "not a land");
        assert!(has_none(&t, s, kws));
    }
    let rows: &[Row] = &[
        ("Feral Deceiver", || {
            deceiver("Feral Deceiver", (2, 2), &[K::Trample])
        }),
        ("Brutal Deceiver", || {
            deceiver("Brutal Deceiver", (1, 0), &[K::FirstStrike])
        }),
        ("Callous Deceiver", || {
            deceiver("Callous Deceiver", (1, 0), &[K::Flying])
        }),
        ("Harsh Deceiver", || {
            // "... If it's a land card, untap ~ and it gets +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Harsh Deceiver");
            pay(&mut t, P0, "2");
            t.g.tap(s);
            t.library_top(P0, "Forest");
            act(&mut t, P0, s, "reveal", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (2, 5));
            assert!(!t.obj_now(s).tapped, "untapped");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Harsh Deceiver");
            pay(&mut t, P0, "2");
            t.g.tap(s);
            t.library_top(P0, "Grizzly Bears");
            act(&mut t, P0, s, "reveal", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (1, 4));
            assert!(t.obj_now(s).tapped, "not a land: stays tapped");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_ace_fights_with_itself_after_the_counter() {
    // "Whenever Ace attacks, you may sacrifice an artifact. When you do, put a +1/+1
    // counter on Ace, then it fights up to one target creature defending player
    // controls." "It" is Ace, named just before (CR 608.2c): Ace fights even when no
    // counter could be put on it. Regression (verified-gap-2 review): "it" compiled as
    // whatever the counter instruction affected, so with Solemnity out, no fight.
    cr!("603.12", "701.14a", "608.2c", "101.3");
    super::structure_seed_common::supported("Ace, Fearless Rebel");
    for solemnity in [false, true] {
        let mut t = TestGame::new(2);
        let ace = t.battlefield(P0, "Ace, Fearless Rebel");
        let thopter = t.battlefield(P0, "Ornithopter");
        let bears = t.battlefield(P1, "Grizzly Bears");
        if solemnity {
            // "Counters can't be put on artifacts, creatures, enchantments, or lands."
            t.battlefield(P1, "Solemnity");
        }
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(thopter)]);
        t.answer_targets(P0, &[Entity::Object(bears)]);
        attacking(&mut t, &[ace]);
        assert!(!t.on_battlefield(thopter), "sacrificed the artifact");
        assert!(!t.on_battlefield(bears), "Ace fought the Bears");
        if solemnity {
            assert!(
                !t.on_battlefield(ace),
                "a 2/2 without its counter: both died"
            );
        } else {
            assert_eq!(t.counters(ace, "+1/+1"), 1);
            assert_eq!(t.obj_now(ace).damage, 2, "the 3/3 was dealt 2");
        }
    }
}
