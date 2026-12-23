//! CR 508.5, 802.2a: an ability of an Aura or Equipment that refers to both the creature
//! it's attached to and a defending player means the player that creature is attacking, or
//! was attacking before it was removed from combat. (Regression: with several defending
//! players, it was the first of them.)

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

fn damage(t: &TestGame, o: ObjectId) -> i32 {
    t.obj_now(o).damage as i32
}

#[test]
fn an_auras_defending_player_is_the_player_the_enchanted_creature_attacks() {
    cr!("508.5", "802.2a");
    // Latulla's Orders: "Whenever enchanted creature deals combat damage to defending
    // player, you may destroy target artifact that player controls."
    for (attacked, other) in [(P1, P2), (P2, P1)] {
        let mut t = TestGame::new(3);
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let orders = t.battlefield(P0, "Latulla's Orders");
        assert!(t.g.attach(orders, obj(giant)));
        let theirs = t.battlefield(attacked, "Sol Ring");
        let spared = t.battlefield(other, "Sol Ring");
        t.answer_yes(P0, true);
        t.set_step(P0, Step::BeginningOfCombat);
        let attacks = [
            (giant, Entity::Player(attacked)),
            (bears, Entity::Player(other)),
        ];
        t.attack(&attacks, &[]);
        assert_eq!((t.life(attacked), t.life(other)), (17, 18));
        assert!(!t.on_battlefield(theirs), "{attacked:?} is attacked");
        assert!(t.on_battlefield(spared), "{attacked:?} is attacked");
    }
}

#[test]
fn an_equipments_defending_player_is_the_player_the_equipped_creature_attacks() {
    cr!("508.5", "802.2a");
    // Kusari-Gama: "Whenever equipped creature deals damage to a blocking creature, this
    // Equipment deals that much damage to each other creature defending player controls."
    // The Giant survives a Wall of Stone; a Craw Wurm kills it before the ability resolves.
    for (attacked, other) in [(P1, P2), (P2, P1)] {
        for (blocker, survives) in [("Wall of Stone", true), ("Craw Wurm", false)] {
            let mut t = TestGame::new(3);
            let giant = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let gama = t.battlefield(P0, "Kusari-Gama");
            assert!(t.g.attach(gama, obj(giant)));
            let blocks = t.battlefield(attacked, blocker);
            let theirs = t.battlefield(attacked, "Ancient Brontodon");
            let spared = t.battlefield(other, "Ancient Brontodon");
            t.set_step(P0, Step::BeginningOfCombat);
            let attacks = [
                (giant, Entity::Player(attacked)),
                (bears, Entity::Player(other)),
            ];
            t.attack(&attacks, &[(blocks, giant)]);
            assert_eq!(t.on_battlefield(giant), survives);
            assert_eq!(
                [blocks, theirs, spared].map(|o| damage(&t, o)),
                [3, 3, 0],
                "{attacked:?} is attacked, blocked by {blocker}"
            );
        }
    }
}
