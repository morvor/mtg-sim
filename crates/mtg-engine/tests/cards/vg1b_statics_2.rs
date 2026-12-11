//! Structure-coverage tests (item `verified-gap-1`, half B), static abilities, part 2:
//! anthems, granted abilities, Auras and Equipment, conditional bonuses and granted
//! triggers whose structures alone kept two or more round-trip cards from being verified.
//! One card is tested per structure (its other cards share it).

use super::vg1b_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn other_creatures_of_a_type_you_control_have_a_keyword() {
    cr!("604.2", "613.1f", "611.3a");
    // Rhox Pikemaster: "Other Soldier creatures you control have first strike." /
    // Sentinel Sliver: "Sliver creatures you control have vigilance." / Talon Sliver: "All
    // Sliver creatures have first strike." / Orcish Siegemaster: "Other Orcs and Goblins
    // you control have trample." / Order of Sacred Dusk: "Other Vampires you control have
    // exalted."
    rows(
        &[
            (
                "Rhox Pikemaster",
                "Elite Vanguard",
                KeywordKind::FirstStrike,
                true,
                false,
            ),
            (
                "Sentinel Sliver",
                "Metallic Sliver",
                KeywordKind::Vigilance,
                true,
                false,
            ),
            (
                "Talon Sliver",
                "Metallic Sliver",
                KeywordKind::FirstStrike,
                true,
                true,
            ),
            (
                "Orcish Siegemaster",
                "Goblin Piker",
                KeywordKind::Trample,
                true,
                false,
            ),
            (
                "Order of Sacred Dusk",
                "Falkenrath Forebear",
                KeywordKind::Exalted,
                true,
                false,
            ),
        ],
        |r| r.0,
        |&(name, kin, kw, _, all)| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let k = t.battlefield(P0, kin);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, kin);
            assert!(t.obj_now(k).has_keyword(kw), "a {kin}");
            assert!(!t.obj_now(bears).has_keyword(kw));
            assert_eq!(
                t.obj_now(theirs).has_keyword(kw),
                all,
                "an opponent's {kin}"
            );
        },
    );
}

#[test]
fn other_creatures_of_a_type_you_control_get_a_bonus_and_trample() {
    cr!("604.2", "613.4c", "613.1f");
    // Rageblood Shaman: "Other Minotaur creatures you control get +1/+1 and have
    // trample."
    supported("Rageblood Shaman");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Rageblood Shaman");
    let m = t.battlefield(P0, "Felhide Minotaur");
    let theirs = t.battlefield(P1, "Felhide Minotaur");
    assert_eq!(t.pt(m), (3, 4));
    assert!(t.obj_now(m).has_keyword(KeywordKind::Trample));
    assert_eq!(t.pt(c), (2, 3), "other");
    assert_eq!(t.pt(theirs), (2, 3));
}

#[test]
fn other_creatures_get_a_bonus_or_penalty() {
    cr!("604.2", "613.4c");
    // Veteran Armorer: "Other creatures you control get +0/+1." / Urborg Shambler: "Other
    // black creatures get -1/-1."
    supported("Veteran Armorer");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Veteran Armorer");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    assert_eq!(
        (t.pt(c), t.pt(bears), t.pt(theirs)),
        ((2, 2), (2, 3), (2, 2))
    );
    supported("Urborg Shambler");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Urborg Shambler");
    let mine = t.battlefield(P0, "Walking Corpse");
    let theirs = t.battlefield(P1, "Walking Corpse");
    let bears = t.battlefield(P1, "Grizzly Bears");
    assert_eq!(t.pt(mine), (1, 1), "every player's black creatures");
    assert_eq!(t.pt(theirs), (1, 1));
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(t.pt(c), (4, 3));
}

#[test]
fn each_creature_you_control_with_a_counter_has_menace() {
    cr!("604.2", "702.111b", "509.1b");
    // Hagra Constrictor: "Each creature you control with a +1/+1 counter on it has
    // menace."
    supported("Hagra Constrictor");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hagra Constrictor");
    let a = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    let b = t.battlefield(P0, "Grizzly Bears");
    let theirs = with_p1p1(&mut t, P1, "Grizzly Bears", 1);
    assert!(t.obj_now(a).has_keyword(KeywordKind::Menace));
    assert!(!t.obj_now(b).has_keyword(KeywordKind::Menace));
    assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Menace));
}

#[test]
fn this_has_a_keyword_while_enchanted_equipped_or_countered() {
    cr!("604.2", "611.3a");
    // Fledgling Osprey: "~ has flying as long as it's enchanted."
    supported("Fledgling Osprey");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Fledgling Osprey");
    assert!(!t.obj_now(c).has_keyword(KeywordKind::Flying));
    cast_resolve(&mut t, P0, "Frog Tongue", &[obj(c)]);
    assert!(t.obj_now(c).has_keyword(KeywordKind::Flying));
    assert!(t.obj_now(c).has_keyword(KeywordKind::Reach), "Frog Tongue");
    assert_eq!(t.hand_size(P0), 1, "Frog Tongue draws");
    // Skyhunter Cub: "As long as ~ is equipped, it gets +1/+1 and has flying."
    supported("Skyhunter Cub");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Skyhunter Cub");
    assert_eq!(t.pt(c), (2, 2));
    let eq = t.battlefield(P0, "Fleetfeather Sandals");
    t.g.attach(eq, Entity::Object(c));
    t.g.recompute();
    assert_eq!(t.pt(c), (3, 3));
    assert!(t.obj_now(c).has_keyword(KeywordKind::Flying));
    assert!(
        t.obj_now(c).has_keyword(KeywordKind::Haste),
        "Fleetfeather Sandals"
    );
    // Sigiled Contender: "~ has lifelink as long as it has a +1/+1 counter on it."
    supported("Sigiled Contender");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Sigiled Contender");
    assert!(!t.obj_now(c).has_keyword(KeywordKind::Lifelink));
    t.g.add_counters(Entity::Object(c), "+1/+1", 1, None);
    t.g.recompute();
    assert!(t.obj_now(c).has_keyword(KeywordKind::Lifelink));
}

#[test]
fn as_long_as_you_control_an_artifact_bonus_and_deathtouch() {
    cr!("604.2", "611.3a", "702.2b");
    // Gravblade Heavy: "As long as you control an artifact, ~ gets +1/+0 and has
    // deathtouch."
    supported("Gravblade Heavy");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Gravblade Heavy");
    t.battlefield(P1, "Sol Ring");
    t.g.recompute();
    assert_eq!(t.pt(c), (3, 4));
    assert!(!t.obj_now(c).has_keyword(KeywordKind::Deathtouch));
    t.battlefield(P0, "Sol Ring");
    t.g.recompute();
    assert_eq!(t.pt(c), (4, 4));
    assert!(t.obj_now(c).has_keyword(KeywordKind::Deathtouch));
}

#[test]
fn bonus_as_long_as_you_control_no_untapped_lands() {
    cr!("604.2", "611.3a");
    // Spur Grappler: "~ gets +2/+1 as long as you control no untapped lands."
    supported("Spur Grappler");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Spur Grappler");
    assert_eq!(t.pt(c), (4, 2), "no lands at all");
    let land = t.battlefield(P0, "Mountain");
    t.g.recompute();
    assert_eq!(t.pt(c), (2, 1));
    t.g.tap(land);
    t.g.recompute();
    assert_eq!(t.pt(c), (4, 2));
}

#[test]
fn delirium_bonus_and_trample() {
    cr!("207.2c", "604.2", "611.3a");
    // Wildfire Wickerfolk: "Delirium — ~ gets +1/+1 and has trample as long as there are
    // four or more card types among cards in your graveyard."
    supported("Wildfire Wickerfolk");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Wildfire Wickerfolk");
    for n in ["Grizzly Bears", "Forest", "Lightning Bolt"] {
        t.graveyard(P0, n);
    }
    t.g.recompute();
    assert_eq!(t.pt(c), (3, 2), "three card types");
    t.graveyard(P0, "Sol Ring");
    t.g.recompute();
    assert_eq!(t.pt(c), (4, 3));
    assert!(t.obj_now(c).has_keyword(KeywordKind::Trample));
}

#[test]
fn power_and_toughness_equal_to_cards_in_all_hands() {
    cr!("604.3", "613.4a");
    // Multani, Maro-Sorcerer: "~'s power and toughness are each equal to the total number
    // of cards in all players' hands."
    supported("Multani, Maro-Sorcerer");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Multani, Maro-Sorcerer");
    t.hand(P0, "Grizzly Bears");
    t.hand(P1, "Grizzly Bears");
    t.hand(P1, "Grizzly Bears");
    t.g.recompute();
    assert_eq!(t.pt(c), (3, 3));
}

#[test]
fn enchanted_creature_bonus_and_keywords() {
    cr!("303.4", "604.2", "613.4c", "613.1f");
    // Serra's Embrace: "Enchanted creature gets +2/+2 and has flying and vigilance." /
    // Gift of Orzhova: "... +1/+1 and has flying and lifelink." / Volcanic Strength: "...
    // +2/+2 and has mountainwalk."
    rows(
        &[
            (
                "Serra's Embrace",
                (2, 2),
                [KeywordKind::Flying, KeywordKind::Vigilance],
            ),
            (
                "Gift of Orzhova",
                (1, 1),
                [KeywordKind::Flying, KeywordKind::Lifelink],
            ),
            (
                "Volcanic Strength",
                (2, 2),
                [KeywordKind::Landwalk, KeywordKind::Landwalk],
            ),
        ],
        |r| r.0,
        |&(name, (p, q), kws)| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t, P0, name, &[obj(bears)]);
            assert_eq!(t.pt(bears), (2 + p, 2 + q));
            for k in kws {
                assert!(t.obj_now(bears).has_keyword(k), "{k:?}");
            }
            assert_eq!(t.pt(other), (2, 2));
            assert!(!t.obj_now(other).has_keyword(kws[0]));
            if name == "Volcanic Strength" {
                // Mountainwalk: unblockable while the defending player controls a
                // Mountain.
                t.battlefield(P1, "Mountain");
                let wall = t.battlefield(P1, "Wall of Stone");
                t.attack(&[(bears, Entity::Player(P1))], &[(wall, bears)]);
                assert_eq!(t.life(P1), 16, "unblocked: 4 damage");
            }
        },
    );
}

#[test]
fn enchanted_creature_gets_a_bonus_if_its_a_color_else_a_penalty() {
    cr!("303.4", "604.2", "611.3a");
    // Serra's Boon: "Enchanted creature gets +1/+2 as long as it's white. Otherwise, it
    // gets -2/-1."
    supported("Serra's Boon");
    let mut t = TestGame::new(2);
    let lions = t.battlefield(P0, "Savannah Lions");
    cast_resolve(&mut t, P0, "Serra's Boon", &[obj(lions)]);
    assert_eq!(t.pt(lions), (3, 3));
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Serra's Boon", &[obj(giant)]);
    assert_eq!(t.pt(giant), (1, 2));
}

#[test]
fn domain_enchanted_creature_gets_a_bonus_per_basic_land_type() {
    cr!("303.4", "305.6", "613.4c");
    // Strength of Unity: "Domain — Enchanted creature gets +1/+1 for each basic land type
    // among lands you control."
    supported("Strength of Unity");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    t.lands(P1, "Island", 1);
    cast_resolve(&mut t, P0, "Strength of Unity", &[obj(bears)]);
    // Plains (paid with) and Forest; not P1's Island.
    assert_eq!(t.pt(bears), (4, 4));
}

#[test]
fn enchanted_creature_has_an_activated_ability() {
    cr!("303.4", "602.1", "613.1f");
    // Shade's Form: "Enchanted creature has "{B}: ~ gets +1/+1 until end of turn.""
    supported("Shade's Form");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Shade's Form", &[obj(bears)]);
    t.lands(P0, "Swamp", 1);
    t.activate(P0, bears, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 3));
}

#[test]
fn equipped_creature_gets_a_bonus_and_is_every_creature_type() {
    cr!("301.5a", "205.3m", "613.1d");
    // Runed Stalactite: "Equipped creature gets +1/+1 and is every creature type."
    supported("Runed Stalactite");
    let mut t = TestGame::new(2);
    let eq = t.battlefield(P0, "Runed Stalactite");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(eq, Entity::Object(bears));
    t.g.recompute();
    assert_eq!(t.pt(bears), (3, 3));
    let b = t.obj_now(bears);
    assert!(b.chars.has_subtype("Elf") && b.chars.has_subtype("Sliver"));
}

#[test]
fn during_your_turn_equipped_creature_has_flying() {
    cr!("301.5a", "611.3a");
    // Hookblade: "During your turn, equipped creature has flying."
    supported("Hookblade");
    let mut t = TestGame::new(2);
    let eq = t.battlefield(P0, "Hookblade");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(eq, Entity::Object(bears));
    t.g.recompute();
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Flying));
    assert_eq!(t.pt(bears), (3, 2));
    t.advance_to(P1, Step::Upkeep);
    assert!(
        !t.obj_now(bears).has_keyword(KeywordKind::Flying),
        "P1's turn"
    );
}

#[test]
fn spell_costs_less_if_it_targets_a_creature_of_a_color() {
    cr!("601.2f", "118.7");
    // Whack: "~ costs {3} less to cast if it targets a white creature." "Target creature
    // gets -4/-4 until end of turn."
    supported("Whack");
    let mut t = TestGame::new(2);
    let lions = t.battlefield(P1, "Savannah Lions");
    t.lands(P0, "Swamp", 1);
    let c = t.hand(P0, "Whack");
    t.cast(P0, c).target(lions).go();
    t.resolve_all();
    assert!(!t.on_battlefield(lions), "cast for {{B}}");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Swamp", 1);
    let c = t.hand(P0, "Whack");
    assert!(
        t.cast(P0, c).target(giant).try_go().is_err(),
        "full cost for a red one"
    );
}

#[test]
fn tapped_permanents_produce_twice_as_much_mana() {
    cr!("106.12", "614.1a");
    // Mana Reflection: "If you tap a permanent for mana, it produces twice as much of that
    // mana instead."
    supported("Mana Reflection");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mana Reflection");
    let f = t.battlefield(P0, "Forest");
    let theirs = t.battlefield(P1, "Forest");
    t.activate(P0, f, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 2);
    t.activate(P1, theirs, 0, &[]).unwrap();
    assert_eq!(t.g.player(P1).mana_pool.count(ManaType::G), 1, "you");
}

#[test]
fn all_permanents_of_a_type_have_an_upkeep_tax() {
    cr!("604.2", "613.1f", "603.2b", "118.12a");
    // Kataki, War's Wage: "All artifacts have "At the beginning of your upkeep, sacrifice ~
    // unless you pay {1}."" / Magus of the Tabernacle: "All creatures have ..."
    rows(
        &[
            ("Kataki, War's Wage", "Sol Ring"),
            ("Magus of the Tabernacle", "Grizzly Bears"),
        ],
        |r| r.0,
        |&(name, kin)| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let theirs = t.battlefield(P1, kin);
            let paid = t.battlefield(P1, kin);
            t.lands(P1, "Wastes", 1);
            // P1 pays for one of them and not the other.
            t.answer_yes(P1, true);
            t.answer_yes(P1, false);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            let left = [theirs, paid]
                .iter()
                .filter(|x| t.on_battlefield(**x))
                .count();
            assert_eq!(left, 1, "one paid for, one sacrificed");
        },
    );
}

#[test]
fn additional_cost_return_a_permanent_you_control() {
    cr!("601.2b", "601.2h");
    // Fear of Isolation: "As an additional cost to cast ~, return a permanent you control
    // to its owner's hand."
    supported("Fear of Isolation");
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Sol Ring");
    t.answer_choose(P0, &[obj(ring)]);
    cast_resolve(&mut t, P0, "Fear of Isolation", &[]);
    assert_eq!(t.zone(ring), Zone::Hand(P0));
    assert_eq!(t.named_on_battlefield("Fear of Isolation").len(), 1);
}
