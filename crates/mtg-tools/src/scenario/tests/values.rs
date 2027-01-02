//! Values of the game (`code.rs`): what is so passes, what isn't fails with what it is, and
//! what is so of anything is no check.

use super::*;
use crate::scenario::code::{Attr, Code, Expr, How, Of};

fn text(s: &str) -> Expr {
    Expr::Text(s.into())
}

fn there(name: &str, seat: Seat) -> Expr {
    Expr::Permanent(name.into(), Some(Box::new(Expr::Seat(seat))))
}

fn expect(e: Expr) -> Op {
    Op::Code(Code::Expect(e, String::new()))
}

fn each(of: Expr, how: How, by: Expr) -> Expr {
    Expr::Each {
        of: Box::new(of),
        var: "x".into(),
        how,
        by: Box::new(by),
    }
}

fn x() -> Expr {
    Expr::Var("x".into())
}

const BEARS: &[(Seat, Where, &str, u32)] = &[
    (A, Battlefield, "Grizzly Bears", 2),
    (A, Battlefield, "Glorious Anthem", 1),
    (B, Battlefield, "Bonesplitter", 1),
];

fn of_bears(e: Vec<Expr>) -> Outcome {
    let mut ops = vec![end_of_main()];
    ops.extend(e.into_iter().map(expect));
    played(true, BEARS, ops)
}

#[test]
fn a_permanent() {
    let bears = || there("Grizzly Bears", A);
    let creatures = each(
        Expr::Game(Of::Battlefield),
        How::Filter,
        x().of(Attr::Is("Creature".into())),
    );
    clean(&of_bears(vec![
        bears().of(Attr::Power).same(Expr::Int(3)),
        bears().of(Attr::BasePower).same(Expr::Int(2)),
        bears().of(Attr::Subtype("Bear".into())),
        bears().of(Attr::Tapped).negated(),
        bears().of(Attr::Controller).same(Expr::Seat(A)),
        bears().of(Attr::Name).same(text("Grizzly Bears")),
        bears().of(Attr::Colors).same(text("G")),
        bears().of(Attr::Plain),
        // (The second of two: another object than the first.)
        there("Grizzly Bears:1", A).of(Attr::Permanent),
        creatures.clone().of(Attr::Size).same(Expr::Int(2)),
        creatures.of(Attr::Contains(Box::new(bears()))),
        there("Bonesplitter", B)
            .of(Attr::AttachedTo)
            .same(Expr::Nothing),
    ]));
}

#[test]
fn what_is_not_so() {
    let bears = || there("Grizzly Bears", A);
    let o = of_bears(vec![bears().of(Attr::Power).same(Expr::Int(2))]);
    fails(&o, "expected 3, got 2");
    fails(&of_bears(vec![bears().of(Attr::Tapped)]), "not so");
    fails(
        &of_bears(vec![there("Shock", A).of(Attr::Tapped)]),
        "no permanent",
    );
    fails(
        &of_bears(vec![there("Grizzly Bears:2", A).of(Attr::Permanent)]),
        "no permanent",
    );
    // (Nothing has no power, whatever would be expected of it.)
    let on = there("Bonesplitter", B).of(Attr::AttachedTo);
    fails(
        &of_bears(vec![on.of(Attr::Power).same(Expr::Int(2)).negated()]),
        "of nothing",
    );
    let wrong = Op::Code(Code::Expect(
        bears().of(Attr::Name).same(text("Grizzly Bears")).negated(),
        "the name".into(),
    ));
    fails(
        &played(true, BEARS, vec![end_of_main(), wrong]),
        "the name: expected not",
    );
}

/// That nothing has a name no card has is no check.
#[test]
fn a_name_nothing_has() {
    let none = |n: &str| {
        each(
            Expr::Game(Of::Battlefield),
            How::Any,
            x().of(Attr::Name).same(text(n)),
        )
        .negated()
    };
    fails(&of_bears(vec![none("Grizly Bears")]), "nothing is checked");
    let so = Expr::Seat(A).of(Attr::Life).same(Expr::Int(20));
    let o = of_bears(vec![none("Grizly Bears"), so]);
    open(&o, Loose::Nothing, "Grizly Bears");
    fails(&of_bears(vec![none("Grizzly Bears")]), "not so");
}

/// What is kept at one time is as it was then; an object is followed.
#[test]
fn what_is_kept() {
    let kept = |n: &str| Expr::Var(n.into());
    let keep = |n: &str, e: Expr| Op::Code(Code::Keep(n.into(), e));
    let life = || Expr::Seat(B).of(Attr::Life);
    let ops = |now: i64| {
        vec![
            run(1, Step::Upkeep),
            keep("life", life()),
            keep("bolt", Expr::Seat(A).of(Attr::Hand).of(Attr::First)),
            bolt(),
            end_of_main(),
            expect(kept("life").same(Expr::Int(20))),
            expect(life().same(Expr::Int(now))),
            expect(kept("bolt").of(Attr::Zone).same(text("graveyard"))),
        ]
    };
    clean(&played(true, BOLT, ops(17)));
    fails(&played(true, BOLT, ops(20)), "expected 17, got 20");
}

/// Steps at a time of the game, for a player: a count by a loop.
#[test]
fn code_at_a_step() {
    let code = |n: i64| {
        let count = || Expr::Var("n".into());
        let more = Expr::Math('+', Box::new(count()), Box::new(Expr::Int(1)));
        vec![
            Code::Keep("n".into(), Expr::Int(0)),
            Code::Each {
                of: Expr::Game(Of::Battlefield),
                var: "x".into(),
                body: vec![
                    Code::If(
                        x().of(Attr::Is("Enchantment".into())),
                        vec![Code::Continue],
                        vec![],
                    ),
                    Code::Keep("n".into(), more),
                ],
            },
            Code::Expect(count().same(Expr::Int(n)), "how many".into()),
            Code::Check(Check::Life(A, 20)),
        ]
    };
    let at = |n: i64| vec![main_phase(B, Act::Code(code(n))), end_of_main()];
    clean(&played(true, BEARS, at(3)));
    fails(&played(true, BEARS, at(4)), "how many: expected 3, got 4");
    let forever = Code::While {
        so: Expr::Bool(true),
        body: vec![],
        step: vec![],
    };
    let ops = vec![end_of_main(), Op::Code(forever)];
    fails(&played(true, BEARS, ops), "doesn't end");
}
