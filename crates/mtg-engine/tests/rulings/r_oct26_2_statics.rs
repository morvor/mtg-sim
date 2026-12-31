//! Rulings item rulings-oct26-2 — static and replacement effects, and what cards are: power
//! and toughness defined in every zone, lands' types, Georgiou at 0 or less life,
//! and Holo-Engineer's Illusions under changes of control.

use crate::r_oct26_1_common::{cast_resolve, e, named};
use crate::r_oct26_2_common::*;
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::{can_activate, can_cast, can_play_land};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::enter;
use crate::r_s08_common::legal_cast_methods;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// Characteristic-defining abilities.
// ---------------------------------------------------------------------------------------

#[test]
fn pike_and_the_drone_count_in_every_zone() {
    cr!("604.3", "208.2a", "613.4a");
    const PIKE: &str = "Captain Pike, Fullness of Time";
    ruling!(
        "Captain Pike, Fullness of Time",
        "The ability that defines Captain Pike's power and toughness applies in all zones, not just the battlefield."
    );
    ruling!(
        "Collective Drone",
        "The ability that defines Collective Drone's power applies in all zones, not just the battlefield."
    );
    supported(PIKE);
    supported("Collective Drone");
    let mut t = TestGame::new(2);
    // P0 controls three lands with two names and two artifact creatures; P1 one of each.
    t.lands(P0, "Forest", 2);
    t.battlefield(P0, "Island");
    t.battlefield(P0, "Memnite");
    t.battlefield(P0, "Ornithopter");
    t.battlefield(P0, "Sol Ring");
    t.battlefield(P1, "Swamp");
    t.battlefield(P1, "Memnite");
    let zones: [fn(&mut TestGame, PlayerId, &str) -> ObjectId; 5] = [
        |t, p, n| t.hand(p, n),
        |t, p, n| t.graveyard(p, n),
        |t, p, n| t.exile(p, n),
        |t, p, n| t.library_top(p, n),
        |t, p, n| t.command(p, n),
    ];
    let mut all = vec![];
    for (owner, pike, drone) in [(P0, (2, 2), (2, 2)), (P1, (1, 1), (1, 2))] {
        for put in zones {
            all.push((put(&mut t, owner, PIKE), pike));
            all.push((put(&mut t, owner, "Collective Drone"), drone));
        }
    }
    for (id, pt) in &all {
        assert_eq!(t.pt(*id), *pt, "{:?}", t.zone(*id));
    }
    // They follow the board as it changes.
    t.battlefield(P0, "Plains");
    t.battlefield(P0, "Bronze Sable");
    for (id, pt) in &all[..10] {
        let toughness = if pt.1 == 2 && t.obj(*id).chars.name == PIKE {
            3
        } else {
            2
        };
        assert_eq!(t.pt(*id), (3, toughness), "{:?}", t.zone(*id));
    }
    // On the stack and then on the battlefield (the Drone counts itself there).
    for (name, spell_pt, there) in [(PIKE, (3, 3), (3, 3)), ("Collective Drone", (3, 2), (4, 2))] {
        add_mana(&mut t, P0, ManaType::G, 2);
        add_mana(&mut t, P0, ManaType::B, 1);
        let c = t.hand(P0, name);
        let s = t.cast(P0, c).go();
        assert_eq!(t.zone(s), Zone::Stack);
        assert_eq!(t.pt(s), spell_pt);
        t.resolve_all();
        assert_eq!(t.pt(s), there, "{name}");
    }
}

// ---------------------------------------------------------------------------------------
// Land types.
// ---------------------------------------------------------------------------------------

/// The colors of mana the first activated ability of the land `id` can add.
fn adds(t: &mut TestGame, id: ObjectId) -> Vec<ManaType> {
    use ManaType::*;
    let p = t.obj(id).controller;
    let mut out = vec![];
    for choice in 0..5 {
        t.g.untap(id);
        t.g.players[p.idx()].mana_pool.empty();
        t.answer(
            p,
            DecisionKind::Option,
            mtg_engine::decision::Answer::Index(choice),
        );
        t.activate(p, id, 0, &[]).unwrap();
        t.clear_answers();
        for m in [W, U, B, R, G] {
            if t.g.player(p).mana_pool.count(m) > 0 && !out.contains(&m) {
                out.push(m);
            }
        }
    }
    out
}

#[test]
fn planet_grants_no_abilities() {
    cr!("205.3i", "305.6");
    ruling!(
        "Andoria",
        "Planet is a land subtype with no special meaning. It doesn't grant the land any intrinsic abilities."
    );
    // (Planet, its colors, how many abilities it has printed)
    for (name, text, abilities) in [
        ("Andoria", "{U} or {R}", 3),
        ("Bajor", "{R} or {W}", 3),
        ("Cardassia Prime", "{W} or {B}", 3),
        ("Earth, Sector 001", "{G} or {U}", 3),
        ("Ferenginar", "{B} or {G}", 3),
        ("Orion", "{R} or {G}", 3),
        ("Qo'noS", "{B} or {R}", 3),
        ("Risa", "{G} or {W}", 3),
        ("Romulus", "{U} or {B}", 3),
        ("Vulcan", "{W} or {U}", 3),
        ("Shore Leave Planet", "{U}", 3),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let land = enter(&mut t, P0, name);
        let o = t.obj(land);
        assert!(o.tapped);
        assert_eq!(o.chars.subtypes.to_vec(), ["Planet"], "{name}");
        // The ones printed, and one of them a mana ability.
        assert_eq!(o.chars.abilities.len(), abilities, "{name}");
        let mana: Vec<_> = o
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)) && a.text.contains("{T}: Add"))
            .collect();
        assert_eq!(mana.len(), 1, "{name}");
        t.resolve_all();
        t.g.objects[land.0 as usize].summoning_sick = false;
        let mut made = adds(&mut t, land);
        let mut printed: Vec<ManaType> = text
            .split(" or ")
            .map(|s| match s {
                "{W}" => ManaType::W,
                "{U}" => ManaType::U,
                "{B}" => ManaType::B,
                "{R}" => ManaType::R,
                _ => ManaType::G,
            })
            .collect();
        made.sort();
        printed.sort();
        assert_eq!(made, printed, "{name}");
    }
}

#[test]
fn shock_lands_have_basic_land_types_and_arent_basic() {
    cr!("205.3i", "205.4c", "305.6", "701.23a", "614.12");
    ruling!(
        "Blood Crypt",
        "This land has two basic land types. It's not basic, so cards such as Final Frontier can't find it, but it does have the appropriate land types for effects such as that of Kishla Village (from the Tarkir: Dragonstorm release)."
    );
    supported("Final Frontier");
    supported("Kishla Village");
    // Kishla Village "enters tapped unless you control an Island or a Swamp".
    for (name, types, village_tapped) in [
        ("Blood Crypt", ["Swamp", "Mountain"], false),
        ("Breeding Pool", ["Forest", "Island"], false),
        ("Godless Shrine", ["Plains", "Swamp"], false),
        ("Hallowed Fountain", ["Plains", "Island"], false),
        ("Overgrown Tomb", ["Swamp", "Forest"], false),
        ("Steam Vents", ["Island", "Mountain"], false),
        ("Watery Grave", ["Island", "Swamp"], false),
        // (Not one of the ruling's cards.)
        ("Stomping Ground", ["Mountain", "Forest"], true),
    ] {
        let mut t = TestGame::new(2);
        let land = t.battlefield(P0, name);
        let chars = &t.obj(land).chars;
        assert!(types.iter().all(|s| chars.has_subtype(s)), "{name}");
        assert!(!chars.supertypes.contains(Supertype::Basic));
        let village = enter(&mut t, P0, "Kishla Village");
        assert_eq!(t.obj(village).tapped, village_tapped, "{name}");
        // Final Frontier: "Search your library for a basic land card or Planet card".
        let crypt = t.library_top(P0, name);
        let island = t.library_top(P0, "Island");
        let andoria = t.library_top(P0, "Andoria");
        let from = t.asked().len();
        t.answer_choose(P0, &[e(crypt)]);
        cast_resolve(&mut t, P0, "Final Frontier", &[]);
        let offered: Vec<Vec<Entity>> = t
            .offered_since(from)
            .iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(offered.len(), 1, "{name}");
        assert!(!offered[0].contains(&e(crypt)));
        assert!(offered[0].contains(&e(island)) && offered[0].contains(&e(andoria)));
        assert_eq!(named(&t, P0, name), [land]);
    }
}

// ---------------------------------------------------------------------------------------
// Georgiou, Terran Emperor: "You don't lose the game for having 0 or less life."
// ---------------------------------------------------------------------------------------

const GEORGIOU: &str = "Georgiou, Terran Emperor";

/// P0 with Georgiou and `life` life.
fn terran(life: i32) -> TestGame {
    supported(GEORGIOU);
    let mut t = TestGame::new(2);
    t.battlefield(P0, GEORGIOU);
    t.g.player_mut(P0).life = life;
    t.settle();
    assert!(!t.has_lost(P0));
    t
}

#[test]
fn at_zero_or_less_life_you_can_pay_no_life_but_zero() {
    cr!("119.4", "119.4b", "118.3", "601.2h", "107.4f", "104.3b");
    ruling!(
        "Georgiou, Terran Emperor",
        "If you're at 0 or less life, you can't pay any amount of life except 0. You can still lose life as a result of damage or an effect (such as the effect of Georgiou's last ability)."
    );
    const N: CastMethod = CastMethod::Normal;
    for life in [0, -3, 5] {
        let ok = life > 0;
        // Erebos's {1}{B}, "Pay 2 life", and Gut Shot's {R/P}.
        let mut t = terran(life);
        let erebos = t.battlefield(P0, "Erebos, God of the Dead");
        add_mana(&mut t, P0, ManaType::B, 2);
        assert_eq!(can_activate(&mut t, P0, erebos), ok, "{life}");
        t.g.players[0].mana_pool.empty();
        let gut_shot = t.hand(P0, "Gut Shot");
        assert_eq!(can_cast(&mut t, P0, gut_shot, N), ok, "{life}");
        // Blood Crypt: "you may pay 2 life. If you don't, it enters tapped."
        t.answer_yes(P0, true);
        let crypt = enter(&mut t, P0, "Blood Crypt");
        t.clear_answers();
        assert_eq!(t.obj(crypt).tapped, !ok);
        assert_eq!(t.life(P0), if ok { life - 2 } else { life });
    }
    // Toxic Deluge: "As an additional cost to cast this spell, pay X life. All creatures get
    // -X/-X until end of turn." With X = 0 it can be paid; there's no other X.
    for life in [0, -3] {
        let mut t = terran(life);
        let bears = t.battlefield(P1, "Grizzly Bears");
        add_mana(&mut t, P0, ManaType::B, 3);
        let deluge = t.hand(P0, "Toxic Deluge");
        assert!(can_cast(&mut t, P0, deluge, N));
        let from = t.asked().len();
        t.cast(P0, deluge).x(0).go();
        for (_, d) in t.offered_since(from) {
            if let Decision::ChooseX { min, max, .. } = d {
                assert_eq!((min, max), (0, 0));
            }
        }
        t.resolve_all();
        assert_eq!((t.life(P0), t.pt(bears)), (life, (2, 2)));
    }
    // Damage and effects still take life: Lightning Bolt, then her own ability.
    let mut t = terran(0);
    cast_resolve(&mut t, P1, "Lightning Bolt", &[P0.into()]);
    assert_eq!(t.life(P0), -3);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (-6, 1));
    assert_eq!(officers(&t, P0), 10);
    assert!(!t.has_lost(P0));
}

/// Costs and effects that take "half your life" or "any amount of life": at 0 or less life
/// they come to 0, which can be paid.
#[test]
fn at_zero_or_less_life_half_of_it_or_any_amount_is_zero() {
    cr!("119.4", "119.4b", "107.1b", "118.3b");
    ruling!(
        "Georgiou, Terran Emperor",
        "If you're at 0 or less life, you can't pay any amount of life except 0."
    );
    ruling!(
        "Lurking Evil",
        "If you have zero or negative life, half your life is zero, so it costs nothing to use the ability."
    );
    supported("Murderous Betrayal");
    supported("Minion of the Wastes");
    supported("Bolas's Citadel");
    for life in [0, -3, 5] {
        let ok = life > 0;
        // "{B}{B}, Pay half your life, rounded up: Destroy target nonblack creature. It can't
        // be regenerated." and "Pay half your life, rounded up: This enchantment becomes a 4/4
        // Phyrexian Horror creature with flying."
        let half = if ok { life - 3 } else { life };
        let mut t = terran(life);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let betrayal = t.battlefield(P0, "Murderous Betrayal");
        add_mana(&mut t, P0, ManaType::B, 2);
        t.activate(P0, betrayal, 0, &[e(bears)]).unwrap();
        t.resolve_all();
        assert_eq!((t.life(P0), t.zone(bears)), (half, Zone::Graveyard(P1)));
        let mut t = terran(life);
        let evil = t.battlefield(P0, "Lurking Evil");
        t.activate(P0, evil, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!((t.life(P0), t.pt(evil)), (half, (4, 4)));
        // "As this creature enters, pay any amount of life. Minion of the Wastes's power and
        // toughness are each equal to the life paid as it entered.": 2 of 5, or 0.
        let mut t = terran(life);
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Number, Answer::Number(2));
        let minion = enter(&mut t, P0, "Minion of the Wastes");
        let most = t.offered_since(from).iter().find_map(|(_, d)| match d {
            Decision::ChooseNumber { min: 0, max, .. } => Some(*max),
            _ => None,
        });
        assert_eq!(most, Some(life.max(0).into()));
        assert_eq!(t.life(P0), if ok { life - 2 } else { life });
        assert_eq!(t.on_battlefield(minion), ok);
        // "You may play lands and cast spells from the top of your library. If you cast a spell
        // this way, pay life equal to its mana value rather than pay its mana cost."
        let mut t = terran(life);
        t.battlefield(P0, "Bolas's Citadel");
        for (card, mana_value) in [("Ornithopter", 0), ("Llanowar Elves", 1), ("Craw Wurm", 6)] {
            let top = t.library_top(P0, card);
            t.settle();
            let castable = !legal_cast_methods(&mut t, P0, top).is_empty();
            assert_eq!(castable, mana_value <= life.max(0), "{card} at {life}");
        }
        let top = t.library_top(P0, "Forest");
        t.settle();
        assert!(can_play_land(&mut t, P0, top));
    }
}

#[test]
fn georgiou_doesnt_stop_other_ways_to_lose() {
    cr!("104.3c", "104.3d", "104.3e", "704.5a", "704.5b", "704.5c");
    ruling!(
        "Georgiou, Terran Emperor",
        "You can still lose the game for other reasons, including drawing a card from a library with no cards in it or having ten or more poison counters."
    );
    for life in [20, -5] {
        // A card drawn from an empty library: her own ability does it.
        let mut t = terran(life);
        t.g.players[0].library.clear();
        t.advance_to(P0, Step::End);
        assert!(!t.has_lost(P0));
        t.resolve_all();
        assert!(t.has_lost(P0) && !t.has_lost(P1));
        // Poison: nine counters and ten.
        let mut t = terran(life);
        t.g.add_counters(Entity::Player(P0), "poison", 9, None);
        t.settle();
        assert!(!t.has_lost(P0));
        t.g.add_counters(Entity::Player(P0), "poison", 1, None);
        t.settle();
        assert!(t.has_lost(P0));
        // An effect that says so: Door to Nothingness, "Target player loses the game."
        let mut t = terran(life);
        let door = t.battlefield(P1, "Door to Nothingness");
        t.g.untap(door);
        for ty in [
            ManaType::W,
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
        ] {
            add_mana(&mut t, P1, ty, 2);
        }
        t.activate(P1, door, 0, &[P0.into()]).unwrap();
        t.resolve_all();
        assert!(t.has_lost(P0));
    }
    // An opponent isn't protected.
    let mut t = terran(20);
    t.g.lose_life(P1, 20);
    t.settle();
    assert!(t.has_lost(P1));
}

// ---------------------------------------------------------------------------------------
// Holo-Engineer: "If one or more tokens would be created under your control, that many 3/3
// colorless Illusion artifact creature tokens are created instead."
// ---------------------------------------------------------------------------------------

/// The tokens `p` controls: (Holo-Engineer's Illusions, others).
fn illusions(t: &TestGame, p: PlayerId) -> (usize, usize) {
    let all = tokens(t, p);
    let illusions = all
        .iter()
        .filter(|id| {
            let o = t.obj(**id);
            o.chars.has_subtype("Illusion")
                && o.is(CardType::Artifact)
                && o.is(CardType::Creature)
                && o.chars.colors == ColorSet::NONE
                && t.pt(**id) == (3, 3)
        })
        .count();
    (illusions, all.len() - illusions)
}

#[test]
fn who_would_create_a_token_is_settled_before_holo_engineer_and_who_gets_it_after() {
    cr!("614.1a", "616.1b", "616.1e", "616.1g", "111.2");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    ruling!(
        "Holo-Engineer",
        "If an effect changes under whose control a token would be created, that effect applies before the effect of Holo-Engineer's last ability applies. If an effect changes under whose control a token would enter the battlefield, that effect applies after the effect of Holo-Engineer's last ability is able to be applied."
    );
    supported("Holo-Engineer");
    // Crafty Cutpurse (P0's): "When this creature enters, each token that would be created under
    // an opponent's control this turn is created under your control instead." Gather Specimens
    // (P0's): "If a creature would enter the battlefield under an opponent's control this turn,
    // it enters under your control instead." P1 casts Raise the Alarm (two 1/1 Soldiers);
    // P0 gets the tokens, which P1 creates and owns, and which are Illusions if ...
    for (taker, engineer, expected) in [
        // ... the player they're created under the control of, P0, has the Engineer,
        ("Crafty Cutpurse", P0, (2, 0)),
        ("Crafty Cutpurse", P1, (0, 2)),
        // ... or, when it's only as they enter that P0 takes them, when P1 has it.
        ("Gather Specimens", P0, (0, 2)),
        ("Gather Specimens", P1, (2, 0)),
    ] {
        supported(taker);
        let mut t = TestGame::new(2);
        t.battlefield(engineer, "Holo-Engineer");
        if taker == "Crafty Cutpurse" {
            enter(&mut t, P0, taker);
            t.resolve_all();
        } else {
            cast_resolve(&mut t, P0, taker, &[]);
        }
        cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
        let case = format!("{taker}, {engineer}'s Engineer");
        assert_eq!(illusions(&t, P0), expected, "{case}: {}", t.dump_log());
        assert_eq!(illusions(&t, P1), (0, 0), "{case}");
        let owners: Vec<PlayerId> = tokens(&t, P0).iter().map(|id| t.obj(*id).owner).collect();
        assert_eq!(owners, [P1, P1], "{case}");
    }
    // Tokens that aren't creatures: Gather Specimens takes the Illusions they become. (P1's
    // Holo-Engineer, a Treasure from Strike It Rich.)
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Holo-Engineer");
    cast_resolve(&mut t, P0, "Gather Specimens", &[]);
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Strike It Rich", &[]);
    assert_eq!(illusions(&t, P0), (1, 0), "{}", t.dump_log());
    assert_eq!(illusions(&t, P1), (0, 0));
}
