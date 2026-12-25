//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-07), in our own
//! words: when abilities trigger, how often, in which order they resolve and what they do
//! then (CR 603).

use crate::r_residue_counters_common::{obj, stack_library, supported};
use crate::r_s01_common::{attack_with, triggers_on_stack};
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s11_common::triggered_from;
use crate::r_s24_common::{controller, enter_together, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_miracle_card_discarded_by_the_spell_that_drew_it() {
    cr!("702.94a", "603.11", "608.2c", "603.3");
    rulesguru!(278);
    // Revealed as it's drawn, it's in the graveyard once the miracle trigger resolves. (With
    // another card to discard, it's cast for its miracle cost.)
    for other in [false, true] {
        let mut t = game(&["Treva's Charm", "Metamorphosis Fanatic"]);
        let charm = t.hand(P0, "Treva's Charm");
        if other {
            let forest = t.hand(P0, "Forest");
            t.answer_choose(P0, &[obj(forest)]);
        }
        let fanatic = t.library_top(P0, "Metamorphosis Fanatic");
        add_mana(&mut t, P0, "WUGBC");
        for _ in 0..3 {
            t.answer_yes(P0, true);
        }
        t.cast(P0, charm).modes(&[2]).go();
        t.resolve();
        t.settle();
        assert_eq!(t.stack_len(), 1);
        assert_eq!(t.in_graveyard(P0, "Metamorphosis Fanatic"), !other);
        t.resolve_all();
        assert_eq!(t.on_battlefield(fanatic), other);
        assert_eq!(t.in_graveyard(P0, "Metamorphosis Fanatic"), !other);
    }
}

#[test]
fn wispweaver_angel_must_target_the_only_other_creature() {
    cr!("603.3d", "115.1d", "603.3b");
    rulesguru!(378);
    let mut t = game(&["Phantasmal Bear", "Wispweaver Angel"]);
    let bear = t.battlefield(P0, "Phantasmal Bear");
    let a = t.hand(P0, "Wispweaver Angel");
    cast_for(&mut t, P0, a, "WWCCCC", &[]);
    t.resolve();
    t.settle();
    // The Angel's ability, and the Bear's above it.
    assert_eq!(t.stack_len(), 2);
    assert_eq!(triggered_from(&t, bear), 1);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Phantasmal Bear"));
}

#[test]
fn agent_maria_hill_tapped_by_merfolk_trickster() {
    cr!("603.2", "702.194a");
    ruling!(
        "Merfolk Trickster",
        "that ability triggers before it loses all abilities"
    );
    rulesguru!(695);
    // She triggers only on being tapped to pay a teamwork cost.
    let mut t = game(&["Agent Maria Hill", "Merfolk Trickster"]);
    let hill = t.battlefield(P0, "Agent Maria Hill");
    let hand = t.hand_size(P0);
    t.answer_targets(P1, &[obj(hill)]);
    cast_out(&mut t, P1, "Merfolk Trickster", "UU", &[]);
    assert!(tapped(&t, hill));
    assert_eq!(ability_count(&mut t, hill), 0);
    assert_eq!(triggered_from(&t, hill), 0);
    assert_eq!((t.counters(hill, "+1/+1"), t.hand_size(P0)), (0, hand));

    // An ability that triggers on becoming tapped, whatever for, has triggered by the time the
    // creature loses it.
    let mut t = game(&["Chrome Companion", "Merfolk Trickster"]);
    let companion = t.battlefield(P0, "Chrome Companion");
    t.answer_targets(P1, &[obj(companion)]);
    cast_out(&mut t, P1, "Merfolk Trickster", "UU", &[]);
    assert_eq!(ability_count(&mut t, companion), 0);
    assert_eq!(triggered_from(&t, companion), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
}

#[test]
fn spellskite_as_the_target_already_isnt_targeted_again() {
    cr!("115.7a", "603.2");
    rulesguru!(738);
    let mut t = game(&["MACO Strike Team", "Spellskite", "Izzet Charm"]);
    let team = t.battlefield(P0, "MACO Strike Team");
    let skite = t.battlefield(P0, "Spellskite");
    let charm = t.hand(P1, "Izzet Charm");
    add_mana(&mut t, P1, "UR");
    let spell = t.cast(P1, charm).modes(&[1]).target(skite).go();
    t.settle();
    assert_eq!(triggered_from(&t, team), 1);
    add_mana(&mut t, P0, "U");
    t.activate(P0, skite, 0, &[obj(spell)]).unwrap();
    t.resolve_all();
    assert_eq!(triggered_from(&t, team), 1);
    assert_eq!(token_names(&t, P0), ["Officer Token"]);
    assert_eq!(t.obj_now(skite).damage, 2);
}

#[test]
fn baral_triggers_for_each_spell_whirlwind_denial_counters() {
    cr!("603.2c", "701.6a");
    rulesguru!(913);
    let mut t = game(&["Baral, Chief of Compliance", "Whirlwind Denial"]);
    let baral = t.battlefield(P0, "Baral, Chief of Compliance");
    for (name, mana) in [("Lightning Helix", "RW"), ("Volt Charge", "RCC")] {
        let c = t.hand(P1, name);
        cast_for(&mut t, P1, c, mana, &[Entity::Player(P0)]);
    }
    respond(&mut t, P0, "Whirlwind Denial", "UC", &[]);
    assert_eq!(t.graveyard_size(P1), 2);
    assert_eq!(t.life(P0), 20);
    assert_eq!(triggered_from(&t, baral), 2);
}

#[test]
fn a_land_an_earlier_effect_found_pays_for_a_trigger() {
    cr!("603.3", "605.3a", "608.2g");
    rulesguru!(1156);
    let mut t = game(&["Assassin's Trophy", "Nihil Spellbomb"]);
    let bomb = t.battlefield(P1, "Nihil Spellbomb");
    let swamp = t.library_top(P1, "Snow-Covered Swamp");
    t.library_top(P1, "Forest");
    let trophy = t.hand(P0, "Assassin's Trophy");
    cast_for(&mut t, P0, trophy, "BG", &[obj(bomb)]);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[obj(swamp)]);
    t.answer_yes(P1, true);
    let hand = t.hand_size(P1);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Nihil Spellbomb"));
    assert!(t.on_battlefield(swamp) && tapped(&t, swamp));
    assert_eq!(t.hand_size(P1), hand + 1);
}

#[test]
fn rockslide_elemental_dies_before_it_gets_its_counter() {
    cr!("510.4", "704.3", "603.3b", "101.4");
    rulesguru!(1190);
    let mut t = game(&["Rockslide Elemental", "Tephraderm"]);
    let rock = t.battlefield(P0, "Rockslide Elemental");
    t.g.add_counters(obj(rock), "+1/+1", 4, None);
    t.g.flush_events();
    t.g.recompute();
    assert_eq!(t.pt(rock), (5, 5));
    let teph = t.battlefield(P1, "Tephraderm");
    attack_with(&mut t, &[(rock, Entity::Player(P1))]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(teph, rock)]),
    );
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::FirstStrikeDamage);
    t.settle();
    assert!(!t.on_battlefield(teph));
    // The active player's trigger is put on the stack first, so Tephraderm's resolves
    // first and deals 5 damage to the 5/5.
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert!(t.in_graveyard(P0, "Rockslide Elemental"));
    t.resolve_all();
}

#[test]
fn gemstone_mine_without_counters_stays_once_blood_moon_is_gone() {
    cr!("305.7", "113.3b", "704.1");
    rulesguru!(1199);
    let mut t = game(&["Gemstone Mine", "Blood Moon", "Unite the Coalition"]);
    let moon = t.battlefield(P0, "Blood Moon");
    let mine = t.battlefield(P0, "Gemstone Mine");
    assert_eq!(t.counters(mine, "mining"), 0);
    let unite = t.hand(P1, "Unite the Coalition");
    add_mana(&mut t, P1, "WUBRGCC");
    let drawer = Entity::Player(P1);
    t.cast(P1, unite)
        .modes(&[1, 1, 1, 1, 4])
        .target(drawer)
        .target(drawer)
        .target(drawer)
        .target(drawer)
        .target(moon)
        .go();
    t.resolve_all();
    assert!(!t.on_battlefield(moon));
    assert!(t.on_battlefield(mine));
}

#[test]
fn unsettled_mariner_triggers_for_all_the_valakut_triggers_first() {
    cr!("603.3b", "603.3d", "405.5");
    ruling!(
        "Valakut, the Molten Pinnacle",
        "Each ability takes into consideration the other Mountains that entered at the same time as the one that caused it to trigger."
    );
    rulesguru!(1228);
    let mut t = game(&["Scapeshift", "Unsettled Mariner"]);
    let mariner = t.battlefield(P1, "Unsettled Mariner");
    let lands = t.lands(P0, "Forest", 7);
    let mut found = vec![obj(t.library_top(P0, "Valakut, the Molten Pinnacle"))];
    for _ in 0..6 {
        found.push(obj(t.library_top(P0, "Mountain")));
    }
    let shift = t.hand(P0, "Scapeshift");
    cast_for(&mut t, P0, shift, "GGCC", &[]);
    let lands: Vec<Entity> = lands.into_iter().map(obj).collect();
    t.answer_choose(P0, &lands);
    t.answer_choose(P0, &found);
    // The last one put on the stack resolves first: that one targets the Mariner.
    for _ in 0..5 {
        t.answer_targets(P0, &[Entity::Player(P1)]);
    }
    t.answer_targets(P0, &[obj(mariner)]);
    t.resolve();
    t.settle();
    let valakut = t.named_on_battlefield("Valakut, the Molten Pinnacle")[0];
    assert_eq!(triggered_from(&t, valakut), 6);
    assert_eq!(triggered_from(&t, mariner), 6);
    assert_eq!(t.stack_len(), 12);
    // All of the Mariner's are above Valakut's.
    for i in 0..12 {
        let source = t.g.ability_source_of(t.g.stack[i]);
        assert_eq!(source, if i < 6 { valakut } else { mariner });
    }
    // Nothing is paid: every one is countered.
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert!(t.on_battlefield(mariner));
}

#[test]
fn protean_thaumaturge_loses_its_ability_as_reprobation_enters() {
    cr!("603.10", "611.3b", "613.1f");
    rulesguru!(1752);
    for (aura, triggers, pt) in [("Reprobation", 0, (0, 1)), ("Pacifism", 1, (0, 4))] {
        let mut t = game(&[aura, "Protean Thaumaturge"]);
        let thaum = t.battlefield(P0, "Protean Thaumaturge");
        t.battlefield(P0, "Shorecomber Crab");
        let on = cast_out(&mut t, P0, aura, "WC", &[obj(thaum)]);
        assert_eq!(attached_to(&t, on), Some(obj(thaum)));
        assert_eq!(triggered_from(&t, thaum), triggers, "{aura}");
        assert_eq!(t.pt(thaum), pt, "{aura}");
    }
}

#[test]
fn heliods_counter_on_a_token_made_by_the_same_spell() {
    cr!("603.3", "603.3d", "608.2c");
    rulesguru!(1753);
    let mut t = game(&["Heliod, Sun-Crowned", "Shamble Back"]);
    t.battlefield(P0, "Heliod, Sun-Crowned");
    let card = t.graveyard(P1, "Grizzly Bears");
    let shamble = t.hand(P0, "Shamble Back");
    cast_for(&mut t, P0, shamble, "B", &[obj(card)]);
    t.g.resolve_top();
    let zombie = t.named_on_battlefield("Zombie Token")[0];
    t.answer_targets(P0, &[obj(zombie)]);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.counters(zombie, "+1/+1"), 1);
}

#[test]
fn a_suspended_kraken_cast_because_of_the_spell_that_then_takes_it() {
    cr!("702.62a", "603.3", "405.5", "601.2i");
    rulesguru!(1851);
    let mut t = game(&["Deep-Sea Kraken", "Eriette's Tempting Apple"]);
    let kraken = t.exile(P0, "Deep-Sea Kraken");
    t.g.objects[kraken.0 as usize]
        .counters
        .insert("time".into(), 1);
    t.g.recompute();
    t.set_step(P1, Step::PrecombatMain);
    let apple = t.hand(P1, "Eriette's Tempting Apple");
    cast_for(&mut t, P1, apple, "CCCC", &[]);
    t.answer_yes(P0, true);
    // The Kraken's trigger, suspend's last ability, the Kraken itself: all before the Apple.
    for _ in 0..3 {
        t.resolve();
    }
    let k = t.named_on_battlefield("Deep-Sea Kraken");
    assert_eq!(k.len(), 1);
    assert_eq!(t.stack_len(), 1);
    t.answer_targets(P1, &[obj(k[0])]);
    t.resolve_all();
    assert_eq!(controller(&mut t, k[0]), P1);
}

#[test]
fn scuzzback_marauders_with_a_minus_counter_under_the_ozolith() {
    cr!("702.79a", "603.4", "603.10a", "122.2");
    rulesguru!(1857);
    let mut t = game(&["The Ozolith", "Scuzzback Marauders"]);
    let ozolith = t.battlefield(P0, "The Ozolith");
    let m = t.battlefield(P0, "Scuzzback Marauders");
    t.g.add_counters(obj(m), "-1/-1", 1, None);
    t.g.flush_events();
    cast_out(&mut t, P1, "Murder", "BBC", &[obj(m)]);
    assert_eq!(triggered_from(&t, m), 0);
    assert!(t.in_graveyard(P0, "Scuzzback Marauders"));
    assert_eq!(t.counters(ozolith, "-1/-1"), 1);
}

#[test]
fn luminous_broodmoth_and_a_creature_given_flying() {
    cr!("603.10a", "613.1f");
    rulesguru!(1931);
    for archetype in [true, false] {
        let mut t = game(&["Luminous Broodmoth", "Archetype of Imagination"]);
        let moth = t.battlefield(P0, "Luminous Broodmoth");
        let lion = t.battlefield(P0, "Silvercoat Lion");
        if archetype {
            t.battlefield(P0, "Archetype of Imagination");
        }
        cast_out(&mut t, P1, "Murder", "BBC", &[obj(lion)]);
        assert_eq!(triggered_from(&t, moth), usize::from(!archetype));
        assert_eq!(t.in_graveyard(P0, "Silvercoat Lion"), archetype);
    }
}

#[test]
fn valakut_in_a_thieves_auction_with_magus_of_the_moon() {
    cr!("603.6a", "603.10", "305.7", "608.2c");
    rulesguru!(2208);
    let mut t = game(&["Thieves' Auction", "Magus of the Moon", "Hinterland Harbor"]);
    let valakut = t.battlefield(P0, "Valakut, the Molten Pinnacle");
    let harbors: Vec<ObjectId> = (0..5)
        .map(|_| t.battlefield(P0, "Hinterland Harbor"))
        .collect();
    let magus = t.battlefield(P0, "Magus of the Moon");
    // P1 takes the Ornithopters in between.
    let thopters: Vec<ObjectId> = (0..7).map(|_| t.battlefield(P1, "Ornithopter")).collect();
    let auction = t.hand(P0, "Thieves' Auction");
    let mine = [vec![valakut], harbors, vec![magus]].concat();
    for (a, b) in mine.iter().zip(&thopters) {
        t.answer_choose_moved(P0, &[obj(*a)]);
        t.answer_choose_moved(P1, &[obj(*b)]);
    }
    cast_for(&mut t, P0, auction, "RRRCCCC", &[]);
    t.resolve();
    t.settle();
    for id in &mine {
        assert_eq!(controller(&mut t, *id), P0);
        assert!(t.on_battlefield(*id));
    }
    let valakut = t.g.current(valakut);
    assert_eq!(types(&mut t, valakut), "Land — Mountain");
    // The Harbors weren't Mountains as they entered, and Valakut lost its ability with the
    // Magus's arrival.
    assert_eq!(triggered_from(&t, valakut), 0);
}

/// The bonus counts the cards of the discard that made it trigger, discarded by a spell or as
/// a cost, one or several.
#[test]
fn captain_howler_counts_the_cards_of_the_discard_it_triggered_on() {
    cr!("603.2c", "608.2h");
    for (card, mana, power) in [("Dark Deal", "BCC", 8), ("Tormenting Voice", "RC", 4)] {
        let mut t = game(&["Captain Howler, Sea Scourge", card]);
        t.battlefield(P0, "Captain Howler, Sea Scourge");
        let bears = t.battlefield(P0, "Grizzly Bears");
        for _ in 0..3 {
            t.hand(P0, "Island");
        }
        let spell = t.hand(P0, card);
        t.answer_targets(P0, &[obj(bears)]);
        cast_for(&mut t, P0, spell, mana, &[]);
        t.settle();
        t.resolve_all();
        assert_eq!(t.pt(bears), (power, 2), "{card}");
    }
}

#[test]
fn captain_howlers_trigger_resolves_without_captain_howler() {
    cr!("113.7a", "603.3b", "101.4", "608.2h");
    rulesguru!(2821);
    let mut t = game(&[
        "Captain Howler, Sea Scourge",
        "Dark Deal",
        "Teferi, Hero of Dominaria",
    ]);
    let howler = t.battlefield(P0, "Captain Howler, Sea Scourge");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let teferi = t.battlefield(P1, "Teferi, Hero of Dominaria");
    t.g.objects[teferi.0 as usize]
        .counters
        .insert("loyalty".into(), 8);
    t.set_step(P1, Step::PrecombatMain);
    t.activate(P1, teferi, 2, &[]).unwrap();
    t.resolve_all();
    for _ in 0..6 {
        t.hand(P0, "Island");
        t.hand(P1, "Island");
    }
    t.set_step(P0, Step::PrecombatMain);
    let deal = t.hand(P0, "Dark Deal");
    cast_for(&mut t, P0, deal, "BCC", &[]);
    t.answer_targets(P0, &[obj(bears)]);
    for _ in 0..5 {
        t.answer_targets(P1, &[obj(howler)]);
    }
    // Ward—{2}, pay 2 life.
    add_mana(&mut t, P1, "CCCCCCCCCC");
    for _ in 0..5 {
        t.answer_yes(P1, true);
    }
    t.resolve();
    t.settle();
    t.resolve_all();
    assert!(t.in_exile("Captain Howler, Sea Scourge"));
    // +2/+0 for each of the six cards discarded.
    assert_eq!(t.pt(bears), (14, 2));
}

#[test]
fn volraths_shapeshifter_as_syr_konrad_sees_the_card_it_copies_leave() {
    cr!("603.10a", "612.6", "608.2h");
    rulesguru!(3079);
    let mut t = game(&[
        "Volrath's Shapeshifter",
        "Syr Konrad, the Grim",
        "Fated Return",
    ]);
    let shifter = t.battlefield(P0, "Volrath's Shapeshifter");
    let konrad = t.graveyard(P0, "Syr Konrad, the Grim");
    t.g.recompute();
    assert_eq!(t.obj(shifter).chars.name.as_str(), "Syr Konrad, the Grim");
    cast_out(&mut t, P0, "Fated Return", "BBBCCCC", &[obj(konrad)]);
    assert!(t.on_battlefield(konrad));
    assert_eq!(triggered_from(&t, shifter), 1);
    assert_eq!(t.life(P1), 19);
}

#[test]
fn a_copy_of_jhoiras_ability_puts_counters_on_the_same_card() {
    cr!("707.10", "608.2h", "702.62a");
    rulesguru!(3085);
    let mut t = game(&["Jhoira of the Ghitu", "Lithoform Engine"]);
    let jhoira = t.battlefield(P0, "Jhoira of the Ghitu");
    let engine = t.battlefield(P0, "Lithoform Engine");
    let bears = t.hand(P0, "Grizzly Bears");
    add_mana(&mut t, P0, "CC");
    let ability = t.activate(P0, jhoira, 0, &[]).unwrap().unwrap();
    add_mana(&mut t, P0, "CC");
    t.activate(P0, engine, 0, &[obj(ability)]).unwrap();
    t.resolve_all();
    let card = t.g.current(bears);
    assert_eq!(t.zone(card), Zone::Exile);
    assert_eq!(t.counters(card, "time"), 8);
    t.g.recompute();
    let suspends = t.obj_now(card).chars.abilities.iter();
    let n = suspends
        .filter(|a| {
            matches!(&a.kind, mtg_engine::ability::AbilityKind::Keyword(k)
                if k.kind == KeywordKind::Suspend)
        })
        .count();
    assert_eq!(n, 1);
}

#[test]
fn harmonic_prodigy_doesnt_double_transluminants_delayed_trigger() {
    cr!("603.2d", "603.7e");
    rulesguru!(3538);
    let mut t = game(&["Harmonic Prodigy", "Transluminant"]);
    t.battlefield(P0, "Harmonic Prodigy");
    let trans = t.battlefield(P0, "Transluminant");
    add_mana(&mut t, P0, "W");
    t.activate(P0, trans, 0, &[]).unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Spirit Token"]);
}

#[test]
fn plumb_the_forbidden_is_copied_though_its_been_countered() {
    cr!("603.7g", "113.7a", "608.2h", "707.10");
    rulesguru!(3677);
    let mut t = game(&["Plumb the Forbidden", "Dismiss"]);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let plumb = t.hand(P0, "Plumb the Forbidden");
    add_mana(&mut t, P0, "BC");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_choose(P0, &[obj(bears)]);
    t.g.turn.priority = Some(P0);
    let spell = t.cast(P0, plumb).go();
    t.settle();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 2);
    respond(&mut t, P1, "Dismiss", "UUCC", &[obj(spell)]);
    assert!(t.in_graveyard(P0, "Plumb the Forbidden"));
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (hand + 1, 19));
}

#[test]
fn mindcrank_mills_the_card_vampiric_tutor_found() {
    cr!("608.2c", "603.3");
    rulesguru!(3910);
    let mut t = game(&["Mindcrank", "Vampiric Tutor"]);
    t.battlefield(P1, "Mindcrank");
    let wurm = t.library_top(P0, "Craw Wurm");
    t.library_top(P0, "Forest");
    t.answer_choose(P0, &[obj(wurm)]);
    cast_out(&mut t, P0, "Vampiric Tutor", "B", &[]);
    assert_eq!(t.life(P0), 18);
    assert!(t.in_graveyard(P0, "Craw Wurm"));
    assert_eq!(t.graveyard_size(P0), 3);
}

#[test]
fn breathless_knight_sees_itself_and_what_enters_with_it() {
    cr!("603.6a", "603.4");
    rulesguru!(4119);
    let mut t = game(&["Breathless Knight", "Rise of the Dark Realms"]);
    let knight = t.graveyard(P0, "Breathless Knight");
    t.graveyard(P1, "Hill Giant");
    cast_out(&mut t, P0, "Rise of the Dark Realms", "BBCCCCCCC", &[]);
    assert_eq!(t.counters(knight, "+1/+1"), 2);
}

#[test]
fn relic_vial_sacrificing_the_last_cleric() {
    cr!("603.10a", "602.2b", "601.2h");
    rulesguru!(4179);
    let mut t = game(&["Relic Vial", "Starlight Invoker"]);
    let vial = t.battlefield(P0, "Relic Vial");
    let invoker = t.battlefield(P0, "Starlight Invoker");
    add_mana(&mut t, P0, "CC");
    t.answer_choose(P0, &[obj(invoker)]);
    t.activate(P0, vial, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Starlight Invoker"));
    assert_eq!((t.life(P0), t.life(P1)), (21, 19));
}

#[test]
fn astral_slide_exiles_leonin_arbiter_before_the_landcycling_search() {
    cr!("702.29c", "603.3", "405.5", "611.3a");
    rulesguru!(4342);
    let mut t = game(&[
        "Astral Slide",
        "Leonin Arbiter",
        "Jennika, Bad Apple Big Sister",
    ]);
    t.battlefield(P0, "Astral Slide");
    let arbiter = t.battlefield(P1, "Leonin Arbiter");
    let plains = t.library_top(P0, "Plains");
    t.library_top(P0, "Forest");
    let jennika = t.hand(P0, "Jennika, Bad Apple Big Sister");
    add_mana(&mut t, P0, "CC");
    t.activate(P0, jennika, 0, &[]).unwrap();
    t.answer_targets(P0, &[obj(arbiter)]);
    t.answer_yes(P0, true);
    t.settle();
    t.resolve();
    assert_eq!(t.zone(arbiter), Zone::Exile);
    t.answer_choose(P0, &[obj(plains)]);
    t.resolve_all();
    assert_eq!(t.zone(plains), Zone::Hand(P0));
}

#[test]
fn thing_in_the_ice_transforms_before_summary_dismissal_resolves() {
    cr!("603.3", "405.5", "701.27a", "603.2");
    rulesguru!(4476);
    supported("Thing in the Ice // Awoken Horror");
    let mut t = game(&["Summary Dismissal"]);
    let thing = t.battlefield(P0, "Thing in the Ice // Awoken Horror");
    t.g.objects[thing.0 as usize]
        .counters
        .insert("ice".into(), 1);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let dismissal = t.hand(P0, "Summary Dismissal");
    cast_for(&mut t, P0, dismissal, "UUCC", &[]);
    t.resolve();
    assert_eq!(t.obj_now(thing).chars.name.as_str(), "Awoken Horror");
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!(t.zone(bears), Zone::Hand(P1));
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Summary Dismissal"));
    assert!(t.on_battlefield(thing));
}
