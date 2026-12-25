//! Small scenarios that show what the runner passes, what it fails and what it leaves open:
//! a pass must mean that everything was done and that something was checked.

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

/// Cards chosen one by one for the bottom of a library: the last one is the bottom card.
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
            says(A, Queue::Choice, pick(last)),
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
