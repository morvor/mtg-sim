//! Situations of the "Name the Rule" quiz on Secrets of Strixhaven (docs/question-sets/README.md)
//! in our own words: triggered abilities, counters, tokens, and choices.

use crate::ntr_common::*;
use crate::r_s01_common::{tokens, triggers_on_stack, with_subtype};
use crate::r_s02_common::create_token;
use crate::r_s06_common::activate_containing;
use crate::r_s11_common::spells_copied;
use crate::r_s17_common::{name_of, transform};
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn an_infusion_ability_whose_life_was_gained_after_it_triggered() {
    cr!("608.2c", "608.2h", "603.4", "207.2c");
    question!("name-the-rule", "sos-1");
    // P1 responds with Hazel's Nocturne, which makes P0 lose 2 life, before or after P0 gains 1.
    for before_emissary in [true, false] {
        let mut t = game(&[
            "Virulent Emissary",
            "Poisoner's Apprentice",
            "Hazel's Nocturne",
        ]);
        t.battlefield(P0, "Virulent Emissary");
        let giant = t.battlefield(P1, "Colossal Dreadmaw");
        resolves_first(&mut t, P0, &["you gain 1 life"]);
        t.enter(P0, "Poisoner's Apprentice");
        t.answer_targets(P0, &[o(giant)]);
        t.settle();
        assert_eq!((waiting(&t), t.life(P0)), (2, 20));
        if before_emissary {
            respond(&mut t, P1, "Hazel's Nocturne", "BCCC", &[]);
        }
        t.resolve();
        assert_eq!((waiting(&t), t.life(P0) > 18), (1, true));
        if !before_emissary {
            respond(&mut t, P1, "Hazel's Nocturne", "BCCC", &[]);
        }
        // Life lost doesn't undo life gained.
        assert_eq!(t.life(P0), 19);
        t.resolve();
        assert_eq!(t.pt(giant), (2, 2));
    }
}

#[test]
fn mana_paid_for_ward_isnt_spent_on_the_spell() {
    cr!("702.21a", "601.2h", "608.2c", "603.4");
    question!("name-the-rule", "sos-5");
    let mut t = game(&[
        "Hungry Graffalon",
        "Deluge Virtuoso",
        "Inkshape Demonstrator",
        "Chelonian Tackle",
    ]);
    let graffalon = t.battlefield(P0, "Hungry Graffalon");
    let virtuoso = t.battlefield(P0, "Deluge Virtuoso");
    let elephant = t.battlefield(P1, "Inkshape Demonstrator");
    let tackle = t.hand(P0, "Chelonian Tackle");
    cast_for(&mut t, P0, tackle, "GCC", &[o(virtuoso), o(elephant)]);
    t.settle();
    // Ward and opus; increment doesn't trigger, since 3 isn't more than 3.
    add_mana(&mut t, P0, "CC");
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.g.players[0].mana_pool.is_empty());
    assert_eq!(t.counters(graffalon, "+1/+1"), 0);
    // The Virtuoso got +1/+1 and +0/+10, and fought.
    assert_eq!(t.pt(virtuoso), (3, 13));
    assert_eq!(crate::r_s07_common::damage_on(&t, elephant), 3);
}

#[test]
fn a_player_loses_life_once_or_twice_depending_on_the_response() {
    cr!("603.2", "603.3b", "608.2b", "608.2c", "701.6a");
    question!("name-the-rule", "sos-7");
    for (response, mana, lost) in [("Brush Off", "UC", 1), ("Banishing Betrayal", "UC", 2)] {
        let mut t = game(&["Melancholic Poet", "Dissection Practice", response]);
        let poet = t.battlefield(P0, "Melancholic Poet");
        let pest = creature_token(&mut t, P1, "Pest", "BG", (1, 1));
        let practice = t.hand(P0, "Dissection Practice");
        let targets = [P1.into(), o(poet), o(pest)];
        let spell = cast_for(&mut t, P0, practice, "B", &targets);
        t.settle();
        assert_eq!(waiting(&t), 1);
        let target = if lost == 1 { spell } else { poet };
        respond(&mut t, P1, response, mana, &[o(target)]);
        assert_eq!(t.on_battlefield(poet), lost == 1);
        t.resolve_all();
        assert_eq!(
            (t.life(P0), t.life(P1)),
            (20 + lost, 20 - lost),
            "{response}"
        );
        assert_eq!(t.on_battlefield(pest), lost == 1);
    }
}

#[test]
fn a_sacrifice_spell_and_its_copy_with_a_creature_dying_between_them() {
    cr!("101.4", "707.10", "603.3b", "608.2d", "117.5", "701.21a");
    ruling!(
        "Social Snub",
        "First the player whose turn it is chooses which creature they're going to sacrifice, then each other player in turn order does the same."
    );
    question!("name-the-rule", "sos-11");
    let choose = |d: &Decision| matches!(d, Decision::ChooseEntities { .. });
    // On P1's own turn, and on P0's (High Fae Trickster lets P1 cast it).
    for active in [P1, P0] {
        let mut t = game(&["Pestbrood Sloth", "High Fae Trickster", "Social Snub"]);
        t.set_step(active, Step::PrecombatMain);
        let emeritus = t.battlefield(P0, "Emeritus of Ideation // Ancestral Recall");
        let sloth = t.battlefield(P0, "Pestbrood Sloth");
        t.battlefield(P1, "High Fae Trickster");
        let inklings = [0, 1].map(|_| creature_token(&mut t, P1, "Inkling", "WB", (2, 1)));
        let snub = t.hand(P1, "Social Snub");
        cast_for(&mut t, P1, snub, "WBC", &[]);
        t.settle();
        assert_eq!(waiting(&t), 1);
        t.answer_yes(P1, true);
        t.resolve();
        assert_eq!((spells_copied(&t), t.stack_len()), (1, 2));
        let order = |t: &TestGame, from: usize| -> Vec<PlayerId> {
            let asked = t.asked()[from..].to_vec();
            asked
                .iter()
                .filter(|(_, d)| choose(d))
                .map(|(p, _)| *p)
                .collect()
        };
        let inactive = if active == P0 { P1 } else { P0 };
        // The copy.
        t.answer_choose(P0, &[o(sloth)]);
        t.answer_choose(P1, &[o(inklings[0])]);
        let from = t.asked().len();
        t.resolve();
        t.settle();
        assert_eq!(order(&t, from), [active, inactive]);
        assert!(!t.on_battlefield(sloth) && !t.on_battlefield(inklings[0]));
        assert!(t.on_battlefield(emeritus) && t.on_battlefield(inklings[1]));
        // The Sloth's ability is above the original spell.
        assert_eq!((waiting(&t), t.stack_len()), (1, 2));
        t.resolve();
        let pests = tokens(&t, P0);
        assert_eq!(pests.len(), 2);
        t.answer_choose(P0, &[o(pests[0])]);
        t.answer_choose(P1, &[o(inklings[1])]);
        let from = t.asked().len();
        t.resolve();
        assert_eq!(order(&t, from), [active, inactive]);
        let mut offered = choices_offered(&t, P0, from).concat();
        offered.sort();
        let mut expected = vec![o(emeritus), o(pests[0]), o(pests[1])];
        expected.sort();
        assert_eq!(offered, expected);
        assert!(t.on_battlefield(emeritus) && !t.on_battlefield(pests[0]));
    }
}

#[test]
fn half_a_stun_counter_is_none_and_entering_tapped_isnt_becoming_tapped() {
    cr!("614.1c", "614.12", "616.1", "107.1a", "603.2e", "107.3m");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "the effect causing the permanent to be given counters may specify which player puts those counters on it"
    );
    question!("name-the-rule", "sos-16");
    let mut t = game(&[
        "Quest for Renewal",
        "Vorinclex, Monstrous Raider",
        "Slumbering Trudge",
    ]);
    let quest = t.battlefield(P0, "Quest for Renewal");
    t.battlefield(P1, "Vorinclex, Monstrous Raider");
    let trudge = t.hand(P0, "Slumbering Trudge");
    add_mana(&mut t, P0, "GCC");
    t.cast(P0, trudge).x(2).go();
    t.answer_yes(P0, true);
    t.resolve();
    t.settle();
    assert!(t.on_battlefield(trudge) && tapped(&t, trudge));
    assert_eq!(t.counters(trudge, "stun"), 0);
    assert_eq!((waiting(&t), t.counters(quest, "quest")), (0, 0));
    // It does trigger for a creature that becomes tapped.
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.tap(bears);
    t.g.flush_events();
    t.settle();
    assert_eq!(waiting(&t), 1);
}

#[test]
fn counters_put_on_creatures_during_a_main_phase() {
    cr!("122.6", "122.8", "603.4", "603.10a", "601.2h", "704.5f");
    question!("name-the-rule", "sos-17");
    let mut t = game(&[
        "Ambitious Augmenter",
        "Mage Tower Referee",
        "Locust Spray",
        "Duty Beyond Death",
    ]);
    t.set_step(P0, Step::PostcombatMain);
    let plain = t.battlefield(P0, "Ambitious Augmenter");
    let stunned = t.battlefield(P0, "Ambitious Augmenter");
    counters(&mut t, stunned, "stun", 2);
    let from = t.g.turn_events.len();
    let referee = t.hand(P0, "Mage Tower Referee");
    cast_for(&mut t, P0, referee, "CC", &[]);
    t.settle();
    // Both Augmenters: two mana is more than 1.
    assert_eq!(waiting(&t), 2);
    let spray = t.hand(P1, "Locust Spray");
    cast_for(&mut t, P1, spray, "B", &[o(plain)]);
    let duty = t.hand(P0, "Duty Beyond Death");
    t.answer_choose(P0, &[o(stunned)]);
    cast_for(&mut t, P0, duty, "WC", &[]);
    t.settle();
    assert!(!t.on_battlefield(stunned));
    t.resolve_all();
    let put: u32 = (t.g.turn_events[from..].iter())
        .filter_map(|e| match e {
            Event::CountersAdded { n, .. } => Some(*n),
            _ => None,
        })
        .sum();
    assert_eq!(put, 4);
    // The Fractal was a 0/0 with stun counters.
    assert!(tokens(&t, P0).is_empty());
    assert_eq!(t.counters(plain, "+1/+1"), 2);
    assert_eq!(t.pt(plain), (2, 2));
    assert_eq!(t.counters(referee, "+1/+1"), 0);
}

#[test]
fn a_doubled_token_that_is_a_copy_gets_its_counters_on_each() {
    cr!("614.1a", "614.12", "608.2c", "111.2", "707.9b", "704.5j");
    question!("name-the-rule", "sos-18");
    const ADRIX: &str = "Adrix and Nev, Twincasters";
    let mut t = game(&["Applied Geometry", ADRIX]);
    let adrix = t.battlefield(P0, ADRIX);
    // (The legend rule leaves one of the three: seen before state-based actions.)
    let geometry = t.hand(P0, "Applied Geometry");
    cast_for(&mut t, P0, geometry, "GUCC", &[o(adrix)]);
    t.g.resolve_top();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 2);
    for token in &made {
        assert_eq!(name_of(&t, *token), ADRIX);
        assert_eq!(t.counters(*token, "+1/+1"), 6);
        assert_eq!(t.pt(*token), (6, 6));
    }
    assert_eq!(with_subtype(&t, P0, "Fractal").len(), 2);
    t.settle();
    assert_eq!(t.named_on_battlefield(ADRIX).len(), 1);
}

#[test]
fn a_copied_ability_whose_controller_has_gained_no_life() {
    cr!("603.4", "707.10", "115.7a", "608.2b", "608.2h", "113.8");
    question!("name-the-rule", "sos-19");
    // What P1 asks the copy, and the ability itself, to target instead.
    for (new, other) in [
        ("Ornithopter", false),
        ("Swab Goblin", false),
        ("Bear Cub", true),
    ] {
        let mut t = game(&[
            "Moseo, Vein's New Dean",
            "Return the Favor",
            "Quakestrider Ceratops",
        ]);
        t.battlefield(P0, "Moseo, Vein's New Dean");
        let cub = t.graveyard(P0, "Bear Cub");
        let ceratops = t.graveyard(P0, "Quakestrider Ceratops");
        let theirs = ["Ornithopter", "Swab Goblin"].map(|n| t.graveyard(P1, n));
        t.g.gain_life(P0, 2);
        t.answer_targets(P0, &[o(cub)]);
        t.advance_to(P0, Step::End);
        t.settle();
        let ability = *t.g.stack.last().expect("the ability");
        let favor = t.hand(P1, "Return the Favor");
        add_mana(&mut t, P1, "RRCC");
        t.g.turn.priority = Some(P1);
        t.cast(P1, favor)
            .modes(&[0, 1])
            .target(ability)
            .target(ability)
            .go();
        let wanted = match new {
            "Ornithopter" => theirs[0],
            "Swab Goblin" => theirs[1],
            _ => cub,
        };
        t.answer_yes(P1, true);
        t.answer_targets(P1, &[o(wanted)]);
        t.answer_targets(P1, &[o(if other { ceratops } else { wanted })]);
        t.resolve();
        assert_eq!(waiting(&t), 2);
        // P1 has gained no life: the copy does nothing.
        t.resolve();
        assert_eq!(waiting(&t), 1);
        assert!(t.in_graveyard(P0, "Bear Cub"));
        assert!(theirs.iter().all(|c| t.zone(*c) == Zone::Graveyard(P1)));
        // The Ceratops has too great a mana value, and P1's cards aren't in P0's graveyard.
        t.resolve();
        assert_eq!(t.named_on_battlefield("Bear Cub").len(), 1);
        assert_eq!(t.obj_now(cub).controller, P0);
        assert_eq!(t.zone(ceratops), Zone::Graveyard(P0));
    }
}

#[test]
fn a_back_faces_name_and_another_chosen_by_one_petrified_hamlet() {
    cr!("201.4", "201.4d", "607.2d", "603.2d", "605.1a");
    interp!("the-chosen-name-is-any-name-chosen");
    question!("name-the-rule", "sos-20");
    const MAP: &str = "Treasure Map // Treasure Cove";
    let mut t = game(&[
        "Starfield Vocalist",
        "Secret Tunnel",
        MAP,
        "Petrified Hamlet",
    ]);
    t.battlefield(P0, "Starfield Vocalist");
    let tunnel = t.battlefield(P1, "Secret Tunnel");
    let map = t.battlefield(P1, MAP);
    for _ in 0..2 {
        t.battlefield(P1, "Grizzly Bears");
    }
    create_token(&mut t, P1, "Treasure");
    for name in ["Treasure Cove", "Secret Tunnel"] {
        t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    }
    t.enter(P0, "Petrified Hamlet");
    t.settle();
    assert_eq!(triggers_on_stack(&t, "land card name"), 2);
    t.resolve_all();
    let mut can = |t: &mut TestGame, source: ObjectId, text: &str| {
        fresh(t);
        add_mana(t, P1, "CCCC");
        t.g.turn.priority = Some(P1);
        let ok = activate_containing(t, P1, source, text).is_ok();
        t.g.players[1].mana_pool = Default::default();
        t.resolve_all();
        ok
    };
    assert!(!can(&mut t, tunnel, "can't be blocked this turn"));
    assert!(can(&mut t, map, "Scry 1"));
    transform(&mut t, map);
    assert_eq!(name_of(&t, map), "Treasure Cove");
    assert!(!can(&mut t, map, "Draw a card"));
    // Mana abilities can be activated.
    assert!(can(&mut t, map, "Add {C}"));
}
