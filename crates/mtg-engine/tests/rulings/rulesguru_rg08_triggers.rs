//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-08), in our own
//! words: triggered abilities, when they trigger, the order they're put on the stack in and
//! what they find as they resolve (CR 603).

use crate::r_residue_counters_common::{obj, supported};
use crate::r_s01_common::{attack_with, tokens, triggers_on_stack};
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s11_common::triggered_from;
use crate::r_s24_common::{controller, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn five_copies_of_hamletback_goliath_in_the_best_order() {
    cr!("603.3b", "608.2h", "603.6a");
    rulesguru!(20);
    // Rite of Replication, kicked: the Goliath sees five others enter, each token the four
    // that entered with it. Who grows by whose power, in the order of resolution (0-4 are
    // the tokens); the first Goliath's own abilities resolve last. An exhaustive search over
    // the orders finds nothing better.
    let best = [
        (2, 3),
        (4, 2),
        (2, 4),
        (0, 2),
        (2, 0),
        (1, 2),
        (2, 1),
        (3, 2),
        (1, 3),
        (3, 1),
        (0, 3),
        (1, 0),
        (0, 1),
        (3, 0),
        (4, 3),
        (0, 4),
        (4, 0),
        (1, 4),
        (4, 1),
        (3, 4),
    ];
    let play = |answer: Option<Vec<usize>>| {
        let mut t = game(&["Rite of Replication", "Hamletback Goliath"]);
        let first = t.battlefield(P0, "Hamletback Goliath");
        let rite = t.hand(P0, "Rite of Replication");
        add_mana(&mut t, P0, "UUCCCCCCC");
        t.cast(P0, rite).kicked(true).target(first).go();
        if let Some(a) = &answer {
            // (Asked first in which order the tokens enter.)
            t.answer(P0, DecisionKind::Order, Answer::Default);
            order(&mut t, P0, a);
        }
        t.resolve();
        let made = tokens(&t, P0);
        assert_eq!(made.len(), 5);
        assert_eq!(t.stack_len(), 25);
        // Who grows, and by whose power, from the bottom of the stack.
        let stack: Vec<(ObjectId, ObjectId)> =
            t.g.stack
                .iter()
                .map(|a| {
                    let entered = t.g.obj(*a).stack.as_ref().unwrap().event.as_ref().unwrap();
                    (t.g.ability_source_of(*a), entered.object.unwrap())
                })
                .collect();
        if answer.is_some() {
            for _ in 0..25 {
                t.answer_yes(P0, true);
            }
            t.resolve_all();
        }
        let total: i32 = made.iter().chain([&first]).map(|g| t.pt(*g).0).sum();
        (first, made, stack, total)
    };
    let (first, made, stack, total) = play(None);
    assert_eq!(total, 36);
    let mut wanted: Vec<(ObjectId, ObjectId)> =
        best.iter().map(|(a, b)| (made[*a], made[*b])).collect();
    wanted.extend(made.iter().map(|m| (first, *m)));
    wanted.reverse();
    let answer = wanted
        .iter()
        .map(|w| stack.iter().position(|s| s == w).unwrap())
        .collect();
    let (_, _, stack, total) = play(Some(answer));
    assert_eq!(stack, wanted);
    assert_eq!(total, 49_278);
}

#[test]
fn valakut_counts_the_other_mountains_as_its_ability_resolves() {
    cr!("603.4", "608.2a");
    rulesguru!(34, 35);
    // Five Mountains besides the one that enters. Destroying the newcomer leaves the five
    // others; destroying one of those doesn't. (Demonic Hordes destroys the land in both.)
    for (land, destroys_newcomer, life) in
        [("Canyon Slough", true, 17), ("Cinder Glade", false, 20)]
    {
        let mut t = game(&["Valakut, the Molten Pinnacle", land, "Demonic Hordes"]);
        let valakut = t.battlefield(P0, "Valakut, the Molten Pinnacle");
        let mountains = t.lands(P0, "Mountain", 5);
        let hordes = t.battlefield(P1, "Demonic Hordes");
        let new = t.hand(P0, land);
        t.play_land(P0, new).unwrap();
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.settle();
        assert_eq!(triggered_from(&t, valakut), 1);
        let target = match destroys_newcomer {
            true => t.g.current(new),
            false => mountains[0],
        };
        t.activate(P1, hordes, 0, &[obj(target)]).unwrap();
        t.resolve();
        assert!(!t.on_battlefield(target));
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{land}");
    }
}

#[test]
fn an_aura_that_takes_a_permanent_as_it_becomes_attached_triggers_it_for_the_new_controller() {
    cr!("603.10", "603.3a", "603.2e", "611.3b");
    rulesguru!(39, 40);
    // "Whenever an Aura becomes attached to this creature": it's already controlled by the
    // Aura's controller then.
    let mut t = game(&["Bramble Elemental", "Dream Leash"]);
    let bramble = t.battlefield(P0, "Bramble Elemental");
    t.g.tap(bramble);
    t.g.flush_events();
    t.set_step(P1, Step::PrecombatMain);
    let leash = cast_out(&mut t, P1, "Dream Leash", "UUCCC", &[obj(bramble)]);
    assert_eq!(attached_to(&t, leash), Some(obj(bramble)));
    assert_eq!(controller(&mut t, bramble), P1);
    assert_eq!(token_names(&t, P1), ["Saproling Token", "Saproling Token"]);
    assert!(token_names(&t, P0).is_empty());

    // "Whenever this creature or another enchantment you control enters" sees the Aura
    // that takes it enter.
    let mut t = game(&["Eidolon of Blossoms", "Biting Tether"]);
    let eidolon = t.battlefield(P0, "Eidolon of Blossoms");
    let hands = (t.hand_size(P0), t.hand_size(P1));
    t.set_step(P1, Step::PrecombatMain);
    cast_out(&mut t, P1, "Biting Tether", "UCCCC", &[obj(eidolon)]);
    assert_eq!(controller(&mut t, eidolon), P1);
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (hands.0, hands.1 + 1));
}

#[test]
fn a_countered_state_trigger_triggers_again() {
    cr!("603.8");
    rulesguru!(167);
    let mut t = game(&["Dark Depths", "Disallow"]);
    let depths = t.battlefield(P0, "Dark Depths");
    t.g.add_counters(obj(depths), "ice", 1, None);
    t.g.flush_events();
    add_mana(&mut t, P0, "CCC");
    t.activate(P0, depths, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(
        (t.counters(depths, "ice"), triggered_from(&t, depths)),
        (0, 1)
    );
    let trigger = *t.g.stack.last().unwrap();
    respond(&mut t, P1, "Disallow", "UUC", &[obj(trigger)]);
    // Countered, it's put on the stack anew.
    assert!(t.on_battlefield(depths));
    assert_eq!((t.stack_len(), triggered_from(&t, depths)), (1, 2));
    assert_ne!(*t.g.stack.last().unwrap(), trigger);
    t.resolve_all();
    assert!(!t.on_battlefield(depths));
    assert_eq!(token_names(&t, P0), ["Marit Lage"]);
}

#[test]
fn bridge_from_below_makes_a_zombie_before_it_is_exiled() {
    cr!("603.3b", "603.4", "603.10a", "608.2c");
    rulesguru!(168, 536);
    // Creatures die for both players at once: both abilities trigger, and their controller
    // orders them.
    for zombie_first in [true, false] {
        let mut t = game(&["Bridge from Below", "Fumigate"]);
        let bridge = t.graveyard(P0, "Bridge from Below");
        t.battlefield(P0, "Craw Wurm");
        t.battlefield(P1, "Wild Jhovall");
        let spell = t.hand(P0, "Fumigate");
        cast_for(&mut t, P0, spell, "WWCCC", &[]);
        order(&mut t, P0, if zombie_first { &[1, 0] } else { &[0, 1] });
        t.resolve();
        assert_eq!(t.life(P0), 22);
        assert_eq!(triggered_from(&t, bridge), 2);
        assert_eq!(triggers_on_stack(&t, "Zombie"), 1);
        t.resolve();
        assert_eq!(tokens(&t, P0).len(), usize::from(zombie_first));
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), usize::from(zombie_first));
        assert!(t.in_exile("Bridge from Below"));
    }

    // Austere Command destroys the enchantments first: the Bridge is in the graveyard
    // already as the creature dies.
    let mut t = game(&["Austere Command", "Sliver Construct"]);
    let bridge = t.battlefield(P0, "Bridge from Below");
    let sliver = t.battlefield(P0, "Sliver Construct");
    let spell = t.hand(P0, "Austere Command");
    add_mana(&mut t, P0, "WWCCCC");
    t.cast(P0, spell).modes(&[1, 2]).go();
    t.resolve_all();
    assert!(!t.on_battlefield(sliver));
    assert_eq!(t.zone(bridge), Zone::Graveyard(P0));
    assert_eq!(tokens(&t, P0).len(), 1);
}

#[test]
fn chalice_of_the_void_counters_brain_freeze_but_not_its_storm_copies() {
    cr!("702.40a", "603.3b", "707.10");
    rulesguru!(179);
    let mut t = game(&["Chalice of the Void", "Brain Freeze"]);
    let chalice = t.battlefield(P1, "Chalice of the Void");
    t.g.add_counters(obj(chalice), "charge", 2, None);
    t.g.flush_events();
    for _ in 0..3 {
        let c = t.hand(P0, "Lightning Bolt");
        cast_for(&mut t, P0, c, "R", &[Entity::Player(P0)]);
        t.resolve_all();
    }
    let library = t.library_size(P1);
    let freeze = t.hand(P0, "Brain Freeze");
    cast_for(&mut t, P0, freeze, "UC", &[Entity::Player(P1)]);
    t.settle();
    // The active player's storm ability is below the Chalice's.
    assert_eq!(t.stack_len(), 3);
    assert_eq!(top_source(&t), chalice);
    t.resolve();
    assert!(t.in_graveyard(P0, "Brain Freeze"));
    assert_eq!(t.library_size(P1), library);
    t.resolve_all();
    assert_eq!(triggered_from(&t, chalice), 1);
    assert_eq!(t.library_size(P1), library - 9);
}

#[test]
fn countering_final_fortunes_delayed_ability() {
    cr!("603.7", "603.7d", "513.1", "701.6a");
    rulesguru!(181);
    for countered in [true, false] {
        let mut t = game(&["Final Fortune", "Voidslime"]);
        cast_out(&mut t, P0, "Final Fortune", "RR", &[]);
        t.advance_to(P0, Step::Upkeep);
        assert!(t.g.turn.extra);
        t.advance_to(P0, Step::End);
        t.settle();
        let delayed = *t.g.stack.last().expect("the delayed ability");
        if countered {
            respond(&mut t, P0, "Voidslime", "GUU", &[obj(delayed)]);
            assert_eq!(t.stack_len(), 0);
        }
        t.resolve_all();
        assert_eq!(t.has_lost(P0), !countered);
    }
}

#[test]
fn an_ichorid_exiled_for_another_exiles_nothing_itself() {
    cr!("603.4", "608.2a", "608.2d");
    rulesguru!(232);
    let mut t = game(&["Ichorid", "Skeletal Crocodile"]);
    let ids = [
        t.graveyard(P0, "Ichorid"),
        t.graveyard(P0, "Ichorid"),
        t.graveyard(P0, "Skeletal Crocodile"),
    ];
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    let first = top_source(&t);
    let second = if first == ids[0] { ids[1] } else { ids[0] };
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(second)]);
    t.resolve();
    assert!(t.on_battlefield(first));
    assert_eq!(t.zone(second), Zone::Exile);
    // The second one isn't in the graveyard: its ability does nothing, and nothing is asked.
    let asked = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!((t.stack_len(), yes_no_since(&t, P0, asked)), (0, 0));
    assert_eq!(t.zone(ids[2]), Zone::Graveyard(P0));
    assert_eq!(t.zone(second), Zone::Exile);
}

#[test]
fn soulbond_doesnt_trigger_with_no_other_creature_there() {
    cr!("702.95a", "603.4", "603.6a");
    rulesguru!(246, 1802);
    // The artifact or enchantment becomes a creature later: as the soulbond creature enters,
    // its controller has no other creature.
    for (becomes, soulbond, mana, pt) in [
        ("Angel's Tomb", "Geist Trappers", "GCCCC", (3, 3)),
        ("Answered Prayers", "Lightning Mauler", "RC", (3, 3)),
    ] {
        let mut t = game(&[becomes, soulbond]);
        let angel = t.battlefield(P0, becomes);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        let card = t.hand(P0, soulbond);
        cast_for(&mut t, P0, card, mana, &[]);
        t.resolve();
        assert_eq!((t.stack_len(), top_source(&t)), (1, angel), "{soulbond}");
        t.resolve_all();
        assert_eq!(t.pt(angel), pt);
        assert_eq!(t.obj_now(card).paired_with, None);
        assert_eq!(t.obj_now(angel).paired_with, None);
        // With that creature there already, the next one is paired with it.
        let again = t.hand(P0, soulbond);
        t.clear_answers();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(angel)]);
        cast_for(&mut t, P0, again, mana, &[]);
        t.resolve_all();
        assert_eq!(t.obj_now(again).paired_with, Some(angel), "{soulbond}");
    }
}

#[test]
fn undying_and_unhallowed_pact_in_either_order() {
    cr!("603.3b", "702.93a", "603.6", "400.7");
    rulesguru!(257);
    // (A creature that could be blocked, unlike the one the site's template gave.) Whichever
    // ability resolves first returns the card; the other finds a new object.
    let mut seen = vec![];
    for picks in [[0, 1], [1, 0]] {
        let mut t = game(&["Young Wolf", "Unhallowed Pact", "Sivitri Scarzam"]);
        let wolf = t.battlefield(P0, "Young Wolf");
        let pact = attach_new(&mut t, P0, "Unhallowed Pact", wolf);
        let sivitri = t.battlefield(P1, "Sivitri Scarzam");
        fight(
            &mut t,
            &[(wolf, Entity::Player(P1))],
            P1,
            &[(sivitri, wolf)],
        );
        order(&mut t, P0, &picks);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        let undying_first = top_source(&t) != pact;
        t.resolve_all();
        assert_eq!(t.zone(pact), Zone::Graveyard(P0));
        assert_eq!(t.named_on_battlefield("Young Wolf").len(), 1);
        assert_eq!(t.counters(wolf, "+1/+1"), u32::from(undying_first));
        seen.push(undying_first);
    }
    assert!(seen.contains(&true) && seen.contains(&false));
}

#[test]
fn casualties_of_war_destroys_the_creature_before_the_aura_on_it() {
    cr!("608.2c", "700.2", "603.10a");
    rulesguru!(1768);
    let mut t = game(&[
        "Casualties of War",
        "Unhallowed Pact",
        "Kasimir the Lone Wolf",
    ]);
    let kasimir = t.battlefield(P0, "Kasimir the Lone Wolf");
    let pact = attach_new(&mut t, P0, "Unhallowed Pact", kasimir);
    let war = t.hand(P1, "Casualties of War");
    t.set_step(P1, Step::PrecombatMain);
    add_mana(&mut t, P1, "BBGGCC");
    t.cast(P1, war)
        .modes(&[1, 2])
        .target(kasimir)
        .target(pact)
        .go();
    t.resolve();
    assert_eq!(t.zone(kasimir), Zone::Graveyard(P0));
    assert_eq!(t.zone(pact), Zone::Graveyard(P0));
    assert_eq!(triggered_from(&t, pact), 1);
    t.resolve_all();
    assert!(t.on_battlefield(kasimir));
}

#[test]
fn a_player_who_loses_leaves_with_their_creatures_which_leave_the_battlefield() {
    cr!("603.6c", "800.4a");
    rulesguru!(321);
    for name in ["Extractor Demon", "Panther Warriors"] {
        supported(name);
    }
    let mut t = main_phase(3);
    let demon = t.battlefield(P0, "Extractor Demon");
    let cat = t.battlefield(P1, "Panther Warriors");
    t.g.players[1].life = 5;
    fight(&mut t, &[(demon, Entity::Player(P1))], P1, &[]);
    t.answer_targets(P0, &[Entity::Player(P2)]);
    t.answer_yes(P0, true);
    let library = t.library_size(P2);
    t.settle();
    assert!(t.has_lost(P1) && !t.on_battlefield(cat));
    assert_eq!(triggered_from(&t, demon), 1);
    t.resolve_all();
    assert_eq!(t.library_size(P2), library - 2);
}

#[test]
fn transguild_promenade_untapped_by_amulet_of_vigor_pays_for_itself() {
    cr!("603.3b", "603.5", "605.3a", "608.2g");
    rulesguru!(374);
    let mut seen = vec![];
    for picks in [[0, 1], [1, 0]] {
        let mut t = game(&["Amulet of Vigor", "Transguild Promenade"]);
        let amulet = t.battlefield(P0, "Amulet of Vigor");
        let land = t.hand(P0, "Transguild Promenade");
        t.play_land(P0, land).unwrap();
        order(&mut t, P0, &picks);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        assert!(tapped(&t, land));
        let untapped_first = top_source(&t) == amulet;
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.on_battlefield(land), untapped_first);
        if untapped_first {
            assert!(tapped(&t, land));
        }
        seen.push(untapped_first);
    }
    assert!(seen.contains(&true) && seen.contains(&false));
}

#[test]
fn noxious_gearhulk_must_target_the_only_other_creature() {
    cr!("603.3d", "603.5", "115.1d");
    rulesguru!(520);
    let mut t = game(&["Noxious Gearhulk", "Phantasmal Image", "Seagraf Skaab"]);
    let skaab = t.battlefield(P0, "Seagraf Skaab");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(skaab)]);
    let image = cast_out(&mut t, P0, "Phantasmal Image", "UC", &[]);
    assert_eq!(t.obj_now(image).chars.name, "Seagraf Skaab");
    t.g.destroy_all(vec![skaab], None, false);
    t.g.flush_events();
    t.settle();
    let hulk = t.hand(P0, "Noxious Gearhulk");
    cast_for(&mut t, P0, hulk, "BBCCCC", &[]);
    let from = t.asked().len();
    t.resolve();
    assert_eq!(targets_offered(&t, from), [obj(image)]);
    // The Gearhulk's ability, and the Image's above it.
    assert_eq!((t.stack_len(), top_source(&t)), (2, image));
    t.resolve_all();
    assert_eq!(t.zone(image), Zone::Graveyard(P0));
    assert_eq!(t.life(P0), 20);
}

#[test]
fn somberwald_stag_fights_only_if_its_controller_chooses_to_as_the_ability_resolves() {
    cr!("603.5", "608.2d", "701.14a");
    ruling!(
        "Somberwald Stag",
        "you choose whether or not to fight as that ability resolves"
    );
    rulesguru!(532);
    for fights in [true, false] {
        let mut t = game(&["Somberwald Stag", "Horned Turtle", "Colossal Might"]);
        let turtle = t.battlefield(P1, "Horned Turtle");
        let stag = t.hand(P0, "Somberwald Stag");
        cast_for(&mut t, P0, stag, "GGCCC", &[]);
        t.answer_targets(P0, &[obj(turtle)]);
        t.resolve();
        assert_eq!(triggered_from(&t, t.g.current(stag)), 1);
        respond(&mut t, P1, "Colossal Might", "RG", &[obj(turtle)]);
        assert_eq!(t.pt(turtle), (5, 6));
        t.answer_yes(P0, fights);
        t.resolve_all();
        assert_eq!(t.on_battlefield(stag), !fights);
        assert_eq!(t.obj_now(turtle).damage, if fights { 4 } else { 0 });
    }
}

#[test]
fn midnight_guard_untaps_between_mentor_of_the_meeks_triggers() {
    cr!("603.3b", "605.3a", "608.2g");
    rulesguru!(705);
    let play = |answer: Option<Vec<usize>>| {
        let mut t = game(&[
            "Cryptolith Rite",
            "Mentor of the Meek",
            "Midnight Guard",
            "Captain's Call",
        ]);
        t.battlefield(P0, "Cryptolith Rite");
        let mentor = t.battlefield(P0, "Mentor of the Meek");
        let guard = t.battlefield(P0, "Midnight Guard");
        t.g.tap(mentor);
        t.g.flush_events();
        let call = t.hand(P0, "Captain's Call");
        cast_for(&mut t, P0, call, "WCCC", &[]);
        if let Some(a) = &answer {
            // (Asked first in which order the tokens enter.)
            t.answer(P0, DecisionKind::Order, Answer::Default);
            order(&mut t, P0, a);
        }
        t.resolve();
        let sources: Vec<ObjectId> =
            t.g.stack
                .iter()
                .map(|a| t.g.ability_source_of(*a))
                .collect();
        (t, mentor, guard, sources)
    };
    let (_, mentor, guard, sources) = play(None);
    assert_eq!(sources.len(), 6);
    let of = |s: ObjectId| (0..6).filter(move |i| sources[*i] == s);
    // From the bottom: the Guard, the Mentor, the Guard, the Mentor ...
    let (guards, mentors): (Vec<usize>, Vec<usize>) =
        (of.clone()(guard).collect(), of(mentor).collect());
    let answer = guards
        .into_iter()
        .zip(mentors)
        .flat_map(|(g, m)| [g, m])
        .collect();
    let (mut t, mentor, guard, sources) = play(Some(answer));
    assert_eq!(sources, [guard, mentor, guard, mentor, guard, mentor]);
    let hand = t.hand_size(P0);
    for n in 1..=3 {
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + n);
        assert!(tapped(&t, guard));
        t.resolve();
        assert!(!tapped(&t, guard));
    }
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn an_elemental_without_a_phoenix_to_return_stays() {
    cr!("603.3d", "115.1d");
    rulesguru!(869);
    for exiled in [true, false] {
        let mut t = game(&["Rekindling Phoenix", "Cremate"]);
        let phoenix = t.battlefield(P0, "Rekindling Phoenix");
        t.g.destroy_all(vec![phoenix], None, false);
        t.g.flush_events();
        t.resolve_all();
        let elemental = tokens(&t, P0)[0];
        if exiled {
            let card = t.g.current(phoenix);
            respond(&mut t, P1, "Cremate", "B", &[obj(card)]);
        }
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(!exiled));
        t.resolve_all();
        assert_eq!(t.on_battlefield(elemental), exiled);
        assert_eq!(t.on_battlefield(phoenix), !exiled);
    }
}

#[test]
fn city_of_brass_at_one_life_casts_angels_grace_if_tapped_before() {
    cr!("603.3", "601.2g", "106.4", "702.61b");
    ruling!(
        "City of Brass",
        "you can tap City of Brass, put its triggered ability on the stack, and then respond to that ability by casting an instant or activating an ability using that mana"
    );
    rulesguru!(891);
    for tapped_first in [true, false] {
        let mut t = game(&["City of Brass", "Angel's Grace"]);
        let city = t.battlefield(P0, "City of Brass");
        t.g.players[0].life = 1;
        let grace = t.hand(P0, "Angel's Grace");
        if tapped_first {
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.activate(P0, city, 0, &[]).unwrap();
            t.settle();
            assert_eq!(t.stack_len(), 1);
        }
        t.cast(P0, grace).go();
        assert!(tapped(&t, city));
        t.resolve_all();
        assert_eq!(triggered_from(&t, city), 1);
        assert_eq!(t.has_lost(P0), !tapped_first);
        assert_eq!(t.life(P0), if tapped_first { 1 } else { 0 });
    }
}

#[test]
fn crewing_a_vehicle_is_activating_an_artifacts_ability() {
    cr!("603.2", "702.122a", "605.1a");
    rulesguru!(945);
    let mut t = game(&[
        "Immolation Shaman",
        "Ovalchase Dragster",
        "Amphin Cutthroat",
    ]);
    let shaman = t.battlefield(P0, "Immolation Shaman");
    let dragster = t.battlefield(P1, "Ovalchase Dragster");
    let salamander = t.battlefield(P1, "Amphin Cutthroat");
    t.answer_choose(P1, &[obj(salamander)]);
    activate_containing(&mut t, P1, dragster, "Crew").unwrap();
    assert!(tapped(&t, salamander));
    t.settle();
    assert_eq!((triggered_from(&t, shaman), top_source(&t)), (1, shaman));
    t.resolve();
    assert_eq!(t.life(P1), 19);
    t.resolve_all();
    assert_eq!(triggered_from(&t, shaman), 1);
}

#[test]
fn a_permanent_whose_delayed_return_is_countered_stays_exiled() {
    cr!("603.7b", "603.7e", "701.6a");
    rulesguru!(982);
    let mut t = game(&[
        "Foot Soldiers",
        "Glimmerpoint Stag",
        "Repudiate // Replicate",
    ]);
    let soldiers = t.battlefield(P1, "Foot Soldiers");
    let stag = t.hand(P0, "Glimmerpoint Stag");
    cast_for(&mut t, P0, stag, "WWCC", &[]);
    t.answer_targets(P0, &[obj(soldiers)]);
    t.resolve_all();
    assert_eq!(t.zone(soldiers), Zone::Exile);
    t.advance_to(P0, Step::End);
    t.settle();
    let delayed = *t.g.stack.last().unwrap();
    assert_eq!(t.g.ability_source_of(delayed), t.g.current(stag));
    let repudiate = t.hand(P1, "Repudiate // Replicate");
    add_mana(&mut t, P1, "UU");
    t.cast(P1, repudiate)
        .method(CastMethod::Half(0))
        .target(delayed)
        .go();
    t.resolve_all();
    // It isn't returned now or at a later end step.
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(soldiers), Zone::Exile);
}

#[test]
fn observed_stasis_doesnt_stop_what_ugin_will_do_as_his_token_leaves() {
    cr!("603.7", "603.7c", "603.7e");
    rulesguru!(1045);
    let mut t = game(&["Ugin, the Ineffable", "Observed Stasis", "Fatal Push"]);
    let ugin = t.battlefield(P0, "Ugin, the Ineffable");
    t.library_top(P0, "Hill Giant");
    t.activate(P0, ugin, 0, &[]).unwrap();
    t.resolve_all();
    let spirit = tokens(&t, P0)[0];
    assert!(!t.in_hand(P0, "Hill Giant"));
    let stasis = cast_out(&mut t, P1, "Observed Stasis", "UCCC", &[obj(spirit)]);
    assert_eq!(attached_to(&t, stasis), Some(obj(spirit)));
    cast_out(&mut t, P1, "Fatal Push", "B", &[obj(spirit)]);
    assert!(!t.on_battlefield(spirit));
    assert!(t.in_hand(P0, "Hill Giant"));
}

#[test]
fn a_creature_dying_before_massacre_girls_ability_resolves_doesnt_count() {
    cr!("603.7a", "608.2c");
    ruling!(
        "Massacre Girl",
        "won't cause its delayed triggered ability to trigger since that delayed triggered ability hasn't been created yet"
    );
    rulesguru!(1049);
    let mut t = game(&[
        "Massacre Girl",
        "Dredge",
        "Bronze Sable",
        "Terrain Elemental",
    ]);
    let sable = t.battlefield(P1, "Bronze Sable");
    let elemental = t.battlefield(P1, "Terrain Elemental");
    let girl = t.hand(P0, "Massacre Girl");
    cast_for(&mut t, P0, girl, "BBCCC", &[]);
    t.resolve();
    assert_eq!(t.stack_len(), 1);
    t.answer_choose(P1, &[obj(sable)]);
    respond(&mut t, P1, "Dredge", "B", &[]);
    assert!(!t.on_battlefield(sable));
    t.resolve_all();
    assert_eq!(triggered_from(&t, t.g.current(girl)), 1);
    assert_eq!(t.pt(elemental), (2, 1));
    assert_eq!(t.pt(girl), (4, 4));
    assert_eq!(t.g.battlefield.len(), 2);
}

#[test]
fn hushbringer_stops_abilities_that_trigger_on_creatures_entering() {
    cr!("603.2", "603.6a", "101.2");
    rulesguru!(1273);
    for hushed in [true, false] {
        let mut t = game(&["Hushbringer", "Hamletback Goliath", "Raptor Companion"]);
        let goliath = t.battlefield(P0, "Hamletback Goliath");
        if hushed {
            t.battlefield(P0, "Hushbringer");
        }
        t.answer_yes(P0, true);
        cast_out(&mut t, P0, "Raptor Companion", "WC", &[]);
        assert_eq!(triggered_from(&t, goliath), usize::from(!hushed));
        assert_eq!(t.pt(goliath).0, if hushed { 6 } else { 9 });
    }
}

#[test]
fn a_planeswalker_that_stops_being_a_creature_hasnt_left_the_battlefield() {
    cr!("603.6c", "514.2");
    rulesguru!(1860);
    let mut t = game(&["The Ozolith", "Gideon Jura"]);
    let ozolith = t.battlefield(P0, "The Ozolith");
    let gideon = t.battlefield(P0, "Gideon Jura");
    activate_containing(&mut t, P0, gideon, "becomes a 6/6").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(gideon), (6, 6));
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(types(&mut t, gideon), "Planeswalker — Gideon");
    assert_eq!(triggered_from(&t, ozolith), 0);
    assert_eq!(
        (
            t.counters(ozolith, "loyalty"),
            t.counters(gideon, "loyalty")
        ),
        (0, 6)
    );
}

#[test]
fn court_of_grace_makes_an_angel_for_a_player_who_became_the_monarch_in_response() {
    cr!("608.2c", "608.2h", "614.15", "603.3");
    rulesguru!(2415);
    let mut t = game(&[
        "Court of Grace",
        "Prophet of Kruphix",
        "Chief Magistrate of Mercadia",
    ]);
    let court = t.battlefield(P0, "Court of Grace");
    t.battlefield(P0, "Prophet of Kruphix");
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!((t.stack_len(), top_source(&t)), (1, court));
    let chief = t.hand(P0, "Chief Magistrate of Mercadia");
    cast_for(&mut t, P0, chief, "RWCCCC", &[]);
    // The creature, its "you become the monarch", then the Court's ability.
    t.resolve();
    t.resolve();
    assert_eq!(t.stack_len(), 1);
    assert!(tokens(&t, P0).is_empty());
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(
        (types(&mut t, made[0]), t.pt(made[0])),
        ("Creature — Angel".into(), (4, 4))
    );
}
