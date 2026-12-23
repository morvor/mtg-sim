//! CR 601.2b, 601.2c, 601.2f: what's offered for a choice made while casting a spell is judged
//! with the choices made after it: X with the creature type and the targets, an additional cost
//! with X, a splice cost with the targets of the spliced text, targets with those that go with
//! them.

use crate::r601_002c_what_must_be_chosen_as_a_target::{board, chosen, names, of};
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::*;
use std::collections::BTreeSet;

const HINATA: &str = "Hinata, Dawn-Crowned";

fn listed(t: &TestGame, c: ObjectId) -> bool {
    t.g.clone().legal_actions(P0).contains(&Action::Cast {
        card: c,
        method: CastMethod::Normal,
    })
}

/// The first answer `f` gives for a decision asked for.
fn first<T>(t: &TestGame, f: impl Fn(&Decision) -> Option<T>) -> Option<T> {
    t.asked().iter().find_map(|(_, d)| f(d))
}

fn greatest_x(t: &TestGame) -> Option<i64> {
    first(t, |d| match d {
        Decision::ChooseX { max, .. } => Some(*max),
        _ => None,
    })
}

/// The targets offered in the first slot.
fn offered(t: &TestGame) -> BTreeSet<Entity> {
    let of = |d: &Decision| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
        _ => None,
    };
    first(t, of).expect("asked").into_iter().collect()
}

#[test]
fn an_additional_cost_neednt_be_paid_if_a_greater_x_costs_less() {
    // March of Otherworldly Light {X}{W}: "This spell costs {2} less to cast for each card
    // exiled this way. / Exile target artifact, creature, or enchantment with mana value X or
    // less." The Scarlet Witch (power 2): "Instant and sorcery spells you cast with mana value
    // 4 or greater cost {X} less to cast, where X is The Scarlet Witch's power."
    cr!("601.2b", "601.2f", "202.3e");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "March of Otherworldly Light",
        "The mana value of March of Otherworldly Light while it's on the stack is the value chosen for X plus 1, no matter how much mana you actually paid to cast it."
    );
    for (spell, land, hand, theirs) in [
        (
            "March of Otherworldly Light",
            "Plains",
            "Savannah Lions",
            "Gray Ogre",
        ),
        (
            "March of Burgeoning Life",
            "Forest",
            "Llanowar Elves",
            "Grizzly Bears",
        ),
    ] {
        // X = 3 costs {3}{W} without the Witch and {1}{W} with it, when X = 2 costs {2}{W}.
        for (mine, min) in [(&[][..], 1), (&["The Scarlet Witch"][..], 0)] {
            let (mut t, c) = board(&[mine, &[theirs]], &[(land, 2)], spell);
            t.hand(P0, hand);
            t.library_top(P0, "Grizzly Bears");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(0));
            let cast = t.cast(P0, c).x(3).try_go();
            assert_eq!(cast.is_ok(), min == 0, "{spell}, {mine:?}");
            let asked = first(&t, |d| match d {
                Decision::OptionalCost { min, .. } => Some(*min),
                _ => None,
            });
            assert_eq!(asked, Some(min), "{spell}, {mine:?}");
            assert!(t.in_hand(P0, hand));
        }
    }
}

#[test]
fn a_splice_cost_counts_the_targets_of_the_spliced_text() {
    // Hinata: "Spells you cast cost {1} less to cast for each target." The first two spells
    // have no targets of their own.
    cr!("702.47a", "601.2b", "601.2f");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Glacial Ray",
        "You choose all targets for the spell after revealing cards you want to splice, including any targets required by the text of any of those cards."
    );
    let (ray, might) = ("Glacial Ray", "Kodama's Might");
    let cards = ["Grizzly Bears", "Hill Giant"];
    for (spell, hand, lands, times) in [
        // {U} and {1}{R}, {1} less.
        (
            "Reach Through Mists",
            &[ray][..],
            &[("Island", 1), ("Mountain", 1)][..],
            1,
        ),
        // {2}{G} and {G}, {1} less.
        ("Kodama's Reach", &[might], &[("Forest", 3)], 1),
        ("Kodama's Reach", &[might], &[("Forest", 2)], 0),
        // {R} and twice {1}{R}, {2} less for three targets.
        ("Lava Spike", &[ray, ray], &[("Mountain", 3)], 2),
        ("Lava Spike", &[ray, ray], &[("Mountain", 2)], 1),
    ] {
        let case = format!("{spell} with {lands:?}");
        let (mut t, c) = board(&[&[HINATA], &cards], lands, spell);
        for n in hand {
            t.hand(P0, n);
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        }
        for n in ["Plains", "Plains", "Plains"] {
            t.library_top(P0, n);
        }
        assert_eq!(listed(&t, c), spell != "Kodama's Reach" || lands[0].1 > 2);
        if !listed(&t, c) {
            continue;
        }
        t.cast(P0, c).go();
        let asked = t.asked().into_iter();
        let splices = asked.filter(|(_, d)| matches!(d, Decision::OptionalCost { .. }));
        assert_eq!(splices.count(), times, "{case}");
        let own = usize::from(spell == "Lava Spike");
        assert_eq!(chosen(&t).len(), own + times, "{case}");
    }
}

#[test]
fn x_is_judged_with_the_creature_type_to_choose() {
    // Selective Snare {X}{U}: "Return X target creatures of the creature type of your choice to
    // their owner's hand."
    cr!("601.2b", "601.2c", "107.3a");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Aphetto Dredging",
        "You need to choose the creature type before choosing the targets."
    );
    let theirs = &["Craw Wurm", "Grizzly Bears", "Grizzly Bears"][..];
    for (islands, most) in [(2, 1), (3, 2), (5, 2)] {
        let (mut t, c) = board(&[&[], theirs], &[("Island", islands)], "Selective Snare");
        // By default as many as there can be, of the type the most creatures have.
        t.cast(P0, c).go();
        assert_eq!(greatest_x(&t), Some(most));
        assert_eq!(names(&t), vec!["Grizzly Bears"; most as usize]);
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Grizzly Bears").len(),
            2 - most as usize
        );
    }
    // Aphetto Dredging {3}{B}: "Return up to three target creature cards of the creature type
    // of your choice from your graveyard to your hand." With one Swamp, only three Bears.
    let yard = [
        "Llanowar Elves",
        "Grizzly Bears",
        "Grizzly Bears",
        "Bear Cub",
    ];
    for (bears, castable) in [(4, true), (3, false)] {
        let (mut t, c) = board(&[&[HINATA]], &[("Swamp", 1)], "Aphetto Dredging");
        for n in &yard[..bears] {
            t.graveyard(P0, n);
        }
        t.g.recompute();
        assert_eq!(t.cast(P0, c).try_go().is_ok(), castable, "{bears}");
        if castable {
            assert_eq!(names(&t).len(), 3);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Llanowar Elves") && t.in_hand(P0, "Bear Cub"));
        }
    }
}

#[test]
fn x_counts_that_life_can_pay_for_a_phyrexian_symbol() {
    // Postmortem Lunge {X}{B/P}: "Return target creature card with mana value X from your
    // graveyard to the battlefield." Goblin Electromancer: "Instant and sorcery spells you cast
    // cost {1} less to cast."
    cr!("601.2b", "601.2f", "107.4f", "107.3a");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Postmortem Lunge",
        "you choose how to pay for each Phyrexian mana symbol at the same time you would choose modes or choose a value for X."
    );
    for (life, castable) in [(20, true), (1, false)] {
        let (mut t, c) = board(
            &[&["Goblin Electromancer"], &[]],
            &[("Swamp", 2)],
            "Postmortem Lunge",
        );
        t.graveyard(P0, "Gray Ogre");
        t.g.players[0].life = life;
        t.g.recompute();
        assert_eq!(t.cast(P0, c).try_go().is_ok(), castable);
        if castable {
            assert_eq!(greatest_x(&t), Some(3));
            assert_eq!(t.life(P0), 18);
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
        }
    }
    // Corrosive Gale {X}{G/P}.
    for (mine, most) in [(&["Goblin Electromancer"][..], 3), (&[], 2)] {
        let (mut t, c) = board(&[mine, &["Wind Drake"]], &[("Forest", 2)], "Corrosive Gale");
        t.cast(P0, c).go();
        assert_eq!(greatest_x(&t), Some(most));
    }
}

#[test]
fn a_hybrid_half_isnt_asked_for_a_reduction_that_was_declined() {
    // Defiler of Vigor: "As an additional cost to cast green permanent spells, you may pay 2
    // life. Those spells cost {G} less to cast if you paid life this way." Runes of the Deus
    // costs {4}{R/G}.
    cr!("601.2b", "601.2f");
    interp!("hybrid-half-for-a-reduction");
    for paid in [true, false] {
        let mine = &["Defiler of Vigor", "Grizzly Bears"][..];
        let lands = [("Forest", 3), ("Mountain", 3)];
        let (mut t, c) = board(&[mine], &lands, "Runes of the Deus");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(paid));
        t.cast(P0, c).go();
        let asked = t.asked();
        let before = asked
            .iter()
            .take_while(|(_, d)| !matches!(d, Decision::ChooseTargets { .. }));
        let half = |d: &Decision| matches!(d, Decision::ChooseOption { prompt, .. } if prompt.contains("{R/G}"));
        assert_eq!(before.filter(|(_, d)| half(d)).count(), usize::from(paid));
    }
}

#[test]
fn only_targets_that_go_with_one_that_can_be_paid_for_are_offered() {
    // Icefall Regent: "Spells your opponents cast that target this creature cost {2} more to
    // cast." The others of its controller have nothing else to go with.
    cr!("601.2c", "601.2f", "601.2h");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Icefall Regent",
        "Icefall Regent’s last ability affects all spells cast by your opponents that target it, including Aura spells and spells with multiple targets."
    );
    let p1: &[&str] = &["Icefall Regent", "Hill Giant"];
    let p2: &[&str] = &["Grizzly Bears", "Wind Drake"];
    for (spell, land) in [("Incriminate", ("Swamp", 2)), ("Bioshift", ("Island", 1))] {
        let (mut t, c) = board(&[&[], p1, p2], &[land], spell);
        t.cast(P0, c).go();
        assert_eq!(names(&t), p2, "{spell}");
        assert_eq!(
            offered(&t),
            chosen(&t).concat().into_iter().collect(),
            "{spell}"
        );
    }
    // Elderwood Scion: "Spells you cast that target this creature cost {2} less to cast." It
    // makes up for the Regent's {2}, but doesn't go with it.
    let mine: &[&str] = &["Elderwood Scion", "Grizzly Bears"];
    let (mut t, c) = board(&[mine, p1], &[("Swamp", 2)], "Incriminate");
    t.cast(P0, c).go();
    let own = mine.iter().map(|n| of(&t, P0, n)).collect();
    assert_eq!(offered(&t), own);
}

#[test]
fn only_modes_with_enough_targets_that_go_together_are_offered() {
    // Cloud's Limit Break {1}{W}: "Cross-Slash — {0} — Destroy target tapped creature. / Blade
    // Beam — {1} — Destroy any number of target tapped creatures with different controllers. /
    // Omnislash — {3}{W} — ..." P1's two creatures don't go together.
    cr!("601.2b", "601.2c", "601.2f", "700.2");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Cloud's Limit Break",
        "You must choose exactly one of the listed modes and pay its associated additional cost in order to cast a spell with tiered."
    );
    let modes = |t: &TestGame| {
        first(t, |d| match d {
            Decision::ChooseModes { available, .. } => Some(available.clone()),
            _ => None,
        })
    };
    for (plains, expected) in [(1, vec![0]), (2, vec![0, 1])] {
        let theirs: &[&str] = &["Grizzly Bears", "Hill Giant"];
        let lands = [("Plains", plains)];
        let (mut t, c) = board(&[&[HINATA], theirs], &lands, "Cloud's Limit Break");
        for n in theirs {
            let o = of(&t, P1, n).object().unwrap();
            t.g.obj_mut(o).tapped = true;
        }
        t.g.dirty = true;
        t.g.recompute();
        t.cast(P0, c).go();
        assert_eq!(modes(&t).unwrap_or(vec![0]), expected, "{plains} Plains");
    }
}

#[test]
fn sets_of_pawprint_modes_that_arent_worth_too_much_are_offered() {
    // Season of the Burrow {3}{W}{W}, five {P}: Rabbit {P}, Exile {P}{P} (a target), Return
    // {P}{P}{P} (a target). With {W}{W}{W} and Hinata, two targets are needed.
    cr!("700.2i", "601.2b", "601.2f");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Season of the Burrow",
        "Each time you select that mode, you can choose a different target, or you can choose the same target."
    );
    let theirs: &[&str] = &["Grizzly Bears", "Bonesplitter"];
    let lands = [("Plains", 3)];
    let (mut t, c) = board(&[&[HINATA], theirs], &lands, "Season of the Burrow");
    t.cast(P0, c).go();
    let sets = first(&t, |d| match d {
        Decision::ChooseModes { combinations, .. } => combinations.clone(),
        _ => None,
    });
    let sets: BTreeSet<Vec<usize>> = sets.expect("sets").into_iter().collect();
    assert_eq!(sets, BTreeSet::from([vec![1, 1], vec![0, 1, 1]]));
    // Season of Gathering {4}{G}{G} has no targets, however often a mode is chosen.
    for (forests, castable) in [(5, false), (6, true)] {
        let lands = [("Forest", forests)];
        let (t, c) = board(&[&[HINATA]], &lands, "Season of Gathering");
        assert_eq!(listed(&t, c), castable, "{forests} Forests");
    }
}
