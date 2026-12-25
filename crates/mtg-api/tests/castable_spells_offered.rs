//! Spells that can be cast only with particular targets, modes, values of X or additional
//! costs are among the priority options an agent gets (CR 117.1a, 601.2b, 601.2c, 601.2h).

use mtg_api::legal::{can_take, priority_options, PriorityOptions};
use mtg_engine::card::card;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_spell_only_some_choices_can_pay_for_is_offered() {
    cr!("601.2b", "601.2c", "601.2h", "118.3");
    interp!("castability-is-optimistic");
    interp!("flagbearer-that-cant-be-paid-for-stops-the-spell");
    let half = CastMethod::Half(1);
    let normal = CastMethod::Normal;
    let memnites = ["Memnite", "Memnite", "Memnite"];
    let hinata = ["Hinata, Dawn-Crowned"];
    type Case<'a> = (
        &'a str,
        &'a CastMethod,
        &'a [&'a str],
        &'a [&'a str],
        &'a str,
    );
    let cases: [(Case, usize, usize); 14] = [
        // "Tap up to two target creatures.", one of which must be the Flagbearer, which costs
        // {1} more to target (register `flagbearer-that-cant-be-paid-for-stops-the-spell`).
        (
            (
                "Frost Breath",
                &normal,
                &["Craw Wurm"],
                &["Coalition Honor Guard", "Callaphe, Beloved of the Sea"],
                "Island",
            ),
            4,
            3,
        ),
        // (Its owner's lands; it's castable with that many, not with fewer.)
        (
            ("Extus, Oriq Overlord", &half, &memnites, &[], "Badlands"),
            2,
            1,
        ),
        (
            (
                "Torgaar, Famine Incarnate",
                &normal,
                &memnites,
                &[],
                "Swamp",
            ),
            2,
            1,
        ),
        (
            ("Hamlet Glutton", &normal, &["Bonesplitter"], &[], "Forest"),
            5,
            4,
        ),
        (
            (
                "Lullmage's Domination",
                &normal,
                &[],
                &["Grizzly Bears", "Craw Wurm"],
                "Island",
            ),
            5,
            4,
        ),
        (
            (
                "Repeal",
                &normal,
                &[],
                &["Spellwild Ouphe", "Air Elemental"],
                "Island",
            ),
            1,
            0,
        ),
        (
            (
                "Collective Defiance",
                &normal,
                &["Elderwood Scion"],
                &["Grizzly Bears"],
                "Mountain",
            ),
            2,
            1,
        ),
        (
            (
                "Magma Opus",
                &normal,
                &hinata,
                &["Grizzly Bears"],
                "Volcanic Island",
            ),
            2,
            1,
        ),
        (
            (
                "Forked Bolt",
                &normal,
                &[],
                &["Terror of the Peaks"],
                "Mountain",
            ),
            1,
            0,
        ),
        // ({3}{R}{W}, {2} less for the two targets of its third mode.)
        (("Lorehold Command", &normal, &hinata, &[], "Plateau"), 3, 2),
        (("Bonecrusher Giant", &half, &hinata, &[], "Mountain"), 1, 0),
        // (Stomp {1}{R}, {1} less for the creature it targets.)
        (
            (
                "Bonecrusher Giant",
                &half,
                &["Battlefield Thaumaturge"],
                &["Grizzly Bears"],
                "Mountain",
            ),
            1,
            0,
        ),
        // (Only kicked, with no creature to target.)
        (("Fight with Fire", &normal, &[], &[], "Mountain"), 9, 8),
        (
            (
                "Incriminate",
                &normal,
                &[],
                &["Icefall Regent", "Hill Giant", "Wind Drake"],
                "Swamp",
            ),
            2,
            1,
        ),
    ];
    for ((spell, method, mine, theirs, land), enough, too_few) in cases {
        for (lands, castable) in [(enough, true), (too_few, false)] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            for (p, names) in [(P0, mine), (P1, theirs)] {
                for n in names {
                    assert!(card(n).is_fully_supported(), "{n}");
                    t.battlefield(p, n);
                }
            }
            t.lands(P0, land, lands);
            let c = t.hand(P0, spell);
            t.g.recompute();
            t.g.turn.priority = Some(P0);
            let cast = Action::Cast {
                card: c,
                method: method.clone(),
            };
            assert_eq!(
                can_take(&t.g, P0, &cast),
                castable,
                "{spell}, {lands} {land}"
            );
            if castable {
                assert!(
                    t.g.legal_actions(P0).contains(&cast),
                    "{spell}, {lands} {land}"
                );
            }
        }
    }
}

#[test]
fn a_spell_that_needs_a_splice_is_offered() {
    // Kodama's Reach {2}{G}, with Kodama's Might ("Splice onto Arcane {G}") a spell that targets
    // a creature: Killian, Ink Duelist's "Spells you cast that target a creature cost {2} less
    // to cast."
    cr!("601.2b", "601.2f", "702.47a", "118.3");
    for (killian, hand, castable) in [
        (true, true, true),
        (false, true, false),
        (true, false, false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if killian {
            t.battlefield(P0, "Killian, Ink Duelist");
        }
        t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Forest", 2);
        let c = t.hand(P0, "Kodama's Reach");
        if hand {
            t.hand(P0, "Kodama's Might");
        }
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        let cast = Action::Cast {
            card: c,
            method: CastMethod::Normal,
        };
        let case = format!("Killian {killian}, Kodama's Might {hand}");
        assert_eq!(can_take(&t.g, P0, &cast), castable, "{case}");
    }
}

#[test]
fn a_permanent_is_exerted_for_mana_as_an_action_of_its_own() {
    // Oasis Ritualist: "{T}: Add one mana of any color. / {T}, Exert this creature: Add two
    // mana of any one color." The payment never exerts it, so an agent activates it first.
    cr!("605.3a", "601.2g", "701.43a");
    interp!("never-exerted-for-mana-automatically");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let druid = t.battlefield(P0, "Oasis Ritualist");
    let bears = t.hand(P0, "Grizzly Bears");
    let uids: Vec<u64> = t
        .obj_now(druid)
        .chars
        .abilities
        .iter()
        .map(|a| a.uid)
        .collect();
    let options = |t: &mut TestGame| {
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        let listed = t.g.legal_actions(P0);
        priority_options(&t.g, P0, &listed, &PriorityOptions::default())
    };
    let exert = Action::Activate {
        source: druid,
        ability: uids[1],
    };
    let cast = Action::Cast {
        card: bears,
        method: CastMethod::Normal,
    };
    let before = options(&mut t);
    assert!(before.contains(&exert) && !before.contains(&cast));
    t.answer(P0, DecisionKind::Option, Answer::Index(4));
    t.activate(P0, druid, 1, &[]).unwrap();
    let after = options(&mut t);
    assert!(after.contains(&cast) && !after.contains(&exert));
}

/// Dwarven Mauler: "Equip abilities you activate that target this creature cost {2} less to
/// activate." An equip ability the player can pay for only with it as the target (601.2c, 602.2b:
/// chosen before the total cost is determined, 601.2f) is among the options with any number of
/// other creatures there; Neurok Stealthsuit's equip was dropped when the few choices tried all
/// took another target.
#[test]
fn an_ability_only_one_target_makes_payable_is_offered() {
    cr!("601.2c", "601.2f", "602.2b", "117.1b");
    interp!("castability-is-optimistic");
    for (creatures, mauler, ok) in [(30, true, true), (30, false, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        // "Equip {1}"
        let axe = t.battlefield(P0, "Bonesplitter");
        let equips = |t: &TestGame| {
            let abilities = &t.g.obj(axe).chars.abilities;
            abilities.iter().map(|a| a.uid).collect::<Vec<u64>>()
        };
        for i in 0..creatures {
            t.battlefield(P0, "Grizzly Bears");
            if mauler && i == creatures / 2 {
                t.battlefield(P0, "Dwarven Mauler");
            }
        }
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        let uids = equips(&t);
        let listed = t.g.legal_actions(P0);
        let offered = priority_options(&t.g, P0, &listed, &PriorityOptions::default());
        let equip = |a: &&Action| {
            matches!(a, Action::Activate { source, ability }
                if *source == axe && uids.contains(ability))
        };
        assert_eq!(offered.iter().find(equip).is_some(), ok, "Mauler: {mauler}");
    }
}

/// "you may choose another player. ... the player you chose may pay for any amount of the
/// generic mana in the spell's total cost.": the spell is offered if that could do.
#[test]
fn a_spell_an_opponents_mana_could_help_pay_for_is_offered() {
    cr!("702.132a", "601.2h");
    interp!("castability-is-optimistic");
    for (theirs, offered) in [(2, true), (1, false)] {
        let mut t = TestGame::new(2);
        // {7}{G}
        let binox = t.hand(P0, "Charging Binox");
        t.lands(P0, "Forest", 6);
        t.lands(P1, "Mountain", theirs);
        t.set_step(P0, Step::PrecombatMain);
        t.g.recompute();
        let cast = Action::Cast {
            card: binox,
            method: CastMethod::Normal,
        };
        assert_eq!(can_take(&t.g, P0, &cast), offered, "{theirs}");
        let listed = t.g.legal_actions(P0);
        let options = priority_options(&t.g, P0, &listed, &PriorityOptions::default());
        assert_eq!(options.contains(&cast), offered, "{theirs}");
    }
}
