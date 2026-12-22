//! "Whenever a player casts their first multicolored spell each turn, each other player
//! draws a card." (Zenith Chronicler): "each other player" is each player other than the
//! player who cast the spell, not other than the ability's controller ("you", CR 109.5): the
//! text is read by the rules of English (CR 608.2c), and "other" contrasts with the player the
//! sentence names. When an opponent casts the spell, Zenith Chronicler's controller draws and
//! the caster doesn't. (Found by forge-compare-2: compiled as "each player other than you".)

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn cast_helix(t: &mut TestGame, caster: PlayerId, at: PlayerId) {
    t.lands(caster, "Mountain", 1);
    t.lands(caster, "Plains", 1);
    let helix = t.hand(caster, "Lightning Helix");
    t.cast(caster, helix).target(Entity::Player(at)).go();
    t.resolve_all();
}

#[test]
fn zenith_chronicler_an_opponent_casts_the_others_draw() {
    cr!("109.5", "603.2", "608.2c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zenith Chronicler");
    t.set_step(P1, Step::PrecombatMain);
    let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
    cast_helix(&mut t, P1, P0);
    assert_eq!(
        t.hand_size(P0),
        h0 + 1,
        "Zenith Chronicler's controller draws"
    );
    assert_eq!(t.hand_size(P1), h1, "the caster doesn't draw");
}

#[test]
fn zenith_chronicler_its_controller_casts_the_opponent_draws() {
    cr!("109.5", "603.2", "608.2c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zenith Chronicler");
    t.set_step(P0, Step::PrecombatMain);
    let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
    cast_helix(&mut t, P0, P1);
    assert_eq!(t.hand_size(P0), h0);
    assert_eq!(t.hand_size(P1), h1 + 1);
}

#[test]
fn zenith_chronicler_in_multiplayer_everyone_but_the_caster_draws() {
    cr!("109.5", "603.2", "608.2c");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Zenith Chronicler");
    t.set_step(P1, Step::PrecombatMain);
    let hands: Vec<usize> = [P0, P1, P2].iter().map(|p| t.hand_size(*p)).collect();
    cast_helix(&mut t, P1, P2);
    assert_eq!(t.hand_size(P0), hands[0] + 1);
    assert_eq!(t.hand_size(P1), hands[1]);
    assert_eq!(t.hand_size(P2), hands[2] + 1);
}

/// "When this creature dies, if it had one or more -1/-1 counters on it, its owner draws
/// that many cards and each other player loses that much life." (Oft-Nabbed Goat): "each
/// other player" is each player other than its owner, whoever controls the Goat (and so the
/// ability, CR 603.3a) when it dies.
#[test]
fn oft_nabbed_goat_each_player_other_than_its_owner_loses_life() {
    cr!("109.5", "603.3a", "608.2c");
    let mut t = TestGame::new(2);
    let goat = t.battlefield(P1, "Oft-Nabbed Goat");
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Swamp", 4);
    // P0 nabs the Goat: P0 draws, gains control of it and puts a -1/-1 counter on it.
    t.activate(P0, goat, 0, &[])
        .expect("an opponent of its controller activates it");
    t.resolve_all();
    assert_eq!(t.obj_now(goat).controller, P0);
    let (life0, life1) = (t.life(P0), t.life(P1));
    let (hand0, hand1) = (t.hand_size(P0), t.hand_size(P1));
    let murder = t.hand(P0, "Murder");
    t.cast(P0, murder).target(goat).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Oft-Nabbed Goat"));
    // Its owner (P1) draws one card; each other player (P0, who controlled it) loses 1.
    assert_eq!(t.hand_size(P1), hand1 + 1);
    assert_eq!(t.hand_size(P0), hand0);
    assert_eq!(t.life(P0), life0 - 1);
    assert_eq!(t.life(P1), life1);
}

/// No card says it, but the reading must not be applied where "you" is named first: in
/// "Whenever an opponent casts a spell, you draw a card and each other player loses 1 life."
/// "each other player" contrasts with you (as in Words of Wisdom's "You draw two cards, then
/// each other player draws a card."), so the caster loses life and you don't.
#[test]
fn each_other_player_after_you_is_each_player_other_than_you() {
    cr!("109.5", "608.2c");
    use mtg_engine::oracle::{self, CompileContext};
    let text =
        "Whenever an opponent casts a spell, you draw a card and each other player loses 1 life.";
    let tl = TypeLine::parse("Enchantment");
    let ctx = CompileContext {
        card_name: "Test Ledger",
        full_name: "Test Ledger",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    let def = mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new("Test Ledger"),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    });
    let mut t = TestGame::new(2);
    t.custom(P0, def, mtg_engine::object::Zone::Battlefield);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Island", 1);
    let opt = t.hand(P1, "Opt");
    let h0 = t.hand_size(P0);
    t.cast(P1, opt).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), h0 + 1, "you draw a card");
    assert_eq!(t.life(P1), 19, "the caster is a player other than you");
    assert_eq!(t.life(P0), 20);
}
