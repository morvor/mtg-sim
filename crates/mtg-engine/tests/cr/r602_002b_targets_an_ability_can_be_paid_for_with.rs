//! CR 601.2c, 601.2f, 601.2h, 602.2b: an activated ability's targets are chosen before its total
//! cost is determined, and may change it. Those that leave a cost its controller can't pay
//! aren't offered, and answering one is an illegal activation that's reversed (734.1). So with
//! the evidence Urgent Necropsy's targets ask for (701.59a).

use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;

fn board(mine: &[&str], theirs: &[&str], lands: (&str, usize)) -> TestGame {
    let mut t = TestGame::new(2);
    for (p, names) in [(P0, mine), (P1, theirs)] {
        for n in names {
            let c = card(n);
            assert!(c.is_fully_supported(), "{n}: {:?}", c.unsupported_text());
            t.battlefield(p, n);
        }
    }
    t.lands(P0, lands.0, lands.1);
    t
}

fn named(t: &TestGame, name: &str) -> Entity {
    Entity::Object(t.named_on_battlefield(name)[0])
}

/// The names of the candidates of each choice of targets P0 was asked for, sorted.
fn offered(t: &TestGame) -> Vec<Vec<String>> {
    let names = |v: Vec<Entity>| {
        let name = |e: &Entity| t.obj(e.object().unwrap()).chars.name.to_string();
        let mut v: Vec<String> = v.iter().map(name).collect();
        v.sort();
        v
    };
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets { candidates, .. } if p == P0 => Some(names(candidates)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_target_that_makes_an_ability_cost_too_much_isnt_offered() {
    // Royal Assassin: "{T}: Destroy target tapped creature." Kopala: "Abilities your opponents
    // activate that target a Merfolk you control cost {2} more to activate."
    cr!("601.2c", "601.2f", "601.2h", "602.2b", "118.3", "734.1");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Kopala, Warden of Waves",
        "start with the mana cost or alternative cost that player is paying"
    );
    const KOPALA: &str = "Kopala, Warden of Waves";
    let theirs = [KOPALA, "Grizzly Bears", "Hill Giant"];
    for (swamps, all) in [(0, false), (1, false), (2, true)] {
        let mut t = board(&["Royal Assassin"], &theirs, ("Swamp", swamps));
        let assassin = t.named_on_battlefield("Royal Assassin")[0];
        for n in theirs {
            let c = t.named_on_battlefield(n)[0];
            t.g.tap(c);
        }
        // Chosen all the same, the ability is reversed if it can't be paid for.
        let kopala = named(&t, KOPALA);
        let ok = t.activate(P0, assassin, 0, &[kopala]).is_ok();
        assert_eq!(ok, all, "{swamps}");
        assert_eq!(t.obj(assassin).tapped, all);
        let mut wanted = vec!["Grizzly Bears", "Hill Giant"];
        if all {
            wanted.push(KOPALA);
        }
        assert_eq!(offered(&t), [wanted], "{swamps}");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(KOPALA).is_empty(), all);
    }
}

#[test]
fn a_target_without_the_reduction_an_ability_needs_isnt_offered() {
    // Raft Security Officer: "{2}, {T}: Tap target creature. This ability costs {1} less to
    // activate if it targets a creature with power 3 or less."
    cr!("601.2c", "601.2f", "601.2h", "602.2b", "118.3");
    interp!("unaffordable-choices-arent-offered");
    const OFFICER: &str = "Raft Security Officer";
    for (plains, all) in [(1, false), (2, true)] {
        let theirs = ["Craw Wurm", "Grizzly Bears"];
        let mut t = board(&[OFFICER], &theirs, ("Plains", plains));
        let officer = t.named_on_battlefield(OFFICER)[0];
        let bears = named(&t, "Grizzly Bears");
        t.activate(P0, officer, 0, &[bears]).unwrap();
        let mut wanted = vec!["Grizzly Bears", OFFICER];
        if all {
            wanted.insert(0, "Craw Wurm");
        }
        assert_eq!(offered(&t), [wanted], "{plains}");
    }
    // Belt of Giant Strength: "Equip {10}. This ability costs {X} less to activate, where X is
    // the power of the creature it targets."
    for (forests, wanted) in [
        (4, vec!["Craw Wurm"]),
        (7, vec!["Craw Wurm", "Hill Giant"]),
        (8, vec!["Craw Wurm", "Grizzly Bears", "Hill Giant"]),
    ] {
        let mine = [
            "Belt of Giant Strength",
            "Grizzly Bears",
            "Hill Giant",
            "Craw Wurm",
        ];
        let mut t = board(&mine, &[], ("Forest", forests));
        let belt = t.named_on_battlefield("Belt of Giant Strength")[0];
        let wurm = named(&t, "Craw Wurm");
        t.activate(P0, belt, 0, &[wurm]).unwrap();
        // (One candidate may be taken without a question.)
        let offered = offered(&t);
        assert!(offered == [wanted.clone()] || wanted.len() == 1 && offered.is_empty());
        t.resolve_all();
        assert_eq!(t.obj(belt).attached_to, Some(wurm));
    }
}

#[test]
fn a_reduction_that_takes_two_targets() {
    // Wayta: "{2}{G}, {T}: Target creature you control fights another target creature. This
    // ability costs {2} less to activate if it targets two creatures you control."
    cr!("601.2c", "601.2f", "601.2h", "602.2b", "118.3");
    interp!("unaffordable-choices-arent-offered");
    const WAYTA: &str = "Wayta, Trainer Prodigy";
    for (forests, all) in [(1, false), (3, true)] {
        let mine = [WAYTA, "Grizzly Bears", "Craw Wurm"];
        let mut t = board(&mine, &["Hill Giant"], ("Forest", forests));
        let wayta = t.named_on_battlefield(WAYTA)[0];
        let (bears, wurm) = (named(&t, "Grizzly Bears"), named(&t, "Craw Wurm"));
        t.activate(P0, wayta, 0, &[bears, wurm]).unwrap();
        let mut second = vec!["Craw Wurm", WAYTA];
        if all {
            second.insert(1, "Hill Giant");
        }
        let first = vec!["Craw Wurm", "Grizzly Bears", WAYTA];
        assert_eq!(offered(&t), [first, second], "{forests}");
    }
}

#[test]
fn a_mode_whose_only_target_makes_the_ability_cost_too_much_isnt_offered() {
    // Umezawa's Jitte: "Remove a charge counter from Umezawa's Jitte: Choose one — ... Target
    // creature gets -1/-1 until end of turn. ..."
    cr!("601.2b", "601.2c", "601.2h", "602.2b", "700.2a", "118.3");
    interp!("unaffordable-choices-arent-offered");
    for (swamps, modes) in [(1, vec![0, 2]), (2, vec![0, 1, 2])] {
        let theirs = ["Kopala, Warden of Waves"];
        let mut t = board(&["Umezawa's Jitte"], &theirs, ("Swamp", swamps));
        let jitte = t.named_on_battlefield("Umezawa's Jitte")[0];
        t.g.add_counters(Entity::Object(jitte), "charge", 1, None);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
        t.activate(P0, jitte, 0, &[]).unwrap();
        let offered = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseModes { available, .. } => Some(available),
            _ => None,
        });
        assert_eq!(offered, Some(modes), "{swamps}");
    }
}

#[test]
fn targets_that_ask_for_more_evidence_than_there_is_arent_offered() {
    // Urgent Necropsy: "As an additional cost to cast this spell, collect evidence X, where X is
    // the total mana value of the permanents this spell targets. Destroy up to one target
    // artifact, up to one target creature, ..."
    cr!("601.2c", "601.2f", "601.2h", "701.59a", "118.3");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Urgent Necropsy",
        "If you can't exile enough cards to meet or exceed the required mana value"
    );
    ruling!(
        "Urgent Necropsy",
        "The value of X is locked in after you choose targets but before you pay costs"
    );
    const STONE: &str = "Mind Stone";
    const BEARS: &str = "Grizzly Bears";
    const GIANT: &str = "Hill Giant";
    // The cards in the graveyard, whether the artifact is chosen, and the creatures offered.
    let cases: [(&[&str], bool, &[&str]); 5] = [
        (&[BEARS], false, &[BEARS]),
        (&[BEARS], true, &[]),
        (&[BEARS, BEARS], false, &[BEARS, GIANT]),
        (&[BEARS, BEARS], true, &[BEARS]),
        (&[GIANT, BEARS], true, &[BEARS, GIANT]),
    ];
    for (graveyard, artifact, creatures) in cases {
        let case = format!("{graveyard:?}, {artifact}");
        let mut t = board(&[], &[STONE, BEARS, GIANT], ("Swamp", 3));
        t.lands(P0, "Forest", 1);
        for c in graveyard {
            t.graveyard(P0, c);
        }
        let spell = t.hand(P0, "Urgent Necropsy");
        let stone = if artifact {
            vec![named(&t, STONE)]
        } else {
            vec![]
        };
        t.answer(P0, DecisionKind::Targets, Answer::Entities(stone));
        t.answer(P0, DecisionKind::Targets, Answer::Entities(vec![]));
        t.cast(P0, spell).go();
        let mut wanted = vec![vec![STONE.to_string()]];
        if !creatures.is_empty() {
            wanted.push(creatures.iter().map(|c| c.to_string()).collect());
        }
        assert_eq!(offered(&t), wanted, "{case}");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(STONE).is_empty(), artifact, "{case}");
    }
}

#[test]
fn a_permanent_chosen_for_two_targets_asks_for_its_evidence_once() {
    // Juggernaut {4}, an artifact creature, is chosen as the target artifact and as the target
    // creature: "the total mana value of the permanents this spell targets" is 4, and Hill Giant
    // {3}{R} in the graveyard is evidence enough.
    cr!("115.3", "601.2c", "601.2f", "701.59a");
    const JUGGERNAUT: &str = "Juggernaut";
    let mut t = board(&[], &[JUGGERNAUT], ("Swamp", 3));
    t.lands(P0, "Forest", 1);
    let evidence = t.graveyard(P0, "Hill Giant");
    let spell = t.hand(P0, "Urgent Necropsy");
    let juggernaut = named(&t, JUGGERNAUT);
    for _ in 0..2 {
        t.answer(
            P0,
            DecisionKind::Targets,
            Answer::Entities(vec![juggernaut]),
        );
    }
    t.cast(P0, spell).go();
    assert_eq!(offered(&t), [[JUGGERNAUT], [JUGGERNAUT]]);
    assert_eq!(t.zone(evidence), mtg_engine::object::Zone::Exile);
    let on_stack = t.g.current(spell);
    let chosen = &t.obj(on_stack).stack.as_ref().unwrap().chosen;
    let targets: Vec<Entity> = chosen.iter().flat_map(|m| m.targets.concat()).collect();
    assert_eq!(targets, [juggernaut, juggernaut]);
    t.resolve_all();
    assert!(t.named_on_battlefield(JUGGERNAUT).is_empty());
}
