//! Tokens one instruction creates enter at the same time: their relative timestamp order is
//! chosen by the active player (CR 613.7m).

use crate::r105_util::card_from_text;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Mirror Match: "For each creature attacking you ..., create a token that's a copy of that
/// creature and that's blocking that creature." All of them are created in one event, and each
/// blocks the creature it's a copy of.
#[test]
fn mirror_match_creates_its_tokens_at_once() {
    cr!("608.2f", "613.7m", "111.2");
    ruling!(
        "Mirror Match",
        "each of those tokens will enter the battlefield blocking the creature"
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let greeter = card_from_text(
        "Greeter",
        "",
        "Enchantment",
        None,
        "Whenever one or more creatures you control enter, you gain 5 life.",
    );
    t.custom(P1, greeter, Zone::Battlefield);
    t.battlefield(P1, "Soul Warden");
    let mirror = t.hand(P1, "Mirror Match");
    t.lands(P1, "Island", 6);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, P1.into()), (giant, P1.into())]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.cast(P1, mirror).go();
    t.resolve();
    t.g.recompute();
    let tokens = |t: &TestGame, name: &str| {
        let all = t.named_on_battlefield(name);
        all.into_iter()
            .find(|x| t.g.obj(*x).controller == P1)
            .unwrap()
    };
    let (b, g) = (tokens(&t, "Grizzly Bears"), tokens(&t, "Hill Giant"));
    let combat = t.g.combat.as_ref().unwrap();
    let blocks = |x: ObjectId, a: ObjectId| {
        combat
            .blockers
            .iter()
            .any(|k| k.id == x && k.blocking.contains(&a))
    };
    assert!(blocks(b, bears) && blocks(g, giant));
    assert!(!blocks(b, giant) && !blocks(g, bears));
    // One event: "whenever one or more other creatures ... enter" triggers once, Soul Warden
    // twice.
    let life = t.life(P1);
    t.resolve_all();
    assert_eq!(t.life(P1), life + 5 + 2, "{}", t.dump_log());
}
