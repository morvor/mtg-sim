//! CR 707.10: a copy of a spell wasn't cast and no card represents it, but the decisions made for
//! the original, such as to pay an additional cost, are copied. What asks whether that cost was
//! paid, or whether the spell was kicked, finds that it was.

use crate::r601_audit_common::{add_mana, supported};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` casts the real card `name` with plenty of mana, paying its optional additional cost if `paid`.
fn cast(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    paid: bool,
    target: Option<Entity>,
) -> ObjectId {
    supported(name);
    let card = t.hand(p, name);
    for m in ManaType::ALL {
        add_mana(t, p, m, 6);
    }
    t.answer(p, DecisionKind::OptionalCost, Answer::Bool(paid));
    if let Some(e) = target {
        t.answer_targets(p, &[e]);
    }
    let spell = t.cast(p, card).go();
    t.clear_answers();
    spell
}

/// Ertai's Trickery: "Counter target spell if it was kicked."
#[test]
fn ertais_trickery_counters_a_copy_of_a_kicked_spell() {
    cr!("707.10", "702.33d");
    ruling!(
        "Burst Lightning",
        "If you copy a kicked spell on the stack, the copy is also kicked."
    );
    for kicked in [true, false] {
        let mut t = TestGame::new(2);
        let lightning = cast(&mut t, P0, "Burst Lightning", kicked, Some(P1.into()));
        cast(&mut t, P0, "Twincast", false, Some(lightning.into()));
        t.resolve();
        let copy = *t.g.stack.last().unwrap();
        assert_ne!(copy, lightning);
        cast(&mut t, P1, "Ertai's Trickery", false, Some(copy.into()));
        t.resolve();
        assert_eq!(t.g.stack.contains(&copy), !kicked, "kicked: {kicked}");
    }
}

/// Flowerfoot Swordmaster: the token that a copy of the spell becomes has offspring too, and its
/// "if its offspring cost was paid" looks at the cost paid for the original.
#[test]
fn a_copied_creature_spells_offspring_cost_was_paid() {
    cr!("707.10", "707.10f", "702.175a");
    for (paid, want) in [
        (true, vec![(1, 1), (1, 1), (1, 2), (1, 2)]),
        (false, vec![(1, 2), (1, 2)]),
    ] {
        let mut t = TestGame::new(2);
        let spell = cast(&mut t, P0, "Flowerfoot Swordmaster", paid, None);
        cast(&mut t, P0, "Double Major", false, Some(spell.into()));
        t.resolve_all();
        let mice = t.named_on_battlefield("Flowerfoot Swordmaster");
        let mut mice: Vec<(i32, i32)> = mice.iter().map(|m| t.pt(*m)).collect();
        mice.sort();
        assert_eq!(mice, want, "paid: {paid}");
    }
}

/// Fraying Sanity: "At the beginning of each end step, enchanted player mills X cards, where X is
/// the number of cards put into their graveyard from anywhere this turn." A copy of a spell is put
/// there as well, once it has resolved or is countered, and ceases to exist, but it's no card.
#[test]
fn fraying_sanity_doesnt_count_copies_of_spells() {
    cr!("108.2", "608.2n", "701.6a", "704.5e", "707.10");
    supported("Fraying Sanity");
    for countered in [false, true] {
        let mut t = TestGame::new(2);
        let curse = t.battlefield(P1, "Fraying Sanity");
        t.g.attach(curse, P0.into());
        let shock = cast(&mut t, P0, "Shock", false, Some(P1.into()));
        cast(&mut t, P0, "Twincast", false, Some(shock.into()));
        t.resolve();
        let copy = *t.g.stack.last().unwrap();
        assert_ne!(copy, shock);
        if countered {
            cast(&mut t, P1, "Counterspell", false, Some(copy.into()));
        }
        t.resolve_all();
        assert_eq!(t.life(P1), if countered { 18 } else { 16 });
        // Twincast and Shock.
        assert_eq!(t.graveyard_size(P0), 2);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.graveyard_size(P0), 4, "countered: {countered}");
    }
}
