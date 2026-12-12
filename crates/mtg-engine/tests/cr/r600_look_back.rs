//! CR 603.9 and 603.10b–f: abilities that trigger on a player losing the game, and
//! triggered abilities that look back in time.

use super::r600_common::*;
use crate::r603_audit_common::supported;
use mtg_engine::ability::*;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn loss_watcher(name: &str) -> CardDef {
    // "Whenever a player loses the game, you gain 2 life."
    CB::new(name)
        .enchantment()
        .ability(trig(TriggerCond::PlayerLoses, Body::effect(gain(2))))
        .build()
}

#[test]
fn loses_the_game_triggers_on_any_loss_or_concession() {
    cr!("603.9");
    let mut t = TestGame::new(3);
    t.custom(P0, loss_watcher("Loss Watcher"), Zone::Battlefield);
    // A state-based loss (0 life).
    t.g.players[P2.idx()].life = 0;
    t.settle();
    assert!(t.has_lost(P2));
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // Conceding.
    let mut t = TestGame::new(3);
    t.custom(P0, loss_watcher("Loss Watcher"), Zone::Battlefield);
    t.g.perform_action(P1, Action::Concede).unwrap();
    assert!(t.has_lost(P1));
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn loses_the_game_abilities_look_back_unless_their_source_leaves_with_the_loser() {
    cr!("603.10", "603.10f", "800.4a");
    interp!("loses-the-game-trigger-leaves-with-the-loser");
    ruling!(
        "Share the Spoils",
        "If you control an opponent's Share the Spoils and that player loses the game, Share the Spoils leaves the game with them and the first ability won't trigger."
    );
    // P0 controls an enchantment owned by P2. When P2 loses, it leaves the game with
    // them (CR 800.4a): the object that carries the ability is gone with the loser, and
    // the ability doesn't trigger (the Share the Spoils ruling; decided by the user).
    let mut t = TestGame::new(3);
    let w = t.custom(P2, loss_watcher("Borrowed Watcher"), Zone::Battlefield);
    t.g.objects[w.0 as usize].base_controller = P0;
    t.g.recompute();
    t.g.player_loses(P2);
    assert!(!t.is_live(w));
    t.settle();
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    // An object that stays in the game sees the loss: P0's own watcher triggers, although
    // P2's permanents leave as P2 loses (the loss is checked before they leave).
    let mut t = TestGame::new(3);
    t.custom(P0, loss_watcher("Loss Watcher"), Zone::Battlefield);
    let bears = t.battlefield(P2, "Grizzly Bears");
    t.g.player_loses(P2);
    assert!(!t.is_live(bears));
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn phasing_out_abilities_look_back_in_time() {
    cr!("603.10", "603.10b");
    // "When this creature phases out, you gain 3 life." A phased-out permanent is treated
    // as though it doesn't exist, but the ability looks back to when it was phased in.
    let def = CB::new("Fading Sentinel")
        .creature(2, 2)
        .ability(trig(
            TriggerCond::PhasesOut(Filter::Source),
            Body::effect(gain(3)),
        ))
        .build();
    let mut t = TestGame::new(2);
    let s = t.custom(P0, def, Zone::Battlefield);
    let phase = CB::new("Phase Test")
        .instant()
        .cost("{0}")
        .spell(Body::simple(
            vec![target_creature()],
            Effect::PhaseOut {
                what: Sel::Target(0),
            },
        ))
        .build();
    let p = t.custom(P0, phase, Zone::Hand(P0));
    t.cast(P0, p).target(s).go();
    t.resolve_all();
    assert!(t.obj(s).phased_out);
    assert_eq!(t.life(P0), 23);
    // An Aura phasing out indirectly with the creature it's attached to also sees it.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let aura = CB::new("Fading Charm")
        .enchantment()
        .subtypes(&["Aura"])
        .ability(AbilityDef::new(
            AbilityKind::Keyword(keywords::Keyword::with_filter(
                keywords::KeywordKind::Enchant,
                Filter::creature(),
            )),
            "Enchant creature",
        ))
        .ability(trig(
            TriggerCond::PhasesOut(Filter::Source),
            Body::effect(gain(4)),
        ))
        .build();
    let a = t.custom(P0, aura, Zone::Battlefield);
    t.g.objects[a.0 as usize].attached_to = Some(Entity::Object(bears));
    t.g.recompute();
    let p = t.custom(
        P0,
        CB::new("Phase Test")
            .instant()
            .cost("{0}")
            .spell(Body::simple(
                vec![target_creature()],
                Effect::PhaseOut {
                    what: Sel::Target(0),
                },
            ))
            .build(),
        Zone::Hand(P0),
    );
    t.cast(P0, p).target(bears).go();
    t.resolve_all();
    assert!(t.obj(a).phased_out_indirectly);
    assert_eq!(t.life(P0), 24);
}

#[test]
fn a_qualified_phasing_out_ability_still_looks_back() {
    cr!("603.10", "603.10b");
    // "Whenever this creature phases out during your turn, you gain 3 life.": the qualifier
    // wraps the phases-out trigger (`TriggerCond::Where`), and the ability still looks back
    // to when its permanent was phased in. (No card in the pool qualifies a phases-out
    // trigger, so the text is compiled for a custom creature.)
    let compiled = compile_def(
        "Flickering Warden",
        "Creature — Spirit",
        "{1}{W}",
        "Whenever this creature phases out during your turn, you gain 3 life.",
    );
    let abs = abilities(&compiled);
    assert_eq!(abs.len(), 1, "{abs:?}");
    let AbilityKind::Triggered(tr) = &abs[0].kind else {
        panic!("{abs:?}");
    };
    assert!(
        matches!(
            &tr.trigger,
            TriggerCond::Where { trigger, cond: Condition::YourTurn }
                if matches!(**trigger, TriggerCond::PhasesOut(Filter::Source))
        ),
        "{:?}",
        tr.trigger
    );
    let def = CB::new("Flickering Warden")
        .creature(2, 2)
        .ability(abs[0].clone())
        .build();
    let mut t = TestGame::new(2);
    let w = t.custom(P0, def, Zone::Battlefield);
    let p = t.custom(P0, phase_test(), Zone::Hand(P0));
    t.cast(P0, p).target(w).go();
    t.resolve_all();
    assert!(t.obj(w).phased_out);
    assert_eq!(t.life(P0), 23);
}

/// "Target creature phases out." for {0}.
fn phase_test() -> CardDef {
    CB::new("Phase Test")
        .instant()
        .cost("{0}")
        .spell(Body::simple(
            vec![target_creature()],
            Effect::PhaseOut {
                what: Sel::Target(0),
            },
        ))
        .build()
}

/// P0 casts Reality Ripple ("Target artifact, creature, or land phases out.") on `target`
/// and it resolves.
fn ripple(t: &mut TestGame, target: ObjectId) {
    supported("Reality Ripple");
    t.lands(P0, "Island", 2);
    let spell = t.hand(P0, "Reality Ripple");
    t.cast(P0, spell).target(target).go();
    t.resolve();
    assert!(t.obj_now(target).phased_out);
}

/// An Aura: "Whenever enchanted creature phases out, you gain 2 life." (No card has one.)
fn phasing_ward() -> CardDef {
    CB::new("Phasing Ward")
        .enchantment()
        .subtypes(&["Aura"])
        .ability(AbilityDef::new(
            AbilityKind::Keyword(keywords::Keyword::with_filter(
                keywords::KeywordKind::Enchant,
                Filter::creature(),
            )),
            "Enchant creature",
        ))
        .ability(trig(
            TriggerCond::PhasesOut(Filter::AttachedToSource),
            Body::effect(gain(2)),
        ))
        .build()
}

#[test]
fn an_aura_that_cant_phase_out_sees_its_creature_phase_out_once() {
    cr!("603.10b", "603.2c", "704.5m");
    ruling!(
        "Spatial Binding",
        "If used on an Aura and the permanent enchanted by that Aura phases out, the Aura will not phase out."
    );
    supported("Spatial Binding");
    // Spatial Binding: "Pay 1 life: Until your next upkeep, target permanent can't phase
    // out." on an Aura with "Whenever enchanted creature phases out, you gain 2 life." When
    // the creature phases out, the Aura stays phased in (and then falls off, CR 704.5m). Its
    // ability existed before the event and still does: one trigger for the one event (CR
    // 603.2c), not one as an ability on the battlefield and another as an ability of what's
    // attached to the permanent phasing out (CR 603.10b).
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ward = t.custom(P0, phasing_ward(), Zone::Battlefield);
    t.g.objects[ward.0 as usize].attached_to = Some(Entity::Object(bears));
    t.g.recompute();
    let binding = t.battlefield(P0, "Spatial Binding");
    t.activate(P0, binding, 0, &[Entity::Object(ward)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 19);
    ripple(&mut t, bears);
    assert!(
        t.in_graveyard(P0, "Phasing Ward"),
        "it didn't phase out, and fell off"
    );
    assert_eq!(t.stack_len(), 1, "one event, one trigger");
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
}

#[test]
fn a_permanent_phased_out_earlier_doesnt_see_another_phase_out() {
    cr!("702.26b", "603.10b");
    // "Whenever another creature phases out, you gain 1 life." A phased-out permanent is
    // treated as though it doesn't exist (CR 702.26b): once the watcher has phased out, a
    // creature phasing out later doesn't trigger it. (The look-back is to the abilities that
    // existed immediately before that event, CR 603.10; the watcher was already phased out.)
    let watcher = CB::new("Phase Watcher")
        .creature(1, 1)
        .ability(trig(
            TriggerCond::PhasesOut(Filter::creature().other()),
            Body::effect(gain(1)),
        ))
        .build();
    let mut t = TestGame::new(2);
    let w = t.custom(P0, watcher, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    // Phased in, it sees another creature phase out.
    ripple(&mut t, bears);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    // It phases out itself: not "another creature".
    ripple(&mut t, w);
    assert_eq!(t.stack_len(), 0);
    // Phased out, it doesn't see the Hill Giant phase out.
    ripple(&mut t, giant);
    assert_eq!(
        t.stack_len(),
        0,
        "a phased-out permanent's ability triggered"
    );
    assert_eq!(t.life(P0), 21);
}

#[test]
fn becoming_unattached_looks_back_in_time() {
    cr!("603.10", "603.10c");
    // Grafted Wargear: "Whenever Grafted Wargear becomes unattached from a permanent,
    // sacrifice that permanent."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ape = t.battlefield(P0, "Craw Wurm");
    let wg = t.battlefield(P0, "Grafted Wargear");
    t.activate(P0, wg, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj(wg).attached_to, Some(Entity::Object(bears)));
    assert_eq!(t.pt(bears), (5, 4));
    // Moving it to another creature: the first one is sacrificed.
    t.activate(P0, wg, 0, &[Entity::Object(ape)]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.on_battlefield(ape));
    // The Equipment leaving the battlefield: it's no longer on the battlefield when it
    // becomes unattached, but the ability looks back and still triggers.
    t.g.destroy(wg, None);
    t.settle();
    assert!(!t.is_live(wg));
    t.resolve_all();
    assert!(!t.on_battlefield(ape));
    assert!(t.in_graveyard(P0, "Craw Wurm"));
}

#[test]
fn leaving_the_battlefield_is_losing_control() {
    cr!("603.10a", "603.10d");
    ruling!(
        "Khârn the Betrayer",
        "You lose control of Khârn the Betrayer when it leaves the battlefield"
    );
    let mut t = TestGame::new(2);
    let k = t.battlefield(P0, "Khârn the Betrayer");
    let before = t.hand_size(P0);
    t.g.destroy(k, None);
    t.resolve_all();
    assert!(!t.on_battlefield(k));
    assert_eq!(t.hand_size(P0), before + 2);
}

#[test]
fn losing_control_looks_back_in_time() {
    cr!("603.10", "603.10d");
    // Khârn the Betrayer: "When you lose control of Khârn the Betrayer, draw two cards."
    let mut t = TestGame::new(2);
    let k = t.battlefield(P0, "Khârn the Betrayer");
    let steal = CB::new("Steal Test")
        .instant()
        .cost("{0}")
        .spell(Body::simple(
            vec![target_creature()],
            Effect::GainControl {
                what: Sel::Target(0),
                who: PlayerRef::You,
                duration: Duration::Permanent,
            },
        ))
        .build();
    let s = t.custom(P1, steal, Zone::Hand(P1));
    let before0 = t.hand_size(P0);
    let before1 = t.hand_size(P1);
    t.cast(P1, s).target(k).go();
    t.resolve_all();
    assert_eq!(t.obj(k).controller, P1);
    // The ability is controlled by the player who lost control (the controller at the
    // time it triggered, looking back), not the new controller.
    assert_eq!(t.hand_size(P0), before0 + 2);
    assert_eq!(t.hand_size(P1), before1 - 1);
}

#[test]
fn spell_countered_abilities_look_back_in_time() {
    cr!("603.10", "603.10e");
    // A spell with "When this spell is countered, you gain 5 life." It's in the graveyard
    // when it's countered, but the ability looks back to when it was on the stack.
    let mut stubborn = TriggeredAbility::new(
        TriggerCond::SpellCountered(Filter::Source),
        Body::effect(gain(5)),
    );
    stubborn.zone = FunctionZone::Stack;
    let def = CB::new("Stubborn Bolt")
        .instant()
        .cost("{0}")
        .ability(trig_from(stubborn))
        .spell(Body::effect(draw(1)))
        .build();
    let mut t = TestGame::new(2);
    let b = t.custom(P0, def, Zone::Hand(P0));
    let spell = t.cast(P0, b).go();
    let counter = t.hand(P1, "Counterspell");
    t.lands(P1, "Island", 2);
    t.cast(P1, counter).target(spell).go();
    t.resolve();
    assert!(t.in_graveyard(P0, "Stubborn Bolt"));
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 25);
    // Resolving normally doesn't trigger it.
    let def = CB::new("Stubborn Bolt")
        .instant()
        .cost("{0}")
        .ability(trig_from({
            let mut s = TriggeredAbility::new(
                TriggerCond::SpellCountered(Filter::Source),
                Body::effect(gain(5)),
            );
            s.zone = FunctionZone::Stack;
            s
        }))
        .spell(Body::effect(draw(1)))
        .build();
    let mut t = TestGame::new(2);
    let b = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, b).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
}

#[test]
fn becoming_unattached_from_a_player_isnt_from_a_permanent() {
    cr!("603.10c", "701.3d", "303.4");
    // An Aura with "Enchant player" and "Whenever this Aura becomes unattached from a
    // permanent, you gain 2 life." moves from P1 to P0: it became unattached from a player
    // (CR 701.3d: "becoming unattached [from that object or player]"), not a permanent, so
    // the ability doesn't trigger (MUTATION.md M2). Destroyed while enchanting a creature,
    // a creature Aura with the ability does trigger: leaving the battlefield, it became
    // unattached from the creature, looking back in time (CR 603.10c).
    let def = |name: &str, enchant: &str| {
        super::r506_common::custom_card(
            name,
            "Enchantment — Aura",
            None,
            &format!(
                "Enchant {enchant}\nWhenever {name} becomes unattached from a permanent, you gain 2 life."
            ),
        )
    };
    let mut t = TestGame::new(2);
    let curse = t.custom(P0, def("Wandering Hex", "player"), Zone::Battlefield);
    assert!(t.g.attach(curse, Entity::Player(P1)));
    t.settle();
    assert!(t.g.attach(curse, Entity::Player(P0)));
    t.g.flush_events();
    t.settle();
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = t.custom(P0, def("Parting Hex", "creature"), Zone::Battlefield);
    assert!(t.g.attach(aura, Entity::Object(bears)));
    t.settle();
    t.g.destroy(aura, None);
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 22, "{}", t.dump_log());
}
