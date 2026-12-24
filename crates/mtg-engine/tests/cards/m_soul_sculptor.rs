//! Soul Sculptor (formerly hand-written; compiled by `src/oracle/patterns/until_spell_cast.rs` and `src/kw/until_spell_cast.rs`).

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn an_enchantment_until_a_player_casts_a_creature_spell() {
    cr!("611.2a", "205.1a", "613.1d", "613.1f");
    ruling!("Soul Sculptor", "is just an enchantment with no abilities");
    let mut t = TestGame::new(2);
    let sculptor = t.battlefield(P0, "Soul Sculptor");
    let angel = t.battlefield(P1, "Serra Angel");
    t.lands(P0, "Plains", 2);
    t.activate(P0, sculptor, 0, &[Entity::Object(angel)])
        .unwrap();
    t.resolve_all();
    let o = t.obj_now(angel);
    assert!(o.is(CardType::Enchantment));
    assert!(!o.is_creature());
    assert!(o.chars.abilities.is_empty());
    // A noncreature spell doesn't end it.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert!(!t.obj_now(angel).is_creature());
    // Nor does the end of the turn: it lasts until a creature spell is cast.
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.obj_now(angel).is_creature());
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!t.obj_now(angel).is_creature());
    t.lands(P0, "Forest", 2);
    let bear = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bear).go();
    assert!(t.obj_now(angel).is_creature());
}

#[test]
fn any_players_creature_spell_ends_it_even_an_artifact_creature() {
    cr!("611.2a", "601.2i");
    ruling!(
        "Soul Sculptor",
        "A “creature spell” is any spell with the type Creature, even if it has other types such as Artifact or Enchantment."
    );
    let mut t = TestGame::new(2);
    let sculptor = t.battlefield(P0, "Soul Sculptor");
    let angel = t.battlefield(P1, "Serra Angel");
    t.lands(P0, "Plains", 2);
    t.activate(P0, sculptor, 0, &[Entity::Object(angel)])
        .unwrap();
    t.resolve_all();
    assert!(!t.obj_now(angel).is_creature());
    assert!(t.obj_now(angel).chars.abilities.is_empty());
    // The opponent casts Ornithopter (an artifact creature spell): the effect ends as it's
    // cast, before it resolves.
    t.advance_to(P1, Step::PrecombatMain);
    let thopter = t.hand(P1, "Ornithopter");
    t.cast(P1, thopter).go();
    assert_eq!(t.stack_len(), 1);
    let o = t.obj_now(angel);
    assert!(o.is_creature());
    assert!(o.has_keyword(KeywordKind::Flying) && o.has_keyword(KeywordKind::Vigilance));
}
