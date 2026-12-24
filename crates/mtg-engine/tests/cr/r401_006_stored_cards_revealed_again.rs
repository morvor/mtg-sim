//! Cards of a library that are revealed on top again (CR 401.6), becoming new objects, while
//! an effect that stored them deals with them.

use crate::r614_audit_common::{cast, cast_resolve, supported};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn name_at(t: &TestGame, p: PlayerId, from_top: usize) -> String {
    let l = &t.g.player(p).library;
    t.obj(l[l.len() - 1 - from_top]).chars.name.to_string()
}

fn names(t: &TestGame, p: PlayerId) -> Vec<String> {
    let l = &t.g.player(p).library;
    l.iter()
        .rev()
        .map(|o| t.obj(*o).chars.name.to_string())
        .collect()
}

/// P0's library: Grizzly Bears (just put on top), then `under` top first (the first of them
/// was the top card, revealed with Courser of Kruphix, before). Returns the Bears.
fn covered(t: &mut TestGame, courser: bool, under: &[&str]) -> ObjectId {
    supported("Courser of Kruphix");
    t.g.players[P0.idx()].library.clear();
    for n in under.iter().rev() {
        t.library_top(P0, n);
    }
    if courser {
        t.battlefield(P0, "Courser of Kruphix");
    }
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(t, P1, "Griptide", &[ob(bears)]);
    assert_eq!(name_at(t, P0, 0), "Grizzly Bears");
    t.g.current(bears)
}

/// "Reveal the top five cards of your library. An opponent separates those cards into two
/// piles. Put one pile into your hand and the other into your graveyard."
#[test]
fn fact_or_fiction() {
    cr!("401.6", "700.3");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = [
            "Craw Wurm",
            "Hill Giant",
            "Gray Ogre",
            "Walking Corpse",
            "Forest",
        ];
        let bears = covered(&mut t, courser, &under);
        t.answer_choose(P1, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Fact or Fiction", &[]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        for n in ["Craw Wurm", "Hill Giant", "Gray Ogre", "Walking Corpse"] {
            assert!(
                t.in_graveyard(P0, n),
                "Courser {courser}: {n}\n{}",
                t.dump_log()
            );
        }
        assert_eq!(names(&t, P0), ["Forest"]);
    }
}

/// "Look at the top three cards of your library. Put one of those cards into your hand, one
/// on top of your library, and one on the bottom of your library."
#[test]
fn telling_time() {
    cr!("401.6", "608.2c");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        let wurm = t.g.player(P0).library[2];
        assert_eq!(t.obj(wurm).chars.name.as_str(), "Craw Wurm");
        t.answer_choose(P0, &[ob(bears)]);
        t.answer_choose(P0, &[ob(wurm)]);
        cast_resolve(&mut t, P0, "Telling Time", &[]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        assert_eq!(
            names(&t, P0),
            ["Craw Wurm", "Forest", "Hill Giant"],
            "Courser {courser}\n{}",
            t.dump_log()
        );
    }
}

/// "Look at the top four cards of your library. Put one of them into your hand and the rest
/// on the bottom of your library in any order."
#[test]
fn impulse() {
    cr!("401.6", "608.2c");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(
            &mut t,
            courser,
            &["Craw Wurm", "Hill Giant", "Gray Ogre", "Forest"],
        );
        t.answer_choose(P0, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Impulse", &[]);
        assert!(t.in_hand(P0, "Grizzly Bears"));
        let l = names(&t, P0);
        assert_eq!(
            (l.len(), l[0].as_str()),
            (4, "Forest"),
            "{courser} {l:?}\n{}",
            t.dump_log()
        );
    }
}

/// Mulch: "Reveal the top four cards of your library. Put all land cards revealed this way into
/// your hand and the rest into your graveyard."
#[test]
fn mulch() {
    cr!("401.6", "608.2c");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        supported("Mulch");
        t.g.players[P0.idx()].library.clear();
        for n in ["Plains", "Gray Ogre", "Island", "Hill Giant", "Craw Wurm"] {
            t.library_top(P0, n);
        }
        if courser {
            t.battlefield(P0, "Courser of Kruphix");
        }
        // Craw Wurm revealed; then covered by a Forest put on top.
        t.set_step(P0, Step::PrecombatMain);
        let land = t.battlefield(P0, "Dryad Arbor");
        cast_resolve(&mut t, P1, "Griptide", &[ob(land)]);
        assert_eq!(name_at(&t, P0, 0), "Dryad Arbor");
        // Arbor, Wurm, Giant, Island | Ogre, Plains
        cast_resolve(&mut t, P0, "Mulch", &[]);
        assert!(t.in_hand(P0, "Dryad Arbor") && t.in_hand(P0, "Island"));
        for n in ["Craw Wurm", "Hill Giant"] {
            assert!(t.in_graveyard(P0, n), "{courser} {n}\n{}", t.dump_log());
        }
        assert_eq!(
            names(&t, P0),
            ["Gray Ogre", "Plains"],
            "{courser}\n{}",
            t.dump_log()
        );
    }
}

/// The pile with the top card goes to the hand; the covered card to the bottom.
#[test]
fn the_card_chosen_for_the_hand_after_the_top_one_left() {
    cr!("401.6");
    // "Reveal the top three cards of your library. An opponent separates those cards into two
    // piles. Put one pile into your hand and the other on the bottom of your library in any
    // order."
    supported("Jace, Architect of Thought");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        let jace = t.battlefield(P0, "Jace, Architect of Thought");
        t.answer_choose(P1, &[ob(bears)]);
        t.activate(P0, jace, 1, &[]).unwrap();
        t.resolve_all();
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        assert_eq!(
            name_at(&t, P0, 0),
            "Forest",
            "{courser} {:?}\n{}",
            names(&t, P0),
            t.dump_log()
        );
    }
}

/// Dimir Charm keeping the top card itself.
#[test]
fn the_card_kept_is_the_revealed_one() {
    cr!("401.6", "701.24g");
    supported("Dimir Charm");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        t.answer(
            P1,
            DecisionKind::Modes,
            mtg_engine::decision::Answer::Indices(vec![2]),
        );
        t.answer_choose(P1, &[ob(bears)]);
        cast_resolve(&mut t, P1, "Dimir Charm", &[Entity::Player(P0)]);
        assert_eq!(
            names(&t, P0),
            ["Grizzly Bears", "Forest"],
            "{courser}\n{}",
            t.dump_log()
        );
        for n in ["Craw Wurm", "Hill Giant"] {
            assert!(t.in_graveyard(P0, n), "{courser} {n}\n{}", t.dump_log());
        }
    }
}

/// Kept: a card in the middle that was revealed on top before.
#[test]
fn the_card_kept_is_the_one_revealed_before() {
    cr!("401.6", "701.24g");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        let wurm = t.g.player(P0).library[2];
        t.answer(
            P1,
            DecisionKind::Modes,
            mtg_engine::decision::Answer::Indices(vec![2]),
        );
        t.answer_choose(P1, &[ob(wurm)]);
        cast_resolve(&mut t, P1, "Dimir Charm", &[Entity::Player(P0)]);
        assert_eq!(
            names(&t, P0),
            ["Craw Wurm", "Forest"],
            "{courser}\n{}",
            t.dump_log()
        );
        for n in ["Grizzly Bears", "Hill Giant"] {
            assert!(t.in_graveyard(P0, n), "{courser} {n}\n{}", t.dump_log());
        }
    }
}

/// "Look at the top two [three] cards of your library. Put one of them into your hand and the
/// other [rest] on the bottom of your library."
#[test]
fn sleight_of_hand_and_anticipate() {
    cr!("401.6", "608.2c");
    for name in ["Sleight of Hand", "Anticipate"] {
        supported(name);
        for courser in [false, true] {
            let mut t = TestGame::new(2);
            let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
            t.answer_choose(P0, &[ob(bears)]);
            cast(&mut t, P0, name, &[]);
            t.resolve_all();
            assert!(t.in_hand(P0, "Grizzly Bears"));
            let l = names(&t, P0);
            assert_ne!(
                l[0],
                "Craw Wurm",
                "{name} {courser} {l:?}\n{}",
                t.dump_log()
            );
        }
    }
}

/// "Look at the top three cards of your library. Put one of those cards into your hand, one
/// into your graveyard, and one on the bottom of your library."
#[test]
fn moment_of_truth() {
    cr!("401.6", "608.2c");
    supported("Moment of Truth");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        let wurm = t.g.player(P0).library[2];
        t.answer_choose(P0, &[ob(bears)]);
        t.answer_choose(P0, &[ob(wurm)]);
        cast_resolve(&mut t, P0, "Moment of Truth", &[]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        assert!(
            t.in_graveyard(P0, "Craw Wurm"),
            "Courser {courser}\n{}",
            t.dump_log()
        );
        assert_eq!(
            names(&t, P0),
            ["Forest", "Hill Giant"],
            "{courser}\n{}",
            t.dump_log()
        );
    }
}

/// "Reveal the top five cards of your library and separate them into two piles. An opponent
/// chooses one of those piles. Put that pile into your hand and the other into your
/// graveyard."
#[test]
fn steam_augury() {
    cr!("401.6", "700.3");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = [
            "Craw Wurm",
            "Hill Giant",
            "Gray Ogre",
            "Walking Corpse",
            "Forest",
        ];
        let bears = covered(&mut t, courser, &under);
        t.answer_choose(P0, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Steam Augury", &[]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        assert!(
            t.in_graveyard(P0, "Craw Wurm"),
            "Courser {courser}\n{}",
            t.dump_log()
        );
        assert_eq!(names(&t, P0), ["Forest"]);
    }
}

/// "Target opponent looks at the top four cards of your library and separates them into a
/// face-down pile and a face-up pile. Put one pile into your hand and the other into your
/// graveyard."
#[test]
fn fortunes_favor() {
    cr!("401.6", "700.3");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = ["Craw Wurm", "Hill Giant", "Gray Ogre", "Forest"];
        let bears = covered(&mut t, courser, &under);
        t.answer_choose(P1, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Fortune's Favor", &[Entity::Player(P1)]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        assert!(
            t.in_graveyard(P0, "Craw Wurm"),
            "Courser {courser}\n{}",
            t.dump_log()
        );
        assert_eq!(names(&t, P0), ["Forest"]);
    }
}

/// "Reveal the top five cards of your library and separate them into two piles. An opponent
/// chooses one of those piles. Put a card from the chosen pile into your hand, then put all
/// other cards revealed this way on the bottom of your library in any order."
#[test]
fn truth_or_tale() {
    cr!("401.6", "700.3");
    supported("Truth or Tale");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = [
            "Craw Wurm",
            "Hill Giant",
            "Gray Ogre",
            "Walking Corpse",
            "Forest",
        ];
        let bears = covered(&mut t, courser, &under);
        t.answer_choose(P0, &[ob(bears)]);
        t.answer_choose(P0, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Truth or Tale", &[]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "{courser}\n{}",
            t.dump_log()
        );
        let l = names(&t, P0);
        assert_eq!(
            (l.len(), l[0].as_str()),
            (5, "Forest"),
            "{courser} {l:?}\n{}",
            t.dump_log()
        );
    }
}

/// Manifest Dread: "Look at the top two cards of your library. Put one onto the battlefield
/// face down as a 2/2 creature and the other into your graveyard."
#[test]
fn manifest_dread() {
    cr!("401.6", "701.62a");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        t.answer_choose(P0, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Manifest Dread", &[]);
        assert!(
            t.in_graveyard(P0, "Craw Wurm"),
            "Courser {courser}\n{}",
            t.dump_log()
        );
        assert_eq!(names(&t, P0), ["Hill Giant", "Forest"]);
    }
}

/// Venture Forth: "Exile cards from the top of your library until you exile a land card. Put
/// that card onto the battlefield and the rest on the bottom of your library in a random
/// order."
#[test]
fn venture_forth() {
    cr!("401.6", "608.2c");
    supported("Venture Forth");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = ["Craw Wurm", "Hill Giant", "Forest", "Plains"];
        covered(&mut t, courser, &under);
        cast_resolve(&mut t, P0, "Venture Forth", &[]);
        let l = names(&t, P0);
        assert_eq!(
            (l.len(), l[0].as_str()),
            (4, "Plains"),
            "Courser {courser} {l:?}\n{}",
            t.dump_log()
        );
    }
}

/// Tasha's Hideous Laughter: "Each opponent exiles cards from the top of their library until
/// that player has exiled cards with total mana value 20 or greater."
#[test]
fn tashas_hideous_laughter() {
    cr!("401.6", "608.2c");
    supported("Tasha's Hideous Laughter");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = [
            "Craw Wurm",
            "Hill Giant",
            "Gray Ogre",
            "Walking Corpse",
            "Craw Wurm",
            "Forest",
        ];
        covered(&mut t, courser, &under);
        t.set_step(P1, Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Tasha's Hideous Laughter", &[]);
        assert_eq!(
            names(&t, P0),
            ["Forest"],
            "Courser {courser}\n{}",
            t.dump_log()
        );
    }
}

/// `top` put on top of the library of [`covered`]'s kind instead of Grizzly Bears.
fn covered_by(t: &mut TestGame, courser: bool, top: &str, under: &[&str]) {
    t.g.players[P0.idx()].library.clear();
    for n in under.iter().rev() {
        t.library_top(P0, n);
    }
    if courser {
        t.battlefield(P0, "Courser of Kruphix");
    }
    t.set_step(P0, Step::PrecombatMain);
    t.settle();
    t.library_top(P0, top);
    t.settle();
}

/// Ripple 4: "you may reveal the top four cards of your library. You may cast spells with
/// the same name as this spell from among those cards without paying their mana costs. Put
/// the rest on the bottom of your library."
#[test]
fn ripple() {
    cr!("401.6", "702.60a");
    supported("Surging Flame");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let under = ["Craw Wurm", "Hill Giant", "Forest", "Plains"];
        covered_by(&mut t, courser, "Surging Flame", &under);
        let flame = cast(&mut t, P0, "Surging Flame", &[Entity::Player(P1)]);
        t.settle();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.answer_yes(P0, false);
        t.resolve();
        assert!(t.g.is_live(flame));
        assert_eq!(t.g.history.spells_cast.len(), 2, "{}", t.dump_log());
        let l = names(&t, P0);
        assert_eq!(
            (l.len(), l[0].as_str()),
            (4, "Plains"),
            "Courser {courser} {l:?}\n{}",
            t.dump_log()
        );
    }
}

/// Niv-Mizzet Reborn: "reveal the top ten cards of your library. For each color pair, choose
/// a card that's exactly those colors from among them. Put the chosen cards into your hand
/// and the rest on the bottom of your library in a random order."
#[test]
fn niv_mizzet_reborn() {
    cr!("401.6", "608.2c");
    supported("Niv-Mizzet Reborn");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let mut under = vec!["Craw Wurm"];
        under.extend(["Hill Giant"; 8]);
        under.push("Plains");
        covered_by(&mut t, courser, "Azorius Guildmage", &under);
        cast_resolve(&mut t, P0, "Niv-Mizzet Reborn", &[]);
        t.resolve_all();
        assert!(t.in_hand(P0, "Azorius Guildmage"), "{}", t.dump_log());
        let l = names(&t, P0);
        assert_eq!(
            (l.len(), l[0].as_str()),
            (10, "Plains"),
            "Courser {courser} {l:?}\n{}",
            t.dump_log()
        );
    }
}

/// Scry and surveil put the cards where they go at the same time.
#[test]
fn scry_and_surveil() {
    cr!("401.6", "701.22a", "701.25a");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        let wurm = t.g.player(P0).library[2];
        t.answer(
            P0,
            DecisionKind::Scry,
            Answer::Split(vec![wurm], vec![bears]),
        );
        cast_resolve(&mut t, P0, "Preordain", &[]);
        assert!(t.in_hand(P0, "Craw Wurm"), "{courser}\n{}", t.dump_log());
        assert_eq!(names(&t, P0), ["Hill Giant", "Forest", "Grizzly Bears"]);
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Craw Wurm", "Hill Giant", "Forest"]);
        let wurm = t.g.player(P0).library[2];
        t.answer(
            P0,
            DecisionKind::Surveil,
            Answer::Split(vec![wurm], vec![bears]),
        );
        cast_resolve(&mut t, P0, "Notion Rain", &[]);
        assert!(t.in_hand(P0, "Craw Wurm") && t.in_hand(P0, "Hill Giant"));
        assert!(t.in_graveyard(P0, "Grizzly Bears"));
        assert_eq!(names(&t, P0), ["Forest"]);
    }
}

fn pool(t: &mut TestGame, p: PlayerId) {
    for m in [mana::ManaType::B, mana::ManaType::G] {
        t.g.players[p.idx()].mana_pool.add_type(m, 5);
    }
}

/// Old Stickfingers: "When you cast this spell, reveal cards from the top of your library
/// until you reveal X creature cards. Put all creature cards revealed this way into your
/// graveyard, then put the rest on the bottom of your library in a random order."
#[test]
fn old_stickfingers() {
    cr!("401.6", "608.2c");
    supported("Old Stickfingers");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        covered(&mut t, courser, &["Shock", "Craw Wurm", "Forest"]);
        pool(&mut t, P0);
        let c = t.hand(P0, "Old Stickfingers");
        t.cast(P0, c).x(2).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P0, "Craw Wurm"));
        assert_eq!(
            names(&t, P0),
            ["Forest", "Shock"],
            "Courser {courser}\n{}",
            t.dump_log()
        );
    }
}

/// Lim-Dûl's Vault: "Look at the top five cards of your library. As many times as you
/// choose, you may pay 1 life, ... Then shuffle and put the last cards you looked at this way
/// on top in any order."
#[test]
fn lim_duls_vault() {
    cr!("701.20d", "701.24b");
    ruling!(
        "Lim-Dûl's Vault",
        "If you pay no life, you shuffle the rest of your library and then put the top five cards back on top in any order."
    );
    supported("Lim-Dûl's Vault");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let looked = ["Grizzly Bears", "Craw Wurm", "Shock", "Gray Ogre", "Swamp"];
        t.g.players[P0.idx()].library.clear();
        for _ in 0..20 {
            t.library_top(P0, "Forest");
        }
        for n in looked.iter().rev() {
            t.library_top(P0, n);
        }
        if courser {
            t.battlefield(P0, "Courser of Kruphix");
        }
        t.set_step(P0, Step::PrecombatMain);
        t.answer_yes(P0, false);
        cast_resolve(&mut t, P0, "Lim-Dûl's Vault", &[]);
        let mut top: Vec<String> = names(&t, P0)[..5].to_vec();
        top.sort();
        let mut want = looked.map(String::from);
        want.sort();
        assert_eq!(top, want, "Courser {courser}\n{}", t.dump_log());
    }
}

/// Long-Term Plans: "Search your library for a card, then shuffle and put that card third
/// from the top." The card found is the revealed top card.
#[test]
fn long_term_plans() {
    cr!("701.20d", "701.24b");
    supported("Long-Term Plans");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        t.g.players[P0.idx()].library.clear();
        for _ in 0..20 {
            t.library_top(P0, "Forest");
        }
        let bears = t.library_top(P0, "Grizzly Bears");
        if courser {
            t.battlefield(P0, "Courser of Kruphix");
        }
        t.set_step(P0, Step::PrecombatMain);
        t.answer_choose(P0, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Long-Term Plans", &[]);
        assert_eq!(
            name_at(&t, P0, 2),
            "Grizzly Bears",
            "Courser {courser}\n{}",
            t.dump_log()
        );
    }
}

/// Winds of Change: "Each player shuffles the cards from their hand into their library, then
/// draws that many cards."
#[test]
fn winds_of_change() {
    cr!("701.20d", "608.2c");
    supported("Winds of Change");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        if courser {
            t.battlefield(P0, "Courser of Kruphix");
        }
        for n in ["Grizzly Bears", "Shock", "Forest"] {
            t.hand(P0, n);
        }
        t.set_step(P0, Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Winds of Change", &[]);
        assert_eq!(t.hand_size(P0), 3, "Courser {courser}\n{}", t.dump_log());
    }
}

/// Karn, Scion of Urza: "Reveal the top two cards of your library. An opponent chooses one of
/// them. Put that card into your hand and exile the other with a silver counter on it."
/// Expressive Iteration: "Look at the top three cards of your library. Put one of them into
/// your hand, put one of them on the bottom of your library, and exile one of them."
#[test]
fn expressive_iteration() {
    cr!("401.6", "608.2c");
    supported("Expressive Iteration");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let bears = covered(&mut t, courser, &["Shock", "Craw Wurm", "Forest"]);
        t.answer_choose(P0, &[ob(bears)]);
        cast_resolve(&mut t, P0, "Expressive Iteration", &[]);
        assert!(t.in_hand(P0, "Grizzly Bears"));
        let l = names(&t, P0);
        assert_eq!(
            (l.len(), l[0].as_str()),
            (2, "Forest"),
            "Courser {courser} {l:?}\n{}",
            t.dump_log()
        );
    }
}

/// P0's library: `cards`, top first, each of which was revealed on top of it (with Courser of
/// Kruphix) before the next one was put there. Returns them.
fn all_revealed(t: &mut TestGame, courser: bool, cards: &[&str]) -> Vec<ObjectId> {
    t.g.players[P0.idx()].library.clear();
    if courser {
        t.battlefield(P0, "Courser of Kruphix");
    }
    t.set_step(P0, Step::PrecombatMain);
    for n in cards.iter().rev() {
        t.library_top(P0, n);
        t.settle();
    }
    t.g.player(P0).library.iter().rev().copied().collect()
}

/// Memories Returning: "Reveal the top five cards of your library. Put one of them into your
/// hand. Then choose an opponent. They put one on the bottom of your library. Then you put one
/// into your hand. Then they put one on the bottom of your library. Put the other into your
/// hand."
#[test]
fn memories_returning() {
    cr!("401.6", "608.2c");
    supported("Memories Returning");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let cards = [
            "Grizzly Bears",
            "Shock",
            "Craw Wurm",
            "Hill Giant",
            "Gray Ogre",
            "Swamp",
            "Forest",
        ];
        all_revealed(&mut t, courser, &cards);
        cast_resolve(&mut t, P0, "Memories Returning", &[]);
        assert_eq!(
            names(&t, P0),
            ["Swamp", "Forest", "Shock", "Hill Giant"],
            "Courser {courser}\n{}",
            t.dump_log()
        );
    }
}

/// Hide in Plain Sight: "Look at the top five cards of your library, cloak two of them, and
/// put the rest on the bottom of your library in a random order."
#[test]
fn hide_in_plain_sight() {
    cr!("401.6", "608.2c");
    supported("Hide in Plain Sight");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        let cards = [
            "Grizzly Bears",
            "Shock",
            "Craw Wurm",
            "Hill Giant",
            "Gray Ogre",
            "Swamp",
            "Forest",
        ];
        let c = all_revealed(&mut t, courser, &cards);
        t.answer_choose(P0, &[ob(c[0]), ob(c[1])]);
        cast_resolve(&mut t, P0, "Hide in Plain Sight", &[]);
        let down = t.g.permanents().filter(|o| o.face_down).count();
        assert_eq!(down, 2, "Courser {courser}\n{}", t.dump_log());
        let l = names(&t, P0);
        assert_eq!((l.len(), l[0].as_str()), (5, "Swamp"), "{l:?}");
    }
}
