//! CR 603.7: "sacrifice that token at the beginning of the next end step" after an ability
//! created tokens is about those tokens, whatever else the ability named (the target or the
//! permanent they copy), and an "unless you pay" in the delayed instruction is decided as the
//! delayed triggered ability resolves (CR 118.12a), not as it's created.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::ENERGY;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The tokens P0 controls.
fn tokens(t: &TestGame) -> Vec<ObjectId> {
    (t.g.battlefield.iter().copied())
        .filter(|id| t.obj_now(*id).is_token() && t.obj_now(*id).controller == P0)
        .collect()
}

/// How often P0 was asked a yes or no question (whether to pay).
fn asked_to_pay(t: &TestGame) -> usize {
    (t.asked().iter())
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// P0 attacks P1 with `attacker`, targeting `target` with the ability that triggers, which
/// resolves.
fn attack(t: &mut TestGame, attacker: ObjectId, target: ObjectId) {
    t.answer_targets(P0, &[obj(target)]);
    let a = vec![(attacker, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(a));
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

#[test]
fn satyas_token_is_sacrificed_unless_its_mana_value_is_paid_then() {
    // "Whenever Satya attacks, create a tapped and attacking token that's a copy of up to one
    // other target nontoken creature you control. You get {E}{E}. At the beginning of the next
    // end step, sacrifice that token unless you pay an amount of {E} equal to its mana value."
    cr!("603.7", "603.7c", "118.12a", "107.14");
    for (name, energy, pays) in [
        ("Grizzly Bears", 0, true),
        ("Grizzly Bears", 0, false),
        ("Hill Giant", 1, true),
        ("Hill Giant", 2, true),
    ] {
        let mut t = TestGame::new(2);
        let satya = t.battlefield(P0, "Satya, Aetherflux Genius");
        let copied = t.battlefield(P0, name);
        t.g.add_counters(Entity::Player(P0), ENERGY, energy, None);
        attack(&mut t, satya, copied);
        let token = tokens(&t)[0];
        assert_eq!(tokens(&t).len(), 1);
        let have = energy + 2;
        assert_eq!(t.g.player(P0).counter(ENERGY), have);
        assert_eq!(asked_to_pay(&t), 0, "not as the attack trigger resolves");
        t.answer_yes(P0, pays);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let cost = if name == "Hill Giant" { 4 } else { 2 };
        let paid = pays && have >= cost;
        assert_eq!(asked_to_pay(&t), usize::from(have >= cost));
        assert_eq!(t.on_battlefield(token), paid);
        assert!(t.on_battlefield(copied), "never the creature copied");
        let left = if paid { have - cost } else { have };
        assert_eq!(t.g.player(P0).counter(ENERGY), left);
    }
}

#[test]
fn ashlings_token_is_sacrificed_unless_the_mana_is_paid_then() {
    // "Whenever you sacrifice a nontoken Elemental, create a token that's a copy of it. The
    // token gains haste until end of turn. At the beginning of your next end step, sacrifice
    // it unless you pay {W}{U}{B}{R}{G}."
    cr!("603.7", "118.12a");
    for pays in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ashling, the Limitless");
        let air = t.battlefield(P0, "Air Elemental");
        for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            t.lands(P0, l, 1);
        }
        // On P1's turn: "your next end step" isn't this turn's.
        t.advance_to(P1, Step::PrecombatMain);
        t.g.sacrifice(air, P0);
        t.settle();
        t.resolve_all();
        let token = tokens(&t)[0];
        assert_eq!(t.obj_now(token).chars.name, "Air Elemental");
        t.advance_to(P1, Step::End);
        t.resolve_all();
        assert!(t.on_battlefield(token) && asked_to_pay(&t) == 0);
        t.answer_yes(P0, pays);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!((asked_to_pay(&t), t.on_battlefield(token)), (1, pays));
        let tapped = |l: &str| t.obj_now(t.named_on_battlefield(l)[0]).tapped;
        assert_eq!((tapped("Plains"), tapped("Swamp")), (pays, pays));
    }
}

#[test]
fn echoing_assaults_token_is_sacrificed_and_the_creature_it_copies_stays() {
    // "Whenever you attack a player, choose target nontoken creature that's attacking that
    // player. Create a token that's a copy of that creature, except it's 1/1. The token enters
    // tapped and attacking that player. Sacrifice it at the beginning of the next end step."
    cr!("603.7", "603.7c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Echoing Assault");
    let giant = t.battlefield(P0, "Hill Giant");
    attack(&mut t, giant, giant);
    let token = tokens(&t)[0];
    assert_eq!((t.pt(token), t.obj_now(token).tapped), ((1, 1), true));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(token) && t.on_battlefield(giant));
}

#[test]
fn firions_token_is_sacrificed_and_the_equipment_it_copies_stays() {
    // "Whenever a nontoken Equipment you control enters, create a token that's a copy of it,
    // except it has "This Equipment's equip abilities cost {2} less to activate." Sacrifice
    // that token at the beginning of the next upkeep."
    cr!("603.7", "603.7c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Firion, Wild Rose Warrior");
    let axe = t.enter(P0, "Bonesplitter");
    t.resolve_all();
    let token = tokens(&t)[0];
    assert_eq!(t.obj_now(token).chars.name, "Bonesplitter");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(token), "the next upkeep, not the end step");
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert!(!t.on_battlefield(token) && t.on_battlefield(axe));
}

#[test]
fn that_token_is_the_target_when_the_target_is_a_token() {
    // "At the beginning of your end step, create a token that's a copy of target token you
    // control. If that token is a Squirrel, instead create two tokens that are copies of it."
    cr!("608.2c");
    for (spell, name, copies) in [
        ("Chatter of the Squirrel", "Squirrel", 2),
        ("Call of the Herd", "Elephant", 1),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Hazel of the Rootbloom");
        t.lands(P0, "Forest", 3);
        let c = t.hand(P0, spell);
        t.cast(P0, c).go();
        t.resolve_all();
        let copied = tokens(&t)[0];
        t.answer_targets(P0, &[obj(copied)]);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let all = tokens(&t);
        assert_eq!(all.len(), 1 + copies, "{name}");
        assert!(all.iter().all(|id| t.obj_now(*id).chars.has_subtype(name)));
    }
}

#[test]
fn foggy_swamp_visions_tokens_are_sacrificed_at_your_next_end_step() {
    // "As an additional cost to cast this spell, waterbend {X}. Exile X target creature cards
    // from graveyards. For each creature card exiled this way, create a token that's a copy of
    // it. At the beginning of your next end step, sacrifice those tokens."
    cr!("603.7", "603.7c");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let giant = t.graveyard(P1, "Hill Giant");
    t.lands(P0, "Swamp", 5);
    let c = t.hand(P0, "Foggy Swamp Visions");
    t.cast(P0, c).x(2).targets(&[obj(bears), obj(giant)]).go();
    t.resolve_all();
    let mut names: Vec<String> = (tokens(&t).iter())
        .map(|id| t.obj_now(*id).chars.name.to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["Grizzly Bears", "Hill Giant"]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(tokens(&t).is_empty());
    assert!(t.in_exile("Grizzly Bears") && t.in_exile("Hill Giant"));
}
