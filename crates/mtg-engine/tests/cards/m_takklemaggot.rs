//! Takklemaggot (compiled: `oracle/patterns/return_aura_chosen_host_or_non_aura.rs`): when
//! the enchanted creature dies, its controller chooses a creature for it to enchant; with
//! none, it returns as a non-Aura enchantment that damages that player each upkeep.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{Color, ColorSet};
use mtg_engine::*;

fn takk_now(t: &TestGame) -> ObjectId {
    let v = t.named_on_battlefield("Takklemaggot");
    assert_eq!(v.len(), 1, "Takklemaggot on the battlefield");
    v[0]
}

fn kill(t: &mut TestGame, creature: ObjectId) {
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(creature).go();
    t.resolve_all();
}

#[test]
fn it_returns_attached_to_a_creature_its_controller_chooses() {
    cr!("608.2d");
    ruling!(
        "Takklemaggot",
        "The player who controlled the creature that went to the graveyard"
    );
    ruling!("Takklemaggot", "The player who controlled it when it left the battlefield is the same player that controls it");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // Listed first, so a default (or the wrong player's) choice would pick it.
    let elves = t.battlefield(P0, "Llanowar Elves");
    let giant = t.battlefield(P1, "Hill Giant");
    let takk = t.battlefield(P0, "Takklemaggot");
    t.g.attach(takk, Entity::Object(bears));
    t.answer_choose(P1, &[Entity::Object(giant)]);
    kill(&mut t, bears);
    let now = takk_now(&t);
    assert_eq!(t.obj_now(now).controller, P0);
    assert_eq!(t.obj_now(now).attached_to, Some(Entity::Object(giant)));
    assert!(t.on_battlefield(elves));
}

#[test]
fn with_no_creature_it_returns_as_a_non_aura_enchantment_that_damages_that_player() {
    // It enters as a non-Aura enchantment (CR 611.2e), so it needn't enchant anything.
    cr!("611.2e");
    ruling!(
        "Takklemaggot",
        "Takklemaggot returns to the battlefield as a non-Aura enchantment"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let takk = t.battlefield(P0, "Takklemaggot");
    t.g.attach(takk, Entity::Object(bears));
    kill(&mut t, bears);
    let now = takk_now(&t);
    let o = t.obj_now(now);
    assert_eq!(o.controller, P0);
    assert_eq!(o.attached_to, None);
    assert!(!o.chars.subtypes.iter().any(|s| s.as_str() == "Aura"));
    // At the beginning of that player's upkeep it deals them 1 damage; not on the
    // controller's.
    t.advance_to(P1, Step::Draw);
    assert_eq!(t.life(P1), 19);
    t.advance_to(P0, Step::Draw);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.life(P1), 19);
    assert!(t.on_battlefield(now));
}

#[test]
fn if_the_creature_is_exiled_it_just_goes_to_the_graveyard() {
    cr!("303.4c", "704.5m");
    ruling!("Takklemaggot", "If the creature leaves the battlefield without going to the graveyard, Takklemaggot is simply put into its owner's graveyard.");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    let takk = t.battlefield(P0, "Takklemaggot");
    t.g.attach(takk, Entity::Object(bears));
    t.lands(P0, "Plains", 1);
    let path = t.hand(P0, "Swords to Plowshares");
    t.cast(P0, path).target(bears).go();
    t.resolve_all();
    assert!(t.named_on_battlefield("Takklemaggot").is_empty());
    assert!(t.in_graveyard(P0, "Takklemaggot"));
}

#[test]
fn it_returns_only_if_still_in_the_graveyard() {
    cr!("603.10a", "400.7");
    ruling!("Takklemaggot", "When the ability resolves, if Takklemaggot is still in that graveyard, it's returned to the battlefield.");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    let takk = t.battlefield(P0, "Takklemaggot");
    t.g.attach(takk, Entity::Object(bears));
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(bears).go();
    t.resolve();
    t.settle();
    // The trigger is on the stack and Takklemaggot is in the graveyard: exile it first.
    assert_eq!(t.stack_len(), 1);
    let in_gy = t.g.current(takk);
    assert!(matches!(t.zone(in_gy), Zone::Graveyard(_)));
    t.g.exile_object(in_gy, None);
    t.resolve_all();
    assert!(t.named_on_battlefield("Takklemaggot").is_empty());
    assert!(t.in_exile("Takklemaggot"));
}

#[test]
fn the_choice_doesnt_target_but_must_be_a_creature_it_could_enchant() {
    cr!("608.2d", "115.10a", "702.16c", "702.18a");
    ruling!("Takklemaggot", "The ability doesn't target a creature, so a creature with shroud, for example, can be chosen. However, only a creature that can be legally enchanted by Takklemaggot can be chosen");
    ruling!(
        "Takklemaggot",
        "If the player can choose a creature, they must do so, no matter who controls it."
    );
    for asks_for_knight in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P1, "Grizzly Bears");
        // Protection from black: Takklemaggot can't enchant it.
        let knight = t.battlefield(P1, "White Knight");
        // Shroud: it can't be targeted, but it can be chosen.
        let swallower = t.battlefield(P0, "Simic Sky Swallower");
        let takk = t.battlefield(P0, "Takklemaggot");
        t.g.attach(takk, Entity::Object(bears));
        // P1 asks for the Knight (not a legal choice), or for no creature, and gets the only
        // creature that is a legal choice, their opponent's.
        let wanted = if asks_for_knight {
            vec![Entity::Object(knight)]
        } else {
            vec![]
        };
        t.answer_choose(P1, &wanted);
        kill(&mut t, bears);
        let offered: Vec<(Vec<Entity>, u32)> = t
            .offered()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities {
                    candidates, min, ..
                } if p == P1 => Some((candidates, min)),
                _ => None,
            })
            .collect();
        assert_eq!(offered, [(vec![Entity::Object(swallower)], 1)]);
        let now = takk_now(&t);
        assert_eq!(t.obj_now(now).attached_to, Some(Entity::Object(swallower)));
        assert_eq!(t.obj_now(now).controller, P0);
    }
}

#[test]
fn with_only_creatures_it_cant_enchant_it_returns_as_a_non_aura_enchantment() {
    cr!("702.16c", "611.2e");
    ruling!("Takklemaggot", "If the player can't choose a creature, Takklemaggot returns to the battlefield as a non-Aura enchantment, and that player is the player that Takklemaggot will deal damage to.");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let knight = t.battlefield(P1, "White Knight");
    let takk = t.battlefield(P0, "Takklemaggot");
    t.g.attach(takk, Entity::Object(bears));
    kill(&mut t, bears);
    let now = takk_now(&t);
    let o = t.obj_now(now);
    assert_eq!(o.attached_to, None);
    assert!(!o.chars.has_subtype("Aura"));
    assert!(!o.chars.keywords().any(|k| k.kind == KeywordKind::Enchant));
    assert!(t.on_battlefield(knight));
    // That player (the creature's controller, not Takklemaggot's) is dealt the damage.
    t.advance_to(P1, Step::Draw);
    assert_eq!(t.life(P1), 19);
    assert_eq!(t.life(P0), 20);
}

/// "A creature that this card could enchant": the card in the graveyard (CR 603.6e), not
/// the Aura as it last existed on the battlefield. Takklemaggot was made white there, so
/// as a permanent it could have enchanted the creature with protection from black, but
/// the black card can't: only the one with protection from white can be chosen.
#[test]
fn it_could_enchant_is_about_the_card_in_the_graveyard() {
    cr!("603.6e", "702.16c");
    ruling!(
        "Takklemaggot",
        "only a creature that can be legally enchanted by Takklemaggot can be chosen, so a creature with protection from black, for example, can't be chosen"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // Protection from black, then protection from white.
    let white_knight = t.battlefield(P1, "White Knight");
    let black_knight = t.battlefield(P1, "Black Knight");
    let takk = t.battlefield(P0, "Takklemaggot");
    t.g.attach(takk, Entity::Object(bears));
    // Blind Seer: "{1}{U}: Target spell or permanent becomes the color of your choice
    // until end of turn." White.
    let seer = t.battlefield(P0, "Blind Seer");
    t.lands(P0, "Island", 2);
    let white = Color::ALL.iter().position(|c| *c == Color::White).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(white));
    t.activate(P0, seer, 0, &[Entity::Object(takk)]).unwrap();
    t.resolve();
    t.g.recompute();
    assert_eq!(t.obj_now(takk).chars.colors, ColorSet::single(Color::White));
    // P1 asks for the White Knight: not a legal choice for the black card.
    t.answer_choose(P1, &[Entity::Object(white_knight)]);
    let from = t.asked().len();
    kill(&mut t, bears);
    let offered: Vec<Entity> = t.asked()[from..]
        .iter()
        .find_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P1 => Some(candidates.clone()),
            _ => None,
        })
        .expect("P1 chooses a creature");
    assert!(!offered.contains(&Entity::Object(white_knight)));
    assert!(offered.contains(&Entity::Object(black_knight)));
    let now = takk_now(&t);
    assert_eq!(
        t.obj_now(now).attached_to,
        Some(Entity::Object(black_knight))
    );
    assert!(t.obj_now(now).chars.colors.contains(Color::Black));
}
