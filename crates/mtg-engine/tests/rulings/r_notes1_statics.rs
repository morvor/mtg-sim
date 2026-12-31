//! Notes on Marvel Super Heroes (item rulings-notes-1): static and replacement effects,
//! effects that change what a permanent is, and damage that is remembered.

use crate::r_notes1_common::*;
use crate::r_p021_common::{giant_growth, has_subtype};
use crate::r_s01_common::supported;
use crate::r_s02_common::{can_activate, create_token, destroy, target_candidates};
use crate::r_s04_common::crew;
use crate::r_s05_common::enter;
use crate::r_s06_common::{attach_new, attached_to, damage, give_control, has_kw};
use crate::r_s07_common::damage_on;
use crate::r_s25_common::cast_new;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// --- Counters ----------------------------------------------------------------------------------

const SAMSON: &str = "Doc Samson, Super Psychiatrist";

#[test]
fn doc_samson_adds_one_counter_and_each_of_him_one_more() {
    cr!("614.1c", "616.1", "122.6a", "306.5b");
    release_note!("Doc Samson, Super Psychiatrist", "3a981898");
    release_note!("Doc Samson, Super Psychiatrist", "6318abb8");
    supported(SAMSON);
    supported("Mirror Gallery");
    for samsons in 0..=3u32 {
        let mut t = TestGame::new(2);
        // Mirror Gallery: "The 'legend rule' doesn't apply."
        t.battlefield(P0, "Mirror Gallery");
        for _ in 0..samsons {
            t.battlefield(P0, SAMSON);
        }
        t.settle();
        assert_eq!(t.named_on_battlefield(SAMSON).len(), samsons as usize);
        // Entering with counters: Phantom Tiger with two +1/+1 counters, Jace Beleren with
        // loyalty 3, a creature with none.
        let tiger = enter(&mut t, P0, "Phantom Tiger");
        assert_eq!(plus1(&t, tiger), 2 + samsons);
        assert_eq!(t.pt(tiger), (3 + samsons as i32, 2 + samsons as i32));
        let jace = enter(&mut t, P0, "Jace Beleren");
        assert_eq!(t.counters(jace, "loyalty"), 3 + samsons);
        let bears = enter(&mut t, P0, "Grizzly Bears");
        assert_eq!(plus1(&t, bears), 0);
        // Put on a permanent already there.
        grow(&mut t, P0, bears, 3);
        assert_eq!(plus1(&t, bears), 3 + samsons);
        // P1's permanents are none of his business.
        let theirs = enter(&mut t, P1, "Phantom Tiger");
        assert_eq!(plus1(&t, theirs), 2);
        grow(&mut t, P0, theirs, 1);
        assert_eq!(plus1(&t, theirs), 3);
    }
}

#[test]
fn kid_loki_knows_who_put_the_counters_and_when() {
    cr!("611.3a", "702.11b", "122.1");
    release_note!("Kid Loki", "90120a5f");
    const LOKI: &str = "Kid Loki";
    supported(LOKI);
    // Counters put by P0 before Kid Loki came; by P1; by P0 on a creature P1 controlled then.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Grizzly Bears");
    let by_p1 = t.battlefield(P0, "Grizzly Bears");
    let stolen = t.battlefield(P1, "Grizzly Bears");
    let plain = t.battlefield(P0, "Grizzly Bears");
    grow(&mut t, P0, mine, 1);
    grow(&mut t, P1, by_p1, 1);
    grow(&mut t, P0, stolen, 1);
    let hexproof =
        |t: &TestGame| [mine, by_p1, stolen, plain].map(|c| has_kw(t, c, KeywordKind::Hexproof));
    assert_eq!(hexproof(&t), [false; 4]);
    let loki = t.battlefield(P0, LOKI);
    t.g.recompute();
    assert_eq!(hexproof(&t), [true, false, false, false]);
    give_control(&mut t, stolen, P0);
    assert_eq!(hexproof(&t), [true, false, true, false]);
    // P1's Shock can't target those two.
    let from = t.asked().len();
    cast_rich(&mut t, P1, "Shock", &[P1.into()]);
    let offered = target_candidates(&t, P1, from).concat();
    assert_eq!(
        [mine, by_p1, stolen, plain].map(|c| offered.contains(&e(c))),
        [false, true, false, true]
    );
    t.resolve_all();
    // The counters needn't be there still.
    t.g.objects[mine.0 as usize].counters.clear();
    t.g.recompute();
    assert_eq!(plus1(&t, mine), 0);
    assert_eq!(hexproof(&t), [true, false, true, false]);
    // Only while Kid Loki is there, and only this turn.
    give_control(&mut t, loki, P1);
    assert_eq!(hexproof(&t), [false; 4]);
    give_control(&mut t, loki, P0);
    assert_eq!(hexproof(&t), [true, false, true, false]);
    t.advance_to(P1, Step::Upkeep);
    t.g.recompute();
    assert_eq!(hexproof(&t), [false; 4]);
}

// --- Doctor Doom -----------------------------------------------------------------------------------

#[test]
fn damage_waits_for_doctor_doom_to_lose_indestructible_but_deathtouch_doesnt() {
    cr!("120.6", "704.5g", "704.5h", "702.12b", "702.2b");
    release_note!("Doctor Doom", "851251d4");
    release_note!("Doctor Doom", "dc94c78c");
    const DOOM: &str = "Doctor Doom";
    supported(DOOM);
    // An artifact creature or a Plan makes him indestructible.
    for keeper in ["Ornithopter", "Claim the Kingdom"] {
        for deathtouch in [false, true] {
            let mut t = TestGame::new(2);
            let doom = t.battlefield(P0, DOOM);
            let keeper = t.battlefield(P0, keeper);
            t.g.recompute();
            assert!(has_kw(&t, doom, KeywordKind::Indestructible));
            let source = t.battlefield(
                P1,
                if deathtouch {
                    "Typhoid Rats"
                } else {
                    "Hill Giant"
                },
            );
            damage(&mut t, source, if deathtouch { 1 } else { 3 }, doom);
            assert!(t.on_battlefield(doom));
            assert_eq!(damage_on(&t, doom), if deathtouch { 1 } else { 3 });
            // Later in the turn, after another spell.
            cast_new(&mut t, P1, "Shock", &[P0.into()]);
            t.resolve_all();
            assert!(t.on_battlefield(doom));
            give_control(&mut t, keeper, P1);
            t.settle();
            assert_eq!(t.on_battlefield(doom), deathtouch);
        }
    }
    // With the damage gone at the end of the turn, losing it later does nothing.
    let mut t = TestGame::new(2);
    let doom = t.battlefield(P0, DOOM);
    let keeper = t.battlefield(P0, "Ornithopter");
    let source = t.battlefield(P1, "Hill Giant");
    damage(&mut t, source, 3, doom);
    t.advance_to(P1, Step::Upkeep);
    destroy(&mut t, keeper);
    assert!(t.on_battlefield(doom));
}

// --- Epic Fight ---------------------------------------------------------------------------------------

#[test]
fn epic_fight_adds_the_power_and_toughness_there_are_as_it_resolves() {
    cr!("701.10b", "608.2h", "701.14a", "613.4c");
    release_note!("Epic Fight", "9564aaeb");
    supported("Epic Fight");
    let cast = |t: &mut TestGame, modes: &[usize], targets: &[ObjectId]| {
        let card = t.hand(P0, "Epic Fight");
        rich(t, P0);
        let mut c = t.cast(P0, card).modes(modes);
        for x in targets {
            c = c.target(*x);
        }
        c.go();
    };
    // A Giant grown in response, and again after it: 3/3, 4/4, then +4/+4, then +3/+3.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    cast(&mut t, &[0], &[giant]);
    grow(&mut t, P0, giant, 1);
    t.resolve_all();
    assert_eq!(t.pt(giant), (8, 8));
    giant_growth(&mut t, P0, giant);
    t.resolve_all();
    assert_eq!(t.pt(giant), (11, 11));
    // It is a bonus: a base power and toughness of 0/1 set later keep it.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    cast(&mut t, &[0], &[wurm]);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (12, 8));
    cast_rich(&mut t, P0, "Turn to Frog", &[e(wurm)]);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (1 + 6, 1 + 4));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(wurm), (6, 4));
    // Both modes: doubled first, it fights with the doubled power.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Colossal Dreadmaw");
    cast(&mut t, &[0, 1], &[giant, giant, theirs]);
    t.resolve_all();
    assert!(!t.on_battlefield(theirs));
    // (6 damage from the Dreadmaw to the 6/6.)
    assert!(!t.on_battlefield(giant));
}

// --- Frozen in Ice --------------------------------------------------------------------------------------

const ICE: &str = "Frozen in Ice";

#[test]
fn a_creature_frozen_in_ice_cant_be_untapped_for_a_cost_or_by_choice() {
    cr!("614.17b", "614.17c", "118.3", "118.12", "608.2d", "122.1d");
    release_note!("Frozen in Ice", "7c162365");
    supported(ICE);
    supported("Halo Fountain");
    supported("Soldevi Golem");
    // Halo Fountain: "{W}, {T}, Untap a tapped creature you control: Create a 1/1 green and
    // white Citizen creature token."
    let mut t = TestGame::new(2);
    let fountain = old(&mut t, P0, "Halo Fountain");
    let frozen = t.battlefield(P0, "Hill Giant");
    t.g.tap(frozen);
    rich(&mut t, P0);
    assert!(can_activate(&mut t, P0, fountain));
    attach_new(&mut t, P1, ICE, frozen);
    assert!(!can_activate(&mut t, P0, fountain));
    assert!(t.activate(P0, fountain, 0, &[]).is_err());
    // A stun counter on it doesn't help: the untapping can't happen, so nothing replaces it.
    t.g.add_counters(e(frozen), "stun", 1, None);
    assert!(!can_activate(&mut t, P0, fountain));
    t.g.untap(frozen);
    assert!(tapped(&t, frozen));
    assert_eq!(t.counters(frozen, "stun"), 1);
    // With another tapped creature, that is the one.
    let other = t.battlefield(P0, "Grizzly Bears");
    t.g.tap(other);
    t.activate(P0, fountain, 0, &[]).unwrap();
    assert!(!tapped(&t, other) && tapped(&t, frozen));
    // An additional cost of a spell (no card has one that untaps something).
    let thaw = crate::r_s01_common::custom_card(
        "Thaw",
        "Instant",
        "{W}",
        None,
        "As an additional cost to cast this spell, untap a tapped creature you control.\nDraw a card.",
    );
    for ice in [true, false] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        t.g.tap(giant);
        if ice {
            attach_new(&mut t, P1, ICE, giant);
        }
        let card = t.custom(P0, thaw.clone(), mtg_engine::object::Zone::Hand(P0));
        rich(&mut t, P0);
        assert_eq!(t.cast(P0, card).try_go().is_err(), ice);
        assert_eq!(tapped(&t, giant), ice);
    }
    // Soldevi Golem: "At the beginning of your upkeep, you may untap target tapped creature an
    // opponent controls. If you do, untap this creature."
    for ice in [true, false] {
        let mut t = TestGame::new(2);
        let golem = t.battlefield(P0, "Soldevi Golem");
        let giant = t.battlefield(P1, "Hill Giant");
        t.g.tap(golem);
        t.g.tap(giant);
        if ice {
            attach_new(&mut t, P0, ICE, giant);
        }
        t.answer_targets(P0, &[e(giant)]);
        t.answer_yes(P0, true);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(waiting(&t, golem), 1);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(yes_no(&t, P0, from).len(), usize::from(!ice));
        assert_eq!(tapped(&t, giant), ice);
        assert_eq!(tapped(&t, golem), ice, "{}", t.dump_log());
    }
}

#[test]
fn a_replacement_that_would_untap_a_frozen_creature_still_replaces_the_event() {
    cr!("614.1a", "614.6", "614.10", "609.3");
    release_note!("Frozen in Ice", "f39fb6ae");
    // Time Vault's "If you would begin your turn while this artifact is tapped, you may skip that
    // turn instead. If you do, untap this artifact.", which a Giant has got since it was frozen.
    supported("Time Vault");
    let vault = mtg_engine::card::card("Time Vault");
    let ability = (vault.front().chars.abilities.iter())
        .find(|a| a.text.contains("skip that turn"))
        .expect("the replacement effect")
        .clone();
    for ice in [true, false] {
        for skip in [true, false] {
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P0, "Hill Giant");
            t.g.tap(giant);
            if ice {
                attach_new(&mut t, P1, ICE, giant);
            }
            let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
            ctx.targets = vec![vec![e(giant)]];
            t.g.exec(
                &Effect::Modify {
                    what: Sel::Target(0),
                    mods: vec![Modification::AddAbility(ability.clone())],
                    duration: Duration::Permanent,
                },
                &mut ctx,
            );
            t.settle();
            assert!(tapped(&t, giant));
            t.set_step(P1, Step::End);
            let number = t.g.turn.number;
            t.answer_yes(P0, skip);
            // Whose upkeep comes next.
            t.advance_to_step(Step::Upkeep);
            assert_eq!(t.g.turn.active, if skip { P1 } else { P0 }, "{ice} {skip}");
            assert!(t.g.turn.number > number);
            // Untapped by the effect, or else (if its controller took the turn) in the untap step.
            assert_eq!(tapped(&t, giant), ice, "{ice} {skip}");
        }
    }
}

// --- Hawkeye --------------------------------------------------------------------------------------------

const HAWKEYE: &str = "Hawkeye, Young Avenger";

/// The damage events since the start of the turn: source, target, amount.
fn hits(t: &TestGame) -> Vec<(ObjectId, Entity, u32)> {
    (t.turn_events.iter())
        .filter_map(|ev| match ev {
            Event::Damage {
                source,
                target,
                amount,
                ..
            } => Some((*source, *target, *amount)),
            _ => None,
        })
        .collect()
}

#[test]
fn hawkeyes_additional_damage_is_the_sources_own() {
    cr!("614.1a", "120.7", "702.15b", "120.2b");
    release_note!("Hawkeye, Young Avenger", "4f26a948");
    release_note!("Hawkeye, Young Avenger", "1f922777");
    supported(HAWKEYE);
    // Prodigal Pyromancer with lifelink pings P1 and P1's Wurm: 1 + 2, all from the Pyromancer.
    // The bonus is Hawkeye's power then: 2, or 5 with counters put in response.
    for grown in [0, 3] {
        for player in [true, false] {
            let mut t = TestGame::new(2);
            let hawkeye = t.battlefield(P0, HAWKEYE);
            let tim = old(&mut t, P0, "Prodigal Pyromancer");
            crate::r_s26_common::modify_until_eot(
                &mut t,
                tim,
                vec![Modification::AddKeyword(Keyword::new(
                    KeywordKind::Lifelink,
                ))],
            );
            let wurm = t.battlefield(P1, "Colossal Dreadmaw");
            let target = if player { P1.into() } else { e(wurm) };
            t.activate(P0, tim, 0, &[target]).unwrap();
            if grown > 0 {
                grow(&mut t, P0, hawkeye, grown);
            }
            t.resolve();
            let n = 1 + 2 + grown;
            assert_eq!(hits(&t), vec![(tim, target, n as u32)]);
            assert_eq!(t.life(P0), 20 + n);
            // Later changes mean nothing.
            grow(&mut t, P0, hawkeye, 1);
            assert_eq!(hits(&t).len(), 1);
        }
    }
    // Hawkeye himself as the source of noncombat damage; not combat damage, not damage to P0's
    // side, not P1's sources.
    let mut t = TestGame::new(2);
    let hawkeye = t.battlefield(P0, HAWKEYE);
    let mine = t.battlefield(P0, "Craw Wurm");
    let theirs = t.battlefield(P1, "Colossal Dreadmaw");
    t.g.deal_damage(hawkeye, P1.into(), 1, false);
    t.g.deal_damage(hawkeye, P1.into(), 1, true);
    t.g.deal_damage(hawkeye, e(mine), 1, false);
    t.g.deal_damage(theirs, e(theirs), 1, false);
    t.settle();
    let amounts: Vec<u32> = hits(&t).iter().map(|h| h.2).collect();
    assert_eq!(amounts, vec![3, 1, 1, 1]);
}

#[test]
fn the_player_dealt_the_damage_orders_hawkeyes_effect_with_others() {
    cr!("616.1", "616.1f", "615.1", "120.8");
    release_note!("Hawkeye, Young Avenger", "623940a1");
    // Furnace of Rath: "If a source would deal damage to a permanent or player, it deals double
    // that damage to that permanent or player instead." Urza's Armor, P1's: "If a source would
    // deal damage to you, prevent 1 of that damage."
    supported("Furnace of Rath");
    supported("Urza's Armor");
    for (other, whose, n, hawkeye_first, dealt) in [
        ("Furnace of Rath", P0, 1, true, 6),
        ("Furnace of Rath", P0, 1, false, 4),
        ("Urza's Armor", P1, 1, true, 2),
        // All of it prevented: Hawkeye adds nothing.
        ("Urza's Armor", P1, 1, false, 0),
        ("Urza's Armor", P1, 2, false, 3),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, HAWKEYE);
        t.battlefield(whose, other);
        let source = t.battlefield(P0, "Hill Giant");
        let from = t.asked().len();
        // The order in which the effects are listed.
        let probe = {
            t.g.deal_damage(source, P1.into(), 1, false);
            replacement_options(&t, from)
        };
        assert_eq!(probe.0, P1);
        let hawkeye = (probe.1.iter())
            .position(|o| o.contains("Hawkeye"))
            .expect("Hawkeye's effect");
        let life = t.life(P1);
        let pick = if hawkeye_first { hawkeye } else { 1 - hawkeye };
        t.answer(P1, DecisionKind::Replacement, Answer::Index(pick));
        t.g.deal_damage(source, P1.into(), n, false);
        t.settle();
        assert_eq!(life - t.life(P1), dealt, "{other} {hawkeye_first}");
    }
    // For a permanent, its controller chooses.
    let mut t = TestGame::new(2);
    t.battlefield(P0, HAWKEYE);
    t.battlefield(P0, "Furnace of Rath");
    let source = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Craw Wurm");
    let from = t.asked().len();
    t.g.deal_damage(source, e(theirs), 1, false);
    assert_eq!(replacement_options(&t, from).0, P1);
}

/// Who chose among replacement effects since `from`, and among which.
fn replacement_options(t: &TestGame, from: usize) -> (PlayerId, Vec<String>) {
    t.asked()[from..]
        .iter()
        .find_map(|(p, d)| match d {
            Decision::ChooseReplacement { options } => Some((*p, options.clone())),
            _ => None,
        })
        .expect("a choice of replacement effects")
}

// --- I Am Iron Man, Iron Man Armor -----------------------------------------------------------------------

const IRON: &str = "I Am Iron Man";

#[test]
fn i_am_iron_man_sets_power_and_toughness_under_whatever_modifies_them() {
    cr!("613.4b", "613.4c", "613.7");
    release_note!("I Am Iron Man", "04239656");
    supported(IRON);
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    // Set to 1/1 before; +3/+3 before; a +1/+1 counter; and an Equipment's +2/+0.
    cast_rich(&mut t, P0, "Turn to Frog", &[e(wurm)]);
    t.resolve_all();
    giant_growth(&mut t, P0, wurm);
    t.resolve_all();
    grow(&mut t, P0, wurm, 1);
    attach_new(&mut t, P0, "Bonesplitter", wurm);
    assert_eq!(t.pt(wurm), (1 + 3 + 1 + 2, 1 + 3 + 1));
    cast_rich(&mut t, P0, IRON, &[e(wurm)]);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (4 + 3 + 1 + 2, 4 + 3 + 1));
    assert!(has_kw(&t, wurm, KeywordKind::Flying));
    // Modified later as well; set later, it isn't 4/4 any more.
    giant_growth(&mut t, P0, wurm);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (4 + 6 + 1 + 2, 4 + 6 + 1));
    cast_rich(&mut t, P0, "Turn to Frog", &[e(wurm)]);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (1 + 6 + 1 + 2, 1 + 6 + 1));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(wurm), (6 + 1 + 2, 4 + 1));
}

#[test]
fn i_am_iron_man_crews_nothing_and_leaves_the_other_types() {
    cr!("205.1b", "702.122a", "702.122c", "301.7");
    release_note!("I Am Iron Man", "6751b068");
    release_note!("I Am Iron Man", "ebce7f4a");
    // Ghost Ark: "Whenever this Vehicle becomes crewed, each artifact creature card in your
    // graveyard gains unearth {3} until end of turn. Crew 2."
    const ARK: &str = "Ghost Ark";
    supported(ARK);
    let mut t = TestGame::new(2);
    let ark = t.battlefield(P0, ARK);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_rich(&mut t, P0, IRON, &[e(ark)]);
    t.resolve();
    assert_eq!(waiting(&t, ark), 0);
    assert!(t.obj_now(ark).is(CardType::Creature) && has_subtype(&t, ark, "Vehicle"));
    assert_eq!(t.pt(ark), (4, 4));
    t.g.recompute();
    crew(&mut t, P0, ark, &[bears]);
    t.resolve();
    assert_eq!(waiting(&t, ark), 1);
    // Other types stay: an Equipment, an enchantment creature, a land creature, a Treasure, a
    // legendary creature.
    for (name, types, subtypes) in [
        ("Bonesplitter", vec![CardType::Artifact], vec!["Equipment"]),
        (
            "Nyxborn Courser",
            vec![CardType::Enchantment],
            vec!["Centaur", "Scout"],
        ),
        ("Dryad Arbor", vec![CardType::Land], vec!["Forest", "Dryad"]),
        ("Treasure", vec![CardType::Artifact], vec!["Treasure"]),
        ("Isamaru, Hound of Konda", vec![], vec!["Dog"]),
    ] {
        let mut t = TestGame::new(2);
        let id = if name == "Treasure" {
            create_token(&mut t, P0, name)
        } else {
            t.battlefield(P0, name)
        };
        cast_rich(&mut t, P0, IRON, &[e(id)]);
        t.resolve_all();
        let o = t.obj_now(id);
        assert!(
            o.is(CardType::Artifact) && o.is(CardType::Creature),
            "{name}"
        );
        assert!(types.iter().all(|ty| o.is(*ty)), "{name}");
        let mut have: Vec<String> = o.chars.subtypes.iter().map(|s| s.to_string()).collect();
        have.sort();
        let mut want: Vec<String> = subtypes.iter().map(|s| s.to_string()).collect();
        want.sort();
        assert_eq!(have, want, "{name}");
        assert_eq!(
            crate::r_p021_common::legendary(&t, id),
            name.starts_with("Isamaru")
        );
        assert_eq!(t.pt(id), (4, 4), "{name}");
    }
}

const ARMOR: &str = "Iron Man Armor";

#[test]
fn iron_man_armor_becomes_a_creature_and_comes_off() {
    cr!("205.1b", "301.5c", "704.5n", "613.1d");
    release_note!("Iron Man Armor", "07dc6697");
    release_note!("Iron Man Armor", "37a07d85");
    supported(ARMOR);
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Hill Giant");
    let armor = attach_new(&mut t, P0, ARMOR, bears);
    assert_eq!(t.pt(bears), (4, 3));
    rich(&mut t, P0);
    crate::r_s06_common::activate_containing(&mut t, P0, armor, "isn't a creature").unwrap();
    assert_eq!(attached_to(&t, armor), Some(e(bears)));
    t.resolve();
    // An Equipment still, and a Construct Hero artifact creature; off the Bears.
    let o = t.obj_now(armor);
    assert!(o.is(CardType::Artifact) && o.is(CardType::Creature));
    let mut types: Vec<String> = o.chars.subtypes.iter().map(|s| s.to_string()).collect();
    types.sort();
    assert_eq!(types, ["Construct", "Equipment", "Hero"]);
    assert_eq!(attached_to(&t, armor), None);
    assert!(t.on_battlefield(armor));
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(t.pt(armor), (1, 1));
    // Equip attaches it to nothing meanwhile.
    rich(&mut t, P0);
    t.answer_targets(P0, &[e(other)]);
    crate::r_s06_common::activate_containing(&mut t, P0, armor, "Equip").unwrap();
    t.resolve_all();
    assert_eq!(attached_to(&t, armor), None);
    assert!(!t.g.attach(armor, e(other)));
    // Once it is no creature any more it doesn't go back by itself, and can be attached again.
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.obj_now(armor).is(CardType::Creature));
    assert!(has_subtype(&t, armor, "Equipment") && !has_subtype(&t, armor, "Hero"));
    assert_eq!(attached_to(&t, armor), None);
    assert!(t.g.attach(armor, e(other)));
    // Unattached when it becomes a creature, with another creature type of its own (Turn to Frog
    // later that turn makes it a Frog, not a Construct Hero; it is an Equipment still).
    let mut t = TestGame::new(2);
    let armor = t.battlefield(P0, ARMOR);
    rich(&mut t, P0);
    crate::r_s06_common::activate_containing(&mut t, P0, armor, "isn't a creature").unwrap();
    t.resolve();
    cast_rich(&mut t, P0, "Turn to Frog", &[e(armor)]);
    t.resolve_all();
    assert!(has_subtype(&t, armor, "Frog") && has_subtype(&t, armor, "Equipment"));
    assert!(!has_subtype(&t, armor, "Hero"));
    // A creature type it has already goes. Mizzium Transreliquat ("{1}{U}{R}: This artifact
    // becomes a copy of target artifact, except it has this ability."), a copy of the Armor,
    // turns into Obsidian Battle-Axe (Kindred Artifact — Warrior Equipment) with the Armor's
    // ability on the stack.
    supported("Mizzium Transreliquat");
    supported("Obsidian Battle-Axe");
    let mut t = TestGame::new(2);
    let armor = t.battlefield(P0, ARMOR);
    let axe = t.battlefield(P0, "Obsidian Battle-Axe");
    let copy = t.battlefield(P0, "Mizzium Transreliquat");
    let become_copy = |t: &mut TestGame, of: ObjectId| {
        rich(t, P0);
        t.answer_targets(P0, &[e(of)]);
        let text = "except it has this ability";
        crate::r_s06_common::activate_containing(t, P0, copy, text).unwrap();
    };
    become_copy(&mut t, armor);
    t.resolve();
    rich(&mut t, P0);
    crate::r_s06_common::activate_containing(&mut t, P0, copy, "isn't a creature").unwrap();
    become_copy(&mut t, axe);
    t.resolve();
    let subtypes = |t: &TestGame| {
        let mut types: Vec<String> = (t.obj_now(copy).chars.subtypes.iter())
            .map(|s| s.to_string())
            .collect();
        types.sort();
        types
    };
    assert_eq!(subtypes(&t), ["Equipment", "Warrior"]);
    assert!(!t.obj_now(copy).is(CardType::Creature));
    t.resolve();
    assert_eq!(subtypes(&t), ["Construct", "Equipment", "Hero"]);
    let o = t.obj_now(copy);
    for ty in [CardType::Kindred, CardType::Artifact, CardType::Creature] {
        assert!(o.is(ty), "{ty:?}");
    }
}
