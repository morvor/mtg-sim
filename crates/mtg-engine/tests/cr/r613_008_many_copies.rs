//! CR 613.8: hundreds of copies of a permanent with a static ability. None of their effects
//! depends on another, so working out the board takes time growing with the number of
//! copies, not with its cube (Primal Vigor and Chrome Dome in the every-card sweep).

use mtg_data::cr;
use mtg_engine::ability::{Ability, AbilityKind};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Seven Primal Vigors make each token 128: two activations of Chrome Dome copying an
/// Equipment that gives its creature toughness and an ability make 256 of them.
#[test]
fn hundreds_of_copies_of_an_equipment() {
    cr!("613.8a", "613.8b", "613.1f", "613.4c");
    let mut t = TestGame::new(2);
    for _ in 0..7 {
        t.battlefield(P0, "Primal Vigor");
    }
    let dome = t.battlefield(P0, "Chrome Dome");
    let armor = t.battlefield(P0, "Leather Armor");
    let robot = t.battlefield(P0, "Ornithopter");
    t.lands(P0, "Wastes", 10);
    t.activate(P0, armor, 0, &[Entity::Object(robot)]).unwrap();
    t.resolve_all();
    for _ in 0..2 {
        t.activate(P0, dome, 0, &[Entity::Object(armor)]).unwrap();
        t.resolve_all();
    }
    let copies = t.named_on_battlefield("Leather Armor");
    assert_eq!(copies.len(), 1 + 2 * 128);
    // The one attached gives +0/+1 and ward, Chrome Dome +1/+0; the unattached copies give
    // nothing.
    assert_eq!(t.pt(robot), (1, 3));
    let wards = |t: &TestGame| {
        let abilities = &t.g.obj(robot).chars.abilities;
        let ward = |a: &&Ability| matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == KeywordKind::Ward);
        abilities.iter().filter(ward).count()
    };
    assert_eq!(wards(&t), 1);
    // A copy that becomes attached gives its own.
    let copy = copies.into_iter().find(|c| *c != armor).unwrap();
    t.activate(P0, copy, 0, &[Entity::Object(robot)]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(robot), (1, 4));
    assert_eq!(wards(&t), 2);
}
