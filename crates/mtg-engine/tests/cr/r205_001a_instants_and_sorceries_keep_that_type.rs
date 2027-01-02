//! CR 205.1a: when an effect sets an object's card types, "an object with either the instant or
//! sorcery card type retains that type". No card does this to an instant or sorcery so far, so the
//! effects are those of custom cards.

use crate::r609_common::{continuous, permanent};
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// An enchantment whose ability says that the cards, or spells, in `zone` "are artifacts".
fn forge(zone: ZoneKind) -> CardDef {
    let artifact = Modification::SetTypes {
        types: vec![CardType::Artifact],
        subtypes: vec![],
    };
    let ability = continuous(Filter::InZone(zone), vec![artifact]);
    permanent("Forge", &[CardType::Enchantment], vec![ability])
}

/// The card types and subtypes of the object now.
fn type_line(t: &mut TestGame, id: ObjectId) -> (CardTypeSet, Vec<String>) {
    t.g.recompute();
    let c = &t.obj_now(id).chars;
    (
        c.card_types,
        c.subtypes.iter().map(|s| s.to_string()).collect(),
    )
}

/// In a graveyard: an instant or sorcery card is an artifact too, and keeps its spell type; other
/// cards are artifacts and nothing else, without the subtypes that went with the other card types.
#[test]
fn an_instant_or_sorcery_card_keeps_that_type_as_its_card_types_are_set() {
    cr!("205.1a");
    let only = |ts: &[CardType]| {
        let mut set = CardTypeSet::default();
        for t in ts {
            set.insert(*t);
        }
        set
    };
    let mut t = TestGame::new(2);
    let cards = [
        ("Lightning Bolt", Some(CardType::Instant), vec![]),
        ("Divination", Some(CardType::Sorcery), vec![]),
        ("Lava Spike", Some(CardType::Sorcery), vec!["Arcane"]),
        ("Grizzly Bears", None, vec![]),
        ("Forest", None, vec![]),
    ];
    let ids = cards.clone().map(|(name, ..)| t.graveyard(P0, name));
    t.custom(P0, forge(ZoneKind::Graveyard), Zone::Battlefield);
    for (id, (name, kept, subtypes)) in ids.into_iter().zip(cards) {
        let types: Vec<CardType> = [CardType::Artifact].into_iter().chain(kept).collect();
        let now = type_line(&mut t, id);
        assert_eq!(now.0, only(&types), "{name}");
        assert_eq!(now.1, subtypes, "{name}");
    }
}

/// On the stack: an instant spell still resolves as one (608.2), and isn't put onto the battlefield
/// as an artifact spell would be (608.3).
#[test]
fn an_instant_spell_whose_card_types_are_set_resolves_as_an_instant() {
    cr!("205.1a", "608.2n", "608.3a");
    let mut t = TestGame::new(2);
    t.custom(P0, forge(ZoneKind::Stack), Zone::Battlefield);
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Forest", 2);
    let card = t.hand(P0, "Lightning Bolt");
    let bolt = t.cast(P0, card).target(Entity::Player(P1)).go();
    let (types, _) = type_line(&mut t, bolt);
    assert!(types.contains(CardType::Instant) && types.contains(CardType::Artifact));
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(t.in_graveyard(P0, "Lightning Bolt"));
    let card = t.hand(P0, "Grizzly Bears");
    let bears = t.cast(P0, card).go();
    let (types, subtypes) = type_line(&mut t, bears);
    assert_eq!(types, CardTypeSet::single(CardType::Artifact));
    assert!(subtypes.is_empty());
    t.resolve_all();
    assert!(!t.named_on_battlefield("Grizzly Bears").is_empty());
}
