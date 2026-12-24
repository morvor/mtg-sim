//! Item `research-settled-1`, point 2: a permanent whose own effect replaces its entering
//! ("If this artifact would enter, you may discard a land card instead. If you do, put this
//! artifact onto the battlefield.", Mox Diamond) still enters as what was settled before
//! that effect was applied had it enter: tapped, as a copy, with counters, under another
//! player's control (interpretation `settled-entry-survives-its-own-instead`).

use crate::r105_util::card_from_text;
use crate::r614_audit_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The options of each choice among replacement effects asked, in order.
fn orders(t: &TestGame) -> Vec<Vec<String>> {
    replacement_choices(t).into_iter().map(|(_, o)| o).collect()
}

/// P0 casts Mox Diamond with a Forest in hand, which P0 discards for it or not
/// (`discards`), and `others` on the battlefield; P0 answers the choices among replacement
/// effects with `picks`.
fn cast_mox(others: &[(PlayerId, &str)], picks: &[usize], discards: bool) -> (TestGame, ObjectId) {
    supported("Mox Diamond");
    let mut t = TestGame::new(2);
    for (p, c) in others {
        supported(c);
        t.battlefield(*p, c);
    }
    let land = t.hand(P0, "Forest");
    let mox = t.hand(P0, "Mox Diamond");
    for i in picks {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    t.answer_yes(P0, discards);
    if discards {
        t.answer_choose(P0, &[obj(land)]);
    }
    t.cast(P0, mox).go();
    t.resolve_all();
    (t, mox)
}

/// [`cast_mox`], discarding the Forest.
fn mox(others: &[(PlayerId, &str)], picks: &[usize]) -> (TestGame, ObjectId) {
    let (t, mox) = cast_mox(others, picks, true);
    assert!(t.in_graveyard(P0, "Forest"));
    (t, mox)
}

#[test]
fn mox_diamond_enters_tapped_under_an_opponents_manglehorn_in_either_order() {
    cr!("614.6", "614.12", "616.1", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Mox Diamond",
        "If you don't discard a land card, Mox Diamond never enters."
    );
    // Manglehorn: "Artifacts your opponents control enter tapped."
    for first in [0, 1] {
        let (t, mox) = mox(&[(P1, "Manglehorn")], &[first]);
        let asked = orders(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0].len(), 2, "{asked:?}");
        assert!(t.on_battlefield(mox));
        assert!(t.obj_now(mox).tapped, "{} first", asked[0][first]);
        // Without the discard it's put into its owner's graveyard, in either order too.
        let (t, mox) = cast_mox(&[(P1, "Manglehorn")], &[first], false);
        assert_eq!(orders(&t).len(), 1);
        assert_eq!(
            t.zone(mox),
            Zone::Graveyard(P0),
            "{} first",
            asked[0][first]
        );
        assert!(!t.obj_now(mox).tapped);
        assert!(t.in_hand(P0, "Forest"));
    }
}

#[test]
fn a_mox_diamond_not_paid_for_goes_where_its_owners_graveyard_is_replaced_by() {
    cr!("614.6", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    // "If you don't, put it into its owner's graveyard." is an event of its own, which
    // Leyline of the Void replaces ("If a card would be put into an opponent's graveyard
    // from anywhere, exile it instead."), whether Manglehorn's "enter tapped" was applied
    // first or not.
    for first in [0, 1] {
        let others = [(P1, "Manglehorn"), (P1, "Leyline of the Void")];
        let (t, mox) = cast_mox(&others, &[first], false);
        assert_eq!(t.zone(mox), Zone::Exile, "{first}");
        assert!(!t.obj_now(mox).face_down && !t.obj_now(mox).tapped);
        assert!(t.in_hand(P0, "Forest"));
    }
}

#[test]
fn heart_of_yavimaya_enters_tapped_under_root_maze_unless_spelunking_untaps_it_after() {
    cr!("614.6", "614.12", "616.1", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    ruling!(
        "Spelunking",
        "you choose the order in which that ability's effect and Spelunking's effect apply."
    );
    supported("Heart of Yavimaya");
    let play = |others: &[&str], first: &[&str]| -> bool {
        // The options aren't known in advance: each choice's index is found by playing the
        // game up to it.
        let mut picks: Vec<usize> = Vec::new();
        loop {
            let mut t = TestGame::new(2);
            for c in others {
                supported(c);
                t.battlefield(P0, c);
            }
            let forest = t.battlefield(P0, "Forest");
            let heart = t.hand(P0, "Heart of Yavimaya");
            t.set_step(P0, Step::PrecombatMain);
            for i in &picks {
                t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
            }
            t.play_land(P0, heart).expect("played");
            t.settle();
            assert!(!t.g.is_live(forest), "sacrificed");
            assert!(t.on_battlefield(heart));
            let asked = orders(&t);
            match (asked.get(picks.len()), first.get(picks.len())) {
                (Some(options), Some(want)) => picks.push(option_index(options, want)),
                (None, None) => return t.obj_now(heart).tapped,
                (a, b) => panic!("{a:?} but {b:?}"),
            }
        }
    };
    // Root Maze: "Artifacts and lands enter tapped."
    assert!(play(&["Root Maze"], &["Root Maze"]));
    assert!(play(&["Root Maze"], &["Heart of Yavimaya"]));
    // With Spelunking ("Lands you control enter untapped."), the last of the two applied
    // decides, whenever Heart's own effect is applied.
    let both = ["Root Maze", "Spelunking"];
    for (first, tapped) in [
        (["Root Maze", "Heart of Yavimaya"], false),
        (["Root Maze", "Spelunking"], false),
        (["Heart of Yavimaya", "Root Maze"], false),
        (["Heart of Yavimaya", "Spelunking"], true),
        (["Spelunking", "Heart of Yavimaya"], true),
        (["Spelunking", "Root Maze"], true),
    ] {
        assert_eq!(play(&both, &first), tapped, "{first:?}");
    }
}

#[test]
fn vesuva_entering_as_a_copy_of_lotus_vale_enters_as_lotus_vale_or_not_at_all() {
    cr!("614.6", "614.12", "616.1c", "707.5");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Vesuva",
        "Any \"As [this land] enters the battlefield\" or \"[This land] enters the battlefield with\" abilities of the copied land will also work."
    );
    supported("Vesuva");
    // "You may have this land enter tapped as a copy of any land on the battlefield."
    let play = |others: &[&str], lands: usize, picks: &[usize]| {
        let mut t = TestGame::new(2);
        for c in others {
            supported(c);
            t.battlefield(P0, c);
        }
        let vale = t.battlefield(P1, "Lotus Vale");
        t.lands(P0, "Forest", lands);
        let vesuva = t.hand(P0, "Vesuva");
        t.set_step(P0, Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(vale)]);
        pick_replacements(&mut t, P0, picks);
        t.play_land(P0, vesuva).expect("played");
        t.settle();
        assert_eq!(t.named_on_battlefield("Forest").len(), 0);
        (t, vesuva)
    };
    let (t, vesuva) = play(&[], 2, &[]);
    assert!(t.on_battlefield(vesuva));
    assert_eq!(t.obj_now(vesuva).chars.name.as_str(), "Lotus Vale");
    assert!(t.obj_now(vesuva).tapped);
    let (t, _) = play(&[], 0, &[]);
    assert!(t.in_graveyard(P0, "Vesuva"));
    // Spelunking ("Lands you control enter untapped.") untaps it, whether it's applied
    // before Lotus Vale's own effect or after it: the copy, and with it "tapped", came
    // first (CR 616.1c).
    for first in [0, 1] {
        let (t, vesuva) = play(&["Spelunking"], 2, &[first]);
        assert_eq!(orders(&t).len(), 1);
        assert_eq!(t.obj_now(vesuva).chars.name.as_str(), "Lotus Vale");
        assert!(!t.obj_now(vesuva).tapped, "{} first", orders(&t)[0][first]);
    }
}

#[test]
fn vesuva_still_enters_as_the_lotus_vale_sacrificed_for_it() {
    cr!("614.6", "707.2", "707.9");
    interp!("settled-entry-survives-its-own-instead");
    // P0's own Lotus Vale is what Vesuva copies and one of the two lands sacrificed.
    let mut t = TestGame::new(2);
    let vale = t.battlefield(P0, "Lotus Vale");
    let forest = t.battlefield(P0, "Forest");
    let vesuva = t.hand(P0, "Vesuva");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(vale)]);
    t.play_land(P0, vesuva).expect("played");
    t.settle();
    assert!(!t.g.is_live(vale) && !t.g.is_live(forest));
    assert!(t.on_battlefield(vesuva));
    assert_eq!(t.obj_now(vesuva).chars.name.as_str(), "Lotus Vale");
    assert!(t.obj_now(vesuva).tapped);
}

#[test]
fn phyrexian_metamorph_entering_as_a_copy_of_mox_diamond_enters_as_mox_diamond() {
    cr!("614.6", "614.12", "616.1c", "707.9");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Phyrexian Metamorph",
        "Any \"as [this] enters\" or \"[this] enters with\" abilities of the chosen permanent will also work."
    );
    supported("Phyrexian Metamorph");
    let mut t = TestGame::new(2);
    let mox = t.battlefield(P1, "Mox Diamond");
    let land = t.hand(P0, "Forest");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(mox)]);
    t.answer_choose(P0, &[obj(land)]);
    let meta = cast_resolve(&mut t, P0, "Phyrexian Metamorph", &[]);
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(t.on_battlefield(meta));
    assert_eq!(t.obj_now(meta).chars.name.as_str(), "Mox Diamond");
}

#[test]
fn mox_diamond_entering_as_a_creature_keeps_the_counter_grumgully_gave_it() {
    cr!("614.6", "614.12", "616.1", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    // March of the Machines makes Mox Diamond a 0/0 creature; Grumgully, the Generous:
    // "Each other non-Human creature you control enters with an additional +1/+1 counter on
    // it."
    for first in [0, 1] {
        let (t, mox) = mox(
            &[
                (P0, "March of the Machines"),
                (P0, "Grumgully, the Generous"),
            ],
            &[first],
        );
        let asked = orders(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert!(t.on_battlefield(mox), "{} first", asked[0][first]);
        assert_eq!(plus_counters(&t, mox), 1);
        assert_eq!(t.pt(t.g.current(mox)), (1, 1));
    }
}

#[test]
fn mox_diamond_entering_as_a_creature_keeps_what_riot_gave_it() {
    cr!("614.6", "614.12", "614.12a", "702.136a");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Rhythm of the Wild",
        "A noncreature card that happens to be entering the battlefield as a creature will have riot"
    );
    // Rhythm of the Wild: "Nontoken creatures you control have riot. (They enter with your
    // choice of a +1/+1 counter or haste.)" (Glorious Anthem keeps the 0/0 alive.)
    let others = [
        (P0, "March of the Machines"),
        (P0, "Glorious Anthem"),
        (P0, "Rhythm of the Wild"),
    ];
    for first in ["Riot", "discard a land card"] {
        for counter in [true, false] {
            let mut t = TestGame::new(2);
            for (p, c) in others {
                supported(c);
                t.battlefield(p, c);
            }
            let land = t.hand(P0, "Forest");
            let mox = t.hand(P0, "Mox Diamond");
            t.g.recompute();
            // The two questions come in the order the effects are applied.
            let answers = if first == "Riot" {
                [counter, true]
            } else {
                [true, counter]
            };
            for a in answers {
                t.answer_yes(P0, a);
            }
            t.answer_choose(P0, &[obj(land)]);
            let i = usize::from(first == "Riot");
            pick_replacements(&mut t, P0, &[i]);
            t.cast(P0, mox).go();
            t.resolve_all();
            let asked = orders(&t);
            assert_eq!(asked.len(), 1, "{asked:?}");
            assert!(asked[0][i].contains(first), "{asked:?}");
            let riot = |d: &Decision| matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("Riot"));
            assert_eq!(asked_count(&t, P0, riot), 1, "chosen once");
            assert!(t.on_battlefield(mox), "{first} first");
            assert_eq!(plus_counters(&t, mox), u32::from(counter), "{first} first");
            let haste = t.obj_now(mox).chars.has_keyword(KeywordKind::Haste);
            assert_eq!(haste, !counter, "{first} first");
        }
    }
}

#[test]
fn mox_diamond_entering_as_a_creature_keeps_master_biomancers_counters_and_type() {
    cr!("614.6", "614.12", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    // Master Biomancer: "Each other creature you control enters with a number of additional
    // +1/+1 counters on it equal to this creature's power and as a Mutant in addition to
    // its other types."
    for first in [0, 1] {
        let others = [(P0, "March of the Machines"), (P0, "Master Biomancer")];
        let (t, mox) = mox(&others, &[first]);
        let asked = orders(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(plus_counters(&t, mox), 2, "{} first", asked[0][first]);
        assert!(
            t.obj_now(mox).chars.has_subtype("Mutant"),
            "{} first",
            asked[0][first]
        );
    }
}

#[test]
fn a_token_copy_of_mox_diamond_enters_tapped_under_manglehorn_or_not_at_all() {
    cr!("614.6", "614.12", "707.2");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Echo Storm",
        "Any “as [this artifact] enters the battlefield” or “[this artifact] enters the battlefield with” abilities of the chosen artifact will also work."
    );
    supported("Echo Storm");
    for discards in [true, false] {
        for first in [0, 1] {
            let mut t = TestGame::new(2);
            t.battlefield(P1, "Manglehorn");
            let mox = t.battlefield(P1, "Mox Diamond");
            let land = t.hand(P0, "Forest");
            pick_replacements(&mut t, P0, &[first]);
            t.answer_yes(P0, discards);
            t.answer_choose(P0, &[obj(land)]);
            cast_resolve(&mut t, P0, "Echo Storm", &[obj(mox)]);
            assert_eq!(orders(&t).len(), 1);
            let tokens: Vec<ObjectId> = t
                .named_on_battlefield("Mox Diamond")
                .into_iter()
                .filter(|o| *o != mox)
                .collect();
            assert_eq!(tokens.len(), usize::from(discards), "{first}");
            assert!(tokens
                .iter()
                .all(|o| t.obj(*o).is_token() && t.obj(*o).tapped));
            assert_eq!(t.in_hand(P0, "Forest"), !discards);
        }
    }
}

#[test]
fn a_copy_of_mox_diamond_put_onto_the_battlefield_attacking_enters_tapped_and_attacking() {
    cr!("614.6", "508.4", "707.9");
    interp!("settled-entry-survives-its-own-instead");
    interp!("replaced-entry-is-the-entry-as-modified");
    // Ilharg, the Raze-Boar: "Whenever Ilharg attacks, you may put a creature card from your
    // hand onto the battlefield tapped and attacking." The creature card is Phyrexian
    // Metamorph, entering as a copy of Mox Diamond (a creature: March of the Machines).
    for discards in [true, false] {
        let mut t = TestGame::new(2);
        for c in ["March of the Machines", "Glorious Anthem"] {
            t.battlefield(P0, c);
        }
        supported("Ilharg, the Raze-Boar");
        let mox = t.battlefield(P0, "Mox Diamond");
        let boar = t.battlefield(P0, "Ilharg, the Raze-Boar");
        let meta = t.hand(P0, "Phyrexian Metamorph");
        let land = t.hand(P0, "Forest");
        let attack = Answer::Attackers(vec![(boar, Entity::Player(P1))]);
        t.answer(P0, DecisionKind::Attackers, attack);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(meta)]);
        t.answer_choose(P0, &[obj(mox)]);
        t.answer_yes(P0, discards);
        t.answer_choose(P0, &[obj(land)]);
        t.advance_to(P0, Step::DeclareAttackers);
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Forest"), discards);
        if !discards {
            assert!(
                t.in_graveyard(P0, "Phyrexian Metamorph"),
                "{}",
                t.dump_log()
            );
            continue;
        }
        let now = t.g.current(meta);
        assert!(t.on_battlefield(now), "{}", t.dump_log());
        assert_eq!(t.obj(now).chars.name.as_str(), "Mox Diamond");
        assert!(t.obj(now).tapped);
        let combat = t.g.combat.as_ref().expect("combat");
        assert!(combat.attackers.iter().any(|a| a.id == now));
    }
}

#[test]
fn heart_of_yavimaya_keeps_the_counter_of_the_grumgully_it_has_you_sacrifice() {
    cr!("614.6", "614.12", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    interp!("entry-effects-of-a-leaving-source");
    // With Ashaya, Soul of the Wild ("Nontoken creatures you control are Forest lands in
    // addition to their other types.") Grumgully is a Forest, and with Nature's Revolt
    // ("All lands are 2/2 creatures that are still lands.") Heart of Yavimaya enters as a
    // creature. Sacrificing Grumgully for it, before or after its effect is applied, still
    // leaves the counter that effect gives.
    let first = |first: &str, played: bool| {
        let mut t = TestGame::new(2);
        for c in ["Ashaya, Soul of the Wild", "Nature's Revolt"] {
            supported(c);
            t.battlefield(P0, c);
        }
        let grumgully = t.battlefield(P0, "Grumgully, the Generous");
        let heart = t.hand(P0, "Heart of Yavimaya");
        t.set_step(P0, Step::PrecombatMain);
        t.answer_choose(P0, &[obj(grumgully)]);
        let i = usize::from(first != "Grumgully");
        pick_replacements(&mut t, P0, &[i]);
        if played {
            t.play_land(P0, heart).expect("played");
        } else {
            t.g.move_object(heart, Zone::Battlefield, MoveCause::Effect, Some(P0));
        }
        t.settle();
        let asked = orders(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert!(asked[0][i].starts_with(first), "{asked:?}");
        assert!(!t.g.is_live(grumgully), "sacrificed");
        assert!(t.on_battlefield(heart));
        assert_eq!(
            plus_counters(&t, heart),
            1,
            "{first} first, played {played}"
        );
    };
    // (Played, or put onto the battlefield by an effect.)
    for played in [true, false] {
        first("Grumgully", played);
        first("Heart of Yavimaya", played);
    }
}

#[test]
fn what_a_permanents_other_abilities_settled_survives_its_own_instead() {
    cr!("614.6", "614.12a", "616.1f", "122.6a");
    interp!("settled-entry-survives-its-own-instead");
    // Made-up permanents whose text has an "instead" like Scorched Ruins' and other abilities
    // that say how it enters. In whichever order they're applied, it enters with what each
    // of them had settled: a color, counters (its own and those an opponent puts on it).
    const INSTEAD: &str = "If ~ would enter, sacrifice a land instead. If you do, put ~ onto \
                           the battlefield. If you don't, put it into its owner's graveyard.";
    let enters = |text: &str| {
        outcomes(|picks| {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Forest");
            let text = format!("{INSTEAD}\n{text}");
            let def = card_from_text("Test Golem", "{0}", "Creature — Golem", Some((1, 1)), &text);
            let golem = t.custom(P0, def, Zone::Hand(P0));
            pick_replacements(&mut t, P0, picks);
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            t.answer_yes(P1, true);
            t.cast(P0, golem).go();
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Forest"));
            assert!(t.on_battlefield(golem));
            let golem = t.obj_now(golem);
            let color = golem.choices.color.map(|c| format!("{c:?}"));
            let result = (color, golem.counters.get("+1/+1").copied().unwrap_or(0));
            (t, result)
        })
    };
    let red = || Some("Red".to_string());
    assert_eq!(enters("As ~ enters, choose a color."), [(red(), 0)].into());
    assert_eq!(
        enters("~ enters with two +1/+1 counters on it."),
        [(None, 2)].into()
    );
    assert_eq!(
        enters("As ~ enters, choose a color.\n~ enters with two +1/+1 counters on it."),
        [(red(), 2)].into()
    );
    // "(As this creature enters, an opponent of your choice may put two +1/+1 counters on
    // it.)"
    assert_eq!(enters("Tribute 2"), [(None, 2)].into());
}

#[test]
fn a_mox_diamond_gather_specimens_takes_enters_under_its_casters_control() {
    cr!("614.6", "614.12", "616.1b", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    interp!("entering-would-be-controller-chooses");
    ruling!(
        "Gather Specimens",
        "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters."
    );
    supported("Gather Specimens");
    // "If a creature would enter under an opponent's control this turn, it enters under your
    // control instead." It's applied first (CR 616.1b); P0, who would control Mox Diamond,
    // is then the one who orders the other effects and may discard a land card, and P0's
    // Grumgully gives it a counter.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P1, "March of the Machines");
    t.battlefield(P0, "Grumgully, the Generous");
    cast_resolve(&mut t, P0, "Gather Specimens", &[]);
    t.set_step(P1, Step::PrecombatMain);
    t.hand(P1, "Swamp");
    let forest = t.hand(P0, "Forest");
    let mox = t.hand(P1, "Mox Diamond");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(forest)]);
    t.cast(P1, mox).go();
    let from = t.asked().len();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(t.in_hand(P1, "Swamp"));
    assert!(t.on_battlefield(mox));
    assert_eq!(t.obj_now(mox).controller, P0);
    assert_eq!(plus_counters(&t, mox), 1);
    // One order asked, of the two effects left once Gather Specimens' is applied; P1 has
    // nothing to decide.
    let asked = replacement_choices(&t);
    assert_eq!(asked.len(), 1, "{asked:?}");
    let (who, options) = &asked[0];
    assert_eq!((*who, options.len()), (P0, 2), "{asked:?}");
    assert!(
        !options.iter().any(|o| o.contains("Gather Specimens")),
        "{asked:?}"
    );
    let decisions = t.asked()[from..].to_vec();
    let p1s = |(p, d): &&(PlayerId, Decision)| *p == P1 && !matches!(d, Decision::Priority { .. });
    assert_eq!(decisions.iter().filter(p1s).count(), 0, "{decisions:?}");
}

#[test]
fn an_aura_spell_whose_entering_its_own_instead_replaces_enters_attached_to_its_target() {
    cr!("614.6", "608.3c");
    interp!("settled-entry-survives-its-own-instead");
    // A made-up Aura with an "instead" of its own: what it was to be attached to as it
    // enters is settled by the spell. Nobody is asked for it again.
    const TEXT: &str = "Enchant creature\nIf ~ would enter, sacrifice a land instead. If you do, \
                        put ~ onto the battlefield. If you don't, put it into its owner's \
                        graveyard.\nEnchanted creature gets +2/+2.";
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Forest");
    t.battlefield(P0, "Runeclaw Bear");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let def = card_from_text("Test Aura", "{0}", "Enchantment — Aura", None, TEXT);
    let aura = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, aura).target(bears).go();
    let from = t.asked().len();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Forest"));
    assert_eq!(t.obj_now(aura).attached_to, Some(obj(bears)));
    assert_eq!(t.pt(bears), (4, 4));
    let creatures = |(_, d): &&(PlayerId, Decision)| matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.contains(&obj(bears)));
    assert_eq!(t.asked()[from..].iter().filter(creatures).count(), 0);
}
