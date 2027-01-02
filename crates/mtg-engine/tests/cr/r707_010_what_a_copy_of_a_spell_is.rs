//! CR 707.10: a copy of a spell wasn't cast and no card represents it, but the decisions made for
//! the original, such as to pay an additional cost, are copied. What asks whether that cost was
//! paid, or whether the spell was kicked, finds that it was.

use crate::r601_audit_common::{add_mana, supported};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` casts the real card `name` with plenty of mana, paying its optional additional cost if `paid`.
fn cast(t: &mut TestGame, p: PlayerId, name: &str, paid: bool, target: Option<Entity>) -> ObjectId {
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

/// Full Bore: "Target creature you control gets +3/+2 until end of turn. If that creature was cast
/// for its warp cost, it also gains trample and haste until end of turn." Double Major copied Bygone
/// Colossus's spell.
#[test]
fn a_copied_spell_was_cast_for_the_originals_warp_cost() {
    cr!("707.10", "707.10f", "702.185a");
    interp!("copied-spell-counts-as-cast-for-the-originals-costs");
    for warped in [true, false] {
        let mut t = TestGame::new(2);
        supported("Bygone Colossus");
        supported("Full Bore");
        let colossus = t.hand(P0, "Bygone Colossus");
        add_mana(&mut t, P0, ManaType::C, 9);
        let spell = if warped {
            let warp = CastMethod::Keyword(KeywordKind::Warp);
            t.cast(P0, colossus).method(warp).go()
        } else {
            t.cast(P0, colossus).go()
        };
        cast(&mut t, P0, "Double Major", false, Some(spell.into()));
        t.resolve();
        t.resolve();
        let token = t.named_on_battlefield("Bygone Colossus")[0];
        assert_eq!(t.g.obj(token).kind, ObjKind::Token);
        cast(&mut t, P0, "Full Bore", false, Some(token.into()));
        t.resolve();
        assert_eq!(t.pt(token), (12, 11));
        for k in [KeywordKind::Trample, KeywordKind::Haste] {
            let has = t.g.obj(token).chars.has_keyword(k);
            assert_eq!(has, warped, "{k:?}, warped: {warped}");
        }
    }
}

/// Uro, Titan of Nature's Wrath: "When Uro enters, sacrifice it unless it escaped." The card cast with
/// its escape ability stays. The token of the copy, which was cast from nowhere, doesn't.
#[test]
fn a_copied_spell_didnt_escape_as_the_original_did() {
    cr!("702.138b", "707.10", "707.10f");
    ruling!(
        "Uro, Titan of Nature's Wrath",
        "Uro's first ability causes you to sacrifice it if you didn't cast it"
    );
    interp!("a-copy-of-an-escaped-spell-didnt-escape");
    supported("Uro, Titan of Nature's Wrath");
    for escaped in [true, false] {
        let mut t = TestGame::new(2);
        for _ in 0..5 {
            t.graveyard(P0, "Wastes");
        }
        for _ in 0..3 {
            t.library_top(P0, "Wastes");
        }
        for m in ManaType::ALL {
            add_mana(&mut t, P0, m, 4);
        }
        let spell = if escaped {
            let uro = t.graveyard(P0, "Uro, Titan of Nature's Wrath");
            let escape = CastMethod::Keyword(KeywordKind::Escape);
            t.cast(P0, uro).method(escape).go()
        } else {
            let uro = t.hand(P0, "Uro, Titan of Nature's Wrath");
            t.cast(P0, uro).go()
        };
        cast(&mut t, P0, "Double Major", false, Some(spell.into()));
        t.resolve_all();
        let uros = t.named_on_battlefield("Uro, Titan of Nature's Wrath");
        assert_eq!(uros.len(), usize::from(escaped), "{escaped}");
        assert!(uros.iter().all(|u| !t.obj(*u).is_token()));
    }
}

/// Chorus of the Conclave: "As an additional cost to cast creature spells, you may pay any amount of
/// mana. If you do, that creature enters with that many additional +1/+1 counters on it."
#[test]
fn an_additional_cost_another_permanent_offered_was_paid_for_the_copy() {
    cr!("118.8", "707.10", "707.10f");
    ruling!(
        "Mendicant Core, Guidelight",
        "The copy remembers any decisions that were made for the original spell as it was cast, including values chosen for X in its mana cost and whether any alternative or additional costs were chosen."
    );
    supported("Chorus of the Conclave");
    supported("Memnite");
    for paid in [3, 0] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Chorus of the Conclave");
        let memnite = t.hand(P0, "Memnite");
        add_mana(&mut t, P0, ManaType::G, 3);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(paid));
        let spell = t.cast(P0, memnite).go();
        t.clear_answers();
        cast(&mut t, P0, "Double Major", false, Some(spell.into()));
        t.resolve_all();
        let memnites = t.named_on_battlefield("Memnite");
        assert_eq!(memnites.len(), 2);
        for m in memnites {
            assert_eq!(t.counters(m, "+1/+1") as i64, paid);
        }
    }
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3mh7gy4vv4s2g (Jess Dunks, Mar 16, 2026): the
/// token that a copy of a spell cast for its sneak cost becomes enters attacking as well. Splinter,
/// Hamato Yoshi has sneak {B}.
#[test]
fn a_copied_spell_was_cast_for_the_originals_sneak_cost() {
    cr!("702.190b", "707.10", "707.10f");
    interp!("copied-spell-counts-as-cast-for-the-originals-costs");
    supported("Splinter, Hamato Yoshi");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let splinter = t.hand(P0, "Splinter, Hamato Yoshi");
    let attack = vec![(bears, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    t.set_step(P0, Step::BeginningOfCombat);
    t.advance_to(P0, Step::DeclareBlockers);
    t.settle();
    add_mana(&mut t, P0, ManaType::B, 1);
    let sneak = CastMethod::Keyword(KeywordKind::Sneak);
    let spell = t.cast(P0, splinter).method(sneak).go();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    cast(&mut t, P0, "Double Major", false, Some(spell.into()));
    t.resolve();
    t.resolve();
    let token = t.named_on_battlefield("Splinter, Hamato Yoshi")[0];
    assert_eq!(t.g.obj(token).kind, ObjKind::Token);
    assert!(t.g.obj(token).tapped);
    let combat = t.g.combat.as_ref().unwrap();
    assert_eq!(combat.attack_target(token), Some(Entity::Player(P1)));
}

/// The same answer, on a copy of a Room spell: the token enters with the half unlocked that was cast.
/// Bottomless Pool: "When you unlock this door, return up to one target creature to its owner's hand."
#[test]
fn the_half_a_copied_room_spell_was_cast_as_is_unlocked() {
    cr!("707.10", "707.10f", "709.5d", "709.5h");
    interp!("copied-spell-counts-as-cast-for-the-originals-costs");
    supported("Bottomless Pool");
    supported("Lithoform Engine");
    for half in [0, 1] {
        let mut t = TestGame::new(2);
        let engine = t.battlefield(P0, "Lithoform Engine");
        let giant = t.battlefield(P1, "Hill Giant");
        let room = t.hand(P0, "Bottomless Pool");
        add_mana(&mut t, P0, ManaType::U, 5);
        let spell = t.cast(P0, room).method(CastMethod::Half(half)).go();
        add_mana(&mut t, P0, ManaType::C, 4);
        t.activate(P0, engine, 2, &[Entity::Object(spell)])
            .expect("activate Lithoform Engine");
        t.resolve();
        t.answer_targets(P0, &[giant.into()]);
        t.resolve();
        let token = *t.g.battlefield.last().unwrap();
        assert_eq!(t.g.obj(token).kind, ObjKind::Token);
        assert_eq!(rooms::unlocked(&t.g, token), [half == 0, half == 1]);
        // The unlocked door's ability, or the original spell.
        t.resolve();
        assert_eq!(t.on_battlefield(giant), half == 1);
    }
}
