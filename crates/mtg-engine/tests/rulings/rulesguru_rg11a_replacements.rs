//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-11), in our own
//! words: several replacement effects on damage, destruction, draws, mana and cards moving
//! (CR 614, 616).

use crate::r_p015_common::move_to;
use crate::r_residue_misc_2b_common::{commander_game, make_commander};
use crate::r_s01_common::{supported, tokens};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s19_common::add_lore;
use crate::r_s24_common::pool;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg11a_common::*;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn umbra_armor_saves_a_creature_incendiary_flow_would_exile() {
    cr!("616.1g", "701.8a", "702.89a");
    interp!("destruction-replacements-before-zone-change-replacements");
    ruling!(
        "Snake Umbra",
        "In either case, all damage is removed from the creature and the Aura is destroyed instead."
    );
    ruling!(
        "Incendiary Flow",
        "The damaged creature will be exiled if it would die for any reason that turn"
    );
    rulesguru!(62);
    let mut t = game(&["Bronze Sable", "Snake Umbra", "Incendiary Flow"]);
    let sable = t.battlefield(P1, "Bronze Sable");
    let umbra = attach_new(&mut t, P1, "Snake Umbra", sable);
    let from = t.asked().len();
    sorcery(&mut t, P0, "Incendiary Flow", "RC", &[o(sable)]);
    assert!(t.on_battlefield(sable));
    // P1 has no choice: being put into a graveyard is a part of being destroyed.
    assert_eq!(who_ordered(&t, from), vec![]);
    assert_eq!(t.obj_now(sable).damage, 0);
    assert_eq!(t.zone(umbra), Zone::Graveyard(P1));
    // Later that turn it's exiled when it would die.
    respond(&mut t, P0, "Murder", "BBC", &[o(sable)]);
    assert_eq!(t.zone(sable), Zone::Exile);
}

#[test]
fn a_regenerated_artifact_is_then_dealt_kolaghans_commands_damage() {
    cr!("608.2c", "614.8", "701.19a", "704.5g");
    rulesguru!(105);
    let mut t = game(&[
        "Kolaghan's Command",
        "Prizefighter Construct",
        "Herbal Poultice",
    ]);
    let construct = t.battlefield(P0, "Prizefighter Construct");
    let poultice = t.battlefield(P1, "Herbal Poultice");
    let command = t.hand(P0, "Kolaghan's Command");
    add_mana(&mut t, P0, "BRC");
    t.cast(P0, command)
        .modes(&[2, 3])
        .target(construct)
        .target(construct)
        .go();
    add_mana(&mut t, P1, "CCC");
    t.activate(P1, poultice, 0, &[o(construct)]).unwrap();
    t.resolve();
    t.resolve();
    assert_eq!(t.zone(construct), Zone::Graveyard(P0));
    // (Without the damage it's saved.)
    let mut t = game(&["Kolaghan's Command"]);
    let construct = t.battlefield(P0, "Prizefighter Construct");
    let poultice = t.battlefield(P1, "Herbal Poultice");
    let command = t.hand(P0, "Kolaghan's Command");
    add_mana(&mut t, P0, "BRC");
    t.cast(P0, command)
        .modes(&[2, 3])
        .target(construct)
        .target(Entity::Player(P1))
        .go();
    add_mana(&mut t, P1, "CCC");
    t.activate(P1, poultice, 0, &[o(construct)]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(construct));
}

#[test]
fn hellbent_twinstrike_destroys_the_swans_instead_of_damaging_them() {
    cr!("614.15", "616.1a");
    rulesguru!(108);
    for hellbent in [true, false] {
        let mut t = game(&["Twinstrike", "Swans of Bryn Argoll"]);
        let swans = [0, 1].map(|_| t.battlefield(P1, "Swans of Bryn Argoll"));
        let strike = t.hand(P0, "Twinstrike");
        if !hellbent {
            t.hand(P0, "Gray Ogre");
        }
        add_mana(&mut t, P0, "BRCCC");
        t.cast(P0, strike).targets(&swans.map(o)).go();
        let from = t.asked().len();
        t.resolve_all();
        // P1 doesn't choose between the two.
        assert_eq!(who_ordered(&t, from), vec![]);
        assert_eq!(swans.iter().all(|s| !t.on_battlefield(*s)), hellbent);
        // Two damage prevented to each: four cards.
        assert_eq!(t.hand_size(P0), if hellbent { 0 } else { 5 });
    }
}

/// P0's draw step with Alhammarret's Archive, Thought Reflection, Blood Scrivener,
/// Nefarious Lich and Words of Worship, whose ability was activated once, against P1's
/// Chains of Mephistopheles, Alms Collector and Rain of Gore; nobody has cards in hand.
fn a_draw_with_nine_effects(order: &[&'static str]) -> TestGame {
    let mut t = main_phase(2);
    t.set_step(P1, Step::End);
    for c in [
        "Alhammarret's Archive",
        "Thought Reflection",
        "Blood Scrivener",
        "Nefarious Lich",
    ] {
        t.battlefield(P0, c);
    }
    let words = t.battlefield(P0, "Words of Worship");
    for c in ["Chains of Mephistopheles", "Alms Collector", "Rain of Gore"] {
        t.battlefield(P1, c);
    }
    for _ in 0..40 {
        t.library_top(P0, "Gray Ogre");
    }
    prefer(&mut t, P0, order);
    t.advance_to(P0, Step::Upkeep);
    add_mana(&mut t, P0, "C");
    t.activate(P0, words, 0, &[]).unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::Draw);
    t.settle();
    t
}

#[test]
fn the_most_cards_from_one_draw_among_many_draw_replacements() {
    cr!("614.5", "614.11a", "616.1", "616.1g", "616.2", "121.2a", "121.6b");
    ruling!(
        "Alms Collector",
        "Once a replacement effect has been applied to an event, it can’t be applied again to the resulting events."
    );
    ruling!(
        "Alhammarret's Archive",
        "the player drawing the card chooses the order in which to apply them"
    );
    rulesguru!(173);
    // Draws within draws: play on a thread with room for them.
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(the_most_cards)
        .unwrap()
        .join()
        .unwrap();
}

fn the_most_cards() {
    for c in [
        "Alhammarret's Archive",
        "Thought Reflection",
        "Blood Scrivener",
        "Nefarious Lich",
        "Words of Worship",
        "Chains of Mephistopheles",
        "Alms Collector",
        "Rain of Gore",
    ] {
        supported(c);
    }
    const LAST: [&str; 2] = ["Nefarious Lich", "Rain of Gore"];
    let best = [
        "Blood Scrivener",
        "Words of Worship",
        "Chains of Mephistopheles",
        "Thought Reflection",
        "Alhammarret's Archive",
    ];
    // Scrivener's two draws are one because of the Collector; the Words make it 5 life, the
    // Archive 10, the Lich 10 draws. The first of those is two cards by the Reflection, of
    // which the second trades a card for two (Chains, Archive): 2 in hand. Each of the other
    // nine discards a card and draws four: 2 + 9 x 3.
    let t = a_draw_with_nine_effects(&[&best[..], &LAST].concat());
    assert_eq!(t.hand_size(P0), 29);
    assert_eq!(t.graveyard_size(P0), 10);
    assert_eq!(t.life(P0), 19);
    // P1's own draw from the Collector: the Chains mill a card.
    assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (0, 1));
    // No fixed order of preference among the five gives more.
    let mut orders = vec![vec![]];
    for _ in 0..best.len() {
        orders = orders
            .iter()
            .flat_map(|v: &Vec<&'static str>| {
                let left = best.iter().filter(|b| !v.contains(b));
                left.map(|b| [&v[..], &[*b]].concat()).collect::<Vec<_>>()
            })
            .collect();
    }
    assert_eq!(orders.len(), 120);
    let hands = orders
        .iter()
        .map(|v| a_draw_with_nine_effects(&[&v[..], &LAST].concat()).hand_size(P0));
    assert_eq!(hands.max(), Some(29));
}

#[test]
fn the_damaged_creatures_controller_orders_the_flame_of_keld_and_soul_scar_mage() {
    cr!("616.1", "616.1f", "614.6");
    ruling!(
        "Soul-Scar Mage",
        "the controller of the creature that would be dealt damage chooses the order in which to apply them"
    );
    rulesguru!(220);
    for (first, counters) in [("Soul-Scar Mage", 2), ("The Flame of Keld", 4)] {
        let mut t = game(&["The Flame of Keld", "Soul-Scar Mage", "Fiery Impulse"]);
        t.battlefield(P0, "Soul-Scar Mage");
        let flame = t.battlefield(P0, "The Flame of Keld");
        let wall = t.battlefield(P1, "Indomitable Ancients");
        add_lore(&mut t, flame, 3);
        t.resolve_all();
        assert!(!t.on_battlefield(flame));
        prefer(&mut t, P1, &[first]);
        let from = t.asked().len();
        cast_out(&mut t, P0, "Fiery Impulse", "R", &[o(wall)]);
        assert_eq!(who_ordered(&t, from), vec![P1]);
        assert_eq!(t.counters(wall, "-1/-1"), counters, "{first} first");
        assert_eq!(t.obj_now(wall).damage, 0);
    }
}

#[test]
fn a_land_for_two_mana_with_damping_sphere_and_mana_reflection() {
    cr!("106.12b", "616.1", "616.1f");
    ruling!(
        "Damping Sphere",
        "If multiple replacement effects would modify the mana an ability you control produces, choose one to apply. After that, determine if any others are applicable."
    );
    rulesguru!(250);
    // The Sphere first: one, doubled. The Reflection first: four, made one.
    for (first, mana) in [("Damping Sphere", 2), ("Mana Reflection", 1)] {
        let mut t = game(&["Damping Sphere", "Mana Reflection", "City of Traitors"]);
        let city = t.battlefield(P0, "City of Traitors");
        t.battlefield(P0, "Mana Reflection");
        t.battlefield(P1, "Damping Sphere");
        prefer(&mut t, P0, &[first]);
        prefer(&mut t, P1, &["asked of the wrong player"]);
        let from = t.asked().len();
        t.activate(P0, city, 0, &[]).unwrap();
        assert_eq!(who_ordered(&t, from), vec![P0]);
        assert_eq!(pool(&t, P0, ManaType::C), mana, "{first} first");
    }
}

#[test]
fn the_player_who_discards_nullhide_ferox_chooses_exile_or_battlefield() {
    cr!("616.1", "616.1e", "616.1f");
    rulesguru!(334);
    for (first, zone) in [
        ("Leyline of the Void", Zone::Exile),
        ("Nullhide Ferox", Zone::Battlefield),
    ] {
        let mut t = game(&["Leyline of the Void", "Nullhide Ferox", "Psychic Miasma"]);
        t.battlefield(P0, "Leyline of the Void");
        let ferox = t.hand(P1, "Nullhide Ferox");
        prefer(&mut t, P1, &[first]);
        let from = t.asked().len();
        sorcery(&mut t, P0, "Psychic Miasma", "BC", &[Entity::Player(P1)]);
        assert_eq!(who_ordered(&t, from), vec![P1]);
        assert_eq!(t.zone(ferox), zone, "{first} first");
        if zone == Zone::Battlefield {
            assert_eq!(t.obj_now(ferox).controller, P1);
        }
    }
}

#[test]
fn the_dying_creatures_controller_chooses_between_kalitas_and_anafenza() {
    cr!("616.1", "616.1e", "616.1f");
    rulesguru!(436);
    for (first, zombies) in [("Kalitas", 1), ("Anafenza", 0)] {
        let mut t = game(&["Kalitas, Traitor of Ghet", "Anafenza, the Foremost"]);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        t.battlefield(P0, "Anafenza, the Foremost");
        let lion = t.battlefield(P1, "Silvercoat Lion");
        prefer(&mut t, P1, &[first]);
        let from = t.asked().len();
        respond(&mut t, P0, "Murder", "BBC", &[o(lion)]);
        assert_eq!(who_ordered(&t, from), vec![P1]);
        assert_eq!(t.zone(lion), Zone::Exile);
        assert_eq!(tokens(&t, P0).len(), zombies, "{first} first");
    }
}

#[test]
fn two_chains_of_mephistopheles_take_two_discards_for_one_card() {
    cr!("614.5", "616.1", "616.1f");
    ruling!(
        "Chains of Mephistopheles",
        "The effect is cumulative. If there are two of these on the battlefield, each of them will modify each draw"
    );
    rulesguru!(441);
    // Hand size after Hydrolash is cast; what's left when it has resolved, and the graveyard
    // (Hydrolash, the discards, and what's milled when there's nothing to discard).
    for (hand, left, graveyard) in [(6, 5, 3), (1, 0, 3)] {
        let mut t = game(&["Chains of Mephistopheles", "Hydrolash"]);
        for _ in 0..2 {
            t.battlefield(P0, "Chains of Mephistopheles");
        }
        for _ in 0..hand {
            t.hand(P0, "Gray Ogre");
        }
        let library = t.library_size(P0);
        cast_out(&mut t, P0, "Hydrolash", "UCC", &[]);
        assert_eq!(t.hand_size(P0), left);
        assert_eq!(t.graveyard_size(P0), graveyard);
        assert_eq!(t.library_size(P0), library - 1);
    }
}

#[test]
fn a_draw_is_skipped_or_replaced_by_underrealm_lich() {
    cr!("614.10", "616.1", "616.1f");
    rulesguru!(442);
    for (first, hand, graveyard) in [("Possessed Portal", 0, 0), ("Underrealm Lich", 1, 2)] {
        let mut t = game(&["Possessed Portal", "Underrealm Lich"]);
        t.set_step(P1, Step::End);
        t.battlefield(P0, "Possessed Portal");
        t.battlefield(P0, "Underrealm Lich");
        t.advance_to(P0, Step::Upkeep);
        prefer(&mut t, P0, &[first]);
        let library = t.library_size(P0);
        let from = t.asked().len();
        t.advance_to(P0, Step::Draw);
        assert_eq!(who_ordered(&t, from), vec![P0]);
        assert_eq!(t.hand_size(P0), hand, "{first} first");
        assert_eq!(t.graveyard_size(P0), graveyard);
        assert_eq!(t.library_size(P0), library - hand - graveyard);
    }
}

#[test]
fn a_countering_spells_own_replacement_comes_first() {
    cr!("614.15", "616.1a", "616.1f", "701.6a");
    rulesguru!(448, 463);
    // Assert Authority exiles Nexus of Fate, which would otherwise be shuffled away.
    let mut t = game(&["Assert Authority", "Nexus of Fate"]);
    let nexus = t.hand(P0, "Nexus of Fate");
    let spell = cast_for(&mut t, P0, nexus, "UUCCCCC", &[]);
    let from = t.asked().len();
    respond(&mut t, P1, "Assert Authority", "UUCCCCC", &[o(spell)]);
    assert_eq!(t.zone(nexus), Zone::Exile);
    assert_eq!(who_ordered(&t, from), vec![]);
    assert_eq!(shuffles(&t, P0), 0);
    // Lapse of Certainty puts Brainstorm on top of its owner's library, so Torrential
    // Gearhulk's "if that spell would be put into your graveyard" has nothing to replace.
    let mut t = game(&["Torrential Gearhulk", "Lapse of Certainty", "Brainstorm"]);
    let brainstorm = t.graveyard(P0, "Brainstorm");
    let gearhulk = t.hand(P0, "Torrential Gearhulk");
    cast_for(&mut t, P0, gearhulk, "UUCCCC", &[]);
    t.answer_targets(P0, &[o(brainstorm)]);
    t.resolve();
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.zone(brainstorm), Zone::Stack);
    let spell = t.g.current(brainstorm);
    let from = t.asked().len();
    respond(&mut t, P1, "Lapse of Certainty", "WCC", &[o(spell)]);
    assert_eq!(library(&t, P0)[0], "Brainstorm");
    assert_eq!(who_ordered(&t, from), vec![]);
    assert!(!t.in_exile("Brainstorm"));
}

#[test]
fn chaos_warp_goes_on_when_the_commander_goes_to_the_command_zone() {
    cr!("701.24c", "903.9b", "608.2c");
    supported("Chaos Warp");
    rulesguru!(332);
    let mut t = commander_game(2);
    let isamaru = t.battlefield(P1, "Isamaru, Hound of Konda");
    make_commander(&mut t, isamaru);
    // Only permanent cards in the library, whatever the shuffle does.
    for c in t.g.player(P1).library.clone() {
        move_to(&mut t, c, Zone::Exile);
    }
    for _ in 0..5 {
        t.library_top(P1, "Gray Ogre");
    }
    t.answer_yes(P1, true);
    cast_out(&mut t, P0, "Chaos Warp", "RCC", &[o(isamaru)]);
    assert_eq!(t.zone(isamaru), Zone::Command);
    assert_eq!(shuffles(&t, P1), 1);
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    assert_eq!(t.library_size(P1), 4);
}

#[test]
fn panglacial_wurm_can_be_cast_while_searching_the_top_four_cards() {
    cr!("701.23f", "614.6");
    ruling!(
        "Aven Mindcensor",
        "searching the top four cards of that library counts as searching that library"
    );
    rulesguru!(338);
    // Third from the top it can be cast; fifth it isn't among the cards looked at.
    for (above, cast) in [(2, true), (4, false)] {
        let mut t = game(&["Panglacial Wurm", "Aven Mindcensor", "Mountain Valley"]);
        let wurm = t.library_top(P0, "Panglacial Wurm");
        for _ in 0..above {
            t.library_top(P0, "Gray Ogre");
        }
        t.lands(P0, "Forest", 7);
        let valley = t.battlefield(P0, "Mountain Valley");
        activate_containing(&mut t, P0, valley, "Search your library").unwrap();
        respond(&mut t, P1, "Aven Mindcensor", "WCC", &[]);
        t.answer_yes(P0, true);
        t.resolve();
        let zone = if cast { Zone::Stack } else { Zone::Library(P0) };
        assert_eq!(t.zone(wurm), zone, "{above} cards above it");
        t.resolve_all();
        assert_eq!(t.on_battlefield(wurm), cast);
    }
}

#[test]
fn casting_a_card_from_the_top_four_brings_no_fifth_card_into_the_search() {
    cr!("701.23f");
    ruling!(
        "Aven Mindcensor",
        "the top four cards remain the same throughout the entire search"
    );
    ruling!(
        "Panglacial Wurm",
        "you must do so before you find any cards with the search effect"
    );
    // The Wurm on top is cast; the Forest fifth from the top still can't be found.
    for (above, found) in [(3, true), (4, false)] {
        let mut t = game(&["Panglacial Wurm", "Aven Mindcensor", "Mountain Valley"]);
        t.battlefield(P1, "Aven Mindcensor");
        let forest = t.library_top(P0, "Forest");
        for _ in 1..above {
            t.library_top(P0, "Gray Ogre");
        }
        let wurm = t.library_top(P0, "Panglacial Wurm");
        t.lands(P0, "Forest", 7);
        let valley = t.battlefield(P0, "Mountain Valley");
        activate_containing(&mut t, P0, valley, "Search your library").unwrap();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(forest)]);
        t.resolve();
        assert_eq!(t.zone(wurm), Zone::Stack);
        assert_eq!(t.on_battlefield(forest), found, "{above} cards above it");
    }
}
