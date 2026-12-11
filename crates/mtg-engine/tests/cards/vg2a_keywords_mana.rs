//! verified-gap-2 (chunk A): keyword abilities whose cost or parameter makes a structure
//! of its own (equip, escape, madness, cumulative upkeep and echo with non-mana costs,
//! warp with {X} or hybrid, blitz, squad and splice with extra costs, devour land,
//! champion of two types, sneak, replicate by tapping a creature, firebending X, enchant
//! with two kinds), and mana abilities whose mana can be spent only on some spells. Each
//! row uses the keyword and checks its cost was paid (with a decoy that can't pay it) and
//! its result (CR 702, 106.6).

use super::vg1b_common::last_offered;
use super::vg2a_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Advances to `p`'s next upkeep, its triggers not yet on the stack.
fn next_upkeep(t: &mut TestGame, p: PlayerId) {
    let other = if p == P0 { P1 } else { P0 };
    if t.g.turn.active == p {
        t.advance_to(other, Step::Upkeep);
    }
    t.advance_to(p, Step::Upkeep);
    t.settle();
}

fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.g.obj(**id);
            o.controller == p && o.is(mtg_engine::types::CardType::Land) && !o.tapped
        })
        .count()
}

fn kw(k: K) -> CastMethod {
    CastMethod::Keyword(k)
}

#[test]
fn vg2a_alternative_and_additional_cast_costs() {
    cr!(
        "702.138a", "702.35a", "702.152a", "702.157a", "702.185a", "702.190a", "702.47a",
        "702.56a", "601.2f"
    );
    let rows: &[Row] = &[
        ("Lunar Hatchling", || {
            // "Escape—{4}{G}{U}, Exile a land you control, Exile five other cards from your
            // graveyard."
            let mut t = TestGame::new(2);
            let h = t.graveyard(P0, "Lunar Hatchling");
            pay(&mut t, P0, "4GU");
            let extra = t.battlefield(P0, "Forest");
            let art = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Forest");
            for _ in 0..4 {
                t.graveyard(P0, "Doom Blade");
            }
            t.graveyard(P1, "Doom Blade");
            assert!(
                t.cast(P0, h).method(kw(K::Escape)).try_go().is_err(),
                "four other cards in your graveyard"
            );
            t.clear_answers();
            t.graveyard(P0, "Doom Blade");
            t.answer_choose(P0, &[Entity::Object(extra)]);
            t.cast(P0, h).method(kw(K::Escape)).go();
            chose_among(&t, extra, &[], &[art, theirs]);
            assert_eq!(t.graveyard_size(P0), 0, "five exiled");
            assert!(!t.on_battlefield(extra), "a land exiled");
            assert!(t.on_battlefield(art) && t.on_battlefield(theirs));
            assert_eq!(t.g.exile.len(), 6);
            assert_eq!(untapped_lands(&t, P0), 0);
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Lunar Hatchling").len(), 1);
        }),
        ("Shadowgrange Archfiend", || {
            // "Madness—{2}{B}, Pay 8 life."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2B");
            let a = t.hand(P0, "Shadowgrange Archfiend");
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.g.discard(P0, a, None);
            assert!(t.in_exile("Shadowgrange Archfiend"), "discarded into exile");
            t.settle();
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(t.life(P0), 12, "paid 8 life");
            assert_eq!(untapped_lands(&t, P0), 0, "and {{2}}{{B}}");
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Shadowgrange Archfiend").len(), 1);
            assert!(
                !t.on_battlefield(g) && t.on_battlefield(b),
                "the greatest power"
            );
            assert_eq!(t.life(P0), 15, "gained 3");
        }),
        ("Sabin, Master Monk", || {
            // "Blitz—{2}{R}{R}, Discard a card."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2RR");
            let s = t.hand(P0, "Sabin, Master Monk");
            let fodder = t.hand(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(fodder)]);
            t.cast(P0, s).method(kw(K::Blitz)).go();
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "discarded a card");
            t.resolve_all();
            let id = t.named_on_battlefield("Sabin, Master Monk")[0];
            assert!(t.obj_now(id).has_keyword(K::Haste));
            let hand = t.hand_size(P0);
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(id), "sacrificed at the end step");
            assert_eq!(t.hand_size(P0), hand + 1, "drew a card when it died");
            // With no other card in hand, the blitz cost can't be paid.
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2RR");
            for c in t.g.player(P0).hand.clone() {
                t.g.discard(P0, c, None);
            }
            let s = t.hand(P0, "Sabin, Master Monk");
            assert!(t.cast(P0, s).method(kw(K::Blitz)).try_go().is_err());
        }),
        ("Thrill-Kill Disciple", || {
            // "Squad—{1}, Discard a card."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2R1");
            for c in t.g.player(P0).hand.clone() {
                t.g.discard(P0, c, None);
            }
            let d = t.hand(P0, "Thrill-Kill Disciple");
            let fodder = t.hand(P0, "Grizzly Bears");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
            t.answer_choose(P0, &[Entity::Object(fodder)]);
            t.cast(P0, d).go();
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "discarded for squad");
            assert_eq!(untapped_lands(&t, P0), 0, "and paid {{1}}");
            t.resolve_all();
            assert_eq!(
                t.named_on_battlefield("Thrill-Kill Disciple").len(),
                2,
                "one copy"
            );
        }),
        ("Broodguard Elite", || {
            // "This creature enters with X +1/+1 counters on it. / When this creature leaves
            // the battlefield, put its counters on target creature you control. / Warp
            // {X}{G}"
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2G");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = t.hand(P0, "Broodguard Elite");
            x_is(&mut t, P0, 2);
            t.cast(P0, e).method(kw(K::Warp)).go();
            assert_eq!(untapped_lands(&t, P0), 0, "{{X}}{{G}} with X = 2");
            t.resolve_all();
            let id = t.named_on_battlefield("Broodguard Elite")[0];
            assert_eq!(t.pt(id), (2, 2));
            let theirs = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[Entity::Object(b)]);
            t.advance_to(P0, Step::End);
            t.resolve_all();
            offers(&t, P0, &[b], &[theirs]);
            assert!(
                t.in_exile("Broodguard Elite"),
                "warp: exiled at the end step"
            );
            assert_eq!(t.counters(b, "+1/+1"), 2, "its counters moved");
        }),
        ("Pinnacle Emissary", || {
            // "Warp {U/R}"
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "R");
            let e = t.hand(P0, "Pinnacle Emissary");
            t.cast(P0, e).method(kw(K::Warp)).go();
            assert_eq!(untapped_lands(&t, P0), 0, "{{U/R}} paid with {{R}}");
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Pinnacle Emissary").len(), 1);
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(t.in_exile("Pinnacle Emissary"));
        }),
        ("Foot Ninjas", || {
            // "Sneak {3}{W/B} (... return an unblocked attacker you control to hand during
            // the declare blockers step. It enters tapped and attacking.) / When this
            // creature enters, you gain 3 life."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "3W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.hand(P0, "Foot Ninjas");
            assert!(
                t.cast(P0, f).method(kw(K::Sneak)).try_go().is_err(),
                "main phase"
            );
            t.clear_answers();
            blocked(&mut t, &[b], &[]);
            t.cast(P0, f).method(kw(K::Sneak)).go();
            assert!(t.in_hand(P0, "Grizzly Bears"), "returned the attacker");
            t.resolve_all();
            let n = t.named_on_battlefield("Foot Ninjas")[0];
            assert!(t.obj_now(n).tapped && t.g.is_attacking(n));
            assert_eq!(t.life(P0), 23);
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 15);
        }),
        ("Hundred-Talon Strike", || {
            // "Target creature gets +1/+0 and gains first strike until end of turn. /
            // Splice onto Arcane—Tap an untapped white creature you control."
            let mut t = TestGame::new(2);
            let w = t.battlefield(P0, "Savannah Lions");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Forest", 1);
            let might = t.hand(P0, "Kodama's Might");
            t.hand(P0, "Hundred-Talon Strike");
            let art = t.battlefield(P1, "Mind Stone");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            t.answer_choose(P0, &[Entity::Object(w)]);
            t.cast(P0, might).target(b).target(b).go();
            offers(&t, P0, &[b, w], &[art]);
            assert!(t.obj_now(w).tapped, "tapped a white creature to splice");
            assert!(!t.obj_now(b).tapped);
            chose_among(&t, w, &[], &[b]);
            t.resolve_all();
            assert_eq!(t.pt(b), (5, 4), "+2/+2 and +1/+0");
            assert!(t.obj_now(b).has_keyword(K::FirstStrike));
            assert!(
                t.in_hand(P0, "Hundred-Talon Strike"),
                "the spliced card stays"
            );
        }),
        ("Horobi's Whisper", || {
            // "If you control a Swamp, destroy target nonblack creature. / Splice onto
            // Arcane—Exile four cards from your graveyard."
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            t.lands(P0, "Forest", 1);
            t.battlefield(P0, "Swamp");
            for _ in 0..4 {
                t.graveyard(P0, "Doom Blade");
            }
            let might = t.hand(P0, "Kodama's Might");
            t.hand(P0, "Horobi's Whisper");
            let z = t.battlefield(P1, "Walking Corpse");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            t.cast(P0, might).target(b).target(g).go();
            // The spliced "target nonblack creature".
            offers(&t, P0, &[g, b], &[z]);
            assert_eq!(t.graveyard_size(P0), 0, "exiled four cards");
            t.resolve_all();
            assert!(!t.on_battlefield(g), "destroyed");
            assert_eq!(t.pt(b), (4, 4));
        }),
        ("Exterminate!", || {
            // "Replicate—Tap an untapped Dalek you control. / Destroy target creature. Its
            // controller loses 3 life."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2B");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P0, "Dalek Drone");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Craw Wurm");
            let e = t.hand(P0, "Exterminate!");
            let art = t.battlefield(P1, "Mind Stone");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
            t.cast(P0, e).target(a).go();
            offers(&t, P0, &[a, b], &[art]);
            assert!(t.obj_now(d).tapped, "tapped the Dalek");
            assert!(!t.obj_now(bears).tapped, "not a Dalek");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[Entity::Object(b)]);
            t.resolve_all();
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b), "the copy too");
            assert_eq!(t.life(P1), 14);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_upkeep_costs_and_entering() {
    cr!("702.24a", "702.30a", "702.82a", "702.72a", "702.189a", "702.5a", "107.4h");
    let rows: &[Row] = &[
        ("Glacial Plating", || {
            // "Cumulative upkeep {S} / Enchanted creature gets +3/+3 for each age counter on
            // this Aura."
            let mut t = TestGame::new(2);
            let p = t.battlefield(P0, "Glacial Plating");
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, p, b);
            let snow = t.battlefield(P0, "Snow-Covered Forest");
            next_upkeep(&mut t, P0);
            t.answer_yes(P0, true);
            t.resolve();
            assert!(t.on_battlefield(p) && t.obj_now(snow).tapped, "paid {{S}}");
            assert_eq!(t.pt(b), (5, 5));
            // A non-snow source can't pay {S}.
            let mut t = TestGame::new(2);
            let p = t.battlefield(P0, "Glacial Plating");
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, p, b);
            t.battlefield(P0, "Forest");
            next_upkeep(&mut t, P0);
            t.answer_yes(P0, true);
            t.resolve();
            assert!(!t.on_battlefield(p), "couldn't pay: sacrificed");
        }),
        ("Polar Kraken", || {
            // "Cumulative upkeep—Sacrifice a land."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Polar Kraken");
            let l = t.battlefield(P0, "Island");
            let l2 = t.battlefield(P0, "Island");
            next_upkeep(&mut t, P0);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(l)]);
            t.resolve();
            assert!(t.on_battlefield(k) && !t.on_battlefield(l) && t.on_battlefield(l2));
            chose_among(&t, l, &[l2], &[k]);
            next_upkeep(&mut t, P0);
            t.answer_yes(P0, true);
            t.resolve();
            assert!(
                !t.on_battlefield(k),
                "two age counters, one land: sacrificed"
            );
            assert!(t.on_battlefield(l2), "nothing paid partially");
        }),
        ("Skizzik Surger", || {
            // "Echo—Sacrifice two lands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skizzik Surger");
            let l: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Mountain")).collect();
            next_upkeep(&mut t, P0);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(l[0]), Entity::Object(l[1])]);
            t.resolve();
            assert!(t.on_battlefield(s));
            chose_among(&t, l[0], &[l[1], l[2]], &[s]);
            assert_eq!(
                t.named_on_battlefield("Mountain").len(),
                1,
                "sacrificed two"
            );
            // With one land, the echo cost can't be paid.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skizzik Surger");
            t.battlefield(P0, "Mountain");
            next_upkeep(&mut t, P0);
            t.answer_yes(P0, true);
            t.resolve();
            assert!(!t.on_battlefield(s));
            assert_eq!(t.named_on_battlefield("Mountain").len(), 1);
        }),
        ("Famished Worldsire", || {
            // "Devour land 3 (As this creature enters, you may sacrifice any number of
            // lands. It enters with three times that many +1/+1 counters on it.)" Cast with
            // eight lands; two of them (tapped for mana) are devoured.
            let mut t = TestGame::new(2);
            let l = pay(&mut t, P0, "5GGG");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.hand(P0, "Famished Worldsire");
            t.cast(P0, w).go();
            t.answer_choose(P0, &[Entity::Object(l[0]), Entity::Object(l[1])]);
            t.resolve();
            let c = last_offered(&t);
            assert!(
                !c.contains(&Entity::Object(b)),
                "devour land: not a creature"
            );
            assert!(c.contains(&Entity::Object(l[2])));
            let id = t.named_on_battlefield("Famished Worldsire")[0];
            assert_eq!(t.counters(id, "+1/+1"), 6, "three for each of two lands");
            assert!(!t.on_battlefield(l[0]) && !t.on_battlefield(l[1]));
            assert!(t.on_battlefield(l[2]) && t.on_battlefield(b));
            t.resolve_all();
        }),
        ("Lightning Crafter", || {
            // "Champion a Goblin or Shaman (When this enters, sacrifice it unless you exile
            // another Goblin or Shaman you control. When this leaves the battlefield, that
            // card returns to the battlefield.)"
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "Goblin Hero");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Goblin Hero");
            t.answer_choose(P0, &[Entity::Object(g)]);
            let c = t.enter(P0, "Lightning Crafter");
            t.resolve_all();
            let offered = last_offered(&t);
            assert!(offered.contains(&Entity::Object(g)));
            assert!(
                !offered.contains(&Entity::Object(b)) && !offered.contains(&Entity::Object(theirs))
            );
            assert!(!offered.contains(&Entity::Object(c)), "another");
            assert!(t.in_exile("Goblin Hero") && t.on_battlefield(c));
            t.g.destroy(c, None);
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Goblin Hero").len(), 2, "returned");
            // A Shaman can be championed too.
            let mut t = TestGame::new(2);
            let sh = t.battlefield(P0, "Sootstoke Kindler");
            t.answer_choose(P0, &[Entity::Object(sh)]);
            let c = t.enter(P0, "Lightning Crafter");
            t.resolve_all();
            assert!(t.in_exile("Sootstoke Kindler") && t.on_battlefield(c));
        }),
        ("Sun Warriors", || {
            // "Firebending X, where X is the number of creatures you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sun Warriors");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            attacking(&mut t, &[s]);
            assert_eq!(pool(&t, P0, ManaType::R), 3, "three creatures you control");
        }),
        ("Tractor Beam", || {
            // "Enchant creature or Spacecraft / When this Aura enters, tap enchanted
            // permanent. / You control enchanted permanent."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2UU");
            let sc = t.battlefield(P1, "Wedgelight Rammer");
            let a = t.battlefield(P1, "Mind Stone");
            let c = t.battlefield(P1, "Hill Giant");
            let beam = t.hand(P0, "Tractor Beam");
            t.cast(P0, beam).target(sc).go();
            offers(&t, P0, &[sc, c], &[a]);
            t.resolve_all();
            assert_eq!(
                t.obj_now(sc).controller,
                P0,
                "a Spacecraft can be enchanted"
            );
            assert!(t.obj_now(sc).tapped);
        }),
        ("Shredder's Armor", || {
            // "Equipped creature gets +2/+1. / Equip—Sacrifice another nonland permanent.
            // Activate only once each turn."
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Shredder's Armor");
            let b = t.battlefield(P0, "Grizzly Bears");
            let m = t.battlefield(P0, "Mind Stone");
            let f = t.battlefield(P0, "Forest");
            let o = t.battlefield(P1, "Hill Giant");
            t.answer_choose(P0, &[Entity::Object(m)]);
            act(&mut t, P0, a, "equip", &[Entity::Object(b)]).unwrap();
            // Equip: target creature you control.
            offers(&t, P0, &[b], &[o]);
            let c = last_offered(&t);
            assert!(c.contains(&Entity::Object(m)));
            assert!(!c.contains(&Entity::Object(f)) && !c.contains(&Entity::Object(a)));
            assert!(!t.on_battlefield(m) && t.on_battlefield(f));
            t.resolve_all();
            assert_eq!(t.pt(b), (4, 3));
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            assert!(
                refused(&mut t, P0, a, "equip", &[Entity::Object(g)]),
                "once each turn"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_restricted_mana() {
    cr!("106.6", "605.1a", "106.4", "602.2");
    let rows: &[Row] = &[
        ("Hydro-Channeler", || {
            // "{1}, {T}: Add one mana of any color. Spend this mana only to cast an instant
            // or sorcery spell."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hydro-Channeler");
            let l = pay(&mut t, P0, "1");
            color(&mut t, P0, ManaType::R);
            act(&mut t, P0, s, "any color", &[]).unwrap();
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped);
            assert_eq!(pool_str(&t, P0), "R");
            t.hand(P0, "Raging Goblin");
            assert!(
                !try_cast(&mut t, P0, "Raging Goblin", &[]),
                "not a creature spell"
            );
            assert_eq!(pool_str(&t, P0), "R");
            t.hand(P0, "Lightning Bolt");
            assert!(try_cast(
                &mut t,
                P0,
                "Lightning Bolt",
                &[Entity::Player(P1)]
            ));
            assert_eq!(pool_total(&t, P0), 0);
        }),
        ("Gallifrey Council Chamber", || {
            // "{T}: Add one mana of any color. Spend this mana only to cast a Time Lord or
            // Alien spell or activate an ability of a Time Lord or Alien."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gallifrey Council Chamber");
            t.battlefield(P0, "Wastes");
            color(&mut t, P0, ManaType::U);
            act(&mut t, P0, s, "any color", &[]).unwrap();
            assert_eq!(pool_str(&t, P0), "U");
            t.hand(P0, "Storm Crow");
            assert!(!try_cast(&mut t, P0, "Storm Crow", &[]), "not an Alien");
            assert_eq!(pool_str(&t, P0), "U");
            t.hand(P0, "Time Beetle");
            assert!(try_cast(&mut t, P0, "Time Beetle", &[]), "an Alien");
            assert_eq!(pool_total(&t, P0), 0);
            // The other half: an ability of an Alien, not of another creature.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gallifrey Council Chamber");
            t.battlefield(P0, "Wastes");
            let dragon = t.battlefield(P0, "Shivan Dragon");
            let alien = t.battlefield(P0, "Dimension X Pizzasaur");
            color(&mut t, P0, ManaType::R);
            act(&mut t, P0, s, "any color", &[]).unwrap();
            assert_eq!(pool_str(&t, P0), "R");
            assert!(
                refused(&mut t, P0, dragon, "+1/+0", &[]),
                "not an ability of a Time Lord or Alien"
            );
            assert_eq!(pool_str(&t, P0), "R");
            act(&mut t, P0, alien, "gain 3 life", &[]).unwrap();
            assert_eq!(
                pool_total(&t, P0),
                0,
                "{{2}}: the Chamber's {{R}} and the Wastes"
            );
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
        }),
    ];
    run_rows(rows);
}
