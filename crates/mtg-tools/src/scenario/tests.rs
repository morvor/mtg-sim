//! Small scenarios that show what the runner passes, what it fails and what it leaves open:
//! a pass must mean that everything was done and that something was checked.

mod made_up;
mod values;

use super::run::{play, Loose, Outcome};
use super::*;

const A: Seat = 0;
const B: Seat = 1;
use Where::{Battlefield, Graveyard, Hand, Library};

/// Two players at 20 life, their cards, and what happens up to the end of the first main
/// phase (or what `ops` says about it).
fn played(strict: bool, cards: &[(Seat, Where, &str, u32)], ops: Vec<Op>) -> Outcome {
    played_at(Table::default(), &["Ann", "Bob"], strict, cards, ops)
}

/// The same with these players, in turn order, at such a table.
fn played_at(
    table: Table,
    names: &[&str],
    strict: bool,
    cards: &[(Seat, Where, &str, u32)],
    ops: Vec<Op>,
) -> Outcome {
    let mut all = Vec::new();
    for (seat, zone, card, n) in cards {
        for _ in 0..*n {
            all.push(Op::Place(Placement {
                seat: *seat,
                zone: *zone,
                card: (*card).into(),
                tapped: false,
                label: None,
            }));
        }
    }
    all.extend(ops);
    let seat = |name: &&str| SeatSetup {
        name: (*name).into(),
        life: 20,
        library: vec![],
    };
    let s = Scenario {
        name: "test".into(),
        seats: names.iter().map(seat).collect(),
        library: Filler {
            card: "Mountain".into(),
            count: 20,
        },
        shuffle: false,
        strict,
        table,
        ops: all,
    };
    play(&s, Default::default()).expect("a scenario that can be set up")
}

/// Three players who may attack each other.
fn three(cards: &[(Seat, Where, &str, u32)], ops: Vec<Op>) -> Outcome {
    played_at(Table::default(), &["Ann", "Bob", "Cid"], true, cards, ops)
}

fn main_phase(seat: Seat, act: Act) -> Op {
    Op::Do {
        seat,
        turn: 1,
        step: Step::PrecombatMain,
        act,
    }
}

fn cast(seat: Seat, card: &str, targets: Vec<Target>) -> Op {
    let (card, how, when) = (card.into(), None, None);
    main_phase(
        seat,
        Act::Cast {
            card,
            how,
            targets,
            when,
        },
    )
}

fn says(seat: Seat, queue: Queue, say: Say) -> Op {
    Op::Answer { seat, queue, say }
}

fn pick(name: &str) -> Say {
    Say::Pick(vec![name.into()])
}

fn run(turn: u32, step: Step) -> Op {
    Op::Run { turn, step }
}

fn end_of_main() -> Op {
    run(1, Step::PrecombatMain)
}

fn life(seat: Seat, n: i32) -> Op {
    Op::Check(Check::Life(seat, n))
}

fn permanents(seat: Seat, name: &str, n: u32) -> Op {
    let name = Some(name.into());
    Op::Check(Check::Permanents { seat, name, n })
}

fn graveyard(seat: Seat, name: &str, n: u32) -> Op {
    let name = Some(name.into());
    Op::Check(Check::Graveyard { seat, name, n })
}

/// Passes with nothing open.
fn clean(o: &Outcome) {
    assert_eq!(o.failures, Vec::<String>::new());
    assert_eq!(o.loose, vec![]);
}

/// Fails, saying `what`.
fn fails(o: &Outcome, what: &str) {
    assert!(o.failures.iter().any(|f| f.contains(what)), "{o:#?}");
}

/// Passes, leaving only `what` open.
fn open(o: &Outcome, kind: Loose, what: &str) {
    assert_eq!(o.failures, Vec::<String>::new());
    let is = |(k, x): &(Loose, String)| *k == kind && x.contains(what);
    assert!(o.loose.len() == 1 && o.loose.iter().all(is), "{o:#?}");
}

const BOLT: &[(Seat, Where, &str, u32)] = &[
    (A, Hand, "Lightning Bolt", 1),
    (A, Battlefield, "Mountain", 1),
];

fn bolt() -> Op {
    cast(A, "Lightning Bolt", vec![Target::Player(B)])
}

#[test]
fn every_check_must_hold() {
    clean(&played(
        true,
        BOLT,
        vec![bolt(), end_of_main(), life(B, 17)],
    ));
    let o = played(
        true,
        BOLT,
        vec![bolt(), end_of_main(), life(A, 20), life(B, 16)],
    );
    assert_eq!(o.failures, ["P1 life: expected 16, got 17"]);
}

/// The check would hold, but the game wasn't the one the scenario describes.
#[test]
fn an_action_that_isnt_taken_fails() {
    // Nothing to pay with.
    let hand = &BOLT[..1];
    let o = played(true, hand, vec![bolt(), end_of_main(), life(A, 20)]);
    fails(&o, "P0 can't cast Lightning Bolt");
    // The turn it was for goes by.
    let bear = &[(A, Battlefield, "Grizzly Bears", 1)];
    let attack = Op::Do {
        seat: A,
        turn: 2,
        step: Step::DeclareAttackers,
        act: Act::Attack {
            attacker: "Grizzly Bears".into(),
            defender: None,
        },
    };
    let o = played(true, bear, vec![attack, run(2, Step::Cleanup), life(B, 20)]);
    fails(
        &o,
        "P0 never did (T2 DeclareAttackers): attack with Grizzly Bears",
    );
    // The permanent it is about isn't there.
    let counters = main_phase(
        A,
        Act::AddCounters {
            name: "Grizzly Bears".into(),
            kind: "+1/+1".into(),
            n: 1,
        },
    );
    let o = played(true, &[], vec![counters, end_of_main(), life(A, 20)]);
    fails(&o, "never did");
    // A target it doesn't have.
    let cards = &[
        (A, Hand, "Divination", 1),
        (A, Battlefield, "Island", 3),
        (B, Battlefield, "Grizzly Bears", 1),
    ];
    let at = vec![Target::Name("Grizzly Bears".into())];
    let o = played(
        true,
        cards,
        vec![
            cast(A, "Divination", at),
            end_of_main(),
            graveyard(A, "Divination", 1),
        ],
    );
    fails(&o, "can't target");
    // Cards added to a game under way.
    let late = Op::Place(Placement {
        seat: A,
        zone: Hand,
        card: "Shock".into(),
        tapped: false,
        label: None,
    });
    let o = played(
        true,
        &[],
        vec![end_of_main(), late, run(1, Step::Cleanup), life(A, 20)],
    );
    fails(&o, "can't change the starting position");
}

/// The game answers for a player whose answer it can't take.
#[test]
fn an_answer_the_question_doesnt_allow_fails() {
    let cards = &[(A, Hand, "Blaze", 1), (A, Battlefield, "Mountain", 3)];
    let blaze = |x: i64, left: i32| {
        let ops = vec![
            cast(A, "Blaze", vec![Target::Player(B)]),
            says(A, Queue::Choice, Say::Number(x)),
            end_of_main(),
            life(B, left),
        ];
        played(true, cards, ops)
    };
    clean(&blaze(2, 18));
    fails(&blaze(5, 18), "an answer the question doesn't allow");
}

#[test]
fn an_answer_nobody_asked_for_is_left_open() {
    let ops = |c| vec![bolt(), says(B, Queue::Choice, Say::Yes), end_of_main(), c];
    let o = played(true, BOLT, ops(life(B, 17)));
    open(&o, Loose::Answer, "P1 was never asked for Yes");
}

/// CR 508.1: the game goes back to before an illegal declaration.
#[test]
fn a_declaration_the_rules_dont_allow_is_left_open() {
    let cards = &[(A, Battlefield, "Sightless Brawler", 1)];
    let attack = Op::Do {
        seat: A,
        turn: 1,
        step: Step::DeclareAttackers,
        act: Act::Attack {
            attacker: "Sightless Brawler".into(),
            defender: None,
        },
    };
    let o = played(
        true,
        cards,
        vec![attack, run(1, Step::EndOfCombat), life(B, 20)],
    );
    open(
        &o,
        Loose::Declaration,
        "P0 can't attack with Sightless Brawler",
    );
}

/// That there's nothing of a name nothing has would hold whatever happened.
#[test]
fn a_check_of_nothing_is_no_check() {
    let cards = &[(A, Battlefield, "Grizzly Bears", 1)];
    let typo = || permanents(A, "Grizly Bears", 0);
    let o = played(true, cards, vec![end_of_main(), typo()]);
    fails(&o, "nothing is checked, and a check of nothing");
    let o = played(true, cards, vec![end_of_main(), typo(), life(A, 20)]);
    open(&o, Loose::Nothing, "nothing is named \"Grizly Bears\"");
    // A card that's elsewhere, and a text of no action there is.
    let gone = permanents(B, "Grizzly Bears", 0);
    clean(&played(true, cards, vec![end_of_main(), gone]));
    let playable = |text: &str| {
        let c = Check::Playable {
            seat: A,
            text: text.into(),
            is: false,
        };
        vec![main_phase(A, Act::Check(c)), end_of_main(), life(A, 20)]
    };
    let o = played(true, cards, playable("Cast Gray Ogre"));
    open(&o, Loose::Nothing, "nothing to do is");
    let hand = &[(A, Hand, "Gray Ogre", 1)];
    clean(&played(true, hand, playable("Cast Gray Ogre")));
}

/// Neither what's said before the game nor what comes after its end is played.
#[test]
fn only_the_game_is_checked() {
    let cards = &[(A, Battlefield, "Grizzly Bears", 1)];
    let o = played(true, cards, vec![life(A, 20), end_of_main()]);
    fails(&o, "nothing is checked, and something before the game");
    let late = || main_phase(A, Act::Check(Check::Life(A, 7)));
    let o = played(true, cards, vec![end_of_main(), late()]);
    fails(
        &o,
        "nothing is checked, and something before the game or after",
    );
    let o = played(true, cards, vec![end_of_main(), life(A, 20), late()]);
    open(&o, Loose::Outside, "P0 never did");
}

/// A scenario may end without a check: what it does must then be all that happens.
#[test]
fn without_a_check_every_question_must_be_answered() {
    clean(&played(true, BOLT, vec![bolt(), end_of_main()]));
    let two = &[(A, Battlefield, "Grizzly Bears", 1), BOLT[0], BOLT[1]];
    let at_any = cast(A, "Lightning Bolt", vec![]);
    let o = played(true, two, vec![at_any, end_of_main()]);
    fails(&o, "nothing is checked, and");
}

/// The modes come with the targets, as answers, or both ways.
#[test]
fn modes_said_twice_are_one_choice() {
    let cards = &[
        (A, Hand, "Boros Charm", 1),
        (A, Battlefield, "Mountain", 1),
        (A, Battlefield, "Plains", 1),
    ];
    let with = |targets, answers: &[Say]| {
        let mut ops = vec![cast(A, "Boros Charm", targets)];
        for x in answers {
            ops.push(says(A, Queue::Mode, x.clone()));
        }
        ops.extend([end_of_main(), life(B, 16)]);
        played(true, cards, ops)
    };
    let (mode, target) = (Target::Mode(1), Target::Player(B));
    clean(&with(vec![mode.clone(), target.clone()], &[]));
    clean(&with(vec![target.clone()], &[Say::Number(1)]));
    // "And no more", where there can't be more, may be about the next question: it's left open.
    let more = with(vec![target.clone()], &[Say::Number(1), Say::Stop]);
    open(&more, Loose::Answer, "Stop");
    clean(&with(vec![mode, target], &[Say::Number(1)]));
}

/// Cards chosen one by one for the bottom of a library: the last one, which needs no
/// answer, is the bottom card.
#[test]
fn cards_put_on_the_bottom_one_by_one() {
    let cards = &[
        (A, Hand, "Preordain", 1),
        (A, Library, "Shock", 1),
        (A, Library, "Grizzly Bears", 1),
        (A, Battlefield, "Island", 1),
        (A, Battlefield, "Mountain", 3),
        (A, Battlefield, "Cellar Door", 1),
    ];
    let bottom = |first: &str, last: &str| {
        let both = vec![first.to_string(), last.to_string()];
        let door = Act::Activate {
            source: Some("Cellar Door".into()),
            ability: "{3}, {T}".into(),
            mana: false,
            targets: vec![Target::Player(A)],
            when: Some(When::NotOnStack("Preordain".into())),
        };
        let ops = vec![
            cast(A, "Preordain", vec![]),
            says(A, Queue::Target, Say::Pick(both)),
            says(A, Queue::Choice, pick(first)),
            main_phase(A, Act::WaitStack { one: false }),
            main_phase(A, door),
            end_of_main(),
            graveyard(A, last, 1),
            graveyard(A, first, 0),
        ];
        played(true, cards, ops)
    };
    clean(&bottom("Shock", "Grizzly Bears"));
    clean(&bottom("Grizzly Bears", "Shock"));
}

/// A spell cast face down is called what its card is.
#[test]
fn a_face_down_spell_by_its_card() {
    let cards = &[
        (A, Hand, "Willbender", 1),
        (A, Battlefield, "Island", 3),
        (B, Hand, "Counterspell", 1),
        (B, Battlefield, "Island", 2),
    ];
    let morph = Act::Cast {
        card: "Willbender".into(),
        how: Some("Morph".into()),
        targets: vec![],
        when: None,
    };
    let ops = vec![
        main_phase(A, morph),
        cast(B, "Counterspell", vec![Target::Name("Willbender".into())]),
        end_of_main(),
        graveyard(A, "Willbender", 1),
    ];
    clean(&played(true, cards, ops));
}

/// Of several permanents with a name: any, every one, the first, the last.
#[test]
fn which_permanent_a_check_is_about() {
    let cards = &[(A, Battlefield, "Grizzly Bears", 2)];
    let counter = |kind: &str| {
        let (name, kind) = ("Grizzly Bears".into(), kind.into());
        main_phase(A, Act::AddCounters { name, kind, n: 1 })
    };
    let with = |c: Check| {
        let ops = vec![
            counter("+1/+1"),
            counter("flying"),
            end_of_main(),
            Op::Check(c),
        ];
        played(true, cards, ops)
    };
    let size = |n: i32, among| {
        with(Check::PowerToughness {
            seat: A,
            name: "Grizzly Bears".into(),
            power: n,
            toughness: n,
            among,
            base: false,
        })
    };
    clean(&size(3, Among::First));
    clean(&size(3, Among::Any));
    clean(&size(2, Among::Any));
    fails(&size(2, Among::First), "power/toughness");
    fails(&size(3, Among::Every), "power/toughness");
    let flies = |has, of| {
        with(Check::Keyword {
            seat: A,
            name: "Grizzly Bears".into(),
            keyword: "flying".into(),
            has,
            of,
        })
    };
    clean(&flies(true, None));
    clean(&flies(false, Some(2)));
    fails(&flies(true, Some(2)), "has \"flying\"");
    fails(&flies(false, Some(1)), "expected 1, got 2");
}

/// CR 103.6a: the cards the players begin with in hand are their opening hands.
#[test]
fn cards_from_the_opening_hand() {
    let cards = &[(A, Hand, "Leyline of Sanctity", 1)];
    let begins = |say, n| {
        let ops = vec![
            says(A, Queue::Choice, say),
            end_of_main(),
            permanents(A, "Leyline of Sanctity", n),
        ];
        played(true, cards, ops)
    };
    clean(&begins(Say::Yes, 1));
    clean(&begins(Say::No, 0));
}

/// "Cast fused Wear // Tear" is the spell with both halves, in the player's action, among the
/// ways to cast the card, and on the stack.
#[test]
fn a_fused_spell_by_its_name() {
    let both = || {
        vec![
            Target::Name("Sol Ring".into()),
            Target::Name("Glorious Anthem".into()),
        ]
    };
    let o = played(
        true,
        &[
            (A, Hand, "Wear // Tear", 1),
            (A, Battlefield, "Plateau", 3),
            (B, Battlefield, "Sol Ring", 1),
            (B, Battlefield, "Glorious Anthem", 1),
            (B, Hand, "Counterspell", 1),
            (B, Battlefield, "Island", 2),
        ],
        vec![
            cast(A, "fused Wear // Tear", both()),
            main_phase(
                B,
                Act::Cast {
                    card: "Counterspell".into(),
                    how: None,
                    targets: vec![Target::Name("Cast fused Wear // Tear".into())],
                    when: Some(When::OnStack("Cast fused Wear // Tear".into())),
                },
            ),
            end_of_main(),
            permanents(B, "Glorious Anthem", 1),
            graveyard(B, "Counterspell", 1),
            graveyard(A, "Wear // Tear", 1),
        ],
    );
    clean(&o);
}

/// A creature card that can be cast only as its Adventure isn't castable by its own name.
#[test]
fn a_card_castable_only_as_its_adventure() {
    let can = |spell: &str, yes: bool| {
        main_phase(
            A,
            Act::Check(Check::Playable {
                seat: A,
                text: spell.into(),
                is: yes,
            }),
        )
    };
    let cards = &[
        (A, Hand, "Brazen Borrower", 1),
        (A, Battlefield, "Island", 2),
        (B, Battlefield, "Grizzly Bears", 1),
    ];
    let o = played(
        true,
        cards,
        vec![
            can("Cast Brazen Borrower", false),
            can("Cast Petty Theft", true),
            end_of_main(),
        ],
    );
    clean(&o);
    let creature = cast(A, "Brazen Borrower", vec![]);
    let o = played(true, cards, vec![creature, end_of_main(), life(A, 20)]);
    fails(&o, "can't cast Brazen Borrower");
}

/// Paying a cost once "and not again" is one answer though it couldn't be paid again.
#[test]
fn a_cost_paid_as_often_as_it_can_be() {
    let cards = &[
        (A, Hand, "Everflowing Chalice", 1),
        (A, Battlefield, "Island", 2),
    ];
    let choice = |say| says(A, Queue::Choice, say);
    let ops = vec![
        cast(A, "Everflowing Chalice", vec![]),
        choice(Say::Yes),
        choice(Say::No),
        end_of_main(),
        permanents(A, "Everflowing Chalice", 1),
    ];
    clean(&played(true, cards, ops));
}

/// Saying yes to a spell to cast from the graveyard casts the one there is, though what
/// comes next declines the spell's target.
#[test]
fn a_yes_isnt_undone_by_a_later_no() {
    let o = played(
        true,
        &[
            (A, Battlefield, "Diviner of Mist", 1),
            (A, Graveyard, "Opt", 1),
        ],
        vec![
            Op::Do {
                seat: A,
                turn: 1,
                step: Step::DeclareAttackers,
                act: Act::Attack {
                    attacker: "Diviner of Mist".into(),
                    defender: Some(Target::Player(B)),
                },
            },
            says(A, Queue::Choice, Say::Yes),
            says(A, Queue::Target, Say::Stop),
            run(1, Step::EndOfCombat),
            Op::Check(Check::Exile {
                owner: Some(A),
                name: Some("Opt".into()),
                n: 1,
            }),
        ],
    );
    assert_eq!(o.failures, Vec::<String>::new());
}

/// "Plot {2}{G}" pays the cost it names, of two; "Suspend 5" is of a card with just that.
#[test]
fn an_ability_by_its_cost_or_its_number() {
    let tapped = |name: &str, n| {
        Op::Check(Check::Tapped {
            seat: Some(A),
            name: name.into(),
            tapped: true,
            n,
        })
    };
    for (cost, lands) in [("Plot {1}{G}", 2), ("Plot {2}{G}", 3)] {
        let plot = Act::Activate {
            source: None,
            ability: cost.into(),
            mana: false,
            targets: vec![],
            when: None,
        };
        let o = played(
            true,
            &[
                (A, Battlefield, "Fblthp, Lost on the Range", 1),
                (A, Library, "Beastbond Outcaster", 1),
                (A, Battlefield, "Forest", 3),
            ],
            vec![main_phase(A, plot), end_of_main(), tapped("Forest", lands)],
        );
        clean(&o);
    }
    let can = |text: &str, is: bool| {
        let text = text.into();
        main_phase(A, Act::Check(Check::Playable { seat: A, text, is }))
    };
    let o = played(
        true,
        &[
            (A, Hand, "Durkwood Baloth", 1),
            (A, Battlefield, "Forest", 1),
        ],
        vec![
            can("Suspend 5", true),
            can("Suspend 3", false),
            end_of_main(),
        ],
    );
    clean(&o);
}

fn play_land(card: &str) -> Op {
    main_phase(A, Act::PlayLand { card: card.into() })
}

fn activate(ability: &str) -> Op {
    let ability = ability.into();
    let (source, mana, targets, when) = (None, false, vec![], None);
    main_phase(
        A,
        Act::Activate {
            source,
            ability,
            mana,
            targets,
            when,
        },
    )
}

fn wait() -> Op {
    main_phase(A, Act::WaitStack { one: false })
}

/// A land is played with the face the action names, a face-down card in exile by what its
/// player knows it to be. Off the battlefield a card has only its front face's name.
#[test]
fn a_land_by_the_face_that_is_played() {
    let o = played(
        true,
        &[
            (A, Hand, "Barkchannel Pathway", 1),
            (A, Graveyard, "Branchloft Pathway", 1),
            (A, Graveyard, "Fire // Ice", 1),
        ],
        vec![
            play_land("Tidechannel Pathway"),
            end_of_main(),
            permanents(A, "Tidechannel Pathway", 1),
            graveyard(A, "Branchloft Pathway", 1),
            graveyard(A, "Branchloft Pathway // Boulderloft Pathway", 1),
            graveyard(A, "Boulderloft Pathway", 0),
            // (A split card has both its names.)
            graveyard(A, "Ice", 1),
        ],
    );
    clean(&o);
    let o = played(
        true,
        &[
            (A, Hand, "Decadent Dragon", 1),
            (A, Battlefield, "Swamp", 3),
            (B, Library, "Forest", 1),
        ],
        vec![
            cast(A, "Expensive Taste", vec![Target::Player(B)]),
            wait(),
            play_land("Forest"),
            end_of_main(),
            permanents(A, "Forest", 1),
        ],
    );
    clean(&o);
}

/// "{4}{U}: Unlock the right half." is of a Room whose right half costs that; a Room with
/// both doors unlocked is known by its whole name.
#[test]
fn a_room_by_its_doors() {
    let pool = "Bottomless Pool // Locker Room";
    let cards = &[(A, Hand, pool, 2), (A, Battlefield, "Island", 11)];
    let ops = vec![
        cast(A, "Locker Room", vec![]),
        wait(),
        cast(A, "Locker Room", vec![]),
        wait(),
        activate("{U}: Unlock the left half."),
        end_of_main(),
        permanents(A, pool, 1),
        permanents(A, "Locker Room", 1),
        permanents(A, "Bottomless Pool", 0),
    ];
    clean(&played(true, cards, ops));
    let ops = vec![
        cast(A, "Locker Room", vec![]),
        wait(),
        activate("{4}{U}: Unlock the right half."),
        end_of_main(),
        permanents(A, "Locker Room", 1),
    ];
    fails(&played(true, cards, ops), "can't activate {4}{U}");
}

/// "{T}:" is an ability that uses the stack if there is one, not a land's mana ability;
/// "without paying manacost" is the way to cast a spell for free.
#[test]
fn what_a_short_text_means() {
    let o = played(
        true,
        &[
            (A, Battlefield, "Forest", 1),
            (A, Battlefield, "Voltaic Visionary", 1),
        ],
        vec![activate("{T}:"), end_of_main(), life(A, 18)],
    );
    clean(&o);
    let untapped = Op::Check(Check::AllTapped {
        name: "Forest".into(),
        tapped: false,
    });
    let o = played(
        true,
        &[
            (A, Battlefield, "Forest", 2),
            (A, Battlefield, "Omniscience", 1),
            (A, Hand, "Grizzly Bears", 1),
        ],
        vec![
            cast(A, "Grizzly Bears", vec![]),
            says(A, Queue::Choice, pick("Without paying manacost: ")),
            end_of_main(),
            permanents(A, "Grizzly Bears", 1),
            untapped,
        ],
    );
    clean(&o);
}

/// "Yes, that one" answers a choice, not the question about targets before it that has an
/// answer of its own.
#[test]
fn a_yes_and_the_choice_after_it_belong_together() {
    let o = played(
        true,
        &[
            (A, Hand, "Bottomless Pool // Locker Room", 1),
            (A, Hand, "Clever Impersonator", 1),
            (A, Battlefield, "Island", 5),
            (A, Battlefield, "Memnite", 1),
            (A, Battlefield, "Ornithopter", 1),
        ],
        vec![
            cast(A, "Bottomless Pool", vec![]),
            says(A, Queue::Target, Say::Stop),
            wait(),
            cast(A, "Clever Impersonator", vec![]),
            says(A, Queue::Choice, Say::Yes),
            says(A, Queue::Choice, pick("Ornithopter")),
            end_of_main(),
            permanents(A, "Memnite", 1),
            permanents(A, "Ornithopter", 2),
        ],
    );
    clean(&o);
    // A target said for later isn't the choice's answer.
    let o = played(
        true,
        &[
            (A, Hand, "Clever Impersonator", 1),
            (A, Hand, "Unsummon", 1),
            (A, Battlefield, "Island", 5),
            (A, Battlefield, "Memnite", 1),
            (A, Battlefield, "Ornithopter", 1),
        ],
        vec![
            cast(A, "Clever Impersonator", vec![]),
            says(A, Queue::Choice, Say::Yes),
            says(A, Queue::Choice, pick("Ornithopter")),
            wait(),
            cast(A, "Unsummon", vec![]),
            says(A, Queue::Target, pick("Memnite")),
            end_of_main(),
            permanents(A, "Memnite", 0),
            permanents(A, "Ornithopter", 2),
        ],
    );
    clean(&o);
}

/// A player who says nothing casts what costs nothing, in a scenario that isn't strict. (Of
/// the cards that could pay a cost they choose none.)
#[test]
fn a_willing_player_casts_for_free() {
    let cards = &[
        (A, Battlefield, "Sunbird's Invocation", 1),
        (A, Battlefield, "Forest", 2),
        (A, Hand, "Grizzly Bears", 1),
        (A, Library, "Memnite", 1),
    ];
    let bears = || {
        vec![
            cast(A, "Grizzly Bears", vec![]),
            end_of_main(),
            permanents(A, "Memnite", 1),
        ]
    };
    assert_eq!(played(false, cards, bears()).failures, Vec::<String>::new());
    fails(
        &played(true, cards, bears()),
        "permanents \"Memnite\": expected 1, got 0",
    );
}

/// The card to reveal as an additional cost, named at once, is a yes to revealing one.
#[test]
fn naming_the_card_to_reveal_is_revealing_it() {
    let o = played(
        true,
        &[
            (A, Hand, "Foul-Tongue Invocation", 1),
            (A, Hand, "Shivan Dragon", 1),
            (A, Battlefield, "Swamp", 3),
        ],
        vec![
            cast(A, "Foul-Tongue Invocation", vec![Target::Player(B)]),
            says(A, Queue::Choice, pick("Shivan Dragon")),
            end_of_main(),
            life(A, 24),
        ],
    );
    clean(&o);
}

/// A token may be called by its subtypes alone, as long as that isn't a card.
#[test]
fn a_token_by_its_kind() {
    let o = played(
        true,
        &[
            (A, Hand, "Dragon Fodder", 1),
            (A, Battlefield, "Mountain", 2),
        ],
        vec![
            cast(A, "Dragon Fodder", vec![]),
            end_of_main(),
            permanents(A, "Goblin Token", 2),
            permanents(A, "Goblin", 2),
            permanents(A, "Token", 0),
        ],
    );
    assert_eq!(o.failures, Vec::<String>::new());
}

fn mana(seat: Seat, ty: char, n: u32) -> Op {
    main_phase(seat, Act::Check(Check::Mana { seat, ty, n }))
}

fn tap_for_mana(ability: &str) -> Op {
    let (source, ability, targets, when) = (None, ability.into(), vec![], None);
    main_phase(
        A,
        Act::Activate {
            source,
            ability,
            mana: true,
            targets,
            when,
        },
    )
}

/// An ability that can't be activated isn't replaced by another one with the same cost:
/// Library of Alexandria draws only with seven cards in hand, whatever else {T} would do.
#[test]
fn an_ability_that_cant_be_activated_isnt_another_one() {
    let draw = "{T}: Draw a card";
    let can = |text: &str, is: bool| {
        let text = text.into();
        main_phase(A, Act::Check(Check::Playable { seat: A, text, is }))
    };
    let cards = |mountains| {
        [
            (A, Battlefield, "Library of Alexandria", 1),
            (A, Battlefield, "Swamp", 1),
            (A, Hand, "Mountain", mountains),
        ]
    };
    clean(&played(
        true,
        &cards(6),
        vec![can(draw, false), can("{T}: Add {B}", true), end_of_main()],
    ));
    fails(
        &played(true, &cards(6), vec![activate(draw), end_of_main()]),
        "can't activate {T}: Draw a card",
    );
    // With seven it's the one.
    let hand = Op::Check(Check::Hand {
        seat: A,
        name: None,
        n: 8,
    });
    clean(&played(
        true,
        &cards(7),
        vec![can(draw, true), activate(draw), end_of_main(), hand],
    ));
    // Nor is a Swamp tapped for {R}.
    fails(
        &played(
            true,
            &cards(0),
            vec![tap_for_mana("{T}: Add {R}"), end_of_main()],
        ),
        "never did (T1 PrecombatMain): activate {T}: Add {R}",
    );
    // One that only begins the same isn't taken for one that can't be activated either.
    let loot = "{T}: Draw a card, then discard a card";
    let mut cards = cards(7).to_vec();
    cards.push((A, Battlefield, "Merfolk Looter", 1));
    fails(
        &played(
            true,
            &cards,
            vec![activate(loot), wait(), activate(loot), end_of_main()],
        ),
        "can't activate {T}: Draw a card, then discard a card",
    );
}

/// The color of the mana: said with the action, for an ability that makes one or the other
/// (written as an ability for each), or by its name.
#[test]
fn which_mana_an_ability_makes() {
    let of_coast = |ability: &str, ty| {
        played(
            true,
            &[
                (A, Battlefield, "Forest", 1),
                (A, Battlefield, "Yavimaya Coast", 1),
            ],
            vec![
                tap_for_mana(ability),
                mana(A, ty, 1),
                end_of_main(),
                life(A, 19),
            ],
        )
    };
    clean(&of_coast(
        "{T}: Add {G}. {this} deals 1 damage to you.",
        'G',
    ));
    clean(&of_coast("{T}: Add {U}", 'U'));
    for (color, ty) in [("Blue", 'U'), ("Black", 'B'), ("Green", 'G')] {
        clean(&played(
            true,
            &[(A, Battlefield, "Birds of Paradise", 1)],
            vec![
                says(A, Queue::Choice, pick(color)),
                tap_for_mana("{T}: Add one mana of any color"),
                mana(A, ty, 1),
                end_of_main(),
            ],
        ));
    }
}

/// "None" answers the question it's queued for, though a later question's answer would fit
/// too: nothing is put into the graveyard by the surveil, and two Mountains are discarded.
#[test]
fn choosing_none_answers_its_question() {
    let two = Say::Pick(vec!["Mountain".into(), "Mountain".into()]);
    let o = played(
        true,
        &[
            (A, Hand, "Consider", 1),
            (A, Hand, "Careful Study", 1),
            (A, Battlefield, "Island", 2),
        ],
        vec![
            says(A, Queue::Target, Say::Stop),
            says(A, Queue::Choice, two),
            cast(A, "Consider", vec![]),
            wait(),
            main_phase(
                A,
                Act::Check(Check::Graveyard {
                    seat: A,
                    name: Some("Mountain".into()),
                    n: 0,
                }),
            ),
            cast(A, "Careful Study", vec![]),
            end_of_main(),
            graveyard(A, "Mountain", 2),
        ],
    );
    clean(&o);
}

/// CR 208.3: what isn't a creature has no power or toughness, only "0/0" says that.
#[test]
fn the_size_of_what_isnt_a_creature() {
    let size = |n| {
        let c = Check::PowerToughness {
            seat: A,
            name: "Smuggler's Copter".into(),
            power: n,
            toughness: n,
            among: Among::First,
            base: false,
        };
        let cards = &[(A, Battlefield, "Smuggler's Copter", 1)];
        played(true, cards, vec![end_of_main(), Op::Check(c)])
    };
    fails(&size(3), "expected 3/3, got [none (not a creature)]");
    clean(&size(0));
}

// How the runner reads answers meant for another engine's questions.

fn choice(say: Say) -> Op {
    says(A, Queue::Choice, say)
}

fn target(say: Say) -> Op {
    says(A, Queue::Target, say)
}

fn counters(name: &str, kind: &str, n: u32) -> Op {
    let (name, kind) = (name.into(), kind.into());
    Op::Check(Check::Counters {
        seat: None,
        name,
        kind,
        n,
    })
}

fn attack(attacker: &str) -> Op {
    Op::Do {
        seat: A,
        turn: 1,
        step: Step::DeclareAttackers,
        act: Act::Attack {
            attacker: attacker.into(),
            defender: Some(Target::Player(B)),
        },
    }
}

/// "None" for a target that had nothing to choose from, which isn't asked for here, isn't the
/// answer to the next one.
#[test]
fn none_for_a_target_that_isnt_asked_for() {
    let entry = |with: &[(Seat, Where, &str, u32)]| {
        let mut cards = vec![
            (A, Hand, "Explosive Entry", 1),
            (A, Battlefield, "Mountain", 2),
            (A, Battlefield, "Silvercoat Lion", 1),
        ];
        cards.extend(with);
        let ops = vec![
            cast(A, "Explosive Entry", vec![]),
            target(Say::Stop),
            target(pick("Silvercoat Lion")),
            end_of_main(),
            counters("Silvercoat Lion", "+1/+1", 1),
        ];
        played(true, &cards, ops)
    };
    clean(&entry(&[]));
    // (With an artifact it is asked.)
    clean(&entry(&[(B, Battlefield, "Memnite", 1)]));
}

/// Naming the creatures "you may choose ... and pay {2} for each of" is choosing to, and paying.
#[test]
fn naming_what_to_pay_for_is_paying() {
    let growth = |say: Option<Say>| {
        let cards = &[
            (A, Battlefield, "Feather, Radiant Arbiter", 1),
            (A, Battlefield, "Grizzly Bears", 1),
            (A, Battlefield, "Forest", 3),
            (A, Hand, "Giant Growth", 1),
        ];
        let feather = Target::Name("Feather, Radiant Arbiter".into());
        let mut ops = vec![cast(A, "Giant Growth", vec![feather])];
        ops.extend(say.map(target));
        ops.push(end_of_main());
        ops.push(Op::Check(Check::Tapped {
            name: "Forest".into(),
            tapped: true,
            seat: None,
            n: if ops.len() == 3 { 3 } else { 1 },
        }));
        played(true, cards, ops)
    };
    clean(&growth(Some(pick("Grizzly Bears"))));
    assert_eq!(growth(None).failures, Vec::<String>::new());
}

/// Whether to pay K'rrik's life for {B} is a yes or a no if the next answer is one.
#[test]
fn life_for_black_mana_is_a_yes_or_no() {
    for (say, left) in [(Say::Yes, 18), (Say::No, 20)] {
        let cards = &[
            (A, Battlefield, "K'rrik, Son of Yawgmoth", 1),
            (A, Battlefield, "Swamp", 1),
            (A, Hand, "Vampire of the Dire Moon", 1),
        ];
        let ops = vec![
            cast(A, "Vampire of the Dire Moon", vec![]),
            choice(say),
            end_of_main(),
            life(A, left),
        ];
        clean(&played(true, cards, ops));
    }
}

/// A coin flip whose result the scenario sets has no use for what a player calls: the next
/// answer stays for the next question.
#[test]
fn a_call_isnt_an_answer() {
    let cards = &[
        (A, Battlefield, "Mountain", 1),
        (A, Hand, "Stitch in Time", 1),
        (A, Battlefield, "Island", 2),
    ];
    let ops = vec![
        choice(Say::Coin(true)),
        cast(A, "Stitch in Time", vec![]),
        end_of_main(),
        graveyard(A, "Stitch in Time", 1),
    ];
    clean(&played(true, cards, ops));
}

/// The permanents a scenario starts with enter untapped, or tapped, as it says, for nothing.
#[test]
fn what_is_there_from_the_start_costs_nothing() {
    let cards = &[(A, Battlefield, "Steam Vents", 2)];
    let steam = |tapped, n| {
        Op::Check(Check::Tapped {
            name: "Steam Vents".into(),
            tapped,
            seat: None,
            n,
        })
    };
    clean(&played(
        true,
        cards,
        vec![end_of_main(), life(A, 20), steam(false, 2)],
    ));
}

/// A creature that has to block does so in a declaration that names only another.
#[test]
fn a_creature_that_has_to_block_isnt_named() {
    let cards = &[
        (A, Battlefield, "Prized Unicorn", 1),
        (B, Battlefield, "Grizzly Bears", 1),
        (B, Battlefield, "Memnite", 1),
    ];
    let block = Op::Do {
        seat: B,
        turn: 1,
        step: Step::DeclareBlockers,
        act: Act::Block {
            blocker: "Grizzly Bears".into(),
            attacker: "Prized Unicorn".into(),
        },
    };
    let ops = vec![
        attack("Prized Unicorn"),
        block,
        run(1, Step::EndOfCombat),
        life(B, 20),
        // (It takes both of them.)
        graveyard(A, "Prized Unicorn", 1),
    ];
    clean(&played(true, cards, ops));
}

/// A block where the rules allow none at all, so that nobody is asked, is one tried on purpose.
#[test]
fn a_block_by_a_creature_that_cant_is_left_open() {
    let cards = &[
        (A, Battlefield, "Azure Drake", 2),
        (B, Battlefield, "Grizzly Bears", 1),
    ];
    let block = Op::Do {
        seat: B,
        turn: 1,
        step: Step::DeclareBlockers,
        act: Act::Block {
            blocker: "Grizzly Bears".into(),
            attacker: "Azure Drake".into(),
        },
    };
    let ops = vec![
        attack("Azure Drake"),
        block,
        run(1, Step::EndOfCombat),
        life(B, 18),
    ];
    open(
        &played(true, cards, ops),
        Loose::Declaration,
        "Grizzly Bears",
    );
}

/// "Sacrifice X creatures": as many as are named.
#[test]
fn how_many_is_how_many_are_named() {
    let cards = &[
        (A, Battlefield, "Swamp", 4),
        (A, Battlefield, "Memnite", 1),
        (A, Battlefield, "Ornithopter", 1),
        (A, Battlefield, "Grizzly Bears", 1),
        (A, Hand, "Plumb the Forbidden", 1),
    ];
    let ops = vec![
        cast(A, "Plumb the Forbidden", vec![]),
        choice(Say::Pick(vec!["Memnite".into(), "Ornithopter".into()])),
        end_of_main(),
        life(A, 17),
        permanents(A, "Grizzly Bears", 1),
        graveyard(A, "Memnite", 1),
    ];
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
}

/// Copying without saying what: the object with the greatest mana value.
#[test]
fn what_is_copied_when_nothing_is_said() {
    let cards = &[
        (A, Battlefield, "Island", 4),
        (A, Battlefield, "Memnite", 1),
        (B, Battlefield, "Hill Giant", 1),
        (B, Battlefield, "Ornithopter", 1),
        (A, Hand, "Clone", 1),
        (A, Graveyard, "Shivan Dragon", 1),
    ];
    let ops = vec![
        cast(A, "Clone", vec![]),
        choice(Say::Yes),
        end_of_main(),
        permanents(A, "Hill Giant", 1),
    ];
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
}

const C: Seat = 2;

/// A creature that has to attack isn't named: whom it attacks is the next answer.
#[test]
fn whom_a_creature_that_has_to_attack_attacks() {
    let cards = &[(A, Battlefield, "Juggernaut", 1)];
    let ops = |who: &str| {
        vec![
            target(pick(who)),
            run(1, Step::EndOfCombat),
            life(B, if who == "Bob" { 15 } else { 20 }),
            life(C, if who == "Cid" { 15 } else { 20 }),
        ]
    };
    clean(&three(cards, ops("Bob")));
    clean(&three(cards, ops("Cid")));
}

/// "For each opponent, up to one target ... that player controls": none for an opponent with
/// nothing to choose from is passed over, as the question isn't asked.
#[test]
fn none_for_an_opponent_who_isnt_asked_about() {
    let cards = &[
        (A, Battlefield, "Plains", 4),
        (A, Hand, "King Solomon's Frogs", 1),
        (C, Battlefield, "Hill Giant", 1),
    ];
    let ops = vec![
        cast(A, "King Solomon's Frogs", vec![]),
        target(Say::Stop),
        target(pick("Hill Giant")),
        end_of_main(),
        permanents(C, "Hill Giant", 0),
    ];
    clean(&three(cards, ops));
}

/// "Memnite:1" is the second Memnite, whichever block is declared first.
#[test]
fn a_blocker_by_its_number() {
    let cards = &[
        (A, Battlefield, "Hill Giant", 1),
        (B, Battlefield, "Memnite", 3),
    ];
    let block = |i: u32| Op::Do {
        seat: B,
        turn: 1,
        step: Step::DeclareBlockers,
        act: Act::Block {
            blocker: format!("Memnite:{i}"),
            attacker: "Hill Giant".into(),
        },
    };
    let ops = vec![
        attack("Hill Giant"),
        block(0),
        block(1),
        block(2),
        run(1, Step::EndOfCombat),
        life(B, 20),
        graveyard(A, "Hill Giant", 1),
    ];
    clean(&played(true, cards, ops));
}

/// Each player's die results are their own, whoever rolls first.
#[test]
fn a_die_roll_is_the_players_own() {
    let cards = &[(A, Battlefield, "Chaos Dragon", 1)];
    let ops = vec![
        says(C, Queue::Choice, Say::Die(20)),
        says(B, Queue::Choice, Say::Die(3)),
        says(A, Queue::Choice, Say::Die(5)),
        target(pick("Bob")),
        run(1, Step::EndOfCombat),
        // (It can't attack Cid, who had the highest result.)
        life(B, 16),
        life(C, 20),
    ];
    clean(&three(cards, ops));
}

/// "No mode" for a triggered ability is said after the mode of the spell that triggers it.
#[test]
fn no_mode_is_an_answer() {
    let cards = &[
        (A, Battlefield, "Hullbreaker Horror", 1),
        (A, Battlefield, "Plateau", 2),
        (A, Hand, "Boros Charm", 1),
    ];
    let ops = vec![
        cast(A, "Boros Charm", vec![Target::Player(B)]),
        says(A, Queue::Mode, Say::Number(1)),
        says(A, Queue::Mode, Say::Stop),
        end_of_main(),
        life(B, 16),
        permanents(A, "Plateau", 2),
    ];
    clean(&played(true, cards, ops));
}

/// "{2}: Any player may", of a special action any player may take for that.
#[test]
fn what_any_player_may_pay_for() {
    let cards = &[
        (A, Battlefield, "Leonin Arbiter", 1),
        (B, Battlefield, "Forest", 2),
    ];
    let ops = vec![
        main_phase(
            B,
            Act::Activate {
                ability: "{2}: Any player may".into(),
                source: None,
                mana: false,
                targets: vec![],
                when: None,
            },
        ),
        end_of_main(),
        Op::Check(Check::AllTapped {
            name: "Forest".into(),
            tapped: true,
        }),
    ];
    clean(&played(true, cards, ops));
}

/// Players attack the one to their left alone, where the game says so.
#[test]
fn a_table_where_only_the_left_is_attacked() {
    let cards = &[(A, Battlefield, "Hill Giant", 1)];
    let to = |who: Seat| Op::Do {
        seat: A,
        turn: 1,
        step: Step::DeclareAttackers,
        act: Act::Attack {
            attacker: "Hill Giant".into(),
            defender: Some(Target::Player(who)),
        },
    };
    let names = ["Ann", "Bob", "Cid"];
    let table = || Table {
        attack: Attack::Left,
        ..Table::default()
    };
    let ops = |who| vec![to(who), run(1, Step::EndOfCombat), life(who, 17)];
    clean(&played_at(table(), &names, true, cards, ops(B)));
    let o = played_at(table(), &names, true, cards, ops(C));
    fails(&o, "life");
}

/// A commander is cast from the command zone.
#[test]
fn a_commander_from_the_command_zone() {
    let table = Table {
        commander: true,
        ..Table::default()
    };
    let cards = &[
        (A, Where::Command, "Isamaru, Hound of Konda", 1),
        (A, Battlefield, "Plains", 1),
    ];
    let ops = vec![
        cast(A, "Isamaru, Hound of Konda", vec![]),
        end_of_main(),
        permanents(A, "Isamaru, Hound of Konda", 1),
    ];
    clean(&played_at(table, &["Ann", "Bob"], true, cards, ops));
}

/// How much mana of each color, asked color by color.
#[test]
fn an_amount_of_each_color() {
    let cards = &[(A, Battlefield, "Forest", 2), (A, Hand, "Manamorphose", 1)];
    let amounts = |v: &[i64]| -> Vec<Op> {
        let mut ops = vec![cast(A, "Manamorphose", vec![])];
        ops.extend(v.iter().map(|n| choice(Say::Number(*n))));
        ops.push(main_phase(A, Act::WaitStack { one: false }));
        ops
    };
    let mut ops = amounts(&[0, 0, 2]);
    ops.extend([choice(Say::Stop), mana(A, 'B', 2), end_of_main()]);
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
    let mut ops = amounts(&[0, 0, 0, 1, 1]);
    ops.extend([mana(A, 'R', 1), mana(A, 'G', 1), end_of_main()]);
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
}

/// Of several lands with the mana ability an action names, the one with nothing else taps
/// first: the others may have more to do.
#[test]
fn mana_comes_from_the_simplest_land() {
    let cards = &[
        (A, Battlefield, "Arena of Glory", 1),
        (A, Battlefield, "Mountain", 1),
    ];
    let tap = |ability: &str| {
        let (source, ability) = (None, ability.into());
        let (mana, targets, when) = (true, vec![], None);
        let act = Act::Activate {
            source,
            ability,
            mana,
            targets,
            when,
        };
        main_phase(A, act)
    };
    let ops = vec![
        tap("{T}: Add {R}"),
        tap("{R}, {T}, Exert"),
        mana(A, 'R', 2),
        end_of_main(),
    ];
    clean(&played(true, cards, ops));
}

/// Saying no to a cost is saying no to what the ability offers instead ("Counter target black
/// spell unless its controller pays {B} or {3}."), and a later yes is for a later question.
#[test]
fn a_no_is_for_the_whole_choice() {
    let cards = &[
        (A, Battlefield, "Thrull Wizard", 1),
        (A, Battlefield, "Swamp", 9),
        (A, Hand, "Banehound", 1),
        (A, Hand, "Mind Raker", 1),
        (B, Where::Exile, "Llanowar Elves", 1),
    ];
    let mut wizard = activate("{1}{B}");
    if let Op::Do { act, .. } = &mut wizard {
        if let Act::Activate { targets, .. } = act {
            targets.push(Target::Name("Banehound".into()));
        }
    }
    let ops = vec![
        cast(A, "Banehound", vec![]),
        wizard,
        choice(Say::No),
        main_phase(A, Act::WaitStack { one: false }),
        cast(A, "Mind Raker", vec![]),
        choice(Say::Yes),
        says(A, Queue::Target, pick("Llanowar Elves")),
        end_of_main(),
        permanents(A, "Banehound", 0),
        permanents(A, "Mind Raker", 1),
    ];
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
}

// What a scenario expects to be refused.

fn refused(what: Forbidden) -> Op {
    Op::Refused(Refused { seat: None, what })
}

fn in_hand(seat: Seat, name: &str, n: u32) -> Op {
    let name = Some(name.into());
    Op::Check(Check::Hand { seat, name, n })
}

/// What the scenario says is illegal must be, for the action or the answer it says: what isn't
/// refused is a failure, and so is a refusal nobody expected.
#[test]
fn what_is_expected_to_be_refused() {
    let act = || refused(Forbidden::Act("Cast Lightning Bolt".into()));
    let bare = &[(A, Hand, "Lightning Bolt", 1)];
    let ops = || vec![bolt(), end_of_main(), act(), life(B, 20)];
    clean(&played(true, bare, ops()));
    // (With a Mountain it isn't refused.)
    fails(&played(true, BOLT, ops()), "didn't refuse");
    let other = refused(Forbidden::Act("Cast Shock".into()));
    let o = played(true, bare, vec![bolt(), end_of_main(), other, life(B, 20)]);
    fails(&o, "can't cast Lightning Bolt");
    fails(&o, "didn't refuse");
}

/// A spell with a target it can't have is as if it had never been begun.
#[test]
fn a_target_that_is_expected_to_be_refused() {
    let cards = &[
        (A, Hand, "Doom Blade", 1),
        (A, Battlefield, "Swamp", 2),
        (B, Battlefield, "Walking Corpse", 1),
        (B, Battlefield, "Grizzly Bears", 1),
    ];
    let on = |name: &str| cast(A, "Doom Blade", vec![Target::Name(name.into())]);
    let act = || refused(Forbidden::Act("Cast Doom Blade".into()));
    let ops = vec![
        on("Walking Corpse"),
        end_of_main(),
        act(),
        in_hand(A, "Doom Blade", 1),
    ];
    clean(&played(true, cards, ops));
    let ops = vec![on("Grizzly Bears"), end_of_main(), act()];
    fails(&played(true, cards, ops), "didn't refuse");
    // (The same given as an answer.)
    let ops = vec![
        cast(A, "Doom Blade", vec![]),
        target(pick("Walking Corpse")),
        end_of_main(),
        act(),
        in_hand(A, "Doom Blade", 1),
    ];
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
}

/// An X that can't be paid, and a mode that can't be chosen.
#[test]
fn an_answer_that_is_expected_to_be_refused() {
    let x = |n| {
        vec![
            cast(A, "Blaze", vec![Target::Player(B)]),
            choice(Say::Number(n)),
            end_of_main(),
            refused(Forbidden::Act("Cast Blaze".into())),
            life(B, 20),
            in_hand(A, "Blaze", 1),
        ]
    };
    let cards = &[(A, Hand, "Blaze", 1), (A, Battlefield, "Mountain", 3)];
    clean(&played(true, cards, x(3)));
    fails(&played(true, cards, x(2)), "didn't refuse");
}

/// What isn't there isn't refused: a card the player doesn't have (or not where it could ever be
/// cast from), an ability of nothing of theirs, a target that is nothing.
#[test]
fn what_isnt_there_isnt_refused() {
    let act = |a: &str| refused(Forbidden::Act(a.into()));
    let bolts = |cards: &[(Seat, Where, &str, u32)]| {
        let ops = vec![bolt(), end_of_main(), act("Cast Lightning Bolt")];
        played(true, cards, ops)
    };
    fails(&bolts(&[]), "never came up");
    fails(&bolts(&[(A, Battlefield, "Mountain", 1)]), "never came up");
    // (On top of their library, if they see it there: Courser of Kruphix.)
    let top = (A, Library, "Lightning Bolt", 1);
    let courser = (A, Battlefield, "Courser of Kruphix", 1);
    fails(&bolts(&[top]), "never came up");
    clean(&bolts(&[top, courser]));
    fails(
        &bolts(&[top, (A, Library, "Mountain", 1), courser]),
        "never came up",
    );
    // (A creature that came this turn can't.)
    let text = "{T}: This creature deals 1 damage";
    let shoot = || {
        let when = None;
        let (source, mana, targets) = (None, false, vec![Target::Player(B)]);
        let ability = text.to_string();
        main_phase(
            A,
            Act::Activate {
                source,
                ability,
                mana,
                targets,
                when,
            },
        )
    };
    let shot = |before: Vec<Op>| {
        let cards = with(&[("Mountain", 3)], &[(A, Hand, "Prodigal Pyromancer", 1)]);
        let ops = [before, vec![shoot(), end_of_main(), act(text)]].concat();
        played(true, &cards, ops)
    };
    let pyromancer = || cast(A, "Prodigal Pyromancer", vec![]);
    clean(&shot(vec![pyromancer(), wait()]));
    // (While it's still on the stack, or in hand.)
    fails(&shot(vec![pyromancer()]), "never came up");
    fails(&shot(vec![]), "never came up");
    // (An ability that works in hand is there.)
    let bare = &[(A, Hand, "Barkhide Mauler", 1)];
    let cycle = vec![activate("Cycling {2}"), end_of_main(), act("Cycling {2}")];
    clean(&played(true, bare, cycle));
    // A target.
    let blade = |target: &str| {
        let cards = with(
            &[("Swamp", 2)],
            &[
                (A, Hand, "Doom Blade", 1),
                (B, Graveyard, "Hill Giant", 1),
                (B, Battlefield, "Grizzly Bears", 1),
            ],
        );
        let ops = vec![
            cast(A, "Doom Blade", vec![Target::Name(target.into())]),
            end_of_main(),
            act("Cast Doom Blade"),
        ];
        played(true, &cards, ops)
    };
    clean(&blade("Hill Giant"));
    fails(&blade("Walking Corpse"), "never came up");
}

/// Of the answers nobody asks for, only those that go with what is refused are as expected.
#[test]
fn what_goes_with_what_is_refused() {
    let cards = &[
        (A, Hand, "Doom Blade", 1),
        (B, Battlefield, "Grizzly Bears", 1),
    ];
    let act = || refused(Forbidden::Act("Cast Doom Blade".into()));
    let bears = || target(pick("Grizzly Bears"));
    let blade = || cast(A, "Doom Blade", vec![]);
    clean(&played(
        true,
        cards,
        vec![blade(), bears(), end_of_main(), act()],
    ));
    let o = played(true, cards, vec![bears(), blade(), end_of_main(), act()]);
    open(&o, Loose::Answer, "Grizzly Bears");
}

/// A choice is refused if the player had one to make and named what is there but can't be it: an
/// answer that is only left over isn't.
#[test]
fn a_choice_that_is_expected_to_be_refused() {
    // "You may sacrifice any number of creatures": one question, or two.
    let eats = |eater: &'static str, named: &[&str], what: Forbidden| {
        let lands = &[("Forest", 1), ("Mountain", 2)];
        let it = &[(A, Hand, eater, 1), (A, Battlefield, "Memnite", 1)];
        let mut ops = vec![cast(A, eater, vec![]), choice(Say::Yes)];
        ops.extend(named.iter().map(|n| target(pick(n))));
        ops.extend([end_of_main(), refused(what), permanents(A, eater, 1)]);
        played(true, &with(lands, it), ops)
    };
    let slime = |named: &str, what: Forbidden| eats("Gluttonous Slime", &[named], what);
    let it = |name: &str| Forbidden::Choice(Some(name.into()));
    clean(&slime("Forest", it("Forest")));
    clean(&slime("Forest", Forbidden::Choice(None)));
    clean(&slime("Forest", Forbidden::Anything));
    fails(&slime("Memnite", it("Memnite")), "didn't refuse");
    fails(&slime("Hill Giant", it("Hill Giant")), "never came up");
    fails(&slime("Hill Giant", Forbidden::Anything), "never came up");
    // (The second time nobody asked.)
    let twice = eats("Gluttonous Slime", &["Memnite"; 2], it("Memnite"));
    fails(&twice, "never came up");
    let hellion = |named: &str| eats("Devouring Hellion", &[named], it(named));
    clean(&hellion("Forest"));
    fails(&hellion("Memnite"), "didn't refuse");
    fails(&hellion("Hill Giant"), "never came up");
    // No question at all.
    let ops = vec![
        cast(A, "Memnite", vec![]),
        choice(pick("Forest")),
        end_of_main(),
        refused(Forbidden::Anything),
    ];
    let cards = &[(A, Hand, "Memnite", 1), (A, Battlefield, "Forest", 1)];
    fails(&played(true, cards, ops), "never came up");
    // How many, where it can only be one.
    let move_it = |n| {
        let cards = with(
            &[("Island", 1)],
            &[
                (A, Battlefield, "Goldberry, River-Daughter", 1),
                (A, Battlefield, "Memnite", 1),
            ],
        );
        let (name, kind) = ("Goldberry, River-Daughter".into(), "charge".into());
        let ops = vec![
            main_phase(A, Act::AddCounters { name, kind, n: 1 }),
            activate("{U}, {T}: Move one or more"),
            target(pick("Memnite")),
            choice(Say::Number(n)),
            end_of_main(),
            refused(Forbidden::Anything),
        ];
        played(true, &cards, ops)
    };
    clean(&move_it(0));
    fails(&move_it(1), "didn't refuse");
}

/// A target among others, and one where there is none to choose ("up to one"): nobody asks for
/// that.
#[test]
fn a_target_that_isnt_among_them() {
    // "Exile up to one target nonland, nontoken permanent you don't control with mana value 4 or
    // less."
    let apparition = |theirs: &[&'static str], named: &str| {
        let mut cards = with(&[("Plains", 3)], &[(A, Hand, "Skyclave Apparition", 1)]);
        cards.extend(theirs.iter().map(|n| (B, Battlefield, *n, 1)));
        let ops = vec![
            cast(A, "Skyclave Apparition", vec![]),
            target(pick(named)),
            end_of_main(),
            refused(Forbidden::Choice(Some(named.into()))),
            permanents(A, "Skyclave Apparition", 1),
        ];
        played(true, &cards, ops)
    };
    for theirs in [&["Serra Angel"][..], &["Serra Angel", "Hill Giant"]] {
        clean(&apparition(theirs, "Serra Angel"));
        fails(&apparition(theirs, "Shivan Dragon"), "didn't refuse");
    }
    fails(&apparition(&["Hill Giant"], "Hill Giant"), "didn't refuse");
}

/// Whom a creature may not attack ("attacks a player other than you if able").
#[test]
fn an_attack_on_a_player_that_is_expected_to_be_refused() {
    let whom = |name: &str| {
        let cards = with(
            &[("Mountain", 5)],
            &[
                (A, Hand, "Maximum Carnage", 1),
                (B, Battlefield, "Hill Giant", 1),
            ],
        );
        let ops = vec![
            cast(A, "Maximum Carnage", vec![]),
            says(B, Queue::Target, pick(name)),
            run(2, Step::EndOfCombat),
            refused(Forbidden::Choice(Some(name.into()))),
        ];
        three(&cards, ops)
    };
    clean(&whom("Ann"));
    fails(&whom("Cid"), "didn't refuse");
}

/// An attack by what can't attack.
#[test]
fn an_attack_that_is_expected_to_be_refused() {
    let with = |name: &str| {
        let what = refused(Forbidden::Attack(name.into()));
        let ops = vec![attack(name), run(1, Step::EndOfCombat), what, life(B, 20)];
        played(true, &[(A, Battlefield, name, 1)], ops)
    };
    clean(&with("Wall of Stone"));
    fails(&with("Hill Giant"), "didn't refuse");
    // (A declaration is refused as a whole.)
    let block = |by: &str, attacker: &str| Op::Do {
        seat: B,
        turn: 1,
        step: Step::DeclareBlockers,
        act: Act::Block {
            blocker: by.into(),
            attacker: attacker.into(),
        },
    };
    let blocks = |by: &[&str]| {
        let attacker = "Underworld Cerberus";
        let mut ops = vec![attack(attacker)];
        ops.extend(by.iter().map(|n| block(n, attacker)));
        ops.extend([
            run(1, Step::EndOfCombat),
            refused(Forbidden::Block(attacker.into())),
            life(B, 14),
        ]);
        let of = |n: &'static str| (B, Battlefield, n, 1);
        let cards = &[
            (A, Battlefield, attacker, 1),
            of("Memnite"),
            of("Ornithopter"),
            of("Hill Giant"),
        ];
        played(true, cards, ops)
    };
    clean(&blocks(&["Memnite", "Ornithopter"]));
    let three = blocks(&["Memnite", "Ornithopter", "Hill Giant"]);
    fails(&three, "didn't refuse");
}

/// A player who has protection given as the target: what the spell would have done is left
/// open, and it isn't cast.
#[test]
fn a_player_who_cant_be_the_target_is_left_open() {
    let mut cards = BOLT.to_vec();
    cards.push((B, Battlefield, "Leyline of Sanctity", 1));
    let o = played(true, &cards, vec![bolt(), end_of_main(), life(B, 20)]);
    open(&o, Loose::Declaration, "can't target");
}

/// A face-down spell, or one cast for bestow, is so only if the scenario says it.
#[test]
fn another_way_to_cast_is_said() {
    let cards = &[
        (A, Hand, "Battering Craghorn", 1),
        (A, Battlefield, "Island", 3),
    ];
    let how = |how: Option<&str>| {
        let (card, how) = ("Battering Craghorn".into(), how.map(String::from));
        let (targets, when) = (vec![], None);
        main_phase(
            A,
            Act::Cast {
                card,
                how,
                targets,
                when,
            },
        )
    };
    let ops = |h| vec![how(h), end_of_main(), permanents(A, "", 1)];
    clean(&played(true, cards, ops(Some("Morph"))));
    fails(&played(true, cards, ops(None)), "can't cast");
}

// What else a scenario can set up and do.

/// Back to the beginning of the turn: what was done since isn't done again.
#[test]
fn a_turn_taken_back() {
    let back = Op::Do {
        seat: A,
        turn: 1,
        step: Step::PostcombatMain,
        act: Act::Rollback {
            turns: 0,
            then: vec![],
        },
    };
    let ops = vec![
        bolt(),
        back,
        run(1, Step::End),
        life(B, 20),
        in_hand(A, "Lightning Bolt", 1),
    ];
    clean(&played(true, BOLT, ops));
}

/// The plane the players are on from the start ("Red spells you cast cost {1} less to cast").
#[test]
fn a_plane_from_the_start() {
    let giant = |plane: bool| {
        let mut cards = vec![(A, Hand, "Hill Giant", 1), (A, Battlefield, "Mountain", 3)];
        cards.extend(plane.then_some((A, Where::Plane, "Feeding Grounds", 1)));
        let ops = vec![
            cast(A, "Hill Giant", vec![]),
            end_of_main(),
            permanents(A, "Hill Giant", 1),
        ];
        played(true, &cards, ops)
    };
    clean(&giant(true));
    fails(&giant(false), "can't cast Hill Giant");
}

/// How many abilities of a kind, by keyword or by text.
#[test]
fn how_many_abilities() {
    let cards = &[
        (A, Battlefield, "Silvercoat Lion", 1),
        (A, Battlefield, "Fervor", 2),
    ];
    let has = |ability: &str, n| {
        let (name, ability) = ("Silvercoat Lion".into(), ability.into());
        let c = Op::Check(Check::Abilities {
            seat: A,
            name,
            ability,
            n,
        });
        played(true, cards, vec![end_of_main(), c])
    };
    clean(&has("Haste", 2));
    fails(&has("Haste", 1), "Haste");
    clean(&has("Flying", 0));
}

/// A text with its period is the whole ability, without it the beginning of one. (One that is
/// quoted within a sentence has no period.)
#[test]
fn an_ability_by_its_text() {
    let has = |name: &str, ability: &str, n| {
        let cards = &[
            (A, Battlefield, "Yavimaya Coast", 1),
            (A, Battlefield, "Vraska, Betrayal's Sting", 1),
            (B, Battlefield, "Silvercoat Lion", 1),
        ];
        let lion = vec![Target::Name("Silvercoat Lion".into())];
        let (ability, when) = (ability.into(), None);
        let (source, mana) = (None, false);
        let treasure = Act::Activate {
            source,
            ability: "-2: Target creature becomes".into(),
            mana,
            targets: lion,
            when,
        };
        let seat = if name == "Silvercoat Lion" { B } else { A };
        let c = Op::Check(Check::Abilities {
            seat,
            name: name.into(),
            ability,
            n,
        });
        played(true, cards, vec![main_phase(A, treasure), end_of_main(), c])
    };
    clean(&has("Yavimaya Coast", "\"{T}: Add {C}.", 1));
    clean(&has("Yavimaya Coast", "\"{T}: Add {G}", 1));
    clean(&has("Yavimaya Coast", "\"{T}: Add {G}.", 0));
    let treasure = "\"{T}, Sacrifice this artifact: Add one mana of any color.";
    clean(&has("Silvercoat Lion", treasure, 1));
    clean(&has("Yavimaya Coast", treasure, 0));
}

/// A commander that is the color its player chooses before the game is the one the deck needs,
/// with nothing said about it (903.5c).
#[test]
fn what_is_chosen_before_the_game() {
    let table = Table {
        commander: true,
        ..Table::default()
    };
    let piper = "The Prismatic Piper";
    let cards = &[
        (A, Where::Command, piper, 1),
        (A, Battlefield, "Mountain", 5),
    ];
    let color = |colors: &str| {
        let (name, colors) = (piper.into(), colors.into());
        let (seat, has) = (A, true);
        vec![
            cast(A, piper, vec![]),
            end_of_main(),
            Op::Check(Check::Color {
                seat,
                name,
                colors,
                has,
            }),
        ]
    };
    let at = |colors| played_at(table.clone(), &["Ann", "Bob"], true, cards, color(colors));
    clean(&at("R"));
    fails(&at("W"), "colors");
}

/// A companion is revealed from the sideboard, and put into its player's hand by name.
#[test]
fn a_companion() {
    let lurrus = "Lurrus of the Dream-Den";
    let cards = with(&[("Mountain", 3)], &[(A, Where::Sideboard, lurrus, 1)]);
    let ops = vec![
        choice(Say::Yes),
        activate("Companion"),
        end_of_main(),
        in_hand(A, lurrus, 1),
    ];
    clean(&played(true, &cards, ops));
}

// More answers meant for another engine's questions.

/// Creatures and lands for `n` of each of these mana costs.
fn lands(names: &[(&'static str, u32)]) -> Vec<(Seat, Where, &'static str, u32)> {
    names
        .iter()
        .map(|(l, n)| (A, Battlefield, *l, *n))
        .collect()
}

/// Cards with these lands.
fn with(
    l: &[(&'static str, u32)],
    cards: &[(Seat, Where, &'static str, u32)],
) -> Vec<(Seat, Where, &'static str, u32)> {
    let mut v = lands(l);
    v.extend(cards);
    v
}

/// A "no" to a kicker cost that can't be paid, which isn't asked about here.
#[test]
fn a_kicker_that_cant_be_paid() {
    let cards = |green: u32| {
        with(
            &[("Island", 3), ("Plains", 3), ("Forest", green)],
            &[(A, Hand, "Sunscape Battlemage", 1)],
        )
    };
    let ops = || {
        vec![
            cast(A, "Sunscape Battlemage", vec![]),
            choice(Say::No),
            choice(Say::Yes),
            end_of_main(),
            Op::Check(Check::Hand {
                seat: A,
                name: None,
                n: 2,
            }),
        ]
    };
    clean(&played(true, &cards(0), ops()));
    clean(&played(true, &cards(2), ops()));
}

/// Players with nothing said about it take all the cards they may look for, and sacrifice
/// what is worth least.
#[test]
fn what_a_player_takes_and_gives() {
    let cards = with(
        &[("Plains", 2)],
        &[
            (A, Hand, "Squadron Hawk", 1),
            (A, Library, "Squadron Hawk", 3),
        ],
    );
    let ops = vec![
        cast(A, "Squadron Hawk", vec![]),
        end_of_main(),
        in_hand(A, "Squadron Hawk", 3),
    ];
    assert_eq!(played(false, &cards, ops).failures, Vec::<String>::new());
    let cards = &[
        (A, Battlefield, "Hill Giant", 1),
        (A, Battlefield, "Viscera Seer", 1),
        (A, Battlefield, "Memnite", 1),
    ];
    let ops = vec![
        activate("Sacrifice a creature"),
        end_of_main(),
        graveyard(A, "Memnite", 1),
    ];
    assert_eq!(played(false, cards, ops).failures, Vec::<String>::new());
}

/// Combat damage nothing is said about: lethal damage to each blocker in turn, as if nothing
/// else dealt any, and the rest to the player with trample, otherwise to the first.
#[test]
fn combat_damage_with_nothing_said() {
    let block = |attacker: &str, blocker: &str| Op::Do {
        seat: B,
        turn: 1,
        step: Step::DeclareBlockers,
        act: Act::Block {
            blocker: blocker.into(),
            attacker: attacker.into(),
        },
    };
    // A 4/4 blocks a 6/4 and a 1/1, both with trample: 2 get through, not 3.
    let giant = "Two-Headed Giant of Foriys";
    let cards = &[
        (A, Battlefield, "Yavimaya Wurm", 1),
        (A, Battlefield, "Charging Badger", 1),
        (B, Battlefield, giant, 1),
    ];
    let ops = vec![
        attack("Yavimaya Wurm"),
        attack("Charging Badger"),
        block("Yavimaya Wurm", giant),
        block("Charging Badger", giant),
        run(1, Step::CombatDamage),
        life(B, 18),
    ];
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
    // 3 damage to two 0/4 Walls: 3 to the one that blocked first. (To two 1/1s: 2 and 1.)
    let cards = &[
        (A, Battlefield, "Hill Giant", 1),
        (B, Battlefield, "Wall of Stone", 1),
        (B, Battlefield, "Wall of Air", 1),
    ];
    let hurt = |name: &str, n| {
        let (seat, name) = (B, name.into());
        Op::Check(Check::Damage { seat, name, n })
    };
    let ops = vec![
        attack("Hill Giant"),
        block("Hill Giant", "Wall of Air"),
        block("Hill Giant", "Wall of Stone"),
        run(1, Step::CombatDamage),
        hurt("Wall of Air", 3),
        hurt("Wall of Stone", 0),
    ];
    assert_eq!(played(true, cards, ops).failures, Vec::<String>::new());
}

/// Damage divided with nothing said: among as many as may be chosen, lethal damage to each in
/// turn.
#[test]
fn damage_divided_with_nothing_said() {
    let cards = with(
        &[("Mountain", 4), ("Forest", 3)],
        &[
            (A, Hand, "Dragonlord Atarka", 1),
            (B, Battlefield, "Grizzly Bears", 3),
        ],
    );
    let ops = vec![
        cast(A, "Dragonlord Atarka", vec![]),
        end_of_main(),
        permanents(B, "Grizzly Bears", 1),
    ];
    assert_eq!(played(false, &cards, ops).failures, Vec::<String>::new());
}

/// With nothing said, a creature becomes a copy of the card with the greatest mana value.
#[test]
fn which_card_to_become_a_copy_of() {
    let cards = with(
        &[("Island", 2), ("Swamp", 1)],
        &[
            (A, Battlefield, "Dimir Doppelganger", 1),
            (A, Graveyard, "Grizzly Bears", 1),
            (A, Graveyard, "Hill Giant", 1),
            (B, Graveyard, "Memnite", 1),
        ],
    );
    let ops = vec![
        activate("{1}{U}{B}: Exile target"),
        end_of_main(),
        permanents(A, "Hill Giant", 1),
    ];
    assert_eq!(played(false, &cards, ops).failures, Vec::<String>::new());
}

/// X is the mana value of the card named for "discard a card with mana value X".
#[test]
fn x_by_the_card_to_discard() {
    let cards = with(
        &[("Forest", 4)],
        &[
            (A, Battlefield, "Knollspine Invocation", 1),
            (A, Hand, "Hill Giant", 1),
            (A, Hand, "Grizzly Bears", 1),
        ],
    );
    let ops = vec![
        activate("{X}, Discard"),
        choice(pick("Grizzly Bears")),
        target(Say::Pick(vec!["Bob".into()])),
        end_of_main(),
        life(B, 18),
        graveyard(A, "Grizzly Bears", 1),
    ];
    assert_eq!(played(true, &cards, ops).failures, Vec::<String>::new());
}

/// The cards to craft with are targets for another engine.
#[test]
fn what_to_craft_with() {
    let cards = with(
        &[("Forest", 5)],
        &[
            (A, Battlefield, "Paleontologist's Pick-Axe", 1),
            (A, Battlefield, "Grizzly Bears", 1),
            (A, Battlefield, "Hill Giant", 1),
            (A, Battlefield, "Silvercoat Lion", 1),
        ],
    );
    let both = Say::Pick(vec!["Grizzly Bears".into(), "Hill Giant".into()]);
    let ops = vec![
        activate("Craft"),
        target(both),
        target(pick("Silvercoat Lion")),
        choice(pick("Hill Giant")),
        end_of_main(),
        permanents(A, "Hill Giant", 1),
        permanents(A, "Silvercoat Lion", 0),
        Op::Check(Check::Exile {
            owner: Some(A),
            name: Some("Hill Giant".into()),
            n: 1,
        }),
    ];
    clean(&played(true, &cards, ops));
}

/// The same one by one, if that many are needed.
#[test]
fn what_to_craft_with_one_by_one() {
    let cards = with(
        &[("Swamp", 6)],
        &[
            (A, Battlefield, "Visage of Dread", 1),
            (A, Battlefield, "Silvercoat Lion", 1),
            (A, Battlefield, "Grizzly Bears", 1),
            (A, Battlefield, "Hill Giant", 1),
        ],
    );
    let ops = vec![
        activate("Craft"),
        target(pick("Hill Giant")),
        target(pick("Grizzly Bears")),
        end_of_main(),
        permanents(A, "Dread Osseosaur", 1),
        permanents(A, "Silvercoat Lion", 1),
        permanents(A, "Grizzly Bears", 0),
        permanents(A, "Hill Giant", 0),
    ];
    clean(&played(true, &cards, ops));
}

/// "Your library, hand, and/or graveyard": in the graveyard, no; in the hand, yes; that card.
#[test]
fn where_to_look_one_by_one() {
    let cards = with(
        &[("Plains", 3)],
        &[(A, Hand, "Runed Crown", 1), (A, Hand, "Rune of Might", 1)],
    );
    let ops = vec![
        cast(A, "Runed Crown", vec![]),
        choice(Say::No),
        choice(Say::Yes),
        choice(pick("Rune of Might")),
        end_of_main(),
        permanents(A, "Rune of Might", 1),
    ];
    clean(&played(true, &cards, ops));
}

/// The answer about a replacement effect comes after those about one that is named first.
#[test]
fn which_replacement_is_asked_about_first() {
    let cards = with(
        &[("Island", 2)],
        &[
            (A, Battlefield, "Inquisitor Eisenhorn", 1),
            (A, Battlefield, "Abundance", 1),
            (A, Hand, "Reach Through Mists", 1),
            (A, Library, "Opt", 1),
        ],
    );
    let ops = vec![
        cast(A, "Reach Through Mists", vec![]),
        choice(pick("Inquisitor Eisenhorn")),
        choice(Say::Yes),
        choice(Say::No),
        end_of_main(),
        in_hand(A, "Opt", 1),
        permanents(A, "Cherubael", 1),
    ];
    clean(&played(true, &cards, ops));
}

/// Yes to another cost than the usual one takes the first of several.
#[test]
fn yes_to_one_of_several_costs() {
    let cards = &[
        (A, Battlefield, "New Perspectives", 2),
        (A, Hand, "Island", 6),
        (A, Hand, "Akroma's Vengeance", 1),
    ];
    let ops = vec![
        activate("Cycling"),
        choice(Say::Yes),
        end_of_main(),
        graveyard(A, "Akroma's Vengeance", 1),
    ];
    clean(&played(true, cards, ops));
}

/// "Unless that player sacrifices a permanent or discards a card": whether to do either, then
/// whether the first.
#[test]
fn one_of_two_ways_out() {
    let cards = with(
        &[("Swamp", 3)],
        &[
            (A, Hand, "Torment of Hailfire", 1),
            (B, Battlefield, "Memnite", 1),
            (B, Hand, "Shock", 1),
        ],
    );
    let bob = |say| says(B, Queue::Choice, say);
    let ops = vec![
        cast(A, "Torment of Hailfire", vec![]),
        choice(Say::Number(1)),
        bob(Say::Yes),
        bob(Say::No),
        bob(pick("Shock")),
        end_of_main(),
        life(B, 20),
        permanents(B, "Memnite", 1),
        graveyard(B, "Shock", 1),
    ];
    clean(&played(true, &cards, ops));
}

/// The same answered one way at a time: a "yes" with no other answer of yes or no after it.
#[test]
fn two_ways_out_one_by_one() {
    let cards = with(
        &[("Swamp", 4)],
        &[
            (A, Hand, "Torment of Hailfire", 1),
            (B, Battlefield, "Memnite", 2),
            (B, Hand, "Shock", 1),
        ],
    );
    let bob = |say| says(B, Queue::Choice, say);
    let torment = |answers: Vec<Say>| {
        let mut ops = vec![
            cast(A, "Torment of Hailfire", vec![]),
            choice(Say::Number(2)),
        ];
        ops.extend(answers.into_iter().map(bob));
        ops.push(end_of_main());
        ops
    };
    let mut ops = torment(vec![Say::No, Say::Yes, Say::Yes, pick("Memnite")]);
    ops.extend([
        life(B, 17),
        permanents(B, "Memnite", 1),
        in_hand(B, "Shock", 1),
    ]);
    clean(&played(true, &cards, ops));
    let mut ops = torment(vec![Say::Yes, pick("Memnite"), Say::No, Say::Yes]);
    ops.extend([
        life(B, 20),
        permanents(B, "Memnite", 1),
        in_hand(B, "Shock", 0),
    ]);
    clean(&played(true, &cards, ops));
}

/// The type a card of two is cast as, with nothing said: not the one a later card needs.
#[test]
fn a_type_to_spare() {
    let cards = with(
        &[("Forest", 2)],
        &[
            (A, Battlefield, "Muldrotha, the Gravetide", 1),
            (A, Graveyard, "Ornithopter", 1),
            (A, Graveyard, "Jeweled Amulet", 1),
            (A, Graveyard, "Grizzly Bears", 1),
        ],
    );
    let two = |second: &str| {
        let ops = vec![
            cast(A, "Ornithopter", vec![]),
            wait(),
            cast(A, second, vec![]),
            end_of_main(),
            permanents(A, second, 1),
        ];
        played(true, &cards, ops)
    };
    clean(&two("Jeweled Amulet"));
    clean(&two("Grizzly Bears"));
}

/// Creatures tapped for convoke in two goes.
#[test]
fn convoke_in_two_goes() {
    let four = &[
        (A, Battlefield, "Hill Giant", 4),
        (A, Hand, "Stoke the Flames", 1),
    ];
    let mut ops = vec![
        cast(A, "Stoke the Flames", vec![Target::Player(B)]),
        target(pick("Hill Giant")),
        target(Say::Stop),
    ];
    ops.extend((0..3).map(|_| target(pick("Hill Giant"))));
    ops.extend([end_of_main(), life(B, 16)]);
    clean(&played(true, four, ops));
}

/// Of two cards by name to look for, the one named and no more.
#[test]
fn one_of_the_cards_to_look_for() {
    let cards = with(
        &[("Mountain", 1), ("Plains", 1)],
        &[
            (A, Hand, "Alpine Houndmaster", 1),
            (A, Library, "Alpine Watchdog", 1),
            (A, Library, "Igneous Cur", 1),
        ],
    );
    let ops = vec![
        cast(A, "Alpine Houndmaster", vec![]),
        choice(Say::Yes),
        target(pick("Igneous Cur")),
        target(Say::Stop),
        end_of_main(),
        in_hand(A, "Igneous Cur", 1),
        in_hand(A, "Alpine Watchdog", 0),
    ];
    assert_eq!(played(true, &cards, ops).failures, Vec::<String>::new());
}

/// "From your hand or the top card of your library": no to the hand is the top card.
#[test]
fn the_top_card_instead_of_one_in_hand() {
    let cards = with(
        &[("Forest", 1)],
        &[
            (A, Battlefield, "Eladamri, Korvecdal", 1),
            (A, Battlefield, "Memnite", 2),
            (A, Hand, "Hill Giant", 1),
            (A, Library, "Grizzly Bears", 1),
        ],
    );
    let ops = vec![
        activate("{G}, {T}"),
        choice(Say::No),
        end_of_main(),
        permanents(A, "Grizzly Bears", 1),
        in_hand(A, "Hill Giant", 1),
    ];
    clean(&played(true, &cards, ops));
}

/// The targets of a copy one by one: this one stays, that one changes.
#[test]
fn new_targets_one_by_one() {
    let cards = with(
        &[("Mountain", 4)],
        &[
            (A, Hand, "Arc Trail", 1),
            (A, Hand, "Reverberate", 1),
            (B, Battlefield, "Hill Giant", 1),
            (B, Battlefield, "Memnite", 1),
        ],
    );
    let copy = |said: [Say; 2], then: &[(&str, u32)]| {
        let mut ops = vec![
            cast(A, "Arc Trail", vec![]),
            target(Say::Pick(vec!["Bob".into()])),
            target(pick("Hill Giant")),
            cast(A, "Reverberate", vec![Target::Name("Arc Trail".into())]),
        ];
        ops.extend(said.map(choice));
        ops.push(target(pick("Memnite")));
        ops.push(end_of_main());
        ops.extend(then.iter().map(|(name, n)| permanents(B, name, *n)));
        played(true, &cards, ops)
    };
    let o = copy([Say::No, Say::Yes], &[("Memnite", 0), ("Hill Giant", 1)]);
    clean(&o);
}

/// "None", to a question about the order of the copies nobody asks, before whether the copy has
/// new targets.
#[test]
fn none_before_new_targets() {
    let cards = with(
        &[("Mountain", 3)],
        &[
            (A, Hand, "Lightning Bolt", 1),
            (A, Hand, "Reverberate", 1),
            (B, Battlefield, "Hill Giant", 1),
        ],
    );
    let ops = vec![
        bolt(),
        cast(
            A,
            "Reverberate",
            vec![Target::Name("Lightning Bolt".into())],
        ),
        choice(Say::Stop),
        choice(Say::Yes),
        target(pick("Hill Giant")),
        end_of_main(),
        life(B, 17),
        permanents(B, "Hill Giant", 0),
    ];
    clean(&played(true, &cards, ops));
}

/// How many counters of each kind: all of them, or so many of this and that.
#[test]
fn counters_of_each_kind() {
    let cards = with(
        &[("Plains", 3)],
        &[(A, Battlefield, "Tayam, Luminous Enigma", 1)],
    );
    let give = |kind: &str, n| {
        let (name, kind) = ("Tayam, Luminous Enigma".into(), kind.into());
        main_phase(A, Act::AddCounters { name, kind, n })
    };
    let ops = vec![
        give("charge", 2),
        give("+1/+1", 2),
        activate("{3}, Remove three counters"),
        choice(Say::Number(1)),
        choice(Say::Number(2)),
        end_of_main(),
        counters("Tayam, Luminous Enigma", "charge", 1),
        counters("Tayam, Luminous Enigma", "+1/+1", 0),
    ];
    assert_eq!(played(true, &cards, ops).failures, Vec::<String>::new());
    let cards = with(
        &[("Swamp", 1)],
        &[
            (A, Hand, "Price of Betrayal", 1),
            (B, Battlefield, "Grizzly Bears", 1),
        ],
    );
    let give = |kind: &str, n| {
        let (name, kind) = ("Grizzly Bears".into(), kind.into());
        main_phase(A, Act::AddCounters { name, kind, n })
    };
    let ops = vec![
        give("charge", 1),
        give("+1/+1", 3),
        cast(
            A,
            "Price of Betrayal",
            vec![Target::Name("Grizzly Bears".into())],
        ),
        choice(Say::Number(1)),
        choice(Say::Number(3)),
        end_of_main(),
        counters("Grizzly Bears", "+1/+1", 0),
        counters("Grizzly Bears", "charge", 0),
    ];
    clean(&played(true, &cards, ops));
}

/// "While the spell isn't on the stack": its ability still is (Journey to Nowhere's ruling:
/// the creature is exiled for good).
#[test]
fn a_spell_off_the_stack_and_its_ability_on_it() {
    let journey = "Journey to Nowhere";
    let cards = with(
        &[("Plains", 2), ("Island", 2)],
        &[
            (A, Hand, journey, 1),
            (A, Hand, "Boomerang", 1),
            (B, Battlefield, "Hill Giant", 1),
        ],
    );
    let boomerang = Act::Cast {
        card: "Boomerang".into(),
        how: None,
        targets: vec![Target::Name(journey.into())],
        when: Some(When::NotOnStack(journey.into())),
    };
    let ops = vec![
        cast(A, journey, vec![]),
        main_phase(A, boomerang),
        end_of_main(),
        permanents(B, "Hill Giant", 0),
        in_hand(A, journey, 1),
    ];
    clean(&played(true, &cards, ops));
}

/// A turn that an effect ends before the step the scenario stops at: the next turn's.
#[test]
fn a_turn_that_ends_early() {
    let cards = with(&[("Island", 6)], &[(A, Hand, "Time Stop", 1)]);
    let ops = vec![
        cast(A, "Time Stop", vec![]),
        run(1, Step::BeginningOfCombat),
        in_hand(B, "Mountain", 1),
        Op::Check(Check::Turn(2)),
    ];
    clean(&played(true, &cards, ops));
}

/// What gives the permission to cast a card, named before how it's cast.
#[test]
fn what_lets_a_card_be_cast() {
    let at = |turn, step, act| Op::Do {
        seat: A,
        turn,
        step,
        act,
    };
    let bears = Act::Cast {
        card: "Grizzly Bears".into(),
        how: None,
        targets: vec![],
        when: None,
    };
    let cards = with(
        &[("Swamp", 4)],
        &[
            (A, Hand, "Court of Locthwain", 1),
            (B, Library, "Grizzly Bears", 1),
            (B, Library, "Mountain", 1),
        ],
    );
    let pays = |how: &[&str], tapped: u32| {
        let mut ops = vec![
            cast(A, "Court of Locthwain", vec![]),
            at(3, Step::PrecombatMain, bears.clone()),
        ];
        ops.extend(how.iter().map(|h| choice(pick(h))));
        ops.extend([
            run(3, Step::PrecombatMain),
            permanents(A, "Grizzly Bears", 1),
            Op::Check(Check::Tapped {
                seat: Some(A),
                name: "Swamp".into(),
                tapped: true,
                n: tapped,
            }),
        ]);
        played(true, &cards, ops)
    };
    clean(&pays(&["Court"], 2));
    clean(&pays(&["Without paying manacost"], 0));
}

/// "Counter each unless its controller pays": about each of them, from the top of the stack.
#[test]
fn what_to_pay_for_from_the_top() {
    let cards = with(
        &[("Mountain", 9)],
        &[
            (A, Battlefield, "Guttersnipe", 1),
            (A, Hand, "Lightning Bolt", 1),
            (B, Battlefield, "Island", 3),
            (B, Hand, "Whirlwind Denial", 1),
        ],
    );
    let pays = |trigger: Say, spell: Say, left| {
        let ops = vec![
            bolt(),
            cast(B, "Whirlwind Denial", vec![]),
            choice(trigger),
            choice(spell),
            end_of_main(),
            life(B, left),
        ];
        clean(&played(true, &cards, ops));
    };
    pays(Say::Yes, Say::No, 18);
    pays(Say::No, Say::Yes, 17);
    pays(Say::No, Say::No, 20);
}

/// The first to be put on the stack, word for word before by its meaning, and with it the
/// others of the same text.
#[test]
fn the_triggers_of_a_text() {
    let cards = with(
        &[("Island", 3)],
        &[
            (A, Battlefield, "Panharmonicon", 1),
            (A, Hand, "Mulldrifter", 1),
        ],
    );
    let evoked = Act::Cast {
        card: "Mulldrifter".into(),
        how: Some("Evoke".into()),
        targets: vec![],
        when: None,
    };
    let ops = vec![
        main_phase(A, evoked),
        choice(pick("When this permanent enters")),
        end_of_main(),
        graveyard(A, "Mulldrifter", 1),
    ];
    let o = played(true, &cards, ops);
    clean(&o);
    let order = o.trace.iter().find(|t| t.contains("Order triggered"));
    assert!(
        order.is_some_and(|t| t.contains("Indices([2, 3, 0, 1])")),
        "{o:#?}"
    );
}

/// The only spell there is to cast is accepted with a yes; a target after it is another's.
#[test]
fn a_target_after_the_only_spell_to_cast() {
    let cards = with(
        &[("Island", 2), ("Swamp", 4), ("Mountain", 1)],
        &[
            (A, Hand, "Uldaros Theorix", 1),
            (A, Hand, "Lightning Bolt", 1),
            (A, Graveyard, "Gray Ogre", 1),
        ],
    );
    let ops = vec![
        cast(A, "Uldaros Theorix", vec![]),
        target(pick("Gray Ogre")),
        choice(Say::Yes),
        wait(),
        cast(A, "Lightning Bolt", vec![]),
        target(pick("Gray Ogre")),
        end_of_main(),
        permanents(A, "Gray Ogre", 0),
    ];
    clean(&played(true, &cards, ops));
}

/// What to keep, where the rest is sacrificed.
#[test]
fn what_to_keep() {
    let cards = with(
        &[("Plains", 2), ("Forest", 1)],
        &[(A, Hand, "Balance", 1), (B, Battlefield, "Swamp", 1)],
    );
    let ops = vec![
        cast(A, "Balance", vec![]),
        choice(pick("Forest")),
        end_of_main(),
        permanents(A, "Forest", 1),
        permanents(A, "Plains", 0),
    ];
    clean(&played(true, &cards, ops));
}

/// Cards to cast one after the other, and then no more.
#[test]
fn cards_cast_one_by_one() {
    let cards = &[
        (A, Battlefield, "Ashiok, Nightmare Muse", 1),
        (B, Where::Exile, "Lightning Bolt", 1),
        (B, Where::Exile, "Grizzly Bears", 1),
    ];
    let more = Act::AddCounters {
        name: "Ashiok, Nightmare Muse".into(),
        kind: "loyalty".into(),
        n: 5,
    };
    let ops = vec![
        main_phase(A, more),
        activate("-7"),
        choice(pick("Lightning Bolt")),
        choice(Say::Yes),
        target(Say::Pick(vec!["Bob".into()])),
        choice(Say::No),
        choice(Say::No),
        end_of_main(),
        life(B, 17),
        permanents(A, "Grizzly Bears", 0),
    ];
    clean(&played(true, cards, ops));
}
