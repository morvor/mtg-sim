//! CR 109.2: "a creature" or "a Pirate you control" that deals damage is a permanent, as the
//! text says neither "source", "spell" nor "card": not a card that deals damage with an ability
//! that works in its owner's hand (channel, "when you cycle this card"). The effects of static
//! abilities on damage are an exception (CR 609.7c).

use crate::r601_audit_common::{add_mana, supported};
use mtg_engine::decision::Action;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::*;

/// `p` activates the ability that `card` has in their hand (channel or cycling), and everything
/// on the stack resolves.
fn use_from_hand(t: &mut TestGame, p: PlayerId, card: &str, target: Option<Entity>) {
    supported(card);
    let c = t.hand(p, card);
    t.library_top(p, "Wastes");
    add_mana(t, p, ManaType::R, 3);
    add_mana(t, p, ManaType::C, 3);
    if let Some(e) = target {
        t.answer_targets(p, &[e]);
    }
    t.g.turn.priority = Some(p);
    let a = (t.g.legal_actions(p).into_iter())
        .find(|a| matches!(a, Action::Activate { source, .. } if *source == c))
        .expect("an ability that works in the hand");
    t.g.perform_action(p, a).unwrap();
    t.resolve_all();
}

/// `p` sacrifices their Mogg Fanatic, which deals 1 damage to `to`.
fn mogg_fanatic(t: &mut TestGame, p: PlayerId, to: Entity) {
    let fanatic = t.battlefield(p, "Mogg Fanatic");
    t.activate(p, fanatic, 0, &[to]).unwrap();
    t.resolve_all();
}

#[test]
fn a_cycled_pirate_card_isnt_a_pirate_you_control() {
    // Malcolm, Keen-Eyed Navigator: "Whenever one or more Pirates you control deal damage to
    // your opponents, you create a Treasure token for each opponent dealt damage." Magmakin
    // Artillerist, a Pirate, deals 1 damage to each opponent when its owner cycles it, and that
    // much when they discard cards while it's on the battlefield.
    cr!("109.2");
    for name in ["Malcolm, Keen-Eyed Navigator", "Essence Sliver"] {
        supported(name);
    }
    let treasures = |t: &TestGame| {
        t.g.permanents()
            .filter(|o| o.chars.has_subtype("Treasure"))
            .count()
    };
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Malcolm, Keen-Eyed Navigator");
    use_from_hand(&mut t, P0, "Magmakin Artillerist", None);
    assert_eq!((t.life(P1), t.life(P2)), (19, 19));
    assert_eq!(treasures(&t), 0);
    t.battlefield(P0, "Magmakin Artillerist");
    let card = t.hand(P0, "Wastes");
    t.g.discard(P0, card, None);
    t.settle();
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (18, 18));
    assert_eq!(treasures(&t), 2);
    // Essence Sliver: "Whenever a Sliver deals damage, its controller gains that much life." One
    // sacrificed to deal the damage does so as it last existed on the battlefield (CR 113.7a).
    cr!("113.7a");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Essence Sliver");
    let acidic = t.battlefield(P0, "Acidic Sliver");
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, acidic, 0, &[P1.into()]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (22, 18));
}

#[test]
fn a_creature_or_spell_is_neither_when_its_card_deals_damage() {
    // Justice: "Whenever a red creature or spell deals damage, this enchantment deals that much
    // damage to that creature's or spell's controller." Ghost-Lit Raider's channel ability makes
    // the discarded card deal the damage.
    cr!("109.2");
    supported("Justice");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Justice");
    let giant = t.battlefield(P0, "Hill Giant");
    use_from_hand(&mut t, P1, "Ghost-Lit Raider", Some(giant.into()));
    assert!(t.in_graveyard(P0, "Hill Giant"));
    assert_eq!(t.life(P1), 20);
    // A spell and a creature, the latter as it last existed.
    let bolt = t.hand(P1, "Lightning Bolt");
    add_mana(&mut t, P1, ManaType::R, 1);
    t.cast(P1, bolt).target(P0).go();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (17, 17));
    mogg_fanatic(&mut t, P1, P0.into());
    assert_eq!((t.life(P0), t.life(P1)), (16, 16));
}

#[test]
fn a_resolved_spell_prevents_only_damage_from_creature_permanents() {
    // Ethereal Haze: "Prevent all damage that would be dealt by creatures this turn."
    cr!("109.2", "113.7a");
    interp!("creatures-as-sources-for-resolved-effects");
    supported("Ethereal Haze");
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 1);
    let haze = t.hand(P0, "Ethereal Haze");
    t.cast(P0, haze).go();
    t.resolve();
    let giant = t.battlefield(P0, "Hill Giant");
    use_from_hand(&mut t, P1, "Ghost-Lit Raider", Some(giant.into()));
    assert!(t.in_graveyard(P0, "Hill Giant"));
    mogg_fanatic(&mut t, P1, P0.into());
    assert_eq!(t.life(P0), 20);
}

#[test]
fn a_static_ability_applies_to_cards_with_the_property_too() {
    cr!("609.7c");
    // Uncle Istvan: "Prevent all damage that would be dealt to this creature by creatures."
    supported("Uncle Istvan");
    let mut t = TestGame::new(2);
    let istvan = t.battlefield(P0, "Uncle Istvan");
    use_from_hand(&mut t, P1, "Ghost-Lit Raider", Some(istvan.into()));
    assert!(t.on_battlefield(istvan));
    // Gratuitous Violence: "If a creature you control would deal damage to a permanent or
    // player, it deals double that damage instead." (A card in a graveyard is its owner's.)
    supported("Gratuitous Violence");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Gratuitous Violence");
    use_from_hand(&mut t, P0, "Magmakin Artillerist", None);
    assert_eq!(t.life(P1), 18);
}
