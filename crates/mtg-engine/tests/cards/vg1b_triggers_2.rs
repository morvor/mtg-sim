//! Structure-coverage tests (item `verified-gap-1`, half B), triggered abilities, part 2:
//! "whenever a permanent of a type enters", dies, attacks/blocks, combat damage and upkeep
//! triggers. Each row names its card, its setup and its own expected outcome.

use super::vg1b_common::*;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color, ColorSet};
use mtg_engine::*;

#[test]
fn whenever_an_artifact_enters_you_may_untap_this() {
    cr!("603.6a", "603.5", "701.26b");
    // "Whenever an artifact enters, you may untap ~."
    rows(
        &["Battered Golem", "Grinding Station"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.g.tap(c);
            t.answer_yes(P0, true);
            etb(&mut t, P1, "Sol Ring");
            assert!(!t.obj_now(c).tapped, "any artifact, an opponent's too");
            t.g.tap(c);
            t.answer_yes(P0, false);
            etb(&mut t, P0, "Sol Ring");
            assert!(t.obj_now(c).tapped, "declined");
            etb(&mut t, P0, "Grizzly Bears");
            assert!(t.obj_now(c).tapped, "not an artifact");
        },
    );
}

#[test]
fn whenever_an_artifact_you_control_enters_put_a_counter_on_this() {
    cr!("603.6a", "122.1");
    // "Whenever an artifact you control enters, put a +1/+1 counter on ~."
    rows(
        &["Donatello, Way with Machines", "Tidus, Blitzball Star"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            etb(&mut t, P0, "Sol Ring");
            assert_eq!(t.counters(c, "+1/+1"), 1);
            etb(&mut t, P1, "Sol Ring");
            etb(&mut t, P0, "Grizzly Bears");
            assert_eq!(
                t.counters(c, "+1/+1"),
                1,
                "an opponent's artifact; a creature"
            );
        },
    );
}

#[test]
fn whenever_an_enchantment_you_control_enters_tap_an_opponents_creature() {
    cr!("603.6a", "115.1", "701.26a");
    // "Whenever an enchantment you control enters, tap target creature an opponent
    // controls."
    rows(
        &["Captivating Unicorn", "Rimefur Reindeer"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(theirs)]);
            etb(&mut t, P0, "Glorious Anthem");
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(theirs)], "not its own controller's creature");
            assert!(t.obj_now(theirs).tapped);
            assert!(!t.obj_now(c).tapped);
            t.g.untap(theirs);
            etb(&mut t, P1, "Glorious Anthem");
            assert!(!t.obj_now(theirs).tapped, "an opponent's enchantment");
        },
    );
}

#[test]
fn whenever_an_equipment_you_control_enters_create_a_creature_token() {
    cr!("603.6a", "111.1", "301.5");
    // "Whenever an Equipment you control enters, create a 2/2 red Rebel creature token." /
    // "... a 1/1 white Ally creature token."
    rows(
        &[
            ("Barret, Avalanche Leader", "Rebel", (2, 2), Color::Red),
            ("Sokka and Suki", "Ally", (1, 1), Color::White),
        ],
        |r| r.0,
        |&(name, sub, pt, color)| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            if name == "Sokka and Suki" {
                // The Ally token's own trigger may attach an Equipment: none.
                t.answer_targets(P0, &[]);
            }
            etb(&mut t, P0, "Bonesplitter");
            let tk = tokens(&t, P0, sub);
            assert_eq!(tk.len(), 1);
            let o = t.obj_now(tk[0]);
            assert!(o.is_creature());
            assert_eq!(o.chars.colors, ColorSet::single(color));
            assert_eq!(t.pt(tk[0]), pt);
            etb(&mut t, P1, "Bonesplitter");
            etb(&mut t, P0, "Sol Ring");
            assert_eq!(
                tokens(&t, P0, sub).len(),
                1,
                "an opponent's; not an Equipment"
            );
        },
    );
}

#[test]
fn whenever_a_creature_dies_its_controller_sacrifices_a_land() {
    cr!("603.6c", "603.10a", "701.21a");
    // "Whenever a creature dies, that creature's controller sacrifices a land of their
    // choice."
    rows(
        &["Burning Sands", "Earthlink"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let forest = t.battlefield(P1, "Forest");
            let swamp = t.battlefield(P1, "Swamp");
            let mine = t.battlefield(P0, "Forest");
            t.answer_choose(P1, &[obj(swamp)]);
            kill(&mut t, bears);
            assert_eq!(t.zone(swamp), Zone::Graveyard(P1), "P1 chose the Swamp");
            assert!(t.on_battlefield(forest) && t.on_battlefield(mine));
        },
    );
}

#[test]
fn when_this_dies_create_an_eldrazi_scion() {
    cr!("603.6c", "111.1", "605.1a");
    ruling!("Blisterpod", "Note that Eldrazi Scions are 1/1, not 0/1.");
    ruling!(
        "Carrier Thrall",
        "Eldrazi and Scion are each separate creature types."
    );
    ruling!(
        "Carrier Thrall",
        "Sacrificing an Eldrazi Scion creature token to add {C} is a mana ability."
    );
    // "When ~ dies, create a 1/1 colorless Eldrazi Scion creature token. It has
    // "Sacrifice ~: Add {C}.""
    rows(
        &["Blisterpod", "Carrier Thrall"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            kill(&mut t, c);
            let tk = tokens(&t, P0, "Scion");
            assert_eq!(tk.len(), 1);
            let o = t.obj_now(tk[0]);
            assert!(o.chars.colors.count() == 0);
            assert!(o.chars.has_subtype("Eldrazi") && o.chars.has_subtype("Scion"));
            assert_eq!(t.pt(tk[0]), (1, 1));
            assert!(
                o.chars.abilities.iter().any(|a| a.is_mana_ability()),
                "it has a mana ability"
            );
            // Sacrificing it adds {C} at once, without using the stack.
            t.activate(P0, tk[0], 0, &[]).unwrap();
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 1);
            assert!(!t.on_battlefield(tk[0]), "sacrificed");
            assert_eq!(t.stack_len(), 0);
        },
    );
}

#[test]
fn when_this_enters_you_may_return_another_creature_you_control() {
    cr!("603.6a", "115.1", "603.5");
    // "When ~ enters, you may return another target creature you control to its owner's
    // hand."
    rows(
        &["Deputy of Acquittals", "Jeskai Barricade"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(bears)]);
            t.answer_yes(P0, true);
            let c = etb(&mut t, P0, name);
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(bears)], "another creature you control");
            assert!(!ch.contains(&obj(theirs)) && !ch.contains(&obj(c)));
            assert_eq!(t.zone(bears), Zone::Hand(P0));
            assert!(t.on_battlefield(c));
        },
    );
}

#[test]
fn when_this_enters_you_may_return_a_land_card_from_your_graveyard() {
    cr!("603.6a", "115.1", "603.5");
    // "When ~ enters, you may return target land card from your graveyard to your hand."
    rows(
        &["Cartographer", "Stoic Builder"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let land = t.graveyard(P0, "Forest");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            t.answer_targets(P0, &[obj(land)]);
            t.answer_yes(P0, true);
            etb(&mut t, P0, name);
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(land)]);
            assert!(!ch.contains(&obj(bears)) && !ch.contains(&obj(theirs)));
            assert_eq!(t.zone(land), Zone::Hand(P0));
        },
    );
}

#[test]
fn when_this_attacks_or_blocks_destroy_it_at_end_of_combat() {
    cr!("603.7a", "603.2", "509.1i", "701.8a");
    // "When ~ attacks or blocks, destroy it at end of combat."
    rows(
        &["Ceremonial Guard", "Vebulid"],
        |r| *r,
        |&name| {
            supported(name);
            // Attacks.
            let mut t = TestGame::new(2);
            let c = with_p1p1(&mut t, P0, name, u32::from(name == "Vebulid"));
            t.attack(&[(c, Entity::Player(P1))], &[]);
            assert!(t.life(P1) < 20, "it dealt its damage");
            assert!(t.on_battlefield(c), "not before the end of combat step");
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            // Blocks (Vebulid with three counters: a 3/3 that survives the Bears' damage).
            let mut t = TestGame::new(2);
            let c = with_p1p1(&mut t, P0, name, 3 * u32::from(name == "Vebulid"));
            let ogre = t.battlefield(P1, "Grizzly Bears");
            let late = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(ogre, Entity::Player(P0))], &[(c, ogre)]);
            assert!(t.on_battlefield(c), "it survived the combat damage");
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert!(t.on_battlefield(late));
        },
    );
}

#[test]
fn whenever_this_attacks_it_gets_a_pt_change() {
    cr!("508.1m", "603.2", "613.4c", "611.2a");
    // "Whenever ~ attacks, it gets +N/-M until end of turn."
    rows(
        &[("Cave People", (2, 2)), ("Flowstone Charger", (5, 2))],
        |r| r.0,
        |&(name, pt)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.attack(&[(c, Entity::Player(P1))], &[]);
            assert_eq!(t.pt(c), pt);
            assert_eq!(t.life(P1), 20 - pt.0);
            next_turn(&mut t);
            assert_ne!(t.pt(c), pt, "until end of turn");
        },
    );
}

#[test]
fn whenever_this_attacks_an_opponents_creature_gets_minus_power() {
    cr!("508.1m", "603.2", "115.1", "613.4c");
    // "Whenever ~ attacks, target creature an opponent controls gets -2/-0 until end of
    // turn."
    rows(
        &["Binding Geist // Spectral Binding", "Vedalken Mesmerist"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let theirs = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(theirs)]);
            t.attack(&[(c, Entity::Player(P1))], &[]);
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(theirs)) && !ch.contains(&obj(mine)));
            assert_eq!(t.pt(theirs), (1, 3));
            next_turn(&mut t);
            assert_eq!(t.pt(theirs), (3, 3));
        },
    );
}

#[test]
fn whenever_this_deals_combat_damage_to_a_player_create_a_blood_token() {
    cr!("510.3a", "603.2", "111.10g");
    // "Whenever ~ deals combat damage to a player, create a Blood token."
    rows(
        &["Belligerent Guest", "Falkenrath Forebear"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.attack(&[(c, Entity::Player(P1))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            let b = tokens(&t, P0, "Blood");
            assert_eq!(b.len(), 1);
            assert!(t.obj_now(b[0]).is(CardType::Artifact));
        },
    );
}

#[test]
fn at_the_beginning_of_your_upkeep_put_a_minus_counter_on_enchanted_creature() {
    cr!("603.2b", "303.4", "122.1");
    // "At the beginning of your upkeep, put a -1/-1 counter on enchanted creature."
    rows(
        &["Biting Tether", "Glistening Oil"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P1, "Hill Giant");
            cast_resolve(&mut t, P0, name, &[obj(giant)]);
            if name == "Biting Tether" {
                assert_eq!(t.obj_now(giant).controller, P0, "you control it");
            }
            assert_eq!(t.counters(giant, "-1/-1"), 0);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.counters(giant, "-1/-1"), 0, "not on an opponent's upkeep");
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.counters(giant, "-1/-1"), 1);
            assert_eq!(t.pt(giant), (2, 2));
        },
    );
}
