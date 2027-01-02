//! CR 614.16: "if an effect would create one or more tokens" and "if an effect would put one or
//! more counters on a permanent" (Doubling Season) don't apply to what the cost of a spell or an
//! activated ability creates or puts, unless another replacement effect has changed it; "if one
//! or more tokens would be created" (Primal Vigor) applies to any. A cost that a resolving spell
//! or ability asks for (CR 118.12: "If you do", "unless", cumulative upkeep) is part of its
//! effect.
//!
//! No card legal in some format has tokens created as the cost of a spell or an activated
//! ability. The rulings that say what then happens are of B.O.B. (Bevy of Beebles), whose
//! loyalty costs create Beebles: "because such cards apply only to effects and not costs, you’d
//! still create only one Beeble", and "other cards like Primal Vigor don’t mention “effects.”"
//! (2020-02-29). Here an artifact made for the purpose has such a cost.

use crate::r600_common::{abilities, act, compile_def, gain, CB};
use crate::r609_common::replacement;
use crate::r614_audit_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::SpecialAction;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// "Create a 1/1 red Goblin creature token."
fn a_goblin() -> Effect {
    let text = "Create a 1/1 red Goblin creature token.";
    let def = compile_def("Goblin Call", "Sorcery", "{R}", text);
    match &abilities(&def)[0].kind {
        AbilityKind::Spell(s) => s.body.effect.clone(),
        other => panic!("{text} {other:?}"),
    }
}

/// "Create a token that's a copy of this artifact."
fn a_copy_of_itself() -> Effect {
    Effect::CreateTokenCopy {
        of: Sel::This,
        count: Value::c(1),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
        mods: vec![],
    }
}

/// The tokens P0 gets by activating "[`cost`]: You gain 1 life." of an artifact, with `with` on
/// the battlefield under P0's control. No replacement effect's order is asked for.
fn tokens_of_a_cost(cost: Effect, with: &[&str]) -> usize {
    let pays = Cost::free().with(CostPart::Effect(Box::new(cost)));
    let idol = CB::new("Test Idol")
        .artifact()
        .ability(act(pays, Body::effect(gain(1))))
        .build();
    let mut t = TestGame::new(2);
    for n in with {
        supported(n);
        t.battlefield(P0, n);
    }
    let idol = t.custom(P0, idol, Zone::Battlefield);
    t.set_step(P0, Step::PrecombatMain);
    let tokens = |t: &TestGame| {
        let all = t.g.battlefield.iter();
        all.filter(|o| t.g.obj(**o).is_token()).count()
    };
    t.activate(P0, idol, 0, &[]).unwrap();
    let made = tokens(&t);
    t.resolve_all();
    assert_eq!(t.life(P0), 21, "the cost was paid");
    assert_eq!(tokens(&t), made);
    made
}

#[test]
fn an_effect_that_asks_for_an_effect_doesnt_apply_to_tokens_created_as_a_cost() {
    cr!("614.16", "602.2b", "118.1");
    for with in [
        "Forest",
        "Doubling Season",
        "Parallel Lives",
        "Anointed Procession",
        "Selesnya Loft Gardens",
    ] {
        assert_eq!(tokens_of_a_cost(a_goblin(), &[with]), 1, "{with}");
        assert_eq!(tokens_of_a_cost(a_copy_of_itself(), &[with]), 1, "{with}");
    }
}

#[test]
fn an_effect_that_asks_only_for_tokens_applies_to_those_created_as_a_cost() {
    cr!("614.16", "602.2b", "614.1a");
    for with in ["Primal Vigor", "Mondrak, Glory Dominus"] {
        assert_eq!(tokens_of_a_cost(a_goblin(), &[with]), 2, "{with}");
        assert_eq!(tokens_of_a_cost(a_copy_of_itself(), &[with]), 2, "{with}");
    }
    // Ojer Taq, Deepest Foundation: creature tokens.
    let ojer = "Ojer Taq, Deepest Foundation";
    assert_eq!(tokens_of_a_cost(a_goblin(), &[ojer]), 3);
    assert_eq!(tokens_of_a_cost(a_copy_of_itself(), &[ojer]), 1);
}

#[test]
fn tokens_created_as_a_cost_are_an_effects_once_a_replacement_effect_changed_them() {
    cr!("614.16", "616.1f");
    interp!("counters-a-replacement-effect-changed-are-put-by-an-effect");
    for cost in [a_goblin(), a_copy_of_itself()] {
        let two = ["Doubling Season", "Primal Vigor"];
        assert_eq!(tokens_of_a_cost(cost.clone(), &two), 2 * 2);
        let three = ["Doubling Season", "Parallel Lives", "Primal Vigor"];
        assert_eq!(tokens_of_a_cost(cost, &three), 2 * 2 * 2);
    }
}

/// "They also apply if another replacement or prevention effect does so, even if the original
/// event being modified wasn’t itself an effect" (614.16): Kalitas, Traitor of Ghet's effect
/// creates the Zombie, though the creature died to pay a cost.
#[test]
fn a_token_a_replacement_effect_creates_for_an_event_of_a_cost_is_an_effects() {
    cr!("614.16", "609.1");
    // "If a nontoken creature an opponent controls would die, exile that card and create a 2/2
    // black Zombie creature token instead."
    for (name, zombies) in [("Forest", 1), ("Doubling Season", 2), ("Primal Vigor", 2)] {
        for card in ["Kalitas, Traitor of Ghet", "Viscera Seer", name] {
            supported(card);
        }
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let seer = t.battlefield(P1, "Viscera Seer");
        t.set_step(P1, Step::PrecombatMain);
        t.answer_choose(P1, &[obj(bears)]);
        t.activate(P1, seer, 0, &[]).unwrap();
        assert!(t.in_exile("Grizzly Bears"), "sacrificed to pay the cost");
        assert_eq!(t.named_on_battlefield("Zombie Token").len(), zombies);
    }
}

/// The Survivors P1 gets as P0 pays Varchild's War-Riders' first upkeep cost ("Cumulative
/// upkeep—Have an opponent create a 1/1 red Survivor creature token."), while P1 controls
/// `theirs` and P0 `ours`.
fn survivors(theirs: &[&str], ours: &[&str]) -> usize {
    supported("Varchild's War-Riders");
    let mut t = TestGame::new(2);
    for (p, names) in [(P1, theirs), (P0, ours)] {
        for n in names {
            supported(n);
            t.battlefield(p, n);
        }
    }
    let riders = t.battlefield(P0, "Varchild's War-Riders");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.on_battlefield(riders), "the cost was paid");
    let made = t.named_on_battlefield("Survivor Token");
    assert!(made.iter().all(|s| t.g.obj(*s).controller == P1));
    made.len()
}

/// "Then you may pay [cost] for each age counter on it. If you don’t, sacrifice it." (702.24a):
/// a cost inside the effect of the resolving ability (118.12).
#[test]
fn an_effect_creates_the_tokens_of_a_cumulative_upkeep() {
    cr!("614.16", "702.24a", "118.12");
    interp!("a-cost-a-resolving-ability-asks-for-is-part-of-its-effect");
    assert_eq!(survivors(&[], &[]), 1);
    assert_eq!(survivors(&["Doubling Season"], &[]), 2);
    assert_eq!(survivors(&["Parallel Lives"], &[]), 2);
    assert_eq!(survivors(&["Anointed Procession"], &[]), 2);
    assert_eq!(survivors(&[], &["Primal Vigor"]), 2);
    assert_eq!(survivors(&["Doubling Season"], &["Primal Vigor"]), 2 * 2);
    // "If an effect would create one or more tokens", under any player's control. Its other
    // effect doubles the age counter the upkeep ability puts, so the cost is paid twice.
    assert_eq!(survivors(&[], &["Selesnya Loft Gardens"]), 2 * 2);
    // Doubling Season's is about tokens under its controller's control.
    assert_eq!(survivors(&[], &["Parallel Lives"]), 1);
}

/// `play` with a Forest, then with Doubling Season, whose controller controls the permanent the
/// counters are put on too: `play` gives the number put, which is doubled.
fn an_effect_puts(n: u32, play: impl Fn(&str) -> u32) {
    assert_eq!(play("Forest"), n);
    assert_eq!(play("Doubling Season"), 2 * n);
}

#[test]
fn an_effect_puts_the_counters_of_a_cumulative_upkeep() {
    cr!("614.16", "702.24a", "118.12");
    interp!("a-cost-a-resolving-ability-asks-for-is-part-of-its-effect");
    // "Cumulative upkeep—Put a +1/+1 counter on a creature an opponent controls."
    supported("Sheltering Ancient");
    an_effect_puts(1, |with| {
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P0, "Sheltering Ancient");
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        plus_counters(&t, bears)
    });
    // "Cumulative upkeep—Put a -1/-1 counter on this creature." Doubling Season doubles the age
    // counter too, so the cost is paid twice.
    supported("Aboroth");
    for (with, n) in [("Forest", 1), ("Doubling Season", 2 * 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        let aboroth = t.battlefield(P0, "Aboroth");
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert_eq!(t.counters(aboroth, "-1/-1"), n, "{with}");
    }
}

#[test]
fn an_effect_puts_the_counters_put_to_keep_something_from_happening() {
    cr!("614.16", "118.12", "118.12a", "702.21a");
    interp!("a-cost-a-resolving-ability-asks-for-is-part-of-its-effect");
    // "Whenever a player puts a Swamp onto the battlefield, this enchantment deals 3 damage to
    // that player unless the player puts a -1/-1 counter on a creature they control."
    supported("Thelon's Chant");
    an_effect_puts(1, |with| {
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let giant = t.battlefield(P1, "Hill Giant");
        t.battlefield(P0, "Thelon's Chant");
        t.set_step(P1, Step::PrecombatMain);
        t.answer_yes(P1, true);
        let swamp = t.hand(P1, "Swamp");
        t.play_land(P1, swamp).unwrap();
        t.resolve_all();
        assert_eq!(t.life(P1), 20, "the cost was paid");
        t.counters(giant, "-1/-1")
    });
    // "Ward—Blight 2. (To blight 2, a player puts two -1/-1 counters on a creature they
    // control.)"
    supported("Auntie Ool, Cursewretch");
    an_effect_puts(2, |with| {
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let dreadmaw = t.battlefield(P1, "Colossal Dreadmaw");
        let auntie = t.battlefield(P0, "Auntie Ool, Cursewretch");
        t.set_step(P1, Step::PrecombatMain);
        t.answer_yes(P1, true);
        cast_resolve(&mut t, P1, "Shock", &[obj(auntie)]);
        assert_eq!(damage_on(&t, auntie), 2, "the cost was paid");
        t.counters(dreadmaw, "-1/-1")
    });
    // "At the beginning of your first main phase, you may blight 2. If you don't, you lose 3
    // life."
    supported("Gutsplitter Gang");
    an_effect_puts(2, |with| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        let gang = t.battlefield(P0, "Gutsplitter Gang");
        t.set_step(P0, Step::Draw);
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
        assert_eq!(t.life(P0), 20, "the cost was paid");
        t.counters(gang, "-1/-1")
    });
}

/// "Put a -1/-1 counter on a creature you control", as a cost.
fn a_minus_counter() -> Cost {
    let text = "Put a -1/-1 counter on a creature you control: You gain 1 life.";
    let relic = compile_def("Test Relic", "Artifact", "{1}", text);
    match &abilities(&relic)[0].kind {
        AbilityKind::Activated(a) => a.cost.clone(),
        other => panic!("{text} {other:?}"),
    }
}

/// "They also apply if another replacement or prevention effect does so" (614.16): the replacement
/// effect that asks for a cost as a permanent enters. No card has such a cost that puts counters
/// or creates tokens, so this land is made for it: "As this land enters, you may put a -1/-1
/// counter on a creature you control. If you don't, it enters tapped."
#[test]
fn a_replacement_effect_puts_the_counters_it_asks_for_as_a_land_enters() {
    cr!("614.16", "614.1c", "614.12a");
    let asks = Effect::PayOptional {
        who: PlayerRef::You,
        cost: a_minus_counter(),
        then: Box::new(Effect::Noop),
        otherwise: Box::new(Effect::EnterTapped),
    };
    let as_it_enters = replacement(
        ReplacementEvent::EntersBattlefield(Filter::Source),
        ReplacementAction::AsEnters(Box::new(asks)),
    );
    let field = CB::new("Blighted Field")
        .land()
        .ability(as_it_enters)
        .build();
    an_effect_puts(1, |with| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        let giant = t.battlefield(P0, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        t.answer_yes(P0, true);
        let field = t.custom(P0, field.clone(), Zone::Hand(P0));
        t.play_land(P0, field).unwrap();
        assert!(!is_tapped(&t, t.g.current(field)), "the cost was paid");
        t.counters(giant, "-1/-1")
    });
}

/// The cost of a spell isn't part of an effect, though its action is the same: "those counters are
/// put on as a cost, not as an effect" (Doubling Season's ruling, of a loyalty ability; an
/// activated ability's cost: `r122_counter_putters.rs`).
#[test]
fn no_effect_puts_the_counters_of_a_spells_cost() {
    cr!("614.16", "601.2h", "118.8");
    // "As an additional cost to cast this spell, you may blight 1. Destroy target creature with
    // mana value 2 or less. If this spell's additional cost was paid, you gain 2 life."
    supported("Requiting Hex");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Doubling Season");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_choose(P0, &[obj(giant)]);
    cast_resolve(&mut t, P0, "Requiting Hex", &[obj(bears)]);
    assert_eq!(t.life(P0), 22, "the cost was paid");
    assert_eq!(t.counters(giant, "-1/-1"), 1);
}

/// Nor is the cost of a special action, though an effect allows it: that effect is over. No card
/// has such a cost that puts counters or creates tokens, so this sorcery is made for it: "Until end
/// of turn, you may put a -1/-1 counter on a creature you control any time you could cast an
/// instant. If you do, you gain 1 life."
#[test]
fn no_effect_puts_the_counters_of_a_special_actions_cost() {
    cr!("614.16", "116.1", "116.2c");
    let offer = Effect::OfferSpecialAction {
        def: Box::new(SpecialActionDef {
            who: PlayerFilter::You,
            cost: a_minus_counter(),
            action: SpecialActionEffect::Effect(gain(1)),
            mana_timing: false,
        }),
        duration: Duration::EndOfTurn,
        repeatable: true,
    };
    let bargain = CB::new("Test Bargain")
        .sorcery()
        .cost("{0}")
        .spell(Body::effect(offer))
        .build();
    for with in ["Forest", "Doubling Season"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        let giant = t.battlefield(P0, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        let bargain = t.custom(P0, bargain.clone(), Zone::Hand(P0));
        t.cast(P0, bargain).go();
        t.resolve_all();
        assert_eq!(t.counters(giant, "-1/-1"), 0);
        t.g.turn.priority = Some(P0);
        let offered = |a: &Action| matches!(a, Action::Special(SpecialAction::Offer { .. }));
        let action = t.g.legal_actions(P0).into_iter().find(offered).unwrap();
        t.g.take_action(P0, action);
        assert_eq!(t.life(P0), 21, "the cost was paid");
        assert_eq!(t.counters(giant, "-1/-1"), 1, "{with}");
    }
}

/// "You may [do something]. If you do, ...": 118.12 calls the action a cost, but the resolving
/// ability's effect has the player do it.
#[test]
fn what_you_may_do_so_that_something_else_happens_is_an_effects() {
    cr!("614.16", "118.12", "609.1");
    interp!("a-cost-a-resolving-ability-asks-for-is-part-of-its-effect");
    // "Whenever this creature or another Ally you control enters, you may create a 2/2 green
    // Wolf creature token. If you do, put a +1/+1 counter on this creature."
    supported("Turntimber Ranger");
    for (name, n) in [("Forest", 1), ("Doubling Season", 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.answer_yes(P0, true);
        let ranger = t.enter(P0, "Turntimber Ranger");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Wolf Token").len(), n, "{name}");
        assert_eq!(plus_counters(&t, ranger), n as u32, "{name}");
    }
    // "Whenever you cast an instant or sorcery spell, you may put three +1/+1 counters on target
    // land you control. If you do, that land becomes a 0/0 Elemental creature with haste ..."
    supported("Noyan Dar, Roil Shaper");
    for (name, n) in [("Forest", 3), ("Doubling Season", 6)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.battlefield(P0, "Noyan Dar, Roil Shaper");
        let land = t.battlefield(P0, "Island");
        t.answer_targets(P0, &[obj(land)]);
        t.answer_yes(P0, true);
        cast_resolve(&mut t, P0, "Opt", &[]);
        assert_eq!(plus_counters(&t, land), n, "{name}");
    }
    // "When this enchantment enters, you may blight 1. If you do, create two 1/1 black and red
    // Goblin creature tokens."
    supported("Boggart Mischief");
    an_effect_puts(1, |with| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_yes(P0, true);
        t.enter(P0, "Boggart Mischief");
        t.resolve_all();
        t.counters(giant, "-1/-1")
    });
}

/// Library of Leng: "If an effect causes you to discard a card, discard it, but you may put it on
/// top of your library instead of into your graveyard." Matt Tabak of Wizards says so of these
/// two cards (Jan 29, 2026, https://bsky.app/profile/wotcmatt.bsky.social/post/3mdlgee3wrk27).
#[test]
fn library_of_leng_applies_to_what_lorehold_has_you_discard_to_draw_a_card() {
    cr!("118.12", "609.1", "702.94a");
    interp!("a-cost-a-resolving-ability-asks-for-is-part-of-its-effect");
    ruling!(
        "Library of Leng",
        "The ability applies any time a spell or ability has you discard as part of its effect."
    );
    supported("Library of Leng");
    // "Each instant and sorcery card in your hand has miracle {2}." and "At the beginning of
    // each opponent's upkeep, you may discard a card. If you do, draw a card."
    supported("Lorehold, the Historian");
    for leng in [false, true] {
        let mut t = TestGame::new(2);
        if leng {
            t.battlefield(P0, "Library of Leng");
        }
        t.battlefield(P0, "Lorehold, the Historian");
        t.lands(P0, "Mountain", 2);
        let shock = t.hand(P0, "Shock");
        t.answer_choose(P0, &[obj(shock)]);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        for _ in 0..5 {
            t.answer_yes(P0, true);
        }
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Shock"));
        // Put on top of the library, the Shock is the card drawn, the first this turn: P0 casts
        // it for its miracle cost.
        assert_eq!(t.life(P1), if leng { 18 } else { 20 }, "{leng}");
    }
}
