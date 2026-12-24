//! What an effect has happen instead of one of several simultaneous events happens at the
//! same time as the others (CR 614.6, 510.2, 704.3): "instead exile it and create a 2/2 black
//! Zombie creature token" exiles that creature with the creatures that die at the same time,
//! and "sacrifice that many permanents instead" sacrifices them as the damage is dealt
//! (register `replacing-instructions-run-as-the-effect-applies`). So the others are as they
//! were before all of it, abilities that look back in time see all of it (CR 603.10a), and
//! the permanent is still destroyed or sacrificed. Found by the review of replace-ref-update:
//! the engine carried those instructions out before the others happened.

use crate::r506_common::custom_card;
use crate::r614_audit_common::{option_index, pick_replacements, replacement_choices};
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `by` casts the sorcery `name` with `lands` in their main phase, and everything resolves.
fn cast_sorcery(t: &mut TestGame, by: PlayerId, name: &str, lands: &[(&str, usize)]) {
    t.set_step(by, Step::PrecombatMain);
    for (l, n) in lands {
        t.lands(by, l, *n);
    }
    let s = t.hand(by, name);
    t.cast(by, s).go();
    t.resolve_all();
}

/// Effects that exile an opponent's dying creatures: one that only changes where they go,
/// and three that do something else as well.
const EXILERS: [&str; 4] = [
    "Leyline of the Void",
    "The Darkness Crystal",
    "Kalitas, Traitor of Ghet",
    "Ravenloft Adventurer",
];

/// Whether an exiler dies with the creatures.
fn is_creature(exiler: &str) -> bool {
    exiler.starts_with("Kalitas") || exiler.starts_with("Ravenloft")
}

#[test]
fn a_creature_exiled_instead_of_dying_sees_the_creatures_dying_with_it() {
    cr!("603.10a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Blood Artist: "Whenever this creature or another creature dies, target player loses 1
    // life and you gain 1 life." P1's is exiled as P0's Grizzly Bears dies: its ability looks
    // back, so it triggers, whichever effect of P0's exiles it. (Day of Judgment also has
    // Kalitas or the Adventurer die, and The Darkness Crystal's controller gains 2 life.)
    for exiler in EXILERS {
        for artist_first in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, exiler);
            let artist = artist_first.then(|| t.battlefield(P1, "Blood Artist"));
            t.battlefield(P0, "Grizzly Bears");
            let artist = artist.unwrap_or_else(|| t.battlefield(P1, "Blood Artist"));
            cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
            let case = format!("{exiler}, artist_first={artist_first}");
            assert_eq!(t.zone(t.g.current(artist)), Zone::Exile, "{case}");
            let deaths = 1 + i32::from(is_creature(exiler));
            let gained = if exiler.starts_with("The") { 2 } else { 0 };
            assert_eq!(t.life(P1), 20 + deaths, "{case}");
            assert_eq!(t.life(P0), 20 + gained - deaths, "{case}");
        }
    }
}

#[test]
fn a_creature_exiled_instead_in_a_state_based_check_sees_the_others_that_die_in_it() {
    cr!("704.3", "603.10a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // As above, with lethal damage (Pyroclasm: "~ deals 2 damage to each creature"), which
    // Kalitas and the Adventurer survive.
    for exiler in EXILERS {
        for artist_first in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, exiler);
            let artist = artist_first.then(|| t.battlefield(P1, "Blood Artist"));
            t.battlefield(P0, "Grizzly Bears");
            let artist = artist.unwrap_or_else(|| t.battlefield(P1, "Blood Artist"));
            cast_sorcery(&mut t, P1, "Pyroclasm", &[("Mountain", 2)]);
            let case = format!("{exiler}, artist_first={artist_first}");
            assert_eq!(t.zone(t.g.current(artist)), Zone::Exile, "{case}");
            let gained = if exiler.starts_with("The") { 2 } else { 0 };
            assert_eq!(t.life(P1), 21, "{case}");
            assert_eq!(t.life(P0), 19 + gained, "{case}");
        }
    }
}

#[test]
fn an_effect_replacing_the_others_deaths_finds_them_as_they_were_before() {
    cr!("614.6", "614.4");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Ambush Commander: "Forests you control are 1/1 green Elf creatures that are still
    // lands." P1's Forests are destroyed with it: they're nontoken creatures that would die,
    // so The Darkness Crystal's effect exiles each, wherever the Commander is among them.
    for commander_first in [true, false] {
        for by in [P0, P1] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "The Darkness Crystal");
            let order = if commander_first {
                ["Ambush Commander", "Forest", "Forest"]
            } else {
                ["Forest", "Forest", "Ambush Commander"]
            };
            let objs = order.map(|name| t.battlefield(P1, name));
            cast_sorcery(&mut t, by, "Day of Judgment", &[("Plains", 4)]);
            let case = format!("commander_first={commander_first}, by={by:?}");
            for x in objs {
                assert_eq!(t.zone(t.g.current(x)), Zone::Exile, "{case}");
            }
            assert_eq!(t.life(P0), 26, "{case}");
        }
    }
}

#[test]
fn a_stolen_creature_exiled_with_the_permanent_that_stole_it_is_an_opponents() {
    cr!("614.6", "614.4");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Roil Elemental: "Landfall — Whenever a land you control enters, you may gain control of
    // target creature for as long as you control this creature." P0's Hill Giant, controlled
    // by P1, would die with the Elemental: "a nontoken creature an opponent controls".
    for giant_first in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Darkness Crystal");
        let giant = giant_first.then(|| t.battlefield(P0, "Hill Giant"));
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P1, "Roil Elemental");
        let giant = giant.unwrap_or_else(|| t.battlefield(P0, "Hill Giant"));
        let land = t.hand(P1, "Island");
        t.play_land(P1, land).unwrap();
        t.answer_targets(P1, &[o(giant)]);
        t.answer_yes(P1, true);
        t.resolve_all();
        assert_eq!(t.obj_now(giant).controller, P1);
        cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
        assert_eq!(t.zone(t.g.current(giant)), Zone::Exile, "{giant_first}");
        assert_eq!(t.life(P0), 24, "giant_first={giant_first}");
    }
}

#[test]
fn a_creature_dying_with_an_exiled_one_has_the_power_it_had_with_it() {
    cr!("603.10a", "608.2h", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Ascendant Evincar: "Other black creatures get +1/+1." Mortis Dogs: "When this creature
    // dies, target player loses life equal to its power." P0's Dogs last existed as a 3/3,
    // also if a counter is put on the card the Evincar becomes (Draugr Necromancer: "If a
    // nontoken creature an opponent controls would die, exile that card with an ice counter on
    // it instead."; Dauthi Voidwalker: "If a card would be put into an opponent's graveyard
    // from anywhere, instead exile it with a void counter on it.").
    let with_counter = ["Draugr Necromancer", "Dauthi Voidwalker"];
    for exiler in EXILERS.into_iter().chain(with_counter) {
        for evincar_first in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, exiler);
            if evincar_first {
                t.battlefield(P1, "Ascendant Evincar");
            }
            let dogs = t.battlefield(P0, "Mortis Dogs");
            if !evincar_first {
                t.battlefield(P1, "Ascendant Evincar");
            }
            t.g.recompute();
            assert_eq!(t.pt(dogs), (3, 3));
            t.answer_targets(P0, &[Entity::Player(P1)]);
            cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
            assert_eq!(t.life(P1), 17, "{exiler}, evincar_first={evincar_first}");
        }
    }
}

#[test]
fn a_creature_exiled_with_a_permanent_leaving_at_the_same_time_was_exiled_with_it() {
    cr!("607.2b", "608.2h", "614.6");
    // Gisa, Glorious Resurrector: "If a creature an opponent controls would die, exile it
    // instead. At the beginning of your upkeep, put all creature cards exiled with Gisa onto
    // the battlefield under your control." With that ability on the stack, Fated Retribution
    // ("Destroy all creatures and planeswalkers.") has Gisa's effect exile Grizzly Bears as
    // Gisa dies: the ability finds that card. So does one like it activated in the opponent's
    // turn (no card has it), when the opponent's creatures leave first.
    let probe = custom_card(
        "Probe Gisa 614",
        "Creature — Human Wizard",
        Some((1, 4)),
        "If a creature an opponent controls would die, exile it instead.\n{0}: Put all creature cards exiled with Probe Gisa 614 onto the battlefield under your control.",
    );
    for printed in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let gisa = if printed {
            t.battlefield(P0, "Gisa, Glorious Resurrector")
        } else {
            t.custom(P0, probe.clone(), Zone::Battlefield)
        };
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P1, "Plains", 7);
        let wrath = t.hand(P1, "Fated Retribution");
        if printed {
            t.advance_to(P0, Step::Upkeep);
            t.settle();
        } else {
            t.activate(P0, gisa, 0, &[]).unwrap();
        }
        assert_eq!(t.stack_len(), 1);
        t.cast(P1, wrath).go();
        t.resolve();
        assert!(!t.on_battlefield(gisa));
        assert_eq!(t.zone(t.g.current(bears)), Zone::Exile, "printed={printed}");
        t.resolve_all();
        let bears = t.g.current(bears);
        assert_eq!(t.zone(bears), Zone::Battlefield, "printed={printed}");
        assert_eq!(t.obj_now(bears).controller, P0);
    }
}

#[test]
fn a_creature_exiled_instead_of_dying_was_still_destroyed() {
    cr!("701.8a", "614.6");
    ruling!(
        "Kaya's Wrath",
        "If a creature you control is destroyed but put into a zone other than a graveyard, you will gain life for it."
    );
    ruling!(
        "Noxious Gearhulk",
        "If it is destroyed but put into a zone other than a graveyard, you'll gain life."
    );
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Kaya's Wrath: "Destroy all creatures. You gain life equal to the number of creatures
    // you controlled that were destroyed this way." P1's effect exiles P0's two creatures.
    for exiler in EXILERS {
        let mut t = TestGame::new(2);
        t.battlefield(P1, exiler);
        let mine = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
        cast_sorcery(&mut t, P0, "Kaya's Wrath", &[("Plains", 2), ("Swamp", 2)]);
        for x in mine {
            assert_eq!(t.zone(t.g.current(x)), Zone::Exile, "{exiler}");
        }
        assert_eq!(t.life(P0), 22, "{exiler}");
    }
    // Noxious Gearhulk: "When this creature enters, you may destroy another target creature.
    // If a creature is destroyed this way, you gain life equal to its toughness." P0's own
    // effect exiles P1's Hill Giant (3/3), alone.
    for exiler in EXILERS {
        let mut t = TestGame::new(2);
        t.battlefield(P0, exiler);
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_targets(P0, &[o(giant)]);
        t.answer_yes(P0, true);
        t.enter(P0, "Noxious Gearhulk");
        t.resolve_all();
        assert_eq!(t.zone(t.g.current(giant)), Zone::Exile, "{exiler}");
        let crystal = if exiler.starts_with("The") { 2 } else { 0 };
        assert_eq!(t.life(P0), 23 + crystal, "{exiler}");
    }
}

#[test]
fn a_creature_exiled_instead_of_dying_was_still_sacrificed() {
    cr!("701.21a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Mayhem Devil: "Whenever a player sacrifices a permanent, this creature deals 1 damage
    // to any target." P1 sacrifices Grizzly Bears, as a cost (Village Rites) or as P0's
    // Cruel Edict instructs.
    for exiler in EXILERS {
        for cost in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, exiler);
            t.battlefield(P1, "Mayhem Devil");
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P1, &[o(bears)]);
            t.answer_targets(P1, &[Entity::Player(P0)]);
            if cost {
                cast_sorcery(&mut t, P1, "Village Rites", &[("Swamp", 1)]);
            } else {
                cast_sorcery(&mut t, P0, "Cruel Edict", &[("Swamp", 2)]);
            }
            let case = format!("{exiler}, cost={cost}");
            assert_eq!(t.zone(t.g.current(bears)), Zone::Exile, "{case}");
            let gained = if exiler.starts_with("The") { 2 } else { 0 };
            assert_eq!(t.life(P0), 19 + gained, "{case}");
        }
    }
}

#[test]
fn what_happens_instead_of_several_simultaneous_events_is_one_event() {
    cr!("603.2c", "614.6", "704.3");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Marneus Calgar: "Whenever one or more tokens you control enter, draw a card." Two of
    // P1's creatures would die at the same time, so the two Zombies created for Kalitas,
    // Traitor of Ghet enter at the same time, whether an effect destroys them (Plague Wind:
    // "Destroy all creatures you don't control. They can't be regenerated."), a check of
    // state-based actions does (Pyroclasm), or they're sacrificed (Barter in Blood: "Each
    // player sacrifices two creatures of their choice."; "Then all creatures are sacrificed
    // simultaneously").
    ruling!(
        "Barter in Blood",
        "Then all creatures are sacrificed simultaneously."
    );
    for (spell, lands) in [
        ("Plague Wind", vec![("Swamp", 9)]),
        ("Pyroclasm", vec![("Mountain", 2)]),
        ("Barter in Blood", vec![("Swamp", 4)]),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        t.battlefield(P0, "Marneus Calgar");
        let mine = [0, 1].map(|_| t.battlefield(P0, "Hill Giant"));
        t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P1, "Grizzly Bears");
        let hand = t.hand_size(P0);
        t.answer_choose(P0, &mine.map(o));
        cast_sorcery(&mut t, P0, spell, &lands);
        assert_eq!(t.named_on_battlefield("Zombie Token").len(), 2, "{spell}");
        assert_eq!(t.hand_size(P0), hand + 1, "{spell}");
    }
    // Vengeful Townsfolk: "Whenever one or more other creatures you control die, put a +1/+1
    // counter on this creature." Two creatures sacrificed for Dralnu, Lich Lord, dealt damage
    // by two sources at the same time, die at the same time.
    let mut t = TestGame::new(2);
    let townsfolk = t.battlefield(P0, "Vengeful Townsfolk");
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    let mine = [0, 1].map(|_| t.battlefield(P0, "Grizzly Bears"));
    let elves = ["Llanowar Elves", "Elvish Mystic"].map(|c| t.battlefield(P1, c));
    for x in mine {
        t.answer_choose(P0, &[o(x)]);
    }
    combat_damage(&mut t, elves.map(|e| (e, o(dralnu), 1)), [0, 1]);
    t.resolve_all();
    assert!(mine.iter().all(|x| !t.on_battlefield(*x)));
    assert_eq!(t.counters(townsfolk, "+1/+1"), 1);
}

#[test]
fn a_creature_leaving_in_the_event_doesnt_see_what_enters_or_is_gained_in_it() {
    cr!("603.10", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Soul Warden: "Whenever another creature enters, you gain 1 life." Epicure of Blood:
    // "Whenever you gain life, each opponent loses 1 life." Neither ability looks back in
    // time, and as the Zombie has entered or the life is gained, the creature is gone.
    for (exiler, watcher) in [
        ("Kalitas, Traitor of Ghet", "Soul Warden"),
        ("The Darkness Crystal", "Epicure of Blood"),
    ] {
        for dies in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, exiler);
            t.battlefield(P0, watcher);
            t.battlefield(P1, "Grizzly Bears");
            if dies {
                cast_sorcery(&mut t, P0, "Day of Judgment", &[("Plains", 4)]);
            } else {
                cast_sorcery(&mut t, P0, "Plague Wind", &[("Swamp", 9)]);
            }
            let case = format!("{watcher}, dies={dies}");
            let seen = i32::from(!dies);
            if watcher == "Soul Warden" {
                assert_eq!(t.named_on_battlefield("Zombie Token").len(), 1, "{case}");
                assert_eq!(t.life(P0), 20 + seen, "{case}");
            } else {
                assert_eq!(t.life(P0), 22, "{case}");
                assert_eq!(t.life(P1), 20 - seen, "{case}");
            }
        }
    }
}

#[test]
fn counters_put_on_a_creature_leaving_in_the_event_arent_on_it_as_it_leaves() {
    cr!("603.10a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Ravenous Slime: "If a creature an opponent controls would die, instead exile it and put
    // a number of +1/+1 counters equal to that creature's power on this creature." The Slime
    // dies with P1's Hill Giant. The Ozolith: "Whenever a creature you control leaves the
    // battlefield, if it had counters on it, put those counters on The Ozolith."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ravenous Slime");
    let ozolith = t.battlefield(P0, "The Ozolith");
    let giant = t.battlefield(P1, "Hill Giant");
    cast_sorcery(&mut t, P0, "Day of Judgment", &[("Plains", 4)]);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
    assert!(t.in_graveyard(P0, "Ravenous Slime"));
    assert_eq!(t.counters(ozolith, "+1/+1"), 0);
}

#[test]
fn cards_drawn_instead_are_drawn_once_the_event_has_happened() {
    cr!("121.7", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P1's The Darkness Crystal exiles P0's Notion Thief and has P1 gain 2 life, and their
    // Nefarious Lich has them draw two cards instead: after the event, so without Notion
    // Thief's "If an opponent would draw a card except the first one they draw in each of
    // their draw steps, instead that player skips that draw and you draw a card."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "The Darkness Crystal");
    t.battlefield(P1, "Nefarious Lich");
    let thief = t.battlefield(P0, "Notion Thief");
    let hands = [t.hand_size(P0), t.hand_size(P1)];
    cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
    assert_eq!(t.zone(t.g.current(thief)), Zone::Exile);
    assert_eq!(t.life(P1), 20);
    assert_eq!([t.hand_size(P0), t.hand_size(P1)], [hands[0], hands[1] + 2]);
}

#[test]
fn cards_drawn_instead_are_drawn_once_an_aura_is_destroyed_for_umbra_armor() {
    cr!("121.7", "614.6", "702.89a", "702.52a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P0's The Darkness Crystal exiles P1's Hill Giant and has P0 gain 2 life, so P0's
    // Nefarious Lich has them draw two cards instead. For Umbra Mystic ("Auras attached to
    // permanents you control have umbra armor.") the Moldervine Cloak on P0's Grizzly Bears is
    // destroyed instead of them, in the event: it's in the graveyard for the draws, one of
    // which P0 replaces with its dredge 2.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Darkness Crystal");
    t.battlefield(P0, "Nefarious Lich");
    t.battlefield(P0, "Umbra Mystic");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let cloak = t.battlefield(P0, "Moldervine Cloak");
    t.g.attach(cloak, o(bears));
    let giant = t.battlefield(P1, "Hill Giant");
    let (hand, library) = (t.hand_size(P0), t.library_size(P0));
    t.answer_yes(P0, true);
    cast_sorcery(&mut t, P0, "Day of Judgment", &[("Plains", 4)]);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
    assert!(t.on_battlefield(bears) && t.in_graveyard(P0, "Umbra Mystic"));
    assert!(t.in_hand(P0, "Moldervine Cloak"));
    assert_eq!(t.hand_size(P0), hand + 2);
    assert_eq!(t.library_size(P0), library - 3);
}

#[test]
fn cards_drawn_instead_of_a_devoured_creature_dying_are_drawn_once_its_gone() {
    cr!("121.7", "614.6", "702.82a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // As P0's Mycoloth enters with another creature it devours Notion Thief ("If an opponent
    // would draw a card except the first one they draw in each of their draw steps, instead
    // that player skips that draw and you draw a card."). P1's The Darkness Crystal exiles it
    // and has P1 gain 2 life, for which P1's Nefarious Lich has them draw two cards instead,
    // after the event in which the Thief left.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "The Darkness Crystal");
    t.battlefield(P1, "Nefarious Lich");
    let thief = t.battlefield(P0, "Notion Thief");
    for name in ["Mycoloth", "Grizzly Bears"] {
        t.graveyard(P0, name);
    }
    t.answer_choose(P0, &[o(thief)]);
    let hands = [t.hand_size(P0), t.hand_size(P1)];
    cast_sorcery(&mut t, P0, "Rise of the Dark Realms", &[("Swamp", 9)]);
    assert_eq!(t.zone(t.g.current(thief)), Zone::Exile);
    let mycoloth = t.named_on_battlefield("Mycoloth")[0];
    assert_eq!(t.counters(mycoloth, "+1/+1"), 2);
    assert_eq!(t.life(P1), 20);
    assert_eq!([t.hand_size(P0), t.hand_size(P1)], [hands[0], hands[1] + 2]);
}

#[test]
fn cards_drawn_instead_of_lifes_gained_for_lifelink_are_drawn_after_the_damage_event() {
    // P0 attacks with Undead Alchemist ("If a Zombie you control would deal combat damage to
    // a player, instead that player mills that many cards.") and Walking Corpse, blocked by
    // P1's Vampire Nighthawk (lifelink). The life gain is a result of the same damage event,
    // so the cards P1's Nefarious Lich has them draw instead come after what the event is,
    // the four cards milled.
    cr!("121.7", "120.3f", "510.2", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        for name in [
            "Hill Giant",
            "Craw Wurm",
            "Island",
            "Island",
            "Island",
            "Island",
        ] {
            t.library_top(P1, name);
        }
        let alchemist = t.battlefield(P0, "Undead Alchemist");
        let corpse = t.battlefield(P0, "Walking Corpse");
        t.battlefield(P1, "Nefarious Lich");
        let nighthawk = t.battlefield(P1, "Vampire Nighthawk");
        let hand = t.hand_size(P1);
        // (Of the two effects that would replace the damage, P1 applies the Alchemist's.)
        pick_replacements(&mut t, P1, &[0]);
        let damage = [
            (alchemist, Entity::Player(P1), 4),
            (nighthawk, o(corpse), 2),
        ];
        combat_damage(&mut t, damage, order);
        t.settle();
        let choices = replacement_choices(&t);
        assert_eq!(option_index(&choices[0].1, "Undead Alchemist"), 0);
        assert_eq!(t.life(P1), 20);
        assert_eq!(t.hand_size(P1), hand + 2);
        for name in ["Hill Giant", "Craw Wurm"] {
            assert!(t.in_hand(P1, name), "{order:?}: {name}");
        }
        let milled = &t.g.players[P1.idx()].graveyard;
        assert_eq!(milled.len(), 4, "{order:?}");
        assert!(milled.iter().all(|c| t.g.obj(*c).chars.name == "Island"));
    }
}

/// P0 attacks P1 with Szadek, Lord of Secrets ("If Szadek would deal combat damage to a
/// player, instead put that many +1/+1 counters on Szadek and that player mills that many
/// cards") and Grizzly Bears, whose damage is offered in the order `order`. If another effect
/// would replace Szadek's 5 damage too, P1 applies Szadek's.
fn szadek_and_bears_deal_combat_damage(t: &mut TestGame, order: [usize; 2]) {
    let szadek = t.battlefield(P0, "Szadek, Lord of Secrets");
    let bears = t.battlefield(P0, "Grizzly Bears");
    pick_replacements(t, P1, &[1]);
    let damage = [
        (szadek, Entity::Player(P1), 5),
        (bears, Entity::Player(P1), 2),
    ];
    combat_damage(t, damage, order);
    t.settle();
    let choices = replacement_choices(t);
    assert_eq!(option_index(&choices[0].1, "Szadek"), 1, "{order:?}");
    assert_eq!(t.counters(szadek, "+1/+1"), 5, "{order:?}");
}

#[test]
fn cards_milled_instead_of_damage_arent_exiled_instead_of_the_damage_dealt_with_it() {
    cr!("510.2", "614.6", "701.17a", "104.3e");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Nefarious Lich: "If damage would be dealt to you, exile that many cards from your
    // graveyard instead. If you can't, you lose the game." The five cards Szadek mills are put
    // into the graveyard as the two for the Bears' damage are exiled from it: those have to be
    // there before.
    for order in [[0, 1], [1, 0]] {
        for cards in [1, 2] {
            let mut t = TestGame::new(2);
            for _ in 0..cards {
                t.graveyard(P1, "Island");
            }
            for _ in 0..5 {
                t.library_top(P1, "Forest");
            }
            t.battlefield(P1, "Nefarious Lich");
            szadek_and_bears_deal_combat_damage(&mut t, order);
            assert_eq!(t.has_lost(P1), cards < 2, "{order:?}, {cards} cards");
            if cards == 2 {
                let graveyard = &t.g.players[P1.idx()].graveyard;
                assert_eq!(graveyard.len(), 5, "{order:?}");
                assert!(graveyard.iter().all(|c| t.g.obj(*c).chars.name == "Forest"));
                assert_eq!(t.g.exile.len(), 2, "{order:?}");
            }
        }
    }
}

#[test]
fn cards_milled_in_the_event_arent_shuffled_away_instead_of_a_loss_in_it() {
    cr!("510.2", "614.6", "701.17a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Lich's Mirror",
        "If the creature is put into your graveyard, it isn't shuffled into your library."
    );
    // P1 can't exile two cards for Nefarious Lich, so P1 would lose the game, and does what
    // Lich's Mirror says instead: the Island in P1's graveyard is shuffled into the library,
    // the five cards put there in the same event aren't.
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        t.graveyard(P1, "Island");
        t.battlefield(P1, "Nefarious Lich");
        t.battlefield(P1, "Lich's Mirror");
        let library = t.g.player(P1).library.len();
        szadek_and_bears_deal_combat_damage(&mut t, order);
        assert!(!t.has_lost(P1), "{order:?}");
        assert_eq!(t.g.players[P1.idx()].graveyard.len(), 5, "{order:?}");
        // The Island, the Lich and the Mirror; five cards milled, seven drawn.
        assert_eq!(t.g.player(P1).library.len(), library + 3 - 5 - 7);
        assert_eq!(t.hand_size(P1), 7, "{order:?}");
    }
}

#[test]
fn what_follows_the_event_finds_what_it_put_somewhere() {
    cr!("121.7", "510.2", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // The Island is exiled in the event that puts the cards milled for Szadek into the
    // graveyard; those are exiled after the draw, which comes once all of the event has
    // happened. (No card has this effect.)
    let text = "If damage would be dealt to you, instead exile all cards from your graveyard, \
                then draw a card, then exile all cards from your graveyard.";
    let shell = || custom_card("Probe Shell 614", "Enchantment", None, text);
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        t.graveyard(P1, "Island");
        t.custom(P1, shell(), Zone::Battlefield);
        szadek_and_bears_deal_combat_damage(&mut t, order);
        assert_eq!(t.hand_size(P1), 1, "{order:?}");
        assert!(t.g.players[P1.idx()].graveyard.is_empty(), "{order:?}");
        assert_eq!(t.g.exile.len(), 6, "{order:?}");
    }
}

#[test]
fn a_token_created_in_the_event_isnt_sacrificed_instead_of_damage_in_it() {
    cr!("510.2", "614.6", "701.21a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P0's Kill-Suit Cultist has Hill Giant destroyed instead of being dealt damage, so P1's
    // Kalitas creates a Zombie as P1's Dralnu, dealt damage at the same time, has P1
    // sacrifice two permanents: Kalitas and Dralnu, as the Zombie isn't there yet.
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        let cultist = t.battlefield(P0, "Kill-Suit Cultist");
        t.lands(P0, "Swamp", 1);
        t.activate(P0, cultist, 0, &[o(giant)]).unwrap();
        t.resolve();
        let dralnu = t.battlefield(P1, "Dralnu, Lich Lord");
        let kalitas = t.battlefield(P1, "Kalitas, Traitor of Ghet");
        let damage = [(kalitas, o(giant), 3), (giant, o(dralnu), 2)];
        combat_damage(&mut t, damage, order);
        t.settle();
        for (p, d) in t.asked() {
            if let Decision::ChooseEntities { candidates, .. } = d {
                assert_eq!((p, candidates.len()), (P1, 2), "{order:?}");
            }
        }
        assert_eq!(t.zone(t.g.current(giant)), Zone::Exile, "{order:?}");
        assert!(!t.on_battlefield(dralnu) && !t.on_battlefield(kalitas));
        let zombies = t.named_on_battlefield("Zombie Token").len();
        assert_eq!(zombies, 1, "{order:?}");
    }
}

#[test]
fn what_happens_instead_isnt_there_as_the_others_are_replaced() {
    // An effect that replaces another of the events finds the game as it was before them, so
    // neither with the Zombie created for Kalitas, Traitor of Ghet nor without the Aura
    // destroyed for umbra armor. (No card has these effects.)
    cr!("614.6", "614.4", "702.89a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    let ward_with = |replaced_by: &str| {
        let text = format!("If a creature you control would die, instead {replaced_by}.");
        custom_card("Probe Ward 614b", "Enchantment", None, &text)
    };
    let offered = |t: &TestGame| -> Vec<Vec<String>> {
        t.asked()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { candidates, .. } if p == P0 => Some(
                    (candidates.iter().filter_map(|e| e.object()))
                        .map(|x| t.g.obj(x).chars.name.to_string())
                        .collect(),
                ),
                _ => None,
            })
            .collect()
    };
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let kalitas = t.battlefield(P0, "Kalitas, Traitor of Ghet");
    let giant = t.battlefield(P0, "Hill Giant");
    let text = "put a +1/+1 counter on a creature you control";
    t.custom(P0, ward_with(text), Zone::Battlefield);
    cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    assert!(t.on_battlefield(kalitas) && t.on_battlefield(giant));
    assert_eq!(t.named_on_battlefield("Zombie Token").len(), 1);
    assert_eq!(offered(&t), [["Kalitas, Traitor of Ghet", "Hill Giant"]; 2]);

    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let ward = t.custom(P0, ward_with("sacrifice an enchantment"), Zone::Battlefield);
    let umbra = t.battlefield(P0, "Hyena Umbra");
    t.g.objects[umbra.0 as usize].attached_to = Some(o(bears));
    t.g.dirty = true;
    t.answer_choose(P0, &[o(umbra)]);
    cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
    assert_eq!(offered(&t), [["Probe Ward 614b", "Hyena Umbra"]]);
    assert!(t.on_battlefield(bears) && t.on_battlefield(giant) && t.on_battlefield(ward));
    assert!(t.in_graveyard(P0, "Hyena Umbra"));

    // An enchantment that would be destroyed with the creature can be the one sacrificed for
    // it, and changes zones once. (Akroma's Vengeance: "Destroy all artifacts, creatures, and
    // enchantments.")
    for names in [
        ["Glorious Anthem", "Hill Giant"],
        ["Hill Giant", "Glorious Anthem"],
    ] {
        let mut t = TestGame::new(2);
        let objs = names.map(|c| t.battlefield(P0, c));
        t.custom(P0, ward_with("sacrifice an enchantment"), Zone::Battlefield);
        let anthem = objs[names.iter().position(|n| *n == "Glorious Anthem").unwrap()];
        t.answer_choose(P0, &[o(anthem)]);
        cast_sorcery(&mut t, P1, "Akroma's Vengeance", &[("Plains", 6)]);
        let mut graveyard: Vec<String> = (t.g.players[P0.idx()].graveyard.iter())
            .map(|c| t.g.obj(*c).chars.name.to_string())
            .collect();
        graveyard.sort();
        assert_eq!(graveyard, ["Glorious Anthem", "Probe Ward 614b"]);
        assert_eq!(t.named_on_battlefield("Glorious Anthem").len(), 0);
        assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1, "{names:?}");
        assert_eq!(offered(&t), [["Glorious Anthem", "Probe Ward 614b"]]);
    }
}

#[test]
fn a_regenerating_permanent_doesnt_change_what_happens_to_the_others() {
    cr!("614.6", "701.19a", "702.12b", "614.17a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Guardian Beast: "As long as this creature is untapped, noncreature artifacts you control
    // ... have indestructible". Regenerating instead of being destroyed taps it, at the same
    // time as the others are destroyed: Sol Ring couldn't be.
    for order in 0..3 {
        let mut t = TestGame::new(2);
        let mut names = ["Guardian Beast", "Grizzly Bears", "Sol Ring"];
        names.rotate_left(order);
        for name in names {
            t.battlefield(P0, name);
        }
        t.lands(P0, "Plains", 1);
        let beast = t.named_on_battlefield("Guardian Beast")[0];
        let ward = t.hand(P0, "Death Ward");
        t.cast(P0, ward).target(beast).go();
        t.resolve_all();
        cast_sorcery(&mut t, P1, "Akroma's Vengeance", &[("Plains", 6)]);
        assert!(t.on_battlefield(beast) && t.obj_now(beast).tapped);
        assert_eq!(t.named_on_battlefield("Sol Ring").len(), 1, "{names:?}");
        assert!(t.in_graveyard(P0, "Grizzly Bears"));
    }
    // Watchdog: "As long as this creature is untapped, all creatures attacking you get
    // -1/-0." It regenerates as P0's attacking Mortis Dogs ("Whenever this creature attacks,
    // it gets +2/+0 until end of turn.") dies: with a power of 3, as it last existed.
    for dogs_first in [true, false] {
        let mut t = TestGame::new(2);
        let dogs = dogs_first.then(|| t.battlefield(P0, "Mortis Dogs"));
        let dog = t.battlefield(P1, "Watchdog");
        let dogs = dogs.unwrap_or_else(|| t.battlefield(P0, "Mortis Dogs"));
        t.lands(P1, "Plains", 8);
        let ward = t.hand(P1, "Death Ward");
        let wrath = t.hand(P1, "Fated Retribution");
        t.set_step(P0, Step::PrecombatMain);
        let attack = Answer::Attackers(vec![(dogs, Entity::Player(P1))]);
        t.answer(P0, DecisionKind::Attackers, attack);
        t.advance_to(P0, Step::DeclareAttackers);
        t.resolve_all();
        assert_eq!(t.pt(dogs), (3, 2));
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.cast(P1, ward).target(dog).go();
        t.resolve_all();
        t.cast(P1, wrath).go();
        t.resolve_all();
        assert!(t.on_battlefield(dog) && t.obj_now(dog).tapped);
        assert_eq!(t.life(P1), 17, "dogs_first={dogs_first}");
    }
}

#[test]
fn an_aura_destroyed_for_umbra_armor_is_there_as_the_others_die() {
    cr!("702.89a", "614.6", "603.10a", "608.2h");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Yavimaya Enchantress: "This creature gets +1/+1 for each enchantment on the
    // battlefield." It dies as a 3/3 while Hyena Umbra is destroyed to save Grizzly Bears.
    // Stalking Vengeance: "Whenever another creature you control dies, it deals damage equal
    // to its power to target player or planeswalker."
    for check in [false, true] {
        for bears_first in [true, false] {
            let mut t = TestGame::new(2);
            let bears = bears_first.then(|| t.battlefield(P0, "Grizzly Bears"));
            let enchantress = t.battlefield(P0, "Yavimaya Enchantress");
            let bears = bears.unwrap_or_else(|| t.battlefield(P0, "Grizzly Bears"));
            t.battlefield(P0, "Stalking Vengeance");
            t.lands(P0, "Plains", 1);
            let umbra = t.hand(P0, "Hyena Umbra");
            t.cast(P0, umbra).target(bears).go();
            t.resolve_all();
            let umbra = t.g.current(umbra);
            assert_eq!(t.pt(enchantress), (3, 3));
            t.answer_targets(P0, &[Entity::Player(P1)]);
            if check {
                // 3 damage to each creature: Grizzly Bears is a 3/3 with the Umbra, and
                // Stalking Vengeance a 5/5.
                cast_sorcery(&mut t, P1, "Sweltering Suns", &[("Mountain", 3)]);
            } else {
                cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
            }
            let case = format!("check={check}, bears_first={bears_first}");
            assert!(
                t.on_battlefield(bears) && !t.on_battlefield(umbra),
                "{case}"
            );
            assert!(!t.on_battlefield(enchantress), "{case}");
            assert_eq!(t.life(P1), 17, "{case}");
        }
    }
}

#[test]
fn a_creature_dying_sees_the_aura_destroyed_for_umbra_armor_with_it() {
    cr!("702.89a", "614.6", "603.10a", "704.3");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Femeref Enchantress: "Whenever an enchantment is put into a graveyard from the
    // battlefield, draw a card." It dies in the event in which Hyena Umbra is destroyed to
    // save Grizzly Bears.
    for check in [false, true] {
        for bears_first in [true, false] {
            let mut t = TestGame::new(2);
            let bears = bears_first.then(|| t.battlefield(P0, "Grizzly Bears"));
            let enchantress = t.battlefield(P0, "Femeref Enchantress");
            let bears = bears.unwrap_or_else(|| t.battlefield(P0, "Grizzly Bears"));
            let umbra = t.battlefield(P0, "Hyena Umbra");
            t.g.objects[umbra.0 as usize].attached_to = Some(o(bears));
            t.g.dirty = true;
            let hand = t.hand_size(P0);
            if check {
                // 3 damage to each creature: Grizzly Bears is a 3/3 with the Umbra.
                cast_sorcery(&mut t, P1, "Sweltering Suns", &[("Mountain", 3)]);
            } else {
                cast_sorcery(&mut t, P1, "Day of Judgment", &[("Plains", 4)]);
            }
            let case = format!("check={check}, bears_first={bears_first}");
            assert!(
                t.on_battlefield(bears) && !t.on_battlefield(umbra),
                "{case}"
            );
            assert!(!t.on_battlefield(enchantress), "{case}");
            assert_eq!(t.hand_size(P0), hand + 1, "{case}");
        }
    }
}

/// Simultaneous combat damage of `amount` from each source to each recipient, in the order
/// `order` gives them.
fn combat_damage<const N: usize>(
    t: &mut TestGame,
    events: [(ObjectId, Entity, u32); N],
    order: [usize; N],
) {
    t.g.deal_damage_batch(order.map(|i| events[i]).to_vec(), true);
}

#[test]
fn permanents_sacrificed_instead_of_damage_leave_as_the_other_damage_is_dealt() {
    cr!("510.2", "614.6", "702.15b", "702.16e");
    ruling!(
        "Dralnu, Lich Lord",
        "they deal or are dealt damage at the same time that they're sacrificed"
    );
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Dralnu, Lich Lord: "If damage would be dealt to Dralnu, sacrifice that many permanents
    // instead." P0's Hill Giant deals its damage with the lifelink of Whip of Erebos
    // ("Creatures you control have lifelink"), sacrificed at the same time.
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        let whip = t.battlefield(P0, "Whip of Erebos");
        let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
        let giant = t.battlefield(P0, "Hill Giant");
        let island = t.battlefield(P0, "Island");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_choose(P0, &[o(whip), o(island)]);
        let damage = [(bears, o(dralnu), 2), (giant, Entity::Player(P1), 3)];
        combat_damage(&mut t, damage, order);
        t.settle();
        assert!(!t.on_battlefield(whip) && !t.on_battlefield(island));
        assert!(t.on_battlefield(dralnu));
        assert_eq!([t.life(P0), t.life(P1)], [23, 17], "{order:?}");
    }
    // Absolute Law: "All creatures have protection from red." Sacrificed the same way, it
    // still prevents the damage P1's Hill Giant would deal to P0's Craw Wurm.
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        let law = t.battlefield(P0, "Absolute Law");
        let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
        let wurm = t.battlefield(P0, "Craw Wurm");
        let island = t.battlefield(P0, "Island");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_choose(P0, &[o(law), o(island)]);
        let damage = [(bears, o(dralnu), 2), (giant, o(wurm), 3)];
        combat_damage(&mut t, damage, order);
        t.settle();
        assert!(!t.on_battlefield(law) && !t.on_battlefield(island));
        assert_eq!(t.obj_now(wurm).damage, 0, "{order:?}");
    }
}

#[test]
fn a_player_loses_life_once_as_permanents_are_sacrificed_instead_of_other_damage() {
    cr!("120.3a", "120.4c", "510.2", "614.4", "614.6");
    ruling!(
        "Dralnu, Lich Lord",
        "Any abilities of the sacrificed permanents that would trigger on that damage don't trigger, but abilities of other permanents that trigger on that damage do."
    );
    interp!(
        "damage-life-loss-per-source",
        "replacing-instructions-run-as-the-effect-applies"
    );
    // Vilis, Broker of Blood: "Whenever you lose life, draw that many cards. (Damage causes
    // loss of life.)" Creatures of P1's deal 2 and 3 damage to P0 as another deals 1 to
    // Dralnu, for which P0 sacrifices Vilis or an Island: P0 loses 5 life at once, and Vilis
    // doesn't see it if it was sacrificed as the damage was dealt.
    for sacrifice_vilis in [true, false] {
        for order in [[0, 1, 2], [1, 0, 2], [1, 2, 0]] {
            let mut t = TestGame::new(2);
            let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
            let vilis = t.battlefield(P0, "Vilis, Broker of Blood");
            let island = t.battlefield(P0, "Island");
            let names = ["Llanowar Elves", "Grizzly Bears", "Hill Giant"];
            let [elves, bears, giant] = names.map(|c| t.battlefield(P1, c));
            let sacrificed = if sacrifice_vilis { vilis } else { island };
            t.answer_choose(P0, &[o(sacrificed)]);
            let hand = t.hand_size(P0);
            let damage = [
                (elves, o(dralnu), 1),
                (bears, Entity::Player(P0), 2),
                (giant, Entity::Player(P0), 3),
            ];
            combat_damage(&mut t, damage, order);
            t.settle();
            let case = format!("sacrifice_vilis={sacrifice_vilis}, {order:?}");
            assert!(!t.on_battlefield(sacrificed), "{case}");
            assert_eq!(t.life(P0), 15, "{case}");
            assert_eq!(t.stack_len(), usize::from(!sacrifice_vilis), "{case}");
            t.resolve_all();
            let drawn = if sacrifice_vilis { 0 } else { 5 };
            assert_eq!(t.hand_size(P0), hand + drawn, "{case}");
        }
    }
    // Bloodletter of Aclazotz: "If an opponent would lose life during your turn, they lose
    // twice that much life instead." Sacrificed as P0's Hill Giant deals 3 damage to P1, it
    // was there before the damage.
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
        let bloodletter = t.battlefield(P0, "Bloodletter of Aclazotz");
        let giant = t.battlefield(P0, "Hill Giant");
        let elves = t.battlefield(P1, "Llanowar Elves");
        t.set_step(P0, Step::CombatDamage);
        t.answer_choose(P0, &[o(bloodletter)]);
        let damage = [(elves, o(dralnu), 1), (giant, Entity::Player(P1), 3)];
        combat_damage(&mut t, damage, order);
        t.settle();
        assert!(!t.on_battlefield(bloodletter), "{order:?}");
        assert_eq!(t.life(P1), 14, "{order:?}");
    }
}

#[test]
fn damage_from_two_sources_is_replaced_with_sacrifices_at_the_same_time() {
    cr!("510.2", "614.6", "603.10a");
    ruling!(
        "Dralnu, Lich Lord",
        "Dralnu may be one of the permanents you sacrifice while applying its replacement effect."
    );
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Two creatures deal 1 damage to Dralnu at the same time. Sacrificed for the first,
    // Dralnu itself still replaces the second.
    let mut t = TestGame::new(2);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    let islands = t.lands(P0, "Island", 3);
    let elves = ["Llanowar Elves", "Elvish Mystic"].map(|c| t.battlefield(P1, c));
    t.answer_choose(P0, &[o(dralnu)]);
    t.answer_choose(P0, &[o(islands[0])]);
    let damage = elves.map(|e| (e, o(dralnu), 1));
    combat_damage(&mut t, damage, [0, 1]);
    t.settle();
    assert!(t.in_graveyard(P0, "Dralnu, Lich Lord"));
    assert!(!t.on_battlefield(islands[0]) && t.on_battlefield(islands[1]));
    // Blood Artist, sacrificed for the first, sees Grizzly Bears sacrificed for the second:
    // it triggers twice.
    let mut t = TestGame::new(2);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    let artist = t.battlefield(P0, "Blood Artist");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = ["Llanowar Elves", "Elvish Mystic"].map(|c| t.battlefield(P1, c));
    t.answer_choose(P0, &[o(artist)]);
    t.answer_choose(P0, &[o(bears)]);
    for _ in 0..2 {
        t.answer_targets(P0, &[Entity::Player(P1)]);
    }
    let damage = elves.map(|e| (e, o(dralnu), 1));
    combat_damage(&mut t, damage, [0, 1]);
    t.resolve_all();
    assert!(!t.on_battlefield(artist) && !t.on_battlefield(bears));
    assert_eq!([t.life(P0), t.life(P1)], [22, 18]);
}

#[test]
fn a_permanent_shuffled_away_as_its_controller_would_lose_sees_the_creatures_dying_then() {
    cr!("704.3", "603.10a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Lich's Mirror: "If you would lose the game, instead shuffle your hand, your graveyard,
    // and all permanents you own into your library, then draw seven cards and your life total
    // becomes 20." The combat damage that has P0 lose also kills P1's Grizzly Bears: P0's
    // Blood Artist leaves at the same time, so it triggers.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lich's Mirror");
    let artist = t.battlefield(P0, "Blood Artist");
    let elves = t.battlefield(P0, "Elvish Visionary");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.players[P0.idx()].life = 3;
    t.answer_targets(P0, &[Entity::Player(P1)]);
    let damage = [(elves, o(bears), 2), (giant, Entity::Player(P0), 3)];
    combat_damage(&mut t, damage, [0, 1]);
    t.resolve_all();
    assert!(!t.on_battlefield(artist) && !t.on_battlefield(elves));
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!([t.life(P0), t.life(P1)], [21, 19]);
}

#[test]
fn a_creature_dying_as_permanents_are_shuffled_away_is_as_it_was_with_them() {
    // The check in which P0, saved by Lich's Mirror, shuffles all permanents P0 owns into
    // their library is one event with P1's creature dying in it (CR 704.3), whose last known
    // information is from before the event.
    cr!("704.3", "614.6", "603.10a", "608.2h");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Mortis Dogs",
        "The loss of life is equal to Mortis Dogs’s power as it last existed on the battlefield."
    );
    ruling!(
        "Hateful Eidolon",
        "If an Aura you control is destroyed at the same time as the creature it enchants, Hateful Eidolon's triggered ability counts that Aura to determine whether it triggers and how many cards you'll draw."
    );
    let saved = |others: &[&str], dying: (PlayerId, &str), aura: Option<&str>| {
        let mut t = TestGame::new(2);
        for _ in 0..12 {
            t.library_top(P0, "Forest");
        }
        let mirror = t.battlefield(P0, "Lich's Mirror");
        for name in others {
            t.battlefield(P0, name);
        }
        let creature = t.battlefield(dying.0, dying.1);
        if let Some(name) = aura {
            let aura = t.battlefield(P0, name);
            t.g.objects[aura.0 as usize].attached_to = Some(o(creature));
        }
        t.g.dirty = true;
        t.g.objects[creature.0 as usize].damage = 5;
        t.g.players[P0.idx()].life = 0;
        t.answer_targets(P1, &[Entity::Player(P0)]);
        t.settle();
        t.resolve_all();
        assert!(t.in_graveyard(dying.0, dying.1), "{}", t.dump_log());
        assert!(!t.on_battlefield(mirror), "{}", t.dump_log());
        ([t.life(P0), t.life(P1)], t.hand_size(P0))
    };
    // Ascendant Evincar: "Other black creatures get +1/+1." Mortis Dogs, a black 2/2: "When
    // this creature dies, target player loses life equal to its power."
    let dogs = saved(&["Ascendant Evincar"], (P1, "Mortis Dogs"), None);
    assert_eq!(dogs, ([17, 20], 7));
    // Zulaport Cutthroat: "Whenever this creature or another creature you control dies, each
    // opponent loses 1 life and you gain 1 life." P0 controlled the creature with Control
    // Magic.
    let bears = (P1, "Grizzly Bears");
    let stolen = saved(&["Zulaport Cutthroat"], bears, Some("Control Magic"));
    assert_eq!(stolen, ([21, 19], 7));
    // Hateful Eidolon: "Whenever an enchanted creature dies, draw a card for each Aura you
    // controlled that was attached to it."
    let enchanted = saved(&["Hateful Eidolon"], bears, Some("Pacifism"));
    assert_eq!(enchanted, ([20, 20], 8));
}

#[test]
fn counters_the_damage_puts_on_a_creature_sacrificed_in_the_event_arent_on_it_as_it_leaves() {
    // P1's Boggart Ram-Gang ("Wither (This deals damage to creatures in the form of -1/-1
    // counters.)") deals 3 damage to P0's Craw Wurm, sacrificed instead of the damage dealt to
    // Dralnu at the same time. The Ozolith: "Whenever a creature you control leaves the
    // battlefield, if it had counters on it, put those counters on The Ozolith."
    cr!("510.2", "614.6", "603.10a", "120.3d");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Dralnu, Lich Lord",
        "they deal or are dealt damage at the same time that they're sacrificed"
    );
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        let ozolith = t.battlefield(P0, "The Ozolith");
        let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
        let wurm = t.battlefield(P0, "Craw Wurm");
        let elves = t.battlefield(P1, "Llanowar Elves");
        let gang = t.battlefield(P1, "Boggart Ram-Gang");
        t.answer_choose(P0, &[o(wurm)]);
        let damage = [(elves, o(dralnu), 1), (gang, o(wurm), 3)];
        combat_damage(&mut t, damage, order);
        t.settle();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Craw Wurm") && t.on_battlefield(dralnu));
        assert_eq!(t.counters(ozolith, "-1/-1"), 0, "{order:?}");
    }
}

#[test]
fn a_card_exiled_instead_with_a_counter_has_it_as_its_exiled() {
    cr!("614.6", "122.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Ravenloft Adventurer: "If a creature an opponent controls would die, instead exile it
    // and put a hit counter on it." The Adventurer dies with them, or not.
    for spell in ["Day of Judgment", "Plague Wind"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ravenloft Adventurer");
        let dying = ["Blood Artist", "Grizzly Bears"].map(|c| t.battlefield(P1, c));
        let lands = if spell == "Plague Wind" {
            ("Swamp", 9)
        } else {
            ("Plains", 4)
        };
        cast_sorcery(&mut t, P0, spell, &[lands]);
        for x in dying {
            let card = t.g.current(x);
            assert_eq!(t.zone(card), Zone::Exile, "{spell}");
            assert_eq!(t.counters(card, "hit"), 1, "{spell}");
        }
    }
}
