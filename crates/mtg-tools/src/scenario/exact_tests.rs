//! What the runner of timelines passes, and what it fails: an action, an answer or a check that
//! isn't so must be seen, and so must a refusal of something our game allows.

use super::exact::play;
use super::perturb;
use super::run::Outcome;
use super::timeline::*;
use super::Step;

fn card(name: &str, label: &str) -> Piece {
    Piece {
        card: name.into(),
        label: Some(label.into()),
        ready: true,
        ..Piece::default()
    }
}

fn label(l: &str) -> Ref {
    Ref::Label(l.into())
}

fn player(name: &str) -> Player {
    let library = (0..6).map(|_| Piece {
        card: "Island".into(),
        ..Piece::default()
    });
    Player {
        name: name.into(),
        life: 20,
        library: library.collect(),
        ..Player::default()
    }
}

/// Ann (with these cards on the battlefield and in hand) and Bob, in Ann's first main phase.
fn table(battlefield: Vec<Piece>, hand: Vec<Piece>, mana: &str) -> Board {
    Board {
        players: vec![
            Player {
                battlefield,
                hand,
                mana: mana.into(),
                ..player("ann")
            },
            player("bob"),
        ],
        turn: 1,
        ..Board::default()
    }
}

fn at(step: Step, player: usize, what: What) -> Entry {
    Entry {
        turn: 1,
        step,
        player,
        what,
        source: None,
        named: false,
        part: false,
    }
}

/// Entries of the first player in the first main phase.
fn main_phase(v: Vec<What>) -> Vec<Entry> {
    let one = |w| at(Step::PrecombatMain, 0, w);
    v.into_iter().map(one).collect()
}

fn go(board: Board, entries: Vec<Entry>) -> Outcome {
    let t = Timeline {
        board,
        entries,
        end: vec![],
    };
    play(&t, Default::default()).expect("a timeline that can be played")
}

fn passes(o: &Outcome) {
    assert!(o.failures.is_empty(), "{:?}\n{:#?}", o.failures, o.trace);
}

fn fails(o: &Outcome, why: &str) {
    assert!(
        o.failures.iter().any(|f| f.contains(why)),
        "{why:?} isn't among {:?}\n{:#?}",
        o.failures,
        o.trace
    );
}

fn cast(l: &str, targets: &[&str]) -> Move {
    let targets = (!targets.is_empty()).then(|| targets.iter().map(|t| label(t)).collect());
    Move::Cast(
        label(l),
        Choices {
            targets,
            ..Choices::default()
        },
    )
}

fn shock() -> Board {
    let bear = card("Grizzly Bears", "bear");
    table(vec![bear], vec![card("Shock", "shock")], "R")
}

/// Ann's Shock at her own creature.
fn shocked(more: Vec<What>) -> Vec<Entry> {
    let mut v = vec![What::Do(cast("shock", &["bear"])), What::Do(Move::Pass)];
    v.extend(more);
    main_phase(v)
}

#[test]
fn what_is_done_and_true_passes() {
    let there = |z, name: &str, n| What::Check(Fact::Count(0, z, name.into(), n));
    let o = go(
        shock(),
        shocked(vec![
            there(Place::Graveyard, "Grizzly Bears", 1),
            there(Place::Battlefield, "Grizzly Bears", 0),
            What::Check(Fact::Stack(vec![])),
        ]),
    );
    passes(&o);
    assert!(o.loose.is_empty(), "{:?}", o.loose);
}

#[test]
fn a_check_that_isnt_so_fails() {
    let o = go(shock(), shocked(vec![What::Check(Fact::Life(1, 18))]));
    fails(&o, "life: expected 18, got 20");
}

/// A label is the object it was given to: the card in the graveyard is another one (400.7).
#[test]
fn a_label_doesnt_follow_its_card() {
    let tapped = What::Check(Fact::Tapped(label("bear"), false));
    fails(&go(shock(), shocked(vec![tapped])), "isn't there");
}

#[test]
fn an_action_that_cant_be_taken_fails() {
    let mut b = shock();
    b.players[0].mana = "G".into();
    fails(&go(b, shocked(vec![])), "can't Cast");
}

#[test]
fn a_target_that_isnt_one_fails() {
    let mut b = shock();
    b.players[0].battlefield.push(card("Forest", "forest"));
    let e = main_phase(vec![What::Do(cast("shock", &["forest"]))]);
    fails(&go(b, e), "forest");
}

#[test]
fn a_moment_that_never_comes_fails() {
    let mut e = shocked(vec![]);
    e.push(at(Step::DeclareBlockers, 0, What::Do(Move::Pass)));
    fails(&go(shock(), e), "never came to");
}

/// What is refused must be impossible here too, and leaves the game as it was.
#[test]
fn a_refusal_is_tried() {
    let mut b = shock();
    b.players[0].battlefield.push(card("Forest", "forest"));
    let refused = |t: &str| What::Refuse(cast("shock", &[t]));
    let done = |t: &str| {
        vec![
            refused(t),
            What::Do(cast("shock", &["bear"])),
            What::Do(Move::Pass),
            What::Check(Fact::Count(0, Place::Graveyard, "Shock".into(), 1)),
        ]
    };
    passes(&go(b.clone(), main_phase(done("forest"))));
    fails(&go(b, main_phase(done("bob"))), "isn't refused");
}

#[test]
fn a_question_nothing_is_said_about_fails() {
    // Whether to return it is asked as the ability resolves.
    let b = table(vec![], vec![card("Man-o'-War", "jelly")], "CCU");
    let mut b2 = b.clone();
    b2.players[1].battlefield = vec![card("Hill Giant", "giant"), card("Goblin Piker", "piker")];
    let cast = What::Do(cast("jelly", &[]));
    let e = |target: Option<&str>| {
        let mut v = vec![cast.clone(), What::Do(Move::Pass)];
        let aim = |t| What::Do(Move::Targets(vec![("target".into(), vec![label(t)])]));
        v.extend(target.map(aim));
        v.push(What::Do(Move::Pass));
        v.push(What::Check(Fact::Count(
            1,
            Place::Hand,
            "Hill Giant".into(),
            1,
        )));
        main_phase(v)
    };
    passes(&go(b2.clone(), e(Some("giant"))));
    fails(&go(b2, e(None)), "is asked");
}

/// An attack is declared as it's said, and one nobody told of isn't guessed.
#[test]
fn attacks_and_blocks_are_said() {
    let mut b = table(vec![card("Hill Giant", "giant")], vec![], "");
    b.players[1].battlefield = vec![card("Grizzly Bears", "bear")];
    let combat = |blocks: Vec<(Ref, Vec<Ref>)>, damage| {
        vec![
            at(
                Step::DeclareAttackers,
                0,
                What::Do(Move::Attack(vec![label("giant")])),
            ),
            at(Step::DeclareBlockers, 1, What::Do(Move::Block(blocks))),
            at(Step::EndOfCombat, 0, What::Check(damage)),
        ]
    };
    let block = vec![(label("bear"), vec![label("giant")])];
    passes(&go(b.clone(), combat(vec![], Fact::Life(1, 17))));
    passes(&go(
        b.clone(),
        combat(block.clone(), Fact::Damage(label("giant"), 2)),
    ));
    fails(
        &go(b.clone(), combat(block, Fact::Life(1, 17))),
        "expected 17, got 20",
    );
    let silent = vec![at(Step::EndOfCombat, 0, What::Check(Fact::Life(1, 20)))];
    fails(&go(b, silent), "is asked DeclareAttackers");
}

/// What is offered is all that can be done: a spell whose mana isn't there is no offer.
#[test]
fn offers_are_all_of_them() {
    let offer = |what: &str, object: Option<&str>| Offer {
        what: what.into(),
        object: object.map(label),
        face: None,
        index: None,
    };
    let offered = |v: Vec<Offer>| main_phase(vec![What::Check(Fact::Offered(0, v))]);
    let mut b = shock();
    b.players[0].hand.push(card("Hill Giant", "giant"));
    let (pass, shock) = (offer("Pass", None), offer("Cast", Some("shock")));
    let giant = offer("Cast", Some("giant"));
    passes(&go(b.clone(), offered(vec![pass.clone(), shock.clone()])));
    fails(&go(b.clone(), offered(vec![pass.clone()])), "offered: Cast");
    fails(
        &go(b, offered(vec![pass, shock, giant])),
        "not offered: Cast",
    );
}

/// The order of a shuffled library and what a die shows are as the timeline says (701.24a,
/// 706.2).
#[test]
fn chance_is_told() {
    let mut b = table(vec![], vec![card("Soldier of Fortune", "x")], "");
    b.players[0].battlefield = vec![card("Soldier of Fortune", "soldier"), card("Mountain", "m")];
    b.players[1].library = vec![card("Forest", "f"), card("Swamp", "s"), card("Plains", "p")];
    let order = |v: &[&str]| v.iter().map(|l| label(l)).collect::<Vec<_>>();
    let e = |said: &[&str], then: &[&str]| {
        let c = Choices {
            targets: Some(vec![label("bob")]),
            mana: Some(vec![label("m")]),
            ..Choices::default()
        };
        main_phase(vec![
            What::Do(Move::Activate(label("soldier"), None, c)),
            What::Do(Move::Say(Topic::Shuffle, Said::Pick(order(said)))),
            What::Do(Move::Pass),
            What::Check(Fact::Zone(1, Place::Library, order(then))),
        ])
    };
    let (a, z) = (["p", "f", "s"], ["s", "f", "p"]);
    passes(&go(b.clone(), e(&a, &a)));
    passes(&go(b.clone(), e(&z, &z)));
    fails(&go(b, e(&a, &z)), "Library: expected");
}

/// Everything a timeline says matters: with any one thing changed it fails.
#[test]
fn a_change_is_noticed() {
    let mut b = shock();
    b.players[0].battlefield.push(card("Forest", "forest"));
    b.players[0]
        .battlefield
        .push(card("Llanowar Elves", "elves"));
    let elves = || label("elves");
    let entries = main_phase(vec![
        What::Refuse(cast("shock", &["forest"])),
        What::Do(cast("shock", &["bear"])),
        What::Check(Fact::Stack(vec![Ref::Named("Shock".into(), 1)])),
        What::Do(Move::Pass),
        What::Check(Fact::Tapped(elves(), false)),
        What::Check(Fact::PowerToughness(elves(), Some((1, 1)))),
        What::Check(Fact::Types(elves(), vec!["Creature".into()])),
        What::Check(Fact::Subtypes(elves(), vec!["Elf".into(), "Druid".into()])),
        What::Check(Fact::Colors(elves(), "G".into())),
        What::Check(Fact::ManaValue(elves(), 1)),
        What::Check(Fact::Controller(elves(), Some(0))),
        What::Check(Fact::Counters(elves(), "+1/+1".into(), 0)),
        What::Check(Fact::Damage(elves(), 0)),
        What::Check(Fact::ManaPool(0, String::new())),
        What::Check(Fact::Monarch(None)),
        What::Check(Fact::Life(0, 20)),
        What::Check(Fact::Count(0, Place::Graveyard, "Shock".into(), 1)),
        What::Check(Fact::Zone(
            0,
            Place::Graveyard,
            vec![
                Ref::Named("Shock".into(), 1),
                Ref::Named("Grizzly Bears".into(), 1),
            ],
        )),
    ]);
    let t = Timeline {
        board: b,
        entries,
        end: vec![Fact::Life(1, 20)],
    };
    let first = play(&t, Default::default()).expect("a timeline that can be played");
    passes(&first);
    let all = perturb::changes(&t, usize::MAX, 0);
    // (All but the pass; an action is refused, left out, and given another target.)
    let act = |e: &&Entry| matches!(e.what, What::Do(Move::Cast(..)));
    let acts = t.entries.iter().filter(act).count();
    assert_eq!(all.len(), t.entries.len() + t.end.len() - 1 + 2 * acts);
    for c in all {
        let o = play(&c.timeline, Default::default());
        let unnoticed = o.is_ok_and(|o| o.failures.is_empty());
        assert!(!unnoticed, "{}: {}", c.kind, c.what);
    }
}

/// What a question allows is compared as it's asked, before the choice is made.
#[test]
fn what_a_question_allows_is_compared() {
    let e = |of: &[&str], most: i64| {
        let of = of.iter().map(|l| label(l)).collect();
        let numbers = Asked::Number {
            least: 0,
            most: Some(most),
        };
        let mut x = cast("fireball", &["bear"]);
        if let Move::Cast(_, c) = &mut x {
            c.x = Some(1);
        }
        main_phase(vec![
            What::Check(Fact::Question(numbers)),
            What::Check(Fact::Question(Asked::Among {
                of,
                least: Some(0),
                most: None,
            })),
            What::Do(x),
        ])
    };
    let mut b = table(vec![card("Grizzly Bears", "bear")], vec![], "RRR");
    b.players[0].hand.push(card("Fireball", "fireball"));
    passes(&go(b.clone(), e(&["bear", "ann", "bob"], 2)));
    fails(&go(b.clone(), e(&["bear", "bob"], 2)), "may be chosen");
    fails(&go(b, e(&["bear", "ann", "bob"], 3)), "the numbers");
}

/// One that is never asked leaves the scenario untold, not passed.
#[test]
fn a_question_never_asked_is_no_pass() {
    let mut entries = shocked(vec![]);
    let asked = What::Check(Fact::Question(Asked::YesNo));
    entries.push(at(Step::PrecombatMain, 0, asked));
    let t = Timeline {
        board: shock(),
        entries,
        end: vec![],
    };
    let e = play(&t, Default::default()).err();
    assert!(e.is_some_and(|e| e.contains("isn't asked")));
}

/// A spell placed on the stack resolves, and only one without choices can be.
#[test]
fn a_spell_is_placed_on_the_stack() {
    let mut b = shock();
    b.stack = vec![(1, card("Divination", "div"))];
    let hand = |n| What::Check(Fact::Count(1, Place::Hand, "Island".into(), n));
    let e = |n| {
        main_phase(vec![
            What::Check(Fact::Stack(vec![label("div")])),
            hand(0),
            What::Do(Move::Pass),
            hand(n),
        ])
    };
    passes(&go(b.clone(), e(2)));
    fails(&go(b.clone(), e(1)), "in Hand: expected 1, got 2");
    b.stack = vec![(1, card("Shock", "other"))];
    let t = Timeline {
        board: b,
        entries: e(2),
        end: vec![],
    };
    assert!(play(&t, Default::default()).is_err());
}
