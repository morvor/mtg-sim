//! The static replacement effects that exist as a simultaneous batch of events is proposed
//! (zone changes, damage, destructions, a check of state-based actions) apply to all its
//! events (CR 614.4, 614.6), also once what replaces one of them has moved their source
//! (register `replacing-instructions-run-as-the-effect-applies`: all of it is one event), and
//! only those: not the effect of a permanent such instructions put onto the battlefield, nor
//! in a batch the instructions make. Found by nversion-replacement-3's review in the
//! comparison with the clean-room reference (corpus-deck games: two Kalitases, two Anafenzas
//! dying together): the engine exiled the first Kalitas before the other events were offered,
//! and its effect no longer reached the creatures dying with it; damage and destructions by
//! nversion-replacement-4 (Kill-Suit Cultist with Torbran, Dralnu with Furnace of Rath),
//! batches inside batches by its review.

use crate::r614_audit_common::{
    cast_resolve, controller, is_tapped, option_index, pick_replacements, plus_counters,
    replacement_choices, supported,
};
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
// ("destroy all", CR 701.8b) are batches too: what replaces one of them happens with the rest
// (nversion-replacement-4, replace-ref-update).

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
    kalitas_making("Peace", "Rest in Peace")
}

/// Kalitas, Traitor of Ghet with its Zombie token replaced by a token named `name` that has
/// the static ability of the card `like` alone.
fn kalitas_making(name: &str, like: &str) -> mtg_engine::card::CardDef {
    use mtg_engine::ability::{AbilityKind, Effect, ReplacementAction, StaticEffect};
    fn token(e: &mut Effect, name: &str, abilities: &[mtg_engine::ability::Ability]) -> bool {
        match e {
            Effect::Seq(v) => v.iter_mut().any(|x| token(x, name, abilities)),
            Effect::CreateToken { spec, .. } => {
                spec.name = name.into();
                spec.scryfall_name = None;
                spec.abilities = abilities.to_vec();
                true
            }
            _ => false,
        }
    }
    let ability: Vec<_> = mtg_engine::card::card(like).faces[0]
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Static(_)))
        .cloned()
        .collect();
    assert_eq!(ability.len(), 1);
    let mut c = mtg_engine::card::card("Kalitas, Traitor of Ghet").faces[0]
        .chars
        .clone();
    c.name = format!("Kalitas, Maker of {name}").into();
    let mut changed = false;
    for a in c.abilities.iter_mut() {
        if let AbilityKind::Static(s) = &mut std::sync::Arc::make_mut(a).kind {
            if let StaticEffect::Replacement(d) = &mut s.effect {
                if let ReplacementAction::Instead(e) = &mut d.action {
                    changed |= token(e, name, &ability);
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
fn a_permanent_the_instructions_put_onto_the_battlefield_doesnt_apply_to_the_batchs_nested_events()
{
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

/// Whether each of P0's Zombies is tapped, once P0's Murder has destroyed `victim` with
/// Kalitas on P0's side.
fn zombies_after_murder(t: &mut TestGame, victim: ObjectId) -> Vec<bool> {
    t.lands(P0, "Swamp", 3);
    let murder = t.hand(P0, "Murder");
    t.cast(P0, murder).target(victim).go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(victim)), Zone::Exile);
    t.named_on_battlefield("Zombie Token")
        .iter()
        .map(|z| t.g.obj(*z).tapped)
        .collect()
}

#[test]
fn an_effect_of_the_only_creature_dying_applies_to_the_zombie_created_instead() {
    cr!("614.4", "614.6", "614.12");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // One event with one effect that does several things: "Kalitas has a single replacement
    // effect that both exiles the opponent's creature and creates a token ... since Thalia
    // still has not left the battlefield yet, we apply Thalia's ability to the token
    // entering. The end result is that Thalia ends up exiled and the token that was created
    // enters the battlefield tapped." (Nathan Long, Rules NetRep, Jan 4, 2018,
    // https://apps.magicjudges.org/forum/topic/40342/)
    for name in [
        // "Creatures and nonbasic lands your opponents control enter tapped."
        "Thalia, Heretic Cathar",
        // "Creatures your opponents control enter tapped."
        "Imposing Sovereign",
        // "Artifacts, creatures, and lands your opponents control enter tapped."
        "Loxodon Gatekeeper",
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let source = t.battlefield(P1, name);
        assert_eq!(zombies_after_murder(&mut t, source), [true], "{name}");
        // Its effect is gone with it: the next Zombie enters untapped.
        let mut tapped = zombies_after_murder(&mut t, bears);
        tapped.sort();
        assert_eq!(tapped, [false, true], "{name}");
    }
}

/// P0's Sower of Temptation gives them control of P1's `stolen`. Then Pyroclasm destroys the
/// Sower and P1's Grizzly Bears, which P0's Kalitas exiles instead: whether the Zombie P0
/// creates instead entered tapped, and its +1/+1 counters.
fn zombie_as_a_sower_dies(stolen: &str) -> (bool, u32) {
    supported("Sower of Temptation");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    let stolen = t.battlefield(P1, stolen);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(stolen)]);
    let sower = t.enter(P0, "Sower of Temptation");
    t.settle();
    t.resolve_all();
    assert_eq!(controller(&mut t, stolen), P0);
    cast_resolve(&mut t, P0, "Pyroclasm", &[]);
    assert!(!t.on_battlefield(sower) && !t.on_battlefield(bears));
    assert_eq!(controller(&mut t, stolen), P1);
    let zombies = t.named_on_battlefield("Zombie Token");
    assert_eq!(zombies.len(), 1);
    (is_tapped(&t, zombies[0]), plus_counters(&t, zombies[0]))
}

#[test]
fn an_effect_is_its_controllers_as_the_event_began_though_control_changes_in_it() {
    cr!("614.4", "109.5", "616.1");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Sower of Temptation: "When this creature enters, gain control of target creature for as
    // long as this creature remains on the battlefield." It leaves with the creature Kalitas
    // replaces the death of, so the stolen creature is P1's again after the event, but it was
    // P0's as the event began, with its effect ("you" is its controller, CR 109.5).
    // Grumgully, the Generous: "Each other non-Human creature you control enters with an
    // additional +1/+1 counter on it."
    assert_eq!(
        zombie_as_a_sower_dies("Grumgully, the Generous"),
        (false, 1)
    );
    // Kinjalli's Sunwing: "Creatures your opponents control enter tapped."
    assert_eq!(zombie_as_a_sower_dies("Kinjalli's Sunwing"), (false, 0));
}

#[test]
fn a_draw_after_what_replaced_it_is_offered_to_the_effects_there_by_then() {
    cr!("121.7", "614.4", "614.5");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Chains of Mephistopheles: "that player discards a card instead. If the player discards
    // a card this way, they draw a card." The draw is an event of its own, after the
    // discard: Blood Scrivener's "If you would draw a card while you have no cards in hand,
    // instead you draw two cards and you lose 1 life" didn't apply to the draw Chains
    // replaced, but does to this one, the player's last card having been discarded.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Blood Scrivener");
    t.battlefield(P1, "Chains of Mephistopheles");
    t.lands(P0, "Island", 1);
    let last = t.hand(P0, "Memnite");
    let reach = t.hand(P0, "Reach Through Mists");
    t.cast(P0, reach).go();
    assert_eq!(t.hand_size(P0), 1);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Memnite"));
    assert!(!t.is_live(last));
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.life(P0), 19);
}

#[test]
fn an_effect_of_the_only_creature_dying_applies_to_what_comes_before_a_draw_too() {
    cr!("614.4", "614.6", "121.7");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // No printed card has such an effect draw a card as well, so a custom Kalitas does: the
    // draw comes after the event, the exile and the Zombie are the event, and Imposing
    // Sovereign, exiled in it, has the Zombie enter tapped.
    let kalitas = crate::r506_common::custom_card(
        "Kalitas, Reader of Blood",
        "Legendary Creature — Vampire Warrior",
        Some((3, 4)),
        "If a nontoken creature an opponent controls would die, instead exile that card, create a 2/2 black Zombie creature token, and draw a card.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, kalitas, Zone::Battlefield);
    let sovereign = t.battlefield(P1, "Imposing Sovereign");
    assert_eq!(zombies_after_murder(&mut t, sovereign), [true]);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn what_comes_after_the_event_is_offered_to_the_effects_there_by_then() {
    cr!("121.7", "614.4", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Nefarious Lich: "If damage would be dealt to you, exile that many cards from your
    // graveyard instead. If you can't, you lose the game. If you would gain life, draw that
    // many cards instead." With no card to exile, the 1 damage is a loss of the game, which
    // Lich's Mirror replaces: the Lich is shuffled into the library with the rest, and only
    // then does P0 draw seven cards and P0's life total become 20. The Lich isn't there any
    // more to replace that life gain with drawing 13 cards.
    let mut t = TestGame::new(2);
    let lich = t.battlefield(P0, "Nefarious Lich");
    t.battlefield(P0, "Lich's Mirror");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.player_mut(P0).life = 7;
    let library = t.g.player(P0).library.len();
    t.g.deal_damage_batch(vec![(bears, Entity::Player(P0), 1)], false);
    assert!(!t.on_battlefield(lich));
    assert_eq!(t.hand_size(P0), 7);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.g.player(P0).library.len(), library + 2 - 7);
}

#[test]
fn an_effect_of_the_only_creature_dying_applies_to_the_counters_and_life_instead_too() {
    cr!("614.4", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Ravenous Slime: "If a creature an opponent controls would die, instead exile it and put
    // a number of +1/+1 counters equal to that creature's power on this creature." Vorinclex,
    // Monstrous Raider (6/6) is the one dying: "If an opponent would put one or more counters
    // on a permanent or player, they put half that many ... instead, rounded down."
    let mut t = TestGame::new(2);
    let slime = t.battlefield(P0, "Ravenous Slime");
    let vorinclex = t.battlefield(P1, "Vorinclex, Monstrous Raider");
    t.g.destroy(vorinclex, None);
    t.settle();
    assert_eq!(t.zone(t.g.current(vorinclex)), Zone::Exile);
    assert_eq!(t.counters(slime, "+1/+1"), 3);
    // The Darkness Crystal: "If a nontoken creature an opponent controls would die, instead
    // exile it and you gain 2 life." Plague Drone: "If an opponent would gain life, that
    // player loses that much life instead."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Darkness Crystal");
    let drone = t.battlefield(P1, "Plague Drone");
    t.g.destroy(drone, None);
    t.settle();
    assert_eq!(t.zone(t.g.current(drone)), Zone::Exile);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn an_effect_of_the_land_sacrificed_instead_of_an_entry_applies_to_the_entry() {
    cr!("614.4", "614.6", "616.1f");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Heart of Yavimaya: "If this land would enter, sacrifice a Forest instead. If you do,
    // put this land onto the battlefield." The Forest is Archelos, Lagoon Mystic ("As long as
    // Archelos is tapped, other permanents enter tapped."), one because of Ashaya, Soul of the
    // Wild ("Nontoken creatures you control are Forest lands in addition to their other
    // types."). Its effect existed before the event, so it applies to the Heart after the
    // Heart's own.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Ashaya, Soul of the Wild");
    let archelos = t.battlefield(P0, "Archelos, Lagoon Mystic");
    t.g.tap(archelos);
    let heart = t.hand(P0, "Heart of Yavimaya");
    t.answer_choose(P0, &[Entity::Object(archelos)]);
    pick_replacements(&mut t, P0, &[1]);
    t.play_land(P0, heart).unwrap();
    t.settle();
    let options = replacement_choices(&t).remove(0).1;
    assert_eq!(option_index(&options, "Heart of Yavimaya"), 1);
    assert!(t.in_graveyard(P0, "Archelos, Lagoon Mystic"));
    assert!(t.on_battlefield(t.g.current(heart)));
    assert!(is_tapped(&t, heart));
}

#[test]
fn a_cant_effect_of_a_creature_dying_in_the_event_applies_to_all_of_it() {
    cr!("614.17a", "614.6", "101.2");
    interp!(
        "cant-effects-exist-as-the-replaced-event-is-proposed",
        "replacing-instructions-run-as-the-effect-applies"
    );
    // Giant Cindermaw: "Players can't gain life." It existed before the event in which it
    // dies, so The Darkness Crystal's player doesn't gain 2 life for it, nor for the creature
    // dying with it.
    for with_bears in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Darkness Crystal");
        let mut dying = vec![t.battlefield(P1, "Giant Cindermaw")];
        if with_bears {
            dying.push(t.battlefield(P1, "Grizzly Bears"));
        }
        t.lands(P0, "Plains", 4);
        let doj = t.hand(P0, "Day of Judgment");
        t.cast(P0, doj).go();
        t.resolve_all();
        for o in &dying {
            assert_eq!(t.zone(t.g.current(*o)), Zone::Exile);
        }
        assert_eq!(t.life(P0), 20, "with_bears={with_bears}");
        // Its effect is gone with it: P0 gains 2 life for the next creature.
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(t.life(P0), 22, "with_bears={with_bears}");
    }
}

#[test]
fn a_platinum_angel_exiled_in_the_check_still_keeps_its_controller_from_losing_in_it() {
    cr!("614.17a", "704.3", "104.2a");
    ruling!(
        "Platinum Angel",
        "It doesn't matter whether you have 0 or less life"
    );
    interp!(
        "cant-effects-exist-as-the-replaced-event-is-proposed",
        "replacing-instructions-run-as-the-effect-applies"
    );
    // Both players are at 0 life and P1's Platinum Angel has lethal damage as state-based
    // actions are checked. They're one event, before which the Angel's "You can't lose the
    // game" existed: only P0 loses, and P1 wins, though Kalitas's effect exiles the Angel in
    // the same check.
    for kalitas in [false, true] {
        let mut t = TestGame::new(2);
        if kalitas {
            t.battlefield(P0, "Kalitas, Traitor of Ghet");
        }
        let angel = t.battlefield(P1, "Platinum Angel");
        t.g.objects[angel.0 as usize].damage = 4;
        t.g.player_mut(P0).life = 0;
        t.g.player_mut(P1).life = 0;
        t.settle();
        assert!(!t.on_battlefield(angel), "kalitas={kalitas}");
        assert_eq!(
            t.g.result,
            Some(GameResult::Win(vec![P1])),
            "kalitas={kalitas}"
        );
    }
}

#[test]
fn damage_that_cant_be_prevented_is_dealt_though_the_effect_saying_so_leaves_in_the_event() {
    cr!("614.17a", "615.12", "510.2", "614.6");
    interp!(
        "cant-effects-exist-as-the-replaced-event-is-proposed",
        "replacing-instructions-run-as-the-effect-applies"
    );
    // P0 (active) controls Questing Beast ("Combat damage that would be dealt by creatures
    // you control can't be prevented."), Dralnu, Lich Lord and Hill Giant; P1 has cast Fog.
    // P1's Grizzly Bears deal 2 combat damage to Dralnu and the Giant 3 to P1 at the same
    // time. P0 applies Dralnu's "sacrifice that many permanents instead" to the former and
    // sacrifices the Beast, or lets Fog prevent it: the Giant's damage can't be prevented
    // either way, since the Beast's effect existed before the damage was dealt.
    let mut sacrificed = 0;
    for first in [0, 1] {
        let mut t = TestGame::new(2);
        let beast = t.battlefield(P0, "Questing Beast");
        let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
        let giant = t.battlefield(P0, "Hill Giant");
        let land = t.battlefield(P0, "Island");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P0, Step::DeclareBlockers);
        t.lands(P1, "Forest", 1);
        let fog = t.hand(P1, "Fog");
        t.cast(P1, fog).go();
        t.resolve_all();
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        t.answer_choose(P0, &[Entity::Object(beast), Entity::Object(land)]);
        t.g.deal_damage_batch(
            vec![
                (bears, Entity::Object(dralnu), 2),
                (giant, Entity::Player(P1), 3),
            ],
            true,
        );
        t.settle();
        assert!(t.on_battlefield(dralnu));
        sacrificed += usize::from(t.in_graveyard(P0, "Questing Beast"));
        assert_eq!(t.life(P1), 17, "first {first}");
    }
    assert_eq!(sacrificed, 1);
}

#[test]
fn a_cant_effect_that_arrives_in_the_event_doesnt_apply_to_it() {
    cr!("614.17a", "614.6");
    interp!(
        "cant-effects-exist-as-the-replaced-event-is-proposed",
        "replacing-instructions-run-as-the-effect-applies"
    );
    // P0 controls The Darkness Crystal ("If a nontoken creature an opponent controls would
    // die, instead exile it and you gain 2 life.") and a Kalitas variant whose token has
    // Giant Cindermaw's "Players can't gain life." P1's Grizzly Bears and Hill Giant are
    // destroyed at the same time, and P1 chooses which effect applies to each. P0 gains 2
    // life for each the Crystal's applies to, also when the variant's applied to the other
    // one first and its token arrived: the token's effect didn't exist before the event.
    for picks in [[0, 0], [0, 1], [1, 0], [1, 1]] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Darkness Crystal");
        let kalitas = kalitas_making("Silence", "Giant Cindermaw");
        t.custom(P0, kalitas, Zone::Battlefield);
        let dying = vec![
            t.battlefield(P1, "Grizzly Bears"),
            t.battlefield(P1, "Hill Giant"),
        ];
        pick_replacements(&mut t, P1, &picks);
        t.g.destroy_all(dying, None, false);
        t.settle();
        let tokens = t.named_on_battlefield("Silence").len() as i32;
        if picks[0] != picks[1] {
            assert_eq!(tokens, 1, "{picks:?}");
        }
        let life = 20 + 2 * (2 - tokens);
        assert_eq!(t.life(P0), life, "{picks:?}");
        // From then on it applies.
        t.g.gain_life(P0, 3);
        let gained = if tokens == 0 { 3 } else { 0 };
        assert_eq!(t.life(P0), life + gained, "{picks:?}");
    }
}
