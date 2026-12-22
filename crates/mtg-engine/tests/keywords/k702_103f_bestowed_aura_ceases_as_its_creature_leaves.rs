//! CR 702.103f with 701.3d and 704.3: when the creature a bestowed Aura enchants leaves the
//! battlefield, the Aura becomes unattached right then (701.3d: "this includes if ... the
//! object leaves the zone it was in") and so ceases to be bestowed ("If a bestowed Aura
//! becomes unattached, it ceases to be bestowed."): not as a state-based action of a later
//! check. Only an Aura attached to an object that's still there but illegal becomes
//! unattached as a state-based action ("If a bestowed Aura is attached to an illegal object
//! or player, it becomes unattached and ceases to be bestowed. This is an exception to rule
//! 704.5m."), found in the game state as the check begins (704.3).
//!
//! nversion-settle-3 had the engine unattach the Aura one check after its creature died, to
//! agree with the clean-room reference (its reading 33); its review restored the timing the
//! CR gives.

use crate::common_k702_011_017::assert_supported;
use crate::common_k702_052_066::{destroy, run_effect};
use mtg_engine::ability::*;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::kw::bestow::is_bestowed;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

const BESTOW: CastMethod = CastMethod::Keyword(KeywordKind::Bestow);

/// P0 casts Nyxborn Rollicker ({R} 1/1, bestow {1}{R}, "Enchanted creature gets +1/+1.")
/// bestowed on `target`; it resolves. Returns the Aura.
fn rollicker_on(t: &mut TestGame, target: ObjectId) -> ObjectId {
    assert_supported("Nyxborn Rollicker");
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Nyxborn Rollicker");
    t.cast(P0, card).method(BESTOW).target(target).go();
    t.resolve_all();
    let aura = t.g.current(card);
    assert!(is_bestowed(&t.g, aura));
    assert_eq!(t.obj_now(aura).attached_to, Some(Entity::Object(target)));
    aura
}

#[test]
fn the_check_that_puts_the_enchanted_creature_into_a_graveyard_leaves_the_aura_a_creature() {
    cr!("702.103f", "701.3d", "704.3", "704.5g");
    ruling!(
        "Nyxborn Rollicker",
        "Unlike other Auras, an Aura with bestow isn't put into its owner's graveyard if it becomes unattached."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let aura = rollicker_on(&mut t, bears);
    assert_eq!(t.pt(bears), (3, 3));
    // Lethal damage for the 3/3 Bears.
    t.g.objects[bears.0 as usize].damage = 3;
    t.g.dirty = true;
    // One check: the Bears are put into the graveyard, and as they leave the Aura becomes
    // unattached and ceases to be bestowed — a 1/1 enchantment creature.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert!(!is_bestowed(&t.g, aura), "{}", t.dump_log());
    assert_eq!(t.obj_now(aura).attached_to, None);
    assert!(t.obj_now(aura).is_creature());
    assert_eq!(t.pt(aura), (1, 1));
    assert_eq!(t.zone(aura), Zone::Battlefield);
    // Nothing was left for the next check.
    assert!(!t.g.check_sbas(), "{}", t.dump_log());
}

#[test]
fn a_bestowed_aura_whose_creature_left_before_a_check_is_a_creature_for_that_check() {
    cr!("702.103f", "701.3d", "704.5f");
    ruling!(
        "Nyxborn Rollicker",
        "Unlike other Auras, an Aura with bestow isn't put into its owner's graveyard if it becomes unattached. Rather, the effect making it an Aura ends, it loses enchant creature, and it remains on the battlefield as an enchantment creature."
    );
    assert_supported("Night of Souls' Betrayal");
    let mut t = TestGame::new(2);
    // Night of Souls' Betrayal: "All creatures get -1/-1."
    t.battlefield(P1, "Night of Souls' Betrayal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let aura = rollicker_on(&mut t, bears);
    assert_eq!(t.pt(bears), (2, 2));
    // A spell destroys the Bears: as they leave, the Aura is a 1/1 creature getting -1/-1.
    destroy(&mut t, bears);
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    // The first check sees a creature with toughness 0 and puts it into the graveyard
    // (704.5f), in that check.
    assert!(t.g.check_sbas());
    assert_eq!(t.zone(aura), Zone::Graveyard(P0), "{}", t.dump_log());
}

#[test]
fn an_attachment_made_illegal_by_a_check_is_undone_by_the_next_check() {
    cr!("702.103f", "704.3", "704.5m", "702.16c");
    ruling!(
        "Boon Satyr",
        "Unlike other Auras, an Aura with bestow isn't put into its owner's graveyard if the enchanted creature leaves the battlefield or becomes an illegal creature for the Aura to enchant."
    );
    assert_supported("Boon Satyr");
    assert_supported("Ensoul Artifact");
    let mut t = TestGame::new(2);
    // Darksteel Relic is a 5/5 artifact creature while Ensoul Artifact ("Enchanted artifact
    // is a creature with base power and toughness 5/5 in addition to its other types.")
    // enchants it.
    let relic = t.battlefield(P0, "Darksteel Relic");
    let ensoul = t.battlefield(P0, "Ensoul Artifact");
    assert!(t.g.attach(ensoul, Entity::Object(relic)));
    t.g.recompute();
    assert!(t.obj_now(relic).is_creature());
    // Boon Satyr ({1}{G}{G} 4/2, bestow {3}{G}{G}, "Enchanted creature gets +4/+2.") cast
    // bestowed on it.
    t.lands(P0, "Forest", 5);
    let card = t.hand(P0, "Boon Satyr");
    t.cast(P0, card).method(BESTOW).target(relic).go();
    t.resolve_all();
    let satyr = t.g.current(card);
    assert!(is_bestowed(&t.g, satyr));
    assert_eq!(t.pt(relic), (9, 7));
    // The Relic gains protection from blue: Ensoul Artifact can't enchant it.
    run_effect(
        &mut t,
        None,
        P0,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::AddKeyword(
                Keyword::with_filter(KeywordKind::Protection, Filter::Color(Color::Blue))
                    .text("protection from blue"),
            )],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(relic)],
    );
    // The first check puts Ensoul Artifact into the graveyard (704.5m, 702.16c). As it
    // began the Relic was a creature, so the Satyr's attachment was legal: it stays
    // attached, an Aura.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert!(t.in_graveyard(P0, "Ensoul Artifact"));
    assert!(!t.obj_now(relic).is_creature());
    assert!(is_bestowed(&t.g, satyr), "{}", t.dump_log());
    assert_eq!(t.obj_now(satyr).attached_to, Some(Entity::Object(relic)));
    assert!(!t.obj_now(satyr).is(CardType::Creature));
    // The next check finds it attached to an illegal object: it becomes unattached and
    // ceases to be bestowed, a 4/2 enchantment creature, instead of going to the graveyard.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert!(!is_bestowed(&t.g, satyr));
    assert_eq!(t.obj_now(satyr).attached_to, None);
    assert!(t.obj_now(satyr).is_creature());
    assert_eq!(t.pt(satyr), (4, 2));
    assert_eq!(t.zone(satyr), Zone::Battlefield);
    assert!(t.on_battlefield(relic));
}

#[test]
fn a_bestowed_aura_on_a_creature_that_leaves_the_game_with_its_owner_ceases_in_that_check() {
    cr!("702.103f", "701.3d", "800.4a");
    ruling!(
        "Gnarled Scarhide",
        "If the enchanted creature leaves the battlefield, the Aura stops being an Aura and remains on the battlefield."
    );
    assert_supported("Gnarled Scarhide");
    let mut t = TestGame::with_config(3, mtg_engine::game::GameConfig::free_for_all());
    // P0 casts Gnarled Scarhide ({B} 2/1, bestow {3}{B}, "Enchanted creature gets +2/+1 and
    // can't block.") bestowed on P1's Bears.
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 4);
    let card = t.hand(P0, "Gnarled Scarhide");
    t.cast(P0, card).method(BESTOW).target(bears).go();
    t.resolve_all();
    let aura = t.g.current(card);
    assert!(is_bestowed(&t.g, aura));
    // P1 loses and leaves the game; the Bears leave with their owner (800.4a, leaving the
    // battlefield, 603.6c). In that check the Scarhide becomes unattached and ceases to be
    // bestowed: P0's 2/1 enchantment creature.
    t.g.players[1].life = 0;
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert!(!t.g.player(P1).in_game());
    assert!(!is_bestowed(&t.g, aura), "{}", t.dump_log());
    assert_eq!(t.obj_now(aura).attached_to, None);
    assert!(t.obj_now(aura).is_creature());
    assert_eq!(t.obj_now(aura).controller, P0);
    assert_eq!(t.pt(aura), (2, 1));
}
