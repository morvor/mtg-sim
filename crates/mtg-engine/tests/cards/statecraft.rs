//! Statecraft: "Prevent all combat damage that would be dealt to and dealt by creatures you control."

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Whose combat damage it prevents (CR 615.1a): that of its controller's creatures, blocked or not,
/// and what would be dealt to them. An opponent's creature deals its combat damage to the player, and
/// damage that isn't combat damage is dealt.
#[test]
fn statecraft_prevents_combat_damage_to_and_by_your_creatures() {
    cr!("615.1a", "510.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Statecraft");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let lions = t.battlefield(P1, "Savannah Lions");
    let damage = |t: &TestGame| [bears, giant, lions].map(|c| t.obj(c).damage);
    t.set_step(P0, Step::PrecombatMain);
    let p1 = Entity::Player(P1);
    t.attack(&[(giant, p1), (bears, p1)], &[(lions, bears)]);
    assert_eq!((t.life(P1), damage(&t)), (20, [0; 3]));
    t.advance_to(P1, Step::PrecombatMain);
    t.attack(&[(lions, Entity::Player(P0))], &[]);
    assert_eq!((t.life(P0), damage(&t)), (18, [0; 3]));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::PrecombatMain);
    t.attack(&[(lions, Entity::Player(P0))], &[(giant, lions)]);
    assert_eq!((t.life(P0), damage(&t)), (18, [0; 3]));
    // Not combat damage.
    t.lands(P0, "Mountain", 1);
    let shock = t.hand(P0, "Shock");
    t.g.turn.priority = Some(P0);
    t.cast(P0, shock).targets(&[Entity::Object(bears)]).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}
