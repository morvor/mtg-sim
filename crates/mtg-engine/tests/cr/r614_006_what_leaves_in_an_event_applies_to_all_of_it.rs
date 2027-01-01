//! CR 614.6, 704.3: the parts of one event (a state-based action check, combat damage, "each
//! player loses 2 life") happen together, whatever order they're worked out in: what leaves in
//! it, or ends as something leaves, still applies to the others, and players lose together.
//! See also `r614_006_what_replaces_part_of_an_event_happens_with_the_rest.rs`.

use crate::r506_common::custom_card;
use crate::r614_audit_common::{cast_resolve, pick_replacements, supported};
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Simultaneous combat damage of each amount from its source to its recipient.
fn combat_damage(t: &mut TestGame, events: &[(ObjectId, Entity, u32)]) {
    t.g.deal_damage_batch(events.to_vec(), true);
    t.settle();
}

/// `p` chooses `ty` as `name` enters under their control.
fn enter_naming(t: &mut TestGame, p: PlayerId, name: &str, ty: &str) -> ObjectId {
    supported(name);
    let i = subtype_lists()
        .creature
        .iter()
        .position(|x| x == ty)
        .unwrap_or_else(|| panic!("no creature type {ty}"));
    t.answer(p, DecisionKind::Option, Answer::Index(i));
    let id = t.enter(p, name);
    t.settle();
    assert!(t.obj_now(id).chars.has_subtype(ty), "{name}");
    id
}

#[test]
fn damage_and_life_gained_in_one_event_reduce_the_life_total_as_a_whole() {
    cr!("120.4d", "120.3a", "120.3f", "510.2", "614.1a");
    interp!("life-floor-counts-life-gained-in-the-same-damage-event");
    interp!("life-total-reduced-by-an-event-replaced-once");
    supported("Enduring Angel // Angelic Enforcer");
    // Enduring Angel: "If your life total would be reduced to 0 or less, instead transform
    // this creature and your life total becomes 3." At 5 life, P0 is dealt 6 while the 2
    // damage of a creature of theirs with lifelink gains them 2: the event leaves them at 1.
    // Dealt 7, it would leave them at 0: it leaves them at 3, the 2 life gained in it counted.
    for (damage, transforms) in [(6, false), (7, true)] {
        for first in [0, 1] {
            let mut t = TestGame::new(2);
            let angel = t.battlefield(P0, "Enduring Angel // Angelic Enforcer");
            let nighthawk = t.battlefield(P0, "Vampire Nighthawk");
            let wurm = t.battlefield(P1, "Craw Wurm");
            t.g.players[P0.idx()].life = 5;
            let mut events = [
                (wurm, Entity::Player(P0), damage),
                (nighthawk, Entity::Player(P1), 2),
            ];
            events.rotate_left(first);
            combat_damage(&mut t, &events);
            let name = t.obj_now(angel).chars.name.clone();
            assert_eq!(name == "Angelic Enforcer", transforms, "{events:?}");
            assert_eq!(t.life(P0), if transforms { 3 } else { 1 }, "{events:?}");
            assert!(!t.has_lost(P0));
        }
    }
}

#[test]
fn each_player_loses_life_at_the_same_time() {
    cr!("608.2e", "101.4", "614.4", "104.4a");
    ruling!(
        "Enduring Angel // Angelic Enforcer",
        "Applying the replacement effect can't cause Enduring Angel to transform if it isn't a double-faced permanent"
    );
    supported("Risky Shortcut");
    // P0 and P1, at 2 life, each control a Clone that is a copy of Enduring Angel: "If your
    // life total would be reduced to 0 or less, instead transform this creature and your life
    // total becomes 3. Then if this creature didn't transform this way, you lose the game."
    // Risky Shortcut: "Draw two cards. Each player loses 2 life." Neither Clone can transform,
    // and both players lose at the same time: the game is a draw.
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P1, "Enduring Angel // Angelic Enforcer");
    let clones = [P0, P1].map(|p| {
        t.answer_choose(p, &[o(angel)]);
        t.enter(p, "Clone")
    });
    t.settle();
    for c in clones {
        assert_eq!(t.obj_now(c).chars.name, "Enduring Angel");
    }
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Murder", &[o(angel)]);
    assert!(!t.on_battlefield(angel));
    for p in [P0, P1] {
        t.g.players[p.idx()].life = 2;
    }
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Risky Shortcut", &[]);
    assert!(t.has_lost(P0) && t.has_lost(P1), "{}", t.dump_log());
}

#[test]
fn a_player_loses_with_the_creature_they_control() {
    cr!("704.3", "104.3b", "800.4a", "800.4d", "603.3a");
    ruling!(
        "Blood Tyrant",
        "Blood Tyrant’s third ability will trigger no matter how a player loses the game"
    );
    // P3's Blood Tyrant ("Whenever a player loses the game, put five +1/+1 counters on this
    // creature."), which P1 controls with Control Magic. P1 and P2 lose in the same check: P1
    // controlled it as they did, so its abilities are those of a player who has left the game,
    // and P3 gets it back without counters. P0's own gets five for each of them.
    let mut t = TestGame::new(4);
    let own = t.battlefield(P0, "Blood Tyrant");
    let tyrant = t.battlefield(P3, "Blood Tyrant");
    let aura = t.battlefield(P1, "Control Magic");
    t.g.objects[aura.0 as usize].attached_to = Some(o(tyrant));
    t.g.dirty = true;
    t.g.recompute();
    assert_eq!(t.obj_now(tyrant).controller, P1);
    for p in [P1, P2] {
        t.g.players[p.idx()].life = 0;
    }
    t.settle();
    t.resolve_all();
    assert!(t.has_lost(P1) && t.has_lost(P2));
    assert!(t.on_battlefield(tyrant));
    assert_eq!(t.obj_now(tyrant).controller, P3);
    let counters = [tyrant, own].map(|c| t.counters(c, "+1/+1"));
    assert_eq!(counters, [0, 10], "{}", t.dump_log());
    assert!(!t.has_lost(P0) && !t.has_lost(P3));
}

#[test]
fn a_creature_that_cant_get_counters_while_another_remains_doesnt_as_that_one_leaves() {
    cr!("611.2b", "614.6", "614.17a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Suncleanser",
        "that player may apply that replacement effect, but they won’t get counters."
    );
    // Suncleanser: "Remove all counters from target creature. It can't have counters put on it
    // for as long as this creature remains on the battlefield." P0's Ravenous Slime ("If a
    // creature an opponent controls would die, instead exile it and put a number of +1/+1
    // counters equal to that creature's power on this creature.") exiles it in the event it
    // leaves in: it still remained before. Another creature that dies later gives counters.
    supported("Suncleanser");
    let mut t = TestGame::new(2);
    let slime = t.battlefield(P0, "Ravenous Slime");
    t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.answer_targets(P1, &[o(slime)]);
    let suncleanser = t.enter(P1, "Suncleanser");
    t.resolve_all();
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Murder", &[o(suncleanser)]);
    assert!(t.in_exile("Suncleanser"));
    assert_eq!(t.counters(slime, "+1/+1"), 0, "{}", t.dump_log());
    cast_resolve(&mut t, P0, "Murder", &[o(bears)]);
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(t.counters(slime, "+1/+1"), 2);
}

#[test]
fn a_token_created_in_the_event_an_enchantment_leaves_in_is_the_type_it_gave() {
    cr!("614.4", "614.6", "614.12", "613.1d");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Conspiracy",
        "Replacement effects that modify creatures of a certain type as they enter the battlefield will apply (or not apply) after you apply this effect."
    );
    ruling!(
        "Kalitas, Traitor of Ghet",
        "If Kalitas dies at the same time as creatures your opponents control, those creature cards will be exiled and you'll get that many Zombies."
    );
    // P0 controls Conspiracy naming Elf ("Creatures you control are the chosen type."),
    // Metallic Mimic naming Elf ("Each other creature you control of the chosen type enters
    // with an additional +1/+1 counter on it.") and Kalitas ("If a nontoken creature an
    // opponent controls would die, instead exile that card and create a 2/2 black Zombie
    // creature token."). Planar Cleansing destroys them all, and P1's Craw Wurm: the Zombie
    // enters with Mimic's counter as an Elf, and only as an Elf.
    for (named, counters) in [(true, 1), (false, 0)] {
        let mut t = TestGame::new(2);
        if named {
            enter_conspiracy(&mut t, "Elf");
        }
        enter_naming(&mut t, P0, "Metallic Mimic", "Elf");
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        t.battlefield(P1, "Craw Wurm");
        t.set_step(P0, Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Planar Cleansing", &[]);
        assert!(t.in_exile("Craw Wurm"));
        assert!(t.in_graveyard(P0, "Metallic Mimic"));
        assert_eq!(t.in_graveyard(P0, "Conspiracy"), named);
        let zombies = t.named_on_battlefield("Zombie Token");
        assert_eq!(zombies.len(), 1, "{}", t.dump_log());
        assert_eq!(t.counters(zombies[0], "+1/+1"), counters, "{named}");
        // Conspiracy is gone: it's a Zombie.
        assert!(t.obj_now(zombies[0]).chars.has_subtype("Zombie"));
        assert!(!t.obj_now(zombies[0]).chars.has_subtype("Elf"));
    }
}

/// P0 controls Conspiracy naming `ty`.
fn enter_conspiracy(t: &mut TestGame, ty: &str) -> ObjectId {
    supported("Conspiracy");
    let i = subtype_lists().creature.iter().position(|x| x == ty);
    t.answer(P0, DecisionKind::Option, Answer::Index(i.expect("a type")));
    t.enter(P0, "Conspiracy")
}

#[test]
fn a_creature_whose_control_ends_in_the_event_can_be_sacrificed_in_it() {
    cr!("510.2", "614.6", "701.21a");
    ruling!(
        "Dralnu, Lich Lord",
        "they deal or are dealt damage at the same time that they're sacrificed"
    );
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Two creatures deal 1 damage to Dralnu ("If damage would be dealt to Dralnu, sacrifice
    // that many permanents instead.") at the same time. Control Magic, sacrificed for it, still
    // gives P0 control of P1's Grizzly Bears, sacrificed with it. The Bears deal their damage at
    // the same time.
    let mut t = TestGame::new(2);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    t.battlefield(P0, "Island");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = t.battlefield(P0, "Control Magic");
    t.g.objects[aura.0 as usize].attached_to = Some(o(bears));
    t.g.dirty = true;
    t.g.recompute();
    let elves = ["Llanowar Elves", "Elvish Mystic"].map(|c| t.battlefield(P1, c));
    t.answer_choose(P0, &[o(aura), o(bears)]);
    let [first, second] = elves.map(|e| (e, o(dralnu), 1));
    combat_damage(&mut t, &[first, second, (bears, Entity::Player(P1), 2)]);
    assert!(t.on_battlefield(dralnu));
    assert_eq!(t.life(P1), 18);
    assert!(t.in_graveyard(P0, "Control Magic"), "{}", t.dump_log());
    assert!(t.in_graveyard(P1, "Grizzly Bears"), "{}", t.dump_log());
}

#[test]
fn a_trigger_made_as_part_of_the_event_finds_what_it_put_somewhere() {
    cr!("603.7a", "603.12", "614.6", "608.2h");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P0's Warden puts a counter on itself instead of being destroyed by the Day of Judgment
    // that destroys their Grizzly Bears. That happens as part of the event, but what triggers
    // on it, or later in the turn, resolves once the event is over, and finds the Bears in the
    // graveyard. So does the trigger of "exile it instead. When you do, ..." (Nemata, Primeval
    // Warden). (No printed card has a trigger made in an "instead" look for anything.)
    let counter = "If this creature would be destroyed, instead put a +1/+1 counter on it.";
    let exile = "If a creature an opponent controls would die, exile it instead.";
    for (instead, trigger) in [
        (counter, "When you do"),
        (counter, "At the beginning of the next end step"),
        (exile, "When you do"),
    ] {
        let text = format!(
            "{instead} {trigger}, return all creature cards from your graveyard to your hand."
        );
        let warden = custom_card("Warden", "Creature — Treefolk", Some((2, 6)), &text);
        let mut t = TestGame::new(2);
        let warden = t.custom(P0, warden, Zone::Battlefield);
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P1, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Day of Judgment", &[]);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.on_battlefield(warden), instead == counter, "{text}");
        assert_eq!(t.in_exile("Hill Giant"), instead == exile, "{text}");
        assert!(t.in_hand(P0, "Grizzly Bears"), "{text}: {}", t.dump_log());
    }
}

#[test]
fn cards_milled_in_the_event_are_those_on_top_of_the_library_before_it() {
    cr!("510.2", "614.6", "701.17a", "104.3e");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Szadek, Lord of Secrets",
        "that player chooses which effect applies first"
    );
    // P1, with no cards in their graveyard to exile for the Bears' damage (Nefarious Lich),
    // would lose the game, and shuffles their permanents into their library instead (Lich's
    // Mirror). The five cards Szadek mills in the same event are the five on top before it,
    // whichever creature's damage is worked out first.
    let top = ["Shock", "Opt", "Duress", "Giant Growth", "Pacifism"];
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Nefarious Lich");
        t.battlefield(P1, "Lich's Mirror");
        for c in top {
            t.library_top(P1, c);
        }
        let szadek = t.battlefield(P0, "Szadek, Lord of Secrets");
        let bears = t.battlefield(P0, "Grizzly Bears");
        pick_replacements(&mut t, P1, &[1]);
        let damage = [
            (szadek, Entity::Player(P1), 5),
            (bears, Entity::Player(P1), 2),
        ];
        combat_damage(&mut t, &order.map(|i| damage[i]));
        assert!(!t.has_lost(P1), "{order:?}");
        assert_eq!(t.graveyard_size(P1), 5, "{order:?}");
        for c in top {
            assert!(t.in_graveyard(P1, c), "{order:?}: {c}");
        }
    }
}

#[test]
fn cards_exiled_from_a_library_in_the_event_are_those_on_top_of_it_before() {
    cr!("510.2", "614.6", "104.3e", "616.1");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Lich's Mirror",
        "Lich's Mirror doesn't affect spells on the stack, cards that have been exiled, or permanents you control but don't own."
    );
    // As above, with cards exiled from the library: P1 applies a card like Crumbling Sanctuary,
    // but worded for each creature's damage, to Hill Giant's 3 damage and Nefarious Lich to the
    // Bears'. (Crumbling Sanctuary's own effect would take all of it.)
    let sanctuary = crate::r105_util::card_from_text(
        "Test Sanctuary",
        "{4}",
        "Artifact",
        None,
        "If a creature would deal damage to a player, that player exiles that many cards from \
         the top of their library instead.",
    );
    let top = ["Shock", "Opt", "Duress"];
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Nefarious Lich");
        t.battlefield(P1, "Lich's Mirror");
        t.custom(P0, sanctuary.clone(), Zone::Battlefield);
        for c in top {
            t.library_top(P1, c);
        }
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P0, "Grizzly Bears");
        // (The sanctuary is the second option.)
        pick_replacements(&mut t, P1, &order.map(|i| 1 - i));
        let damage = [
            (giant, Entity::Player(P1), 3),
            (bears, Entity::Player(P1), 2),
        ];
        combat_damage(&mut t, &order.map(|i| damage[i]));
        assert!(!t.has_lost(P1), "{order:?}");
        assert_eq!(t.g.exile.len(), 3, "{order:?}");
        for c in top {
            assert!(t.in_exile(c), "{order:?}: {c}");
        }
    }
}

#[test]
fn a_player_who_loses_for_several_parts_of_an_event_loses_once() {
    cr!("510.2", "614.6", "104.3e");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Lich's Mirror",
        "a single Lich's Mirror will replace all of them. You'll do what Lich's Mirror says just once."
    );
    // P1 has no card to exile for either of two creatures' damage (Nefarious Lich: "If you
    // can't, you lose the game."). Lich's Mirror ("If you would lose the game, instead shuffle
    // your hand, your graveyard, and all permanents you own into your library, then draw seven
    // cards and your life total becomes 20.") replaces that once: P1 has seven cards in hand,
    // not fourteen.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Nefarious Lich");
    t.battlefield(P1, "Lich's Mirror");
    let damage =
        ["Grizzly Bears", "Hill Giant"].map(|c| (t.battlefield(P0, c), Entity::Player(P1), 2));
    combat_damage(&mut t, &damage);
    assert!(!t.has_lost(P1));
    assert_eq!((t.hand_size(P1), t.life(P1)), (7, 20), "{}", t.dump_log());
}

#[test]
fn damage_to_several_opponents_is_prevented_separately_for_each() {
    cr!("615.5", "615.12", "510.2");
    interp!("prevention-of-a-sources-damage-happens-for-each");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    ruling!(
        "The Mindskinner",
        "Damage dealt to an opponent by a source you control will be replaced only once"
    );
    // (The rest of it, "with that opponent milling that many cards", contradicts the card's
    // text, "each opponent mills": docs/RULING_DISCREPANCIES.md.)
    interp!("ruling-contradicting-oracle-gives-way");
    ruling!(
        "The Water Crystal",
        "each opponent mills eight more cards than originally instructed"
    );
    // The Mindskinner: "If a source you control would deal damage to an opponent, prevent that
    // damage and each opponent mills that many cards." P0's Grizzly Bears deal 2 to P1 as Hill
    // Giant deals 3 to P2, or to P1 too: each opponent mills two cards, and three cards. A
    // second Mindskinner changes nothing (Mirror Gallery: "The "legend rule" doesn't apply.").
    // The Water Crystal ("If an opponent would mill one or more cards, they mill that many
    // cards plus four instead.") adds four to each, and two of them eight.
    for name in ["The Mindskinner", "The Water Crystal", "Mirror Gallery"] {
        supported(name);
    }
    for giants_opponent in [P2, P1] {
        for (skinners, crystals, milled) in [(1, 0, 5), (2, 0, 5), (1, 1, 13), (1, 2, 21)] {
            let mut t = TestGame::new(3);
            t.battlefield(P0, "Mirror Gallery");
            for _ in 0..skinners {
                t.battlefield(P0, "The Mindskinner");
            }
            for _ in 0..crystals {
                t.battlefield(P0, "The Water Crystal");
            }
            for p in [P1, P2] {
                for _ in 0..milled {
                    t.library_top(p, "Forest");
                }
            }
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            combat_damage(
                &mut t,
                &[
                    (bears, Entity::Player(P1), 2),
                    (giant, Entity::Player(giants_opponent), 3),
                ],
            );
            assert_eq!([t.life(P1), t.life(P2)], [20, 20]);
            let graveyards = [t.graveyard_size(P1), t.graveyard_size(P2)];
            let case = format!("{skinners} {crystals} {giants_opponent:?}");
            assert_eq!(graveyards, [milled; 2], "{case}");
        }
    }
    // Damage that can't be prevented (Leyline of Punishment: "Damage can't be prevented.") is
    // dealt, and the rest happens in the same way: two and three cards, four added to each.
    supported("Leyline of Punishment");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "The Mindskinner");
    t.battlefield(P0, "The Water Crystal");
    t.battlefield(P0, "Leyline of Punishment");
    for p in [P1, P2] {
        for _ in 0..13 {
            t.library_top(p, "Forest");
        }
    }
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    combat_damage(
        &mut t,
        &[
            (bears, Entity::Player(P1), 2),
            (giant, Entity::Player(P2), 3),
        ],
    );
    assert_eq!([t.life(P1), t.life(P2)], [18, 17]);
    assert_eq!([t.graveyard_size(P1), t.graveyard_size(P2)], [13; 2]);
    // Hostility: "If a spell you control would deal damage to an opponent, prevent that damage.
    // Create a 3/1 red Elemental Shaman creature token with haste for each 1 damage prevented
    // this way." Flame Rift deals 4 damage to each player; Peregrin Took adds a Food each time
    // tokens would be created.
    for name in ["Hostility", "Peregrin Took", "Flame Rift"] {
        supported(name);
    }
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Hostility");
    t.battlefield(P0, "Peregrin Took");
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Flame Rift", &[]);
    assert_eq!([t.life(P0), t.life(P1), t.life(P2)], [16, 20, 20]);
    assert_eq!(t.named_on_battlefield("Elemental Shaman Token").len(), 8);
    assert_eq!(t.named_on_battlefield("Food Token").len(), 2);
}
