//! CR 707.9e: "Some replacement effects that generate copy effects include an exception that's
//! an additional effect ... If another copy effect is applied to that object after applying the
//! copy effect with that exception, the exception's effect doesn't happen." An effect that
//! creates a token that's a copy isn't such a replacement effect, so the counters it has the
//! token enter with stay (register `token-copys-counters-stay-under-a-later-copy-effect`).

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Littjara Mirrorlake ("Create a token that's a copy of target creature you control, except it
/// enters with an additional +1/+1 counter on it.") activated for `target`. Returns the token's
/// name, its +1/+1 counters, and its power and toughness.
fn mirrorlake_token(t: &mut TestGame, target: ObjectId) -> (String, u32, (i32, i32)) {
    supported("Littjara Mirrorlake");
    let lake = t.battlefield(P0, "Littjara Mirrorlake");
    t.lands(P0, "Forest", 2);
    t.lands(P0, "Island", 3);
    t.activate(P0, lake, 1, &[obj(target)]).unwrap();
    t.resolve_all();
    let tokens: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|o| t.g.obj(*o).is_token())
            .collect();
    assert_eq!(tokens.len(), 1, "{}", t.dump_log());
    let token = tokens[0];
    (
        t.obj_now(token).chars.name.to_string(),
        t.counters(token, "+1/+1"),
        t.pt(token),
    )
}

#[test]
fn a_token_copys_counter_stays_if_it_enters_as_essence_of_the_wild() {
    cr!("111.3", "614.12", "616.1c", "707.9e");
    interp!("token-copys-counters-stay-under-a-later-copy-effect");
    ruling!(
        "Essence of the Wild",
        "External abilities may still affect how a creature enters."
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P0, "Essence of the Wild");
    assert_eq!(
        mirrorlake_token(&mut t, giant),
        ("Essence of the Wild".to_string(), 1, (7, 7))
    );
}

/// The token is a copy of a Clone that copied nothing, whose ability it has as it enters (CR
/// 707.5): a copy effect applied to the token after its creator said what it would be.
#[test]
fn a_token_copy_of_a_clone_keeps_its_counter_whatever_it_copies() {
    cr!("111.3", "614.12", "707.5", "707.9e");
    interp!("token-copys-counters-stay-under-a-later-copy-effect");
    for (copies, expected) in [
        (true, ("Hill Giant".to_string(), 1, (4, 4))),
        (false, ("Clone".to_string(), 1, (1, 1))),
    ] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        let clone = t.battlefield(P0, "Clone");
        t.g.add_counters(obj(clone), "+1/+1", 1, None);
        let what: &[Entity] = if copies { &[obj(giant)] } else { &[] };
        t.answer_choose(P0, what);
        assert_eq!(mirrorlake_token(&mut t, clone), expected);
    }
}

/// Ochre Jelly says its token's counters in a sentence of their own: "The token enters with half
/// that many +1/+1 counters on it, rounded down."
#[test]
fn ochre_jellys_token_keeps_its_counters_as_essence_of_the_wild() {
    cr!("614.1c", "614.12", "616.1c", "707.9e");
    interp!("token-copys-counters-stay-under-a-later-copy-effect");
    supported("Ochre Jelly");
    let mut t = TestGame::new(2);
    let jelly = t.battlefield(P0, "Ochre Jelly");
    t.g.add_counters(obj(jelly), "+1/+1", 5, None);
    let essence = t.battlefield(P0, "Essence of the Wild");
    t.lands(P0, "Swamp", 3);
    cast_resolve(&mut t, P0, "Murder", &[obj(jelly)]);
    t.advance_to_step(Step::End);
    t.resolve_all();
    let token: Vec<ObjectId> = t
        .named_on_battlefield("Essence of the Wild")
        .into_iter()
        .filter(|o| *o != essence)
        .collect();
    assert_eq!(token.len(), 1);
    assert!(t.obj_now(token[0]).is_token());
    assert_eq!(t.counters(token[0], "+1/+1"), 2);
    assert_eq!(t.pt(token[0]), (8, 8));
}
