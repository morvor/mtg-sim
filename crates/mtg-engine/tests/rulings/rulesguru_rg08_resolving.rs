//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-08), in our own
//! words: what a spell or ability finds and does as it resolves (CR 608).

use crate::r_residue_counters_common::with_counters;
use crate::r_s01_common::{custom_card, stack_library, tokens, triggers_on_stack, watch};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s24_common::controller;
use crate::r_s31_common::revealed_cards;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn dracoplasm_and_thief_of_blood_entering_together_both_use_the_memnite() {
    cr!("614.12a", "616.1", "608.2h");
    interp!("entries-worked-out-before-anything-moves");
    rulesguru!(281);
    // A Memnite with a +1/+1 counter. What the two have their controller do is worked out
    // with everything still in place and done at once: a 2/2 is sacrificed and its counter
    // removed, whichever effect is applied first.
    for first in [0, 1] {
        let mut t = game(&["Dracoplasm", "Thief of Blood", "Clarion Ultimatum"]);
        let memnite = with_counters(&mut t, P0, "Memnite", 1);
        // (Clarion Ultimatum finds cards named like the permanents its player chooses, all
        // four of theirs.)
        let plasm = t.battlefield(P0, "Dracoplasm");
        let aura = attach_new(&mut t, P0, "Holy Strength", plasm);
        let thief = t.battlefield(P0, "Thief of Blood");
        let new = stack_library(&mut t, P0, &["Dracoplasm", "Thief of Blood"]);
        let ultimatum = t.hand(P0, "Clarion Ultimatum");
        t.answer_choose(P0, &[o(memnite), o(plasm), o(aura), o(thief)]);
        t.answer_choose(P0, &[o(new[0])]);
        t.answer_choose(P0, &[o(new[1])]);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        t.answer_choose(P0, &[o(memnite)]);
        cast_for(&mut t, P0, ultimatum, "GGWWWUU", &[]);
        t.resolve();
        assert_eq!(t.zone(memnite), Zone::Graveyard(P0));
        assert_eq!(t.pt(new[0]), (2, 2), "Dracoplasm, {first}");
        assert_eq!(t.pt(new[1]), (2, 2), "Thief of Blood, {first}");
        assert_eq!(t.counters(new[1], "+1/+1"), 1);
    }
}

#[test]
fn soul_burn_gains_nothing_under_everlasting_torment() {
    cr!("614.17", "609.3");
    ruling!(
        "Everlasting Torment",
        "Spells and abilities that would normally cause a player to gain life still resolve, but the life-gain part simply has no effect."
    );
    rulesguru!(295);
    let wither = "All damage is dealt as though its source had wither.";
    let wither = custom_card("Withering Field", "Enchantment", "{2}", None, wither).into();
    let torment = mtg_engine::card::card("Everlasting Torment");
    // With wither alone it gains nothing either: the counters have taken the creature's
    // toughness by the time it's asked for.
    for (enchantment, gained) in [(Some(torment), 0), (Some(wither), 0), (None, 2)] {
        let mut t = game(&["Everlasting Torment", "Soul Burn"]);
        if let Some(e) = enchantment {
            t.place_def(P0, e, Zone::Battlefield);
        }
        let maaka = t.battlefield(P1, "Feral Maaka");
        let burn = t.hand(P0, "Soul Burn");
        add_mana(&mut t, P0, "BBBBB");
        t.cast(P0, burn).x(2).target(maaka).go();
        t.resolve_all();
        assert!(!t.on_battlefield(maaka));
        assert_eq!(t.life(P0), 20 + gained);
    }
}

#[test]
fn smallpox_sacrifices_the_smiter_it_made_its_player_discard() {
    cr!("608.2c", "614.1a", "701.9a");
    ruling!(
        "Smallpox",
        "Next, each player chooses a card in hand without revealing it, then all of the cards are discarded at the same time."
    );
    rulesguru!(335);
    let mut t = game(&["Smallpox", "Loxodon Smiter"]);
    let ogre = t.battlefield(P1, "Gray Ogre");
    let smiter = t.hand(P1, "Loxodon Smiter");
    let pox = t.hand(P0, "Smallpox");
    t.answer_choose(P1, &[o(smiter)]);
    let seen = watch(
        &mut t,
        P1,
        |d| matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.len() == 2),
        |g| g.find_in_zone(Zone::Battlefield, "Loxodon Smiter").len(),
    );
    t.answer_choose_moved(P1, &[o(smiter)]);
    cast_for(&mut t, P0, pox, "BB", &[]);
    t.resolve_all();
    assert_eq!(*seen.lock().unwrap(), vec![1], "chosen on the battlefield");
    assert_eq!(t.zone(smiter), Zone::Graveyard(P1));
    assert!(t.on_battlefield(ogre));
}

#[test]
fn cannibalize_exiles_the_constrictor_before_it_puts_the_counters() {
    cr!("608.2c", "614.4");
    ruling!(
        "Cannibalize",
        "You choose which gets the counters and which is to get exiled on resolution."
    );
    rulesguru!(347);
    for (exile_snake, counters) in [(true, 2), (false, 3)] {
        let mut t = game(&["Cannibalize", "Winding Constrictor"]);
        let keepers = t.battlefield(P1, "Keepers of the Faith");
        let snake = t.battlefield(P1, "Winding Constrictor");
        let c = t.hand(P0, "Cannibalize");
        let (gone, kept) = match exile_snake {
            true => (snake, keepers),
            false => (keepers, snake),
        };
        t.answer_choose(P0, &[o(gone)]);
        add_mana(&mut t, P0, "BC");
        t.cast(P0, c).targets(&[o(keepers), o(snake)]).go();
        t.resolve_all();
        assert_eq!(t.zone(gone), Zone::Exile);
        assert_eq!(t.counters(kept, "+1/+1"), counters);
    }
}

#[test]
fn arcbound_ravager_dies_before_anything_can_be_sacrificed_to_it() {
    cr!("704.3", "704.5f", "117.5", "702.43a");
    rulesguru!(376);
    let mut t = game(&["Elesh Norn, Grand Cenobite", "Arcbound Ravager"]);
    t.battlefield(P1, "Elesh Norn, Grand Cenobite");
    let stadiums = [0, 1].map(|_| t.battlefield(P0, "Strixhaven Stadium"));
    let ravager = t.hand(P0, "Arcbound Ravager");
    add_mana(&mut t, P0, "CC");
    t.cast(P0, ravager).go();
    // Whenever its controller gets priority: is it on the battlefield, is it in the graveyard?
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::Priority { .. }),
        |g| {
            [Zone::Battlefield, Zone::Graveyard(P0)]
                .map(|z| g.find_in_zone(z, "Arcbound Ravager").len())
        },
    );
    t.advance_to(P0, Step::BeginningOfCombat);
    // Its 0/0 with modular's counter is a -1/-1.
    let seen = seen.lock().unwrap();
    assert!(seen.contains(&[0, 1]), "{seen:?}");
    assert!(seen.iter().all(|s| s[0] == 0), "{seen:?}");
    assert!(stadiums.iter().all(|s| t.on_battlefield(*s)));
}

#[test]
fn madcap_experiment_finds_the_emperion_before_its_damage() {
    cr!("608.2c", "614.17a", "120.3a");
    ruling!(
        "Madcap Experiment",
        "The number of cards revealed this way includes the artifact card you put onto the battlefield."
    );
    rulesguru!(89);
    for (artifact, life) in [("Platinum Emperion", 10), ("Sol Ring", -2)] {
        let mut t = game(&["Madcap Experiment", "Platinum Emperion"]);
        t.g.players[P0.idx()].life = 10;
        let cards = [&["Island"; 11][..], &[artifact]].concat();
        stack_library(&mut t, P0, &cards);
        let madcap = t.hand(P0, "Madcap Experiment");
        cast_for(&mut t, P0, madcap, "RCCC", &[]);
        t.resolve();
        assert_eq!(t.life(P0), life);
        assert_eq!(t.has_lost(P0), life <= 0);
        assert_eq!(t.named_on_battlefield(artifact).len(), 1);
    }
}

#[test]
fn release_the_gremlins_doesnt_resolve_without_its_artifact() {
    cr!("608.2b");
    ruling!(
        "Release the Gremlins",
        "if every target artifact becomes an illegal target, Release the Gremlins doesn’t resolve and no tokens are created"
    );
    rulesguru!(91);
    let mut t = game(&["Release the Gremlins", "Smash"]);
    let thopter = t.battlefield(P1, "Ornithopter");
    make_token(&mut t, thopter);
    let release = t.hand(P0, "Release the Gremlins");
    add_mana(&mut t, P0, "RCC");
    t.cast(P0, release).x(1).target(thopter).go();
    respond(&mut t, P1, "Smash", "RCC", &[o(thopter)]);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 0);
    assert!(t.in_graveyard(P0, "Release the Gremlins"));
}

#[test]
fn unlicensed_disintegration_checks_for_an_artifact_after_destroying() {
    cr!("608.2c", "608.2h");
    ruling!(
        "Unlicensed Disintegration",
        "Whether or not you control an artifact is checked only after the creature is destroyed"
    );
    rulesguru!(92);
    for (another, life) in [(false, 20), (true, 17)] {
        let mut t = game(&["Unlicensed Disintegration", "Icehide Golem"]);
        let golem = t.battlefield(P0, "Icehide Golem");
        if another {
            t.battlefield(P0, "Sol Ring");
        }
        respond(&mut t, P0, "Unlicensed Disintegration", "BRC", &[o(golem)]);
        assert!(!t.on_battlefield(golem));
        assert_eq!(t.life(P0), life);
    }
}

#[test]
fn assassins_trophy_on_mindlock_orb_lets_its_controller_search() {
    cr!("608.2c", "611.3a", "701.23a");
    rulesguru!(971);
    let mut t = game(&["Mindlock Orb", "Assassin's Trophy"]);
    let orb = t.battlefield(P1, "Mindlock Orb");
    let forest = t.library_top(P1, "Forest");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[o(forest)]);
    respond(&mut t, P0, "Assassin's Trophy", "BG", &[o(orb)]);
    assert!(!t.on_battlefield(orb));
    assert!(t.on_battlefield(forest));
}

#[test]
fn command_the_dreadhordes_damage_can_be_prevented() {
    cr!("615.1", "608.2c");
    ruling!(
        "Command the Dreadhorde",
        "Command the Dreadhorde deals damage to you before the creature and planeswalker cards are put onto the battlefield"
    );
    rulesguru!(990);
    let mut t = game(&[
        "Safe Passage",
        "Command the Dreadhorde",
        "Draco",
        "Reaper King",
    ]);
    let draco = t.graveyard(P0, "Draco");
    let king = t.graveyard(P1, "Reaper King");
    respond(&mut t, P0, "Safe Passage", "WCC", &[]);
    let command = t.hand(P0, "Command the Dreadhorde");
    add_mana(&mut t, P0, "BBCCCC");
    t.cast(P0, command).targets(&[o(draco), o(king)]).go();
    t.resolve_all();
    for c in [draco, king] {
        assert!(t.on_battlefield(c));
        assert_eq!(controller(&mut t, c), P0);
    }
    assert_eq!(t.life(P0), 20);
}

#[test]
fn biomantic_mastery_draws_for_the_player_still_in_the_game() {
    cr!("608.2b", "800.4a", "704.5a");
    rulesguru!(1083);
    let mut t = game_of(3, &["Biomantic Mastery", "Slaying Fire"]);
    for _ in 0..2 {
        t.battlefield(P1, "Gray Ogre");
    }
    for _ in 0..3 {
        t.battlefield(P2, "Gray Ogre");
    }
    t.g.players[P2.idx()].life = 3;
    let mastery = t.hand(P0, "Biomantic Mastery");
    add_mana(&mut t, P0, "GGGCCCC");
    t.cast(P0, mastery)
        .target(Entity::Player(P1))
        .target(Entity::Player(P2))
        .go();
    respond(&mut t, P1, "Slaying Fire", "RCC", &[Entity::Player(P2)]);
    t.settle();
    assert!(t.has_lost(P2));
    let hand = t.hand_size(P0);
    t.resolve_all();
    // P1's two creatures; the three P2 had count for nothing.
    assert_eq!(t.hand_size(P0), hand + 2);
}

#[test]
fn infernal_tutor_reveals_the_only_card_in_hand() {
    cr!("608.2c", "608.2d", "701.20a");
    rulesguru!(1185);
    let mut t = game(&["Infernal Tutor"]);
    let other = t.hand(P0, "Infernal Tutor");
    t.library_top(P0, "Gray Ogre");
    let third = t.library_top(P0, "Infernal Tutor");
    let tutor = t.hand(P0, "Infernal Tutor");
    cast_for(&mut t, P0, tutor, "BC", &[]);
    let from = t.asked().len();
    t.answer_choose(P0, &[o(other)]);
    t.answer_choose(P0, &[o(third)]);
    t.resolve();
    // It has to reveal the one card in hand, and finds only a card with the same name. It
    // isn't asked anything else.
    let asked: Vec<(Vec<Entity>, u32)> = t
        .offered_since(from)
        .iter()
        .map(|(_, d)| match d {
            Decision::ChooseEntities {
                candidates, min, ..
            } => (candidates.clone(), *min),
            d => panic!("{d:?}"),
        })
        .collect();
    assert_eq!(asked[0], (vec![o(other)], 1));
    assert_eq!(asked[1].0, [o(third)]);
    assert_eq!(asked.len(), 2);
    assert!(revealed_cards(&t).contains(&other));
    assert_eq!(t.zone(third), Zone::Hand(P0));
}

#[test]
fn cauldrons_gift_returns_a_creature_it_just_milled() {
    cr!("608.2c", "115.10a");
    ruling!(
        "Cauldron's Gift",
        "The creature card you return with Cauldron's Gift may be one that you just put into your graveyard with its adamant ability."
    );
    rulesguru!(1237);
    let mut t = game(&["Cauldron's Gift"]);
    let wurm = stack_library(
        &mut t,
        P0,
        &["Broodhunter Wurm", "Island", "Island", "Island"],
    )[0];
    let gift = t.hand(P0, "Cauldron's Gift");
    t.answer_yes(P0, true);
    t.answer_choose_moved(P0, &[o(wurm)]);
    cast_for(&mut t, P0, gift, "BBBCC", &[]);
    t.resolve();
    assert!(t.on_battlefield(wurm));
    assert_eq!(t.counters(wurm, "+1/+1"), 1);
}

#[test]
fn illicit_auction_for_platinum_emperion_costs_the_bid() {
    cr!("608.2c", "614.17a");
    rulesguru!(1366);
    let mut t = game(&["Illicit Auction", "Platinum Emperion"]);
    let emperion = t.battlefield(P1, "Platinum Emperion");
    let auction = t.hand(P0, "Illicit Auction");
    // P0's bidding starts at 0, so that they can bid 5 only once P1 has topped it.
    t.answer_yes(P1, true);
    t.answer(P1, DecisionKind::Number, Answer::Number(1));
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Number, Answer::Number(5));
    t.answer_yes(P1, false);
    cast_for(&mut t, P0, auction, "RRCCC", &[o(emperion)]);
    t.resolve_all();
    // The life is lost while the Emperion is still P1's.
    assert_eq!(controller(&mut t, emperion), P0);
    assert_eq!((t.life(P0), t.life(P1)), (15, 20));
}

#[test]
fn fantastic_bounce_draws_after_narset_is_gone() {
    cr!("608.2c", "611.3a");
    ruling!(
        "Narset, Parter of Veils",
        "Your opponents can each draw a maximum of one card each on each player's turn."
    );
    rulesguru!(1590);
    for (narset_returned, drawn) in [(true, 1), (false, 0)] {
        let mut t = game(&["Fantastic Bounce", "Narset, Parter of Veils"]);
        let narset = t.battlefield(P1, "Narset, Parter of Veils");
        let ogre = t.battlefield(P1, "Gray Ogre");
        // P0 has drawn a card this turn.
        t.g.draw_cards(P0, 1);
        t.settle();
        let bounce = t.hand(P0, "Fantastic Bounce");
        let hand = t.hand_size(P0) - 1;
        let target = if narset_returned { narset } else { ogre };
        cast_for(&mut t, P0, bounce, "UCCC", &[o(target)]);
        t.resolve();
        assert_eq!(t.zone(target), Zone::Hand(P1));
        assert_eq!(t.hand_size(P0), hand + drawn);
    }
}

#[test]
fn tempt_with_discoverys_first_land_is_seen_before_the_opponents_decide() {
    cr!("608.2c", "608.2d");
    ruling!(
        "Tempt with Discovery",
        "Your opponents decide in turn order whether or not they accept the offer"
    );
    rulesguru!(1812);
    let mut t = game_of(3, &["Tempt with Discovery"]);
    let land = t.library_top(P0, "Maze of Ith");
    let forest = t.library_top(P1, "Forest");
    let tempt = t.hand(P0, "Tempt with Discovery");
    let seen = watch(
        &mut t,
        P1,
        |d| matches!(d, Decision::YesNo { .. }),
        |g| g.find_in_zone(Zone::Battlefield, "Maze of Ith").len(),
    );
    t.answer_choose(P0, &[o(land)]);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[o(forest)]);
    t.answer_yes(P2, false);
    cast_for(&mut t, P0, tempt, "GCCC", &[]);
    t.resolve();
    assert_eq!(seen.lock().unwrap().first(), Some(&1));
    assert!(t.on_battlefield(land) && t.on_battlefield(forest));
}

#[test]
fn icehide_golem_turned_into_an_enchantment_is_still_destroyed() {
    cr!("608.2b", "115.1", "707.2");
    rulesguru!(1838);
    let mut t = game(&[
        "Mystic Melting",
        "Icehide Golem",
        "Mirrorweave",
        "Grim Guardian",
    ]);
    let golem = t.battlefield(P1, "Icehide Golem");
    let guardian = t.battlefield(P1, "Grim Guardian");
    let melting = t.hand(P0, "Mystic Melting");
    cast_for(&mut t, P0, melting, "GCCC", &[o(golem)]);
    respond(&mut t, P1, "Mirrorweave", "WWCC", &[o(guardian)]);
    assert_eq!(t.obj_now(golem).chars.name, "Grim Guardian");
    assert!(!types(&mut t, golem).contains("Artifact"));
    t.resolve_all();
    assert!(!t.on_battlefield(golem));
    assert!(t.on_battlefield(guardian));
}

#[test]
fn nyxbloom_ancient_helps_pay_for_itself_with_flash() {
    cr!("605.3a", "614.1a", "608.2c", "118.7a");
    ruling!(
        "Flash",
        "Only the generic mana in that creature's mana cost is reduced."
    );
    rulesguru!(2065);
    for (lands, stays) in [(4, true), (3, false)] {
        let mut t = game(&["Flash", "Nyxbloom Ancient", "Rimewood Falls"]);
        let falls = t.lands(P0, "Rimewood Falls", lands);
        let nyx = t.hand(P0, "Nyxbloom Ancient");
        let flash = t.hand(P0, "Flash");
        t.cast(P0, flash).go();
        assert_eq!(falls.iter().filter(|l| t.obj_now(**l).tapped).count(), 2);
        t.answer_choose(P0, &[o(nyx)]);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve();
        // {2}{G}{G}{G}: two lands make six mana, of which one is left; one land makes three.
        assert_eq!(t.on_battlefield(nyx), stays, "{lands} lands");
        if stays {
            assert_eq!(t.g.players[P0.idx()].mana_pool.total(), 1);
        } else {
            assert_eq!(t.zone(nyx), Zone::Graveyard(P0));
        }
    }
}

#[test]
fn deaths_shadow_outgrows_flame_spills_damage() {
    cr!("120.4a", "704.3", "704.5g", "120.10");
    ruling!(
        "Flame Spill",
        "Flame Spill simultaneously deals damage to the creature and to its controller"
    );
    rulesguru!(2078);
    let mut t = game(&["Death's Shadow", "Flame Spill"]);
    t.g.players[P1.idx()].life = 12;
    let shadow = t.battlefield(P1, "Death's Shadow");
    respond(&mut t, P0, "Flame Spill", "RCC", &[o(shadow)]);
    assert_eq!(t.life(P1), 9);
    assert!(t.on_battlefield(shadow));
    assert_eq!(t.pt(shadow), (4, 4));
    assert_eq!(t.obj_now(shadow).damage, 1);
}

#[test]
fn feast_of_blood_outlives_dryad_militant() {
    cr!("608.2n", "614.1a", "608.2c");
    ruling!(
        "Dryad Militant",
        "If an instant or sorcery spell destroys Dryad Militant directly (like Murder does), that instant or sorcery card will be put into its owner's graveyard."
    );
    rulesguru!(2763);
    let mut t = game(&["Feast of Blood", "Dryad Militant"]);
    let dryad = t.battlefield(P1, "Dryad Militant");
    for _ in 0..2 {
        t.battlefield(P0, "Vampire Interloper");
    }
    let feast = t.hand(P0, "Feast of Blood");
    cast_for(&mut t, P0, feast, "BC", &[o(dryad)]);
    t.resolve_all();
    assert_eq!(t.zone(dryad), Zone::Graveyard(P1));
    assert_eq!(t.zone(feast), Zone::Graveyard(P0));
    assert_eq!(t.life(P0), 24);
}

#[test]
fn solidarity_of_heroes_still_doubles_the_remaining_targets_counters() {
    cr!("608.2b", "701.10e");
    ruling!(
        "Solidarity of Heroes",
        "If one or more of its targets are legal when it tries to resolve, the spell will resolve and affect only those legal targets."
    );
    rulesguru!(3527);
    let mut t = game(&["Solidarity of Heroes", "Papalymo Totolymo"]);
    let wizard = with_counters(&mut t, P1, "Papalymo Totolymo", 1);
    let guard = with_counters(&mut t, P1, "Trokin High Guard", 3);
    let heroes = t.hand(P0, "Solidarity of Heroes");
    add_mana(&mut t, P0, "GGCC");
    t.cast(P0, heroes).targets(&[o(wizard), o(guard)]).go();
    add_mana(&mut t, P1, "CCCC");
    activate_containing(&mut t, P1, wizard, "Sacrifice").unwrap();
    assert!(!t.on_battlefield(wizard));
    t.resolve_all();
    assert_eq!(t.counters(guard, "+1/+1"), 6);
}

#[test]
fn hazezon_tamar_blinked_with_its_ability_waiting_makes_two_sets_of_warriors() {
    cr!("603.7a", "603.7b", "603.10a", "400.7");
    ruling!(
        "Hazezon Tamar",
        "The first ability creates a delayed triggered ability that triggers at the beginning of your next upkeep. It doesn't matter who controls Hazezon Tamar at that time, or even if it's on the battlefield."
    );
    rulesguru!(3696);
    let mut t = game(&["Otherworldly Journey", "Hazezon Tamar"]);
    t.lands(P0, "Plains", 3);
    let hazezon = t.enter(P0, "Hazezon Tamar");
    t.settle();
    assert_eq!(waiting(&t), 1);
    let journey = t.hand(P0, "Otherworldly Journey");
    cast_for(&mut t, P0, journey, "WC", &[o(hazezon)]);
    t.resolve_all();
    assert_eq!(t.zone(hazezon), Zone::Exile);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.named_on_battlefield("Hazezon Tamar").len(), 1);
    assert_eq!(tokens(&t, P0).len(), 0);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    // Both see the same three lands, and nothing has left since: all of them stay.
    assert_eq!(tokens(&t, P0).len(), 6);
}

#[test]
fn tempted_by_the_oriq_has_no_legal_target_after_insurrection() {
    cr!("608.2b", "115.1", "613.1b");
    rulesguru!(3717);
    let mut t = game_of(
        3,
        &[
            "Leyline of Anticipation",
            "Tempted by the Oriq",
            "Insurrection",
        ],
    );
    t.battlefield(P0, "Leyline of Anticipation");
    let theirs = [P1, P2].map(|p| {
        let c = t.battlefield(p, "Savannah Lions");
        make_token(&mut t, c);
        c
    });
    let oriq = t.hand(P0, "Tempted by the Oriq");
    cast_for(&mut t, P0, oriq, "UUUC", &theirs.map(o));
    let insurrection = t.hand(P0, "Insurrection");
    cast_for(&mut t, P0, insurrection, "RRRCCCCC", &[]);
    t.resolve();
    assert!(theirs.iter().all(|c| controller(&mut t, *c) == P0));
    // "That player controls" is no longer true of either.
    t.resolve_all();
    assert_eq!(t.zone(oriq), Zone::Graveyard(P0));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(controller(&mut t, theirs[0]), P1);
    assert_eq!(controller(&mut t, theirs[1]), P2);
}

#[test]
fn academic_dispute_teaches_nothing_once_phantasmal_image_is_gone() {
    cr!("608.2b", "701.48a");
    rulesguru!(3760);
    let mut t = game(&["Academic Dispute", "Phantasmal Image"]);
    let ogre = t.battlefield(P1, "Gray Ogre");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[o(ogre)]);
    let image = t.enter(P1, "Phantasmal Image");
    assert_eq!(t.pt(image), (2, 2));
    let dispute = t.hand(P0, "Academic Dispute");
    let spare = t.hand(P0, "Island");
    cast_for(&mut t, P0, dispute, "R", &[o(image)]);
    t.settle();
    assert_eq!(triggers_on_stack(&t, "becomes the target"), 1);
    t.resolve();
    assert!(!t.on_battlefield(image));
    let (from, hand) = (t.asked().len(), t.hand_size(P0));
    t.resolve_all();
    assert_eq!(yes_no_since(&t, P0, from), 0);
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(t.zone(spare), Zone::Hand(P0));
}

#[test]
fn strixhaven_stadiums_first_trigger_to_resolve_takes_a_player_out() {
    cr!("603.3b", "608.2c", "603.2c");
    ruling!(
        "Strixhaven Stadium",
        "because the counters are removed, it is difficult (but not impossible) to make multiple players lose the game from this ability in the same combat phase"
    );
    ruling!(
        "Strixhaven Stadium",
        "You can put these abilities on the stack in any order. The last ability put on the stack will be the first to resolve."
    );
    rulesguru!(3915);
    for orders in [[0, 1], [1, 0]] {
        let mut t = game_of(3, &["Strixhaven Stadium"]);
        let stadium = t.battlefield(P0, "Strixhaven Stadium");
        t.g.add_counters(o(stadium), "point", 9, None);
        let a = t.battlefield(P0, "Gray Ogre");
        let b = t.battlefield(P0, "Hill Giant");
        fight(
            &mut t,
            &[(a, Entity::Player(P1)), (b, Entity::Player(P2))],
            P1,
            &[],
        );
        order(&mut t, P0, &orders);
        t.settle();
        assert_eq!(waiting(&t), 2);
        t.resolve();
        // One player loses: the one whose trigger was put on the stack last.
        let out = [P1, P2].map(|p| t.has_lost(p));
        assert_eq!(out, [orders[1] == 0, orders[1] == 1], "{orders:?}");
        assert_eq!(t.counters(stadium, "point"), 0);
        t.resolve_all();
        assert_eq!([P1, P2].map(|p| t.has_lost(p)), out);
        assert_eq!(t.counters(stadium, "point"), 1);
    }
}

#[test]
fn epicenter_doesnt_resolve_against_a_hexproof_player() {
    cr!("608.2b", "702.11c", "614.15");
    rulesguru!(3947);
    for plating in [true, false] {
        let mut t = game(&["Epicenter", "Lazotep Plating", "Brain Freeze"]);
        for _ in 0..6 {
            t.graveyard(P0, "Island");
        }
        t.lands(P0, "Mountain", 2);
        t.lands(P1, "Forest", 2);
        let epicenter = t.hand(P0, "Epicenter");
        cast_for(&mut t, P0, epicenter, "RCCCC", &[Entity::Player(P1)]);
        let freeze = t.hand(P0, "Brain Freeze");
        if plating {
            let plating = t.hand(P1, "Lazotep Plating");
            cast_for(&mut t, P1, plating, "UC", &[]);
        }
        cast_for(&mut t, P0, freeze, "UC", &[Entity::Player(P0)]);
        t.resolve_all();
        assert!(t.graveyard_size(P0) >= 9);
        let left = |t: &TestGame, n: &str| t.named_on_battlefield(n).len();
        let want = if plating { (2, 2) } else { (0, 0) };
        assert_eq!(
            (left(&t, "Mountain"), left(&t, "Forest")),
            want,
            "{plating}"
        );
    }
}

#[test]
fn offering_to_asha_resolves_whatever_became_of_the_warhorse() {
    cr!("608.2b", "115.1", "608.2c");
    ruling!(
        "Offering to Asha",
        "You gain 4 life whether or not the targeted spell’s controller pays {4} and whether or not the targeted spell is countered."
    );
    rulesguru!(4164);
    let mut t = game(&["Offering to Asha", "Chain of Plasma", "Searing Spear"]);
    let horse = t.battlefield(P1, "Armored Warhorse");
    let spear = t.hand(P0, "Searing Spear");
    cast_for(&mut t, P0, spear, "RC", &[o(horse)]);
    let spell = t.g.current(spear);
    let offering = t.hand(P1, "Offering to Asha");
    cast_for(&mut t, P1, offering, "WUCC", &[o(spell)]);
    respond(&mut t, P0, "Chain of Plasma", "RC", &[o(horse)]);
    t.settle();
    assert!(!t.on_battlefield(horse));
    // The Spear has no legal target any more, but it's still a spell on the stack.
    t.resolve();
    assert_eq!(t.zone(spear), Zone::Graveyard(P0));
    assert_eq!((t.life(P0), t.life(P1)), (20, 24));
    assert_eq!(t.stack_len(), 0);
}
