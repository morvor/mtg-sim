//! A mana ability that touched a library isn't reversed with the illegal action it was
//! activated for (CR 734.1; register `reversal-undoes-mana-abilities`): it's performed again
//! on the restored game (`kept_mana_abilities.rs`) with the mana, payments and decisions of
//! the attempt. Several activations of one source, mana that counted what's back, abilities
//! activated to pay for others, and what the rollback property checks of all that. The basic
//! cases are in `r733_001_kept_library_actions.rs`.

use crate::r506_common::custom_card;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::game::EventObserver;
use mtg_engine::mana::{ManaCost, ManaType};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// The mana in P0's pool, sorted.
fn pool(t: &TestGame) -> Vec<ManaType> {
    let mana = &t.g.player(P0).mana_pool.mana;
    let mut v: Vec<ManaType> = mana.iter().map(|m| m.ty).collect();
    v.sort();
    v
}

/// "Whenever you tap a `what` for mana, add an additional {G} and draw a card.": a triggered
/// mana ability that makes the abilities that trigger it ones that can't be reversed.
fn insight(t: &mut TestGame, what: &str) {
    let text =
        format!("Whenever you tap a {what} for mana, add an additional {{G}} and draw a card.");
    let card = custom_card("Fertile Insight", "Enchantment", None, &text);
    t.custom(P0, card, Zone::Battlefield);
}

/// A 1/1 creature of P0's that can use its {T} abilities.
fn creature(t: &mut TestGame, name: &str, subtype: &str, text: &str) -> ObjectId {
    let types = format!("Creature — {subtype}");
    let id = t.custom(
        P0,
        custom_card(name, &types, Some((1, 1)), text),
        Zone::Battlefield,
    );
    t.g.objects[id.0 as usize].summoning_sick = false;
    id
}

/// An instant with mana cost `cost` and "As an additional cost to cast this spell, sacrifice
/// a Dragon.", in `zone`: with no Dragon, casting it is illegal once its mana is paid.
fn dragon_toll(t: &mut TestGame, cost: &str, zone: Zone) -> ObjectId {
    let mut def = custom_card(
        "Dragon Toll",
        "Instant",
        None,
        "As an additional cost to cast this spell, sacrifice a Dragon.\nYou gain 1 life.",
    );
    let cost = ManaCost::parse(cost).unwrap();
    def.faces[0].chars.colors = cost.colors();
    def.faces[0].chars.mana_cost = Some(cost);
    t.custom(P0, def, zone)
}

/// P0 tries to cast `spell`, which is illegal; `spell` is back where it was.
fn try_to_cast(t: &mut TestGame, spell: ObjectId) {
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err(), "{r:?}");
    assert!(t.g.stack.is_empty());
}

#[test]
fn each_activation_that_paid_for_a_kept_one_stays() {
    cr!("734.1", "605.3b");
    interp!("reversal-undoes-mana-abilities");
    let mut t = TestGame::new(2);
    insight(&mut t, "Prism");
    // "Sacrifice a creature: Add one mana of any color."
    t.battlefield(P0, "Phyrexian Altar");
    let prism = creature(
        &mut t,
        "Living Prism",
        "Prism",
        "{2}, {T}: Add {R}{R}{R}{R}{R}.",
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    let sacrificed = [
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P0, "Gray Ogre"),
    ];
    for c in sacrificed {
        t.answer_choose(P0, &[Entity::Object(c)]);
    }
    let spell = dragon_toll(&mut t, "{R}{R}{R}{R}{R}", Zone::Hand(P0));
    let hand = t.hand_size(P0);
    try_to_cast(&mut t, spell);
    // The Prism's ability drew a card, so it stays, and with it both of the Altar's, whose
    // mana was spent on it: the same creatures are sacrificed.
    assert!(t.g.obj(prism).tapped);
    let mut mana = vec![ManaType::R; 5];
    mana.push(ManaType::G);
    assert_eq!(pool(&t), mana);
    for name in ["Hill Giant", "Gray Ogre"] {
        assert!(t.in_graveyard(P0, name), "{name}: {}", t.dump_log());
    }
    assert!(t.on_battlefield(bears));
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.g.reversals.kept_abilities, 3);
}

#[test]
fn a_kept_mana_ability_keeps_the_mana_it_made() {
    cr!("734.1");
    interp!("reversal-undoes-mana-abilities");
    // The Archdruid's "{T}: Add {G} for each Elf you control." is activated before or after
    // the Spawn, an Elf, was sacrificed for {R} (the Spawn's ability is reversed). It isn't
    // reversed itself: whatever it made in the attempt is what's in the pool, however many
    // Elves there are again now.
    for spawn_first in [true, false] {
        let mut t = TestGame::new(2);
        insight(&mut t, "Druid");
        let make = |t: &mut TestGame, spawn: bool| match spawn {
            true => creature(
                t,
                "Elf Spawn",
                "Elf Spawn",
                "Sacrifice this creature: Add {R}.",
            ),
            false => creature(
                t,
                "Elf Archdruid",
                "Elf Druid",
                "{T}: Add {G} for each Elf you control.",
            ),
        };
        let (a, b) = (make(&mut t, spawn_first), make(&mut t, !spawn_first));
        let (spawn, druid) = if spawn_first { (a, b) } else { (b, a) };
        t.battlefield(P0, "Elvish Warrior");
        let made: Arc<Mutex<Vec<usize>>> = Arc::default();
        let m2 = made.clone();
        t.g.observer = Some(EventObserver::new(move |_g, ev| {
            if let Event::ManaAbilityAdded { obj, mana, .. } = ev {
                if *obj == druid {
                    m2.lock().unwrap().push(mana.len());
                }
            }
        }));
        let spell = dragon_toll(&mut t, "{R}{G}", Zone::Hand(P0));
        try_to_cast(&mut t, spell);
        let made = made.lock().unwrap().clone();
        // Once in the attempt, once as it's performed again.
        assert_eq!(made.len(), 2, "{spawn_first}: {made:?}");
        assert_eq!(made[0], made[1], "{spawn_first}");
        assert_eq!(pool(&t), vec![ManaType::G; made[0] + 1], "{spawn_first}");
        assert!(t.on_battlefield(spawn), "{spawn_first}: reversed");
        assert!(t.g.obj(druid).tapped, "{spawn_first}: kept");
        assert_eq!(t.g.reversals.kept_abilities, 1);
    }
}

#[test]
fn a_kept_mana_ability_that_paid_for_a_reversed_one_leaves_its_mana() {
    cr!("734.1", "605.3b");
    interp!("reversal-undoes-mana-abilities");
    let mut t = TestGame::new(2);
    insight(&mut t, "creature");
    let pebble = creature(&mut t, "Living Pebble", "Construct", "{T}: Add {C}.");
    // "{1}, {T}: Add {W}{U}.": paid for with the Pebble's {C}. The Signet's ability touched
    // no library, so it's reversed, and the payment for it with it.
    let signet = t.battlefield(P0, "Azorius Signet");
    let spell = dragon_toll(&mut t, "{W}{U}", Zone::Hand(P0));
    try_to_cast(&mut t, spell);
    assert!(t.g.obj(pebble).tapped);
    assert!(!t.g.obj(signet).tapped);
    assert_eq!(pool(&t), [ManaType::G, ManaType::C]);
    assert_eq!(t.g.reversals.kept_abilities, 1);
}

#[test]
fn a_kept_mana_ability_of_real_cards_asks_nothing_again() {
    cr!("734.1", "605.4a", "603.2");
    interp!("reversal-undoes-mana-abilities");
    interp!("reversal-kept-library-actions-trigger");
    // Overabundance: "Whenever a player taps a land for mana, that player adds one mana of any
    // type that land produced, and this enchantment deals 1 damage to that player." Angel of
    // Suffering: "If damage would be dealt to you, prevent that damage and mill twice that
    // many cards." So tapping the Swamp for mana mills two cards.
    let mut t = TestGame::new(2);
    for name in ["Overabundance", "Angel of Suffering", "Manabarbs"] {
        t.battlefield(P0, name);
    }
    // "{2}, {T}: Add {B} for each Swamp you control."
    let coffers = t.battlefield(P0, "Cabal Coffers");
    let swamp = t.lands(P0, "Swamp", 1)[0];
    t.battlefield(P0, "Phyrexian Altar");
    let creatures = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
    let library = t.library_size(P0);
    let spell = dragon_toll(&mut t, "{B}{B}{B}{B}", Zone::Hand(P0));
    let from = t.asked().len();
    try_to_cast(&mut t, spell);
    assert_eq!(t.library_size(P0), library - 2, "{}", t.dump_log());
    assert_eq!(t.graveyard_size(P0), 2);
    // The Swamp stays tapped, its mana and Overabundance's in the pool; what the Altar's
    // sacrifices paid for isn't.
    assert!(t.g.obj(swamp).tapped && !t.g.obj(coffers).tapped);
    assert_eq!(pool(&t), [ManaType::B, ManaType::B]);
    for c in creatures {
        assert!(t.on_battlefield(c));
    }
    // P0 ordered the milled cards once, as the ability was first activated.
    let orders = t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::Order { .. }))
        .count();
    assert_eq!(orders, 1);
    // "Whenever a player taps a land for mana, this enchantment deals 1 damage to that
    // player." (Manabarbs): the Swamp was tapped for mana once.
    let sources: Vec<&str> =
        t.g.pending_triggers
            .iter()
            .map(|p| &*t.g.obj(p.source).chars.name)
            .collect();
    assert_eq!(sources, ["Manabarbs"]);
}

#[test]
fn a_spell_cast_from_the_top_of_a_library_goes_back_there_above_what_was_drawn() {
    cr!("734.1", "601.2a", "121.1");
    interp!("reversal-undoes-mana-abilities");
    interp!("illegal-action-reversal-restores-libraries");
    // Future Sight: "You may play lands and cast spells from the top of your library." The
    // card drawn for the Pebble's mana is the one under the spell, which was on the stack.
    let mut t = TestGame::new(2);
    insight(&mut t, "creature");
    t.battlefield(P0, "Future Sight");
    let pebble = creature(&mut t, "Living Pebble", "Construct", "{T}: Add {R}.");
    let second = t.library_top(P0, "Shock");
    let spell = dragon_toll(&mut t, "{R}", Zone::Library(P0));
    let library = &mut t.g.players[P0.idx()].library;
    library.retain(|c| *c != spell);
    library.push(spell);
    t.g.recompute();
    let size = t.library_size(P0);
    try_to_cast(&mut t, spell);
    assert!(t.g.obj(pebble).tapped);
    assert_eq!(t.g.library_top(P0), Some(t.g.current(spell)));
    assert_eq!(t.zone(t.g.current(second)), Zone::Hand(P0));
    assert_eq!(t.library_size(P0), size - 1);
}

#[test]
fn a_kept_mana_ability_was_activated_this_turn_and_a_reversed_one_wasnt() {
    cr!("734.1", "602.5");
    interp!("reversal-undoes-mana-abilities");
    let mut t = TestGame::new(2);
    insight(&mut t, "creature");
    let kept = creature(
        &mut t,
        "Living Pebble",
        "Construct",
        "{T}: Add {R}. Activate only once each turn.",
    );
    let stone = custom_card(
        "Dull Stone",
        "Artifact",
        None,
        "{0}: Add {R}. Activate only once each turn.",
    );
    let reversed = t.custom(P0, stone, Zone::Battlefield);
    let spell = dragon_toll(&mut t, "{R}{R}", Zone::Hand(P0));
    try_to_cast(&mut t, spell);
    assert_eq!(pool(&t), [ManaType::R, ManaType::G]);
    t.g.untap(kept);
    assert!(t.activate(P0, kept, 0, &[]).is_err());
    assert!(t.activate(P0, reversed, 0, &[]).is_ok());
}

#[test]
fn the_halves_of_the_next_spell_are_settled_with_a_kept_abilitys_mana() {
    cr!("734.1", "601.2b", "601.2f", "118.13a");
    interp!("reversal-undoes-mana-abilities");
    interp!("hybrid-half-for-a-reduction");
    use mtg_engine::properties::agent::undone_difference;
    // Goblin Electromancer: "Instant and sorcery spells you cast cost {1} less to cast."
    // {2/U}{2/R}{2/W} is paid as {U}{R}{1} with the Pebble's {U} and {G} and the Mountain's
    // {R}; reversed, the Pebble's ability stays. The same spell, however its symbols are
    // listed, is then cast with that mana and the Mountain, now that there's a Dragon.
    for again in ["{2/U}{2/R}{2/W}", "{2/W}{2/R}{2/U}", "{2/R}{2/W}{2/U}"] {
        let mut t = TestGame::new(2);
        insight(&mut t, "creature");
        t.battlefield(P0, "Goblin Electromancer");
        let pebble = creature(&mut t, "Living Pebble", "Construct", "{T}: Add {U}.");
        let mountain = t.lands(P0, "Mountain", 1)[0];
        let spell = dragon_toll(&mut t, "{2/U}{2/R}{2/W}", Zone::Hand(P0));
        let before = t.g.clone();
        try_to_cast(&mut t, spell);
        assert_eq!(undone_difference(&before, &t.g), None);
        assert!(t.g.obj(pebble).tapped && !t.g.obj(mountain).tapped);
        assert_eq!(pool(&t), [ManaType::U, ManaType::G]);
        t.battlefield(P0, "Shivan Dragon");
        let spell = dragon_toll(&mut t, again, Zone::Hand(P0));
        let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
        assert!(r.is_ok(), "{again}: {r:?}");
        assert!(pool(&t).is_empty() && t.g.obj(mountain).tapped, "{again}");
    }
}

#[test]
fn a_kept_abilitys_mana_settles_no_half_of_a_spell_it_cant_be_spent_on() {
    cr!("734.1", "106.6", "601.2b", "601.2f");
    interp!("reversal-undoes-mana-abilities");
    interp!("hybrid-half-for-a-reduction");
    // Casting a creature spell is reversed; the Pebble's mana, which only a creature spell can
    // use, stays, with Fertile Insight's {G}. The instant that then costs {2/U}{2/R} less {1}
    // is paid with the land's color and the {G}, however its symbols are listed.
    for (kept, land, color) in [
        ("{U}", "Mountain", ManaType::U),
        ("{R}", "Island", ManaType::R),
    ] {
        for cost in ["{2/U}{2/R}", "{2/R}{2/U}"] {
            let mut t = TestGame::new(2);
            insight(&mut t, "creature");
            t.battlefield(P0, "Goblin Electromancer");
            let text = format!("{{T}}: Add {kept}. Spend this mana only to cast a creature spell.");
            creature(&mut t, "Living Pebble", "Construct", &text);
            let land = t.lands(P0, land, 1)[0];
            let mut def = custom_card(
                "Toll Beast",
                "Creature — Beast",
                Some((2, 2)),
                "As an additional cost to cast this spell, sacrifice a Dragon.",
            );
            def.faces[0].chars.mana_cost = ManaCost::parse(kept);
            let beast = t.custom(P0, def, Zone::Hand(P0));
            try_to_cast(&mut t, beast);
            assert_eq!(pool(&t), [color, ManaType::G]);
            t.battlefield(P0, "Shivan Dragon");
            let spell = dragon_toll(&mut t, cost, Zone::Hand(P0));
            let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
            assert!(r.is_ok(), "{kept} {cost}: {r:?}");
            assert_eq!(pool(&t), [color], "{kept} {cost}");
            assert!(t.g.obj(land).tapped, "{kept} {cost}");
        }
    }
}

#[test]
fn a_kept_mana_abilitys_own_cost_is_paid_with_the_same_halves() {
    cr!("734.1", "605.3b", "602.2b", "118.13a");
    interp!("reversal-undoes-mana-abilities");
    interp!("hybrid-half-for-a-reduction");
    use mtg_engine::properties::agent::undone_difference;
    use ManaType::{B, G, R, W};
    // The Prairie's ability draws a card, so it stays, with the lands whose mana paid for it.
    // The mana that was in the pool before isn't what it was paid with. With Heartstone
    // ("Activated abilities of creatures cost {1} less to activate. ...") {2/U}{2/R} is paid
    // as {U}{1}.
    let rows: [(&str, &[&str], &str, &[ManaType], &[ManaType]); 5] = [
        ("{R/W}", &["Mountain"], "{B}{B}", &[], &[B, B, G]),
        ("{R/W}", &["Plains"], "{B}{B}", &[], &[B, B, G]),
        ("{R/W}", &["Mountain"], "{B}{B}{W}", &[W], &[W, B, B, G]),
        (
            "{2/U}{2/R}",
            &["Island", "Wastes"],
            "{B}{B}",
            &[],
            &[B, B, G],
        ),
        (
            "{2/U}{2/R}",
            &["Island", "Wastes"],
            "{B}{B}{R}{R}",
            &[R, R],
            &[B, B, R, R, G],
        ),
    ];
    for (cost, lands, spell_cost, floating, left) in rows {
        let mut t = TestGame::new(2);
        insight(&mut t, "creature");
        if cost == "{2/U}{2/R}" {
            t.battlefield(P0, "Heartstone");
        }
        let text = format!("{cost}, {{T}}: Add {{B}}{{B}}.");
        let prairie = creature(&mut t, "Living Prairie", "Construct", &text);
        let lands: Vec<ObjectId> = lands.iter().map(|n| t.lands(P0, n, 1)[0]).collect();
        for m in floating {
            t.g.player_mut(P0).mana_pool.add_type(*m, 1);
        }
        let spell = dragon_toll(&mut t, spell_cost, Zone::Hand(P0));
        let before = t.g.clone();
        try_to_cast(&mut t, spell);
        let row = format!("{cost} for {spell_cost}: {}", t.dump_log());
        assert_eq!(undone_difference(&before, &t.g), None, "{row}");
        assert_eq!(pool(&t), left, "{row}");
        assert!(t.g.obj(prairie).tapped, "{row}");
        assert!(lands.iter().all(|l| t.g.obj(*l).tapped), "{row}");
        let kept = t.g.reversals.kept_abilities as usize;
        assert_eq!(kept, 1 + lands.len(), "{row}");
    }
}

#[test]
fn a_mana_ability_that_cant_be_performed_again_leaves_only_its_library_actions() {
    cr!("734.1");
    interp!("reversal-undoes-mana-abilities");
    use ManaType::{B, G, R};
    // Mana abilities are activated before anything else is paid (CR 601.2g-h), so nothing else
    // in an attempt makes one legal. The test does: a Swamp is there in the attempt alone.
    let mut t = TestGame::new(2);
    insight(&mut t, "creature");
    let text = "{T}: Add {B}. Activate only if you control a Swamp.";
    let hollow = custom_card("Tainted Hollow", "Land", None, text);
    let hollow = t.custom(P0, hollow, Zone::Battlefield);
    let pebble = creature(&mut t, "Living Pebble", "Construct", "{T}: Add {B}.");
    let prism = creature(&mut t, "Living Prism", "Prism", "{B}, {T}: Add {R}.");
    let hand = t.hand_size(P0);
    let before = t.g.clone();
    t.lands(P0, "Swamp", 1);
    for source in [hollow, pebble, prism] {
        t.activate(P0, source, 0, &[]).unwrap();
    }
    // The Prism's ability was paid with the Hollow's mana; the Pebble's is left.
    let black = t.g.player(P0).mana_pool.mana.iter().find(|m| m.ty == B);
    assert_eq!(black.and_then(|m| m.source), Some(pebble));
    assert_eq!((pool(&t), t.hand_size(P0)), (vec![B, R, G, G], hand + 2));
    t.g.roll_back(before);
    // The Pebble's ability stays, with its mana. The Hollow's can't, so the Prism's isn't paid
    // for again (with the Pebble's mana least of all): the card it drew is what stays of it.
    assert!(t.g.obj(pebble).tapped && !t.g.obj(hollow).tapped && !t.g.obj(prism).tapped);
    assert_eq!((pool(&t), t.hand_size(P0)), (vec![B, G], hand + 2));
    assert_eq!(t.g.reversals.kept_abilities, 1);
}

#[test]
fn a_creature_tapped_for_the_cost_isnt_tapped_for_mana() {
    cr!("601.2h", "734.1");
    // "As an additional cost to cast this spell, tap an untapped creature you control.": the
    // Forest pays {G}, whichever comes first, so nothing is reversed and no card is drawn.
    for forest_first in [true, false] {
        let mut t = TestGame::new(2);
        insight(&mut t, "creature");
        if forest_first {
            t.lands(P0, "Forest", 1);
        }
        let elf = creature(&mut t, "Living Pebble", "Construct", "{T}: Add {G}.");
        if !forest_first {
            t.lands(P0, "Forest", 1);
        }
        let mut def = custom_card(
            "Tap Toll",
            "Instant",
            None,
            "As an additional cost to cast this spell, tap an untapped creature you control.\nYou gain 1 life.",
        );
        def.faces[0].chars.mana_cost = ManaCost::parse("{G}");
        let spell = t.custom(P0, def, Zone::Hand(P0));
        let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
        assert!(r.is_ok(), "{forest_first}: {r:?}");
        assert!(t.g.obj(elf).tapped);
        assert_eq!((pool(&t).len(), t.hand_size(P0)), (0, 0));
    }
}

#[test]
fn the_rollback_property_checks_what_a_kept_mana_ability_left() {
    cr!("734.1");
    interp!("reversal-undoes-mana-abilities");
    use mtg_engine::properties::agent::undone_difference;
    // docs/PROPERTIES.md, rollback identity: with the Pebble's ability kept, everything it
    // didn't do is undone.
    let mut t = TestGame::new(2);
    insight(&mut t, "creature");
    let pebble = creature(&mut t, "Living Pebble", "Construct", "{T}: Add {R}.");
    let mountain = t.lands(P0, "Mountain", 1)[0];
    let spell = dragon_toll(&mut t, "{R}{R}", Zone::Hand(P0));
    let before = t.g.clone();
    try_to_cast(&mut t, spell);
    assert!(t.g.obj(pebble).tapped && !t.g.obj(mountain).tapped);
    assert_eq!(undone_difference(&before, &t.g), None);
    type Change = fn(&mut mtg_engine::game::Game, ObjectId);
    let wrong: [(&str, Change); 5] = [
        ("a mana missing", |g, _| {
            g.player_mut(P0).mana_pool.mana.pop();
        }),
        ("another player's mana", |g, _| {
            g.player_mut(P1).mana_pool.add_type(ManaType::R, 1);
        }),
        ("the Mountain tapped", |g, m| g.obj_mut(m).tapped = true),
        ("life lost", |g, _| g.player_mut(P0).life -= 1),
        ("damage left", |g, m| g.obj_mut(m).damage = 1),
    ];
    for (what, change) in wrong {
        let mut g = t.g.clone();
        change(&mut g, mountain);
        assert!(undone_difference(&before, &g).is_some(), "{what}");
    }
}
