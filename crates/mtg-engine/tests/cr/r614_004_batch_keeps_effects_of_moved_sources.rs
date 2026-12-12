//! The static replacement effects that exist as a simultaneous batch of events is proposed
//! (zone changes, damage, destructions, a check of state-based actions) apply to all its
//! events (CR 614.4, 614.6), also once an earlier event's replacement has carried out
//! instructions that moved their source (register
//! `replacing-instructions-run-as-the-effect-applies`: the instructions run as the effect
//! applies), and only those: not the effect of a permanent such instructions put onto the
//! battlefield, nor in a batch the instructions make. Found by nversion-replacement-3's
//! review in the comparison with the clean-room reference (corpus-deck games: two
//! Kalitases, two Anafenzas dying together): the engine exiled the first Kalitas before the
//! other events were offered, and its effect no longer reached the creatures dying with it;
//! damage and destructions by nversion-replacement-4 (Kill-Suit Cultist with Torbran,
//! Dralnu with Furnace of Rath), batches inside batches by its review.

use crate::r614_audit_common::{option_index, replacement_choices};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The spell or ability that destroyed `obj` this turn, for each time it was (`None`: a
/// state-based action, CR 704.5g).
fn destroyed_by(t: &TestGame, obj: ObjectId) -> Vec<Option<ObjectId>> {
    t.turn_events
        .iter()
        .filter_map(|e| match e {
            mtg_engine::events::Event::Destroyed { obj: o, cause, .. } if *o == obj => Some(*cause),
            _ => None,
        })
        .collect()
}

fn zombies(t: &TestGame, p: PlayerId) -> usize {
    t.named_on_battlefield("Zombie Token")
        .iter()
        .filter(|z| t.g.obj(**z).controller == p)
        .count()
}

#[test]
fn two_kalitases_dying_together_each_exile_the_other_players_creatures() {
    cr!("614.4", "614.6", "614.1a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Kalitas, Traitor of Ghet: "If a nontoken creature an opponent controls would die,
    // instead exile that card and create a 2/2 black Zombie creature token." Day of
    // Judgment destroys each player's Kalitas and Grizzly Bears at the same time: each
    // Kalitas's effect replaces the other player's creatures dying, the other Kalitas
    // included, whichever of the events is replaced first. (Before the fix, the Kalitas
    // offered first was exiled as the other's effect applied, so its own effect no longer
    // applied to the other player's creatures: they died, and its controller got no
    // Zombies.)
    for p0_first in [true, false] {
        let mut t = TestGame::new(2);
        let mut objs = Vec::new();
        for p in if p0_first { [P0, P1] } else { [P1, P0] } {
            objs.push(t.battlefield(p, "Kalitas, Traitor of Ghet"));
            objs.push(t.battlefield(p, "Grizzly Bears"));
        }
        t.lands(P0, "Plains", 4);
        let doj = t.hand(P0, "Day of Judgment");
        t.cast(P0, doj).go();
        t.resolve_all();
        for o in &objs {
            assert_eq!(t.zone(t.g.current(*o)), Zone::Exile, "p0_first={p0_first}");
        }
        assert_eq!(zombies(&t, P0), 2, "p0_first={p0_first}");
        assert_eq!(zombies(&t, P1), 2, "p0_first={p0_first}");
    }
}

/// P1 (active) casts Day of Judgment over P0's Kalitas and Grizzly Bears and P1's Kalitas
/// and Leyline of the Void; P0 answers its choices with `answers`.
fn kalitases_and_leyline(answers: &[usize]) -> TestGame {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Kalitas, Traitor of Ghet");
    t.battlefield(P1, "Leyline of the Void");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 4);
    for a in answers {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*a));
    }
    let doj = t.hand(P1, "Day of Judgment");
    t.cast(P1, doj).go();
    t.resolve_all();
    t
}

#[test]
fn a_kalitas_exiled_by_the_other_still_applies_to_the_creatures_dying_with_it() {
    cr!("614.4", "616.1", "616.1e");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P1's events are offered first (APNAP): P0's Kalitas replaces P1's Kalitas dying
    // (exile, and a Zombie for P0). P1's Kalitas existed as the event was proposed, so its
    // effect still applies to P0's creatures dying at the same time, as Leyline of the
    // Void's ("If a card would be put into an opponent's graveyard from anywhere, exile it
    // instead.") does: P0 chooses which one applies to each (CR 616.1).
    let t = kalitases_and_leyline(&[]);
    let asked = replacement_choices(&t);
    assert_eq!(asked.len(), 2, "{asked:?}");
    let opts = asked[0].1.clone();
    assert_eq!(asked[0].0, P0);
    let kalitas = option_index(&opts, "Kalitas");
    let leyline = option_index(&opts, "Leyline of the Void");
    // Kalitas's effect for both: P1 gets two Zombies.
    let t = kalitases_and_leyline(&[kalitas, kalitas]);
    assert_eq!(zombies(&t, P0), 1);
    assert_eq!(zombies(&t, P1), 2);
    // Leyline's for both: exiled, and no Zombie for P1.
    let t = kalitases_and_leyline(&[leyline, leyline]);
    assert_eq!(zombies(&t, P0), 1);
    assert_eq!(zombies(&t, P1), 0);
    assert!(t.g.players[0].graveyard.is_empty());
}

// Damage dealt at the same time (CR 510.2, 120.2) and permanents destroyed at the same time
// ("destroy all", CR 701.8b) are batches too: their replacements' instructions also run as
// the effect applies (nversion-replacement-4).

/// P0 controls Torbran, Thane of Red Fell and Raging Goblin; P1's Kill-Suit Cultist has
/// made the next damage that would be dealt to Torbran this turn destroy it instead. P1's
/// Grizzly Bears deal 2 damage to Torbran, Torbran 2 to the Bears and the Goblin 1 to P1,
/// at the same time, offered in the order `order`.
fn torbran_destroyed_by_kill_suit_cultist(order: [usize; 3]) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let torbran = t.battlefield(P0, "Torbran, Thane of Red Fell");
    let goblin = t.battlefield(P0, "Raging Goblin");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let cultist = t.battlefield(P1, "Kill-Suit Cultist");
    t.lands(P1, "Swamp", 1);
    t.activate(P1, cultist, 0, &[Entity::Object(torbran)])
        .unwrap();
    t.resolve();
    let evs = [
        (bears, Entity::Object(torbran), 2),
        (torbran, Entity::Object(bears), 2),
        (goblin, Entity::Player(P1), 1),
    ];
    t.g.deal_damage_batch(order.iter().map(|i| evs[*i]).collect(), true);
    t.settle();
    (t, torbran, bears)
}

#[test]
fn torbran_destroyed_instead_of_being_dealt_damage_still_adds_to_the_damage_dealt_with_it() {
    cr!("614.4", "614.6", "510.2");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Kill-Suit Cultist",
        "This ability causes a creature to be destroyed instead of being dealt damage."
    );
    // Torbran: "If a red source you control would deal damage to an opponent or a permanent
    // an opponent controls, it deals that much damage plus 2 instead." Kill-Suit Cultist's
    // effect replaces the damage to Torbran with its destruction, which happens instead, at
    // the same time as the rest of the combat damage: Torbran's effect existed as that
    // damage was proposed, so the Goblin deals 3 to P1 and Torbran 4 to the Bears, whichever
    // part is offered first. (Before the fix, with the damage to Torbran offered first,
    // Torbran was in the graveyard before the rest was offered: 1 and 2.)
    for order in [[0, 1, 2], [2, 1, 0], [1, 0, 2]] {
        let (t, torbran, bears) = torbran_destroyed_by_kill_suit_cultist(order);
        assert!(
            t.in_graveyard(P0, "Torbran, Thane of Red Fell"),
            "{order:?}"
        );
        assert!(!t.on_battlefield(torbran));
        assert_eq!(t.life(P1), 17, "{order:?}");
        assert!(!t.on_battlefield(bears), "4 damage: {order:?}");
    }
}

/// P0 controls Dralnu, Lich Lord ("If damage would be dealt to Dralnu, sacrifice that many
/// permanents instead.") and Furnace of Rath, nothing else; P1's Grizzly Bears deal 2
/// damage to Dralnu and its Hill Giant 3 to P0 at the same time, offered in the order
/// `order`.
fn dralnu_sacrificing_furnace(order: [usize; 2]) -> TestGame {
    let mut t = TestGame::new(2);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    t.battlefield(P0, "Furnace of Rath");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let evs = [
        (bears, Entity::Object(dralnu), 2),
        (giant, Entity::Player(P0), 3),
    ];
    t.g.deal_damage_batch(order.iter().map(|i| evs[*i]).collect(), true);
    t.settle();
    t
}

#[test]
fn furnace_sacrificed_for_dralnu_still_doubles_the_damage_dealt_with_it() {
    cr!("614.4", "614.6", "510.2");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Dralnu, Lich Lord",
        "Dralnu may be one of the permanents you sacrifice while applying its replacement effect."
    );
    // Whichever of Furnace's and Dralnu's effects P0 applies first to the damage to Dralnu,
    // P0 sacrifices both permanents (2 or 4 for its two). They're sacrificed instead of
    // that damage, at the same time as the damage to P0 is dealt: Furnace of Rath ("If a
    // source would deal damage to a permanent or player, it deals double that damage to
    // that permanent or player instead.") existed as the damage was proposed and doubles
    // the Hill Giant's damage too (6). (Before the fix, with the damage to Dralnu offered
    // first, Furnace was gone: 3.)
    for order in [[0, 1], [1, 0]] {
        let t = dralnu_sacrificing_furnace(order);
        assert!(t.in_graveyard(P0, "Furnace of Rath"), "{order:?}");
        assert!(t.in_graveyard(P0, "Dralnu, Lich Lord"), "{order:?}");
        assert_eq!(t.life(P0), 14, "{order:?}");
    }
}

/// P0 (active) controls Dralnu, Lich Lord, Furnace of Rath and Raging Goblin; P1's Grizzly
/// Bears deal 2 damage to Dralnu and the Goblin deals 1 to P1, at the same time. P0 applies
/// the effect at `first` first to the damage to Dralnu and, sacrificing two permanents,
/// chooses Furnace and the Goblin.
fn dralnu_sacrificing_a_goblin_dealing_damage(first: usize) -> TestGame {
    let mut t = TestGame::new(2);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    let furnace = t.battlefield(P0, "Furnace of Rath");
    let goblin = t.battlefield(P0, "Raging Goblin");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
    t.answer_choose(P0, &[Entity::Object(furnace), Entity::Object(goblin)]);
    t.g.deal_damage_batch(
        vec![
            (bears, Entity::Object(dralnu), 2),
            (goblin, Entity::Player(P1), 1),
        ],
        true,
    );
    t.settle();
    t
}

#[test]
fn a_goblin_sacrificed_for_dralnu_deals_its_damage_doubled_by_a_furnace_sacrificed_with_it() {
    cr!("614.4", "614.6", "510.2");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Dralnu, Lich Lord",
        "If any of the sacrificed permanents would deal or be dealt damage at the same time as Dralnu, they deal or are dealt damage at the same time that they're sacrificed."
    );
    // P0 is active: the damage to Dralnu is offered before the damage to P1 (APNAP, CR
    // 616.1). Furnace and the Goblin are sacrificed instead of the damage to Dralnu
    // (Dralnu's effect applied first: two permanents; Furnace's first: four, all three of
    // P0's). They're sacrificed at the same time as the Goblin deals its damage, so it
    // deals it, and Furnace, which existed as the damage was proposed, doubles it: P1 at
    // 18.
    for first in [0, 1] {
        let t = dralnu_sacrificing_a_goblin_dealing_damage(first);
        assert!(t.in_graveyard(P0, "Raging Goblin"), "first {first}");
        assert!(t.in_graveyard(P0, "Furnace of Rath"), "first {first}");
        assert_eq!(t.life(P1), 18, "first {first}");
    }
}

/// An Aura like Hyena Umbra (umbra armor: "If enchanted creature would be destroyed,
/// instead remove all damage from it and destroy this Aura.") that also has Kalitas,
/// Traitor of Ghet's "If a nontoken creature an opponent controls would die, instead exile
/// that card and create a 2/2 black Zombie creature token." No printed card has umbra armor
/// together with an effect on other permanents' destruction or death (register
/// `replacing-instructions-run-as-the-effect-applies`), so it's a custom one.
fn exiling_umbra() -> mtg_engine::card::CardDef {
    use mtg_engine::ability::AbilityKind;
    let mut c = mtg_engine::card::card("Hyena Umbra").faces[0].chars.clone();
    c.name = "Exiling Umbra".into();
    let kalitas = mtg_engine::card::card("Kalitas, Traitor of Ghet");
    c.abilities.extend(
        kalitas.faces[0]
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Static(_)))
            .cloned(),
    );
    mtg_engine::card::CardDef::custom(c)
}

#[test]
fn an_aura_destroyed_by_umbra_armor_still_applies_to_the_creatures_destroyed_with_it() {
    cr!("614.4", "614.6", "702.89a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Hyena Umbra",
        "If a spell or ability says that it would \"destroy\" a creature enchanted with an Aura that has umbra armor, that spell or ability is what causes the Aura to be destroyed instead."
    );
    // Day of Judgment destroys P0's Grizzly Bears (enchanted by the Aura) and P1's Hill
    // Giant at the same time. Umbra armor replaces the Bears' destruction with the Aura's:
    // Day of Judgment destroys the Aura instead, at the same time as the Giant, so the
    // Aura's Kalitas effect, which existed as the destruction was proposed, still applies
    // to the Giant dying (exiled, a Zombie for P0), whichever is destroyed first. (Before
    // the fix: the Aura was in the graveyard before the Giant's zone change was offered.)
    for bears_first in [true, false] {
        let mut t = TestGame::new(2);
        let (bears, giant) = if bears_first {
            let b = t.battlefield(P0, "Grizzly Bears");
            (b, t.battlefield(P1, "Hill Giant"))
        } else {
            let g = t.battlefield(P1, "Hill Giant");
            (t.battlefield(P0, "Grizzly Bears"), g)
        };
        let aura = t.custom(P0, exiling_umbra(), Zone::Battlefield);
        assert!(t.g.attach(aura, Entity::Object(bears)));
        t.g.recompute();
        t.lands(P0, "Plains", 4);
        let doj = t.hand(P0, "Day of Judgment");
        let spell = t.cast(P0, doj).go();
        t.resolve_all();
        assert!(t.on_battlefield(bears), "bears_first={bears_first}");
        assert!(!t.on_battlefield(aura));
        // Day of Judgment destroyed the Aura (the ruling).
        assert_eq!(destroyed_by(&t, aura), vec![Some(spell)]);
        assert_eq!(
            t.zone(t.g.current(giant)),
            Zone::Exile,
            "bears_first={bears_first}"
        );
        assert_eq!(zombies(&t, P0), 1, "bears_first={bears_first}");
    }
}

/// Kalitas, Traitor of Ghet with its Zombie token replaced by a "Peace" token that has
/// Rest in Peace's "If a card or token would be put into a graveyard from anywhere, exile it
/// instead.": a replacement whose instructions put onto the battlefield a permanent with a
/// replacement effect. No printed card does that to a batch's later events (register
/// `replacing-instructions-run-as-the-effect-applies`), so it's a custom one.
fn kalitas_making_peace() -> mtg_engine::card::CardDef {
    use mtg_engine::ability::{AbilityKind, Effect, ReplacementAction, StaticEffect};
    fn token(e: &mut Effect, abilities: &[mtg_engine::ability::Ability]) -> bool {
        match e {
            Effect::Seq(v) => v.iter_mut().any(|x| token(x, abilities)),
            Effect::CreateToken { spec, .. } => {
                spec.name = "Peace".into();
                spec.scryfall_name = None;
                spec.abilities = abilities.to_vec();
                true
            }
            _ => false,
        }
    }
    let peace: Vec<_> = mtg_engine::card::card("Rest in Peace").faces[0]
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Static(_)))
        .cloned()
        .collect();
    assert_eq!(peace.len(), 1);
    let mut c = mtg_engine::card::card("Kalitas, Traitor of Ghet").faces[0]
        .chars
        .clone();
    c.name = "Kalitas, Maker of Peace".into();
    let mut changed = false;
    for a in c.abilities.iter_mut() {
        if let AbilityKind::Static(s) = &mut std::sync::Arc::make_mut(a).kind {
            if let StaticEffect::Replacement(d) = &mut s.effect {
                if let ReplacementAction::Instead(e) = &mut d.action {
                    changed |= token(e, &peace);
                }
            }
        }
    }
    assert!(changed, "Kalitas's token instruction");
    mtg_engine::card::CardDef::custom(c)
}

#[test]
fn a_permanent_the_instructions_put_onto_the_battlefield_doesnt_apply_to_the_batch() {
    cr!("614.4", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P1 (active) casts Day of Judgment over P1's Grizzly Bears and P0's Hill Giant and
    // Kalitas variant. P1's events are offered first (APNAP): the Bears are exiled instead
    // of dying and P0 gets the Peace token, at the same time as P0's creatures die. Its
    // effect didn't exist as the destruction was proposed (CR 614.4), so P0's creatures go
    // to the graveyard. (Before the fix, the token was on the battlefield as their zone
    // changes were offered, and they were exiled.)
    let mut t = TestGame::new(2);
    let kalitas = t.custom(P0, kalitas_making_peace(), Zone::Battlefield);
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 4);
    let doj = t.hand(P1, "Day of Judgment");
    t.cast(P1, doj).go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    assert_eq!(t.named_on_battlefield("Peace").len(), 1);
    assert!(
        t.in_graveyard(P0, "Hill Giant"),
        "{:?}",
        t.zone(t.g.current(giant))
    );
    assert!(
        t.in_graveyard(P0, "Kalitas, Maker of Peace"),
        "{:?}",
        t.zone(t.g.current(kalitas))
    );
    // Afterwards it exists, as any Rest in Peace: the next creature to die is exiled.
    let bears2 = t.battlefield(P1, "Grizzly Bears");
    t.g.destroy(bears2, None);
    t.settle();
    assert_eq!(t.zone(t.g.current(bears2)), Zone::Exile);
}

#[test]
fn a_permanent_the_instructions_put_onto_the_battlefield_doesnt_apply_to_the_batchs_nested_events(
) {
    cr!("614.4", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P1 (active) controls Grizzly Bears, on which P0's Kill-Suit Cultist has made the next
    // damage "destroy that creature instead"; P0 controls the Kalitas variant making a
    // Peace token and Dralnu, Lich Lord ("If damage would be dealt to Dralnu, sacrifice that
    // many permanents instead."). Damage is dealt to the Bears and to Dralnu at the same
    // time, P1's first (APNAP): the Bears are destroyed instead, exiled instead of dying, and
    // P0 gets the Peace token; then Dralnu is sacrificed instead of being dealt damage. The
    // sacrifice is part of the same simultaneous event, and the token's effect didn't exist
    // as it was proposed (CR 614.4): Dralnu goes to the graveyard. (Before the review's fix,
    // the sacrifice, a batch of its own inside the damage's, took the effects that existed
    // when it began: Dralnu was exiled.)
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.custom(P0, kalitas_making_peace(), Zone::Battlefield);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    let bears = t.battlefield(P1, "Grizzly Bears");
    // (P0's own Cultist, sacrificed to activate it: Kalitas doesn't exile it.)
    let cultist = t.battlefield(P0, "Kill-Suit Cultist");
    t.lands(P0, "Swamp", 1);
    t.activate(P0, cultist, 0, &[Entity::Object(bears)])
        .unwrap();
    t.resolve();
    assert!(t.named_on_battlefield("Peace").is_empty());
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P0, &[Entity::Object(dralnu)]);
    t.g.deal_damage_batch(
        vec![
            (giant, Entity::Object(bears), 1),
            (giant, Entity::Object(dralnu), 1),
        ],
        false,
    );
    t.settle();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    assert_eq!(t.named_on_battlefield("Peace").len(), 1);
    assert!(
        t.in_graveyard(P0, "Dralnu, Lich Lord"),
        "{:?}",
        t.zone(t.g.current(dralnu))
    );
}

#[test]
fn an_aura_destroyed_by_umbra_armor_in_a_state_based_check_still_applies_to_its_other_events() {
    cr!("614.4", "614.6", "702.89a", "704.3", "704.5g");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Hyena Umbra",
        "if a spell or ability deals lethal damage to a creature enchanted with an Aura that has umbra armor, the game rules regarding lethal damage cause the Aura to be destroyed"
    );
    // P0's Grizzly Bears (enchanted by the Aura) and P1's Hill Giant have lethal damage
    // marked: one check of state-based actions destroys both (CR 704.3). Umbra armor
    // replaces the Bears' destruction with the Aura's, at the same time as the Giant's: the
    // Aura's Kalitas effect still applies to the Giant dying.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = t.custom(P0, exiling_umbra(), Zone::Battlefield);
    assert!(t.g.attach(aura, Entity::Object(bears)));
    t.g.recompute();
    let src = t.battlefield(P1, "Raging Goblin");
    t.g.deal_damage_batch(
        vec![
            (src, Entity::Object(bears), 3),
            (src, Entity::Object(giant), 3),
        ],
        false,
    );
    t.settle();
    assert!(t.on_battlefield(bears));
    assert!(!t.on_battlefield(aura));
    // The state-based action destroyed the Aura, not the Goblin's damage (the ruling).
    assert_eq!(destroyed_by(&t, aura), vec![None]);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
    assert_eq!(zombies(&t, P0), 1);
}
