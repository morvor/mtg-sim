//! CR 508.5a, 802.2a: which player "defending player" means in a game with several defending
//! players — the one each attacking creature is attacking, or, when no attacking creature
//! says which, one the controller of the spell or ability chooses.

use super::r506_common::*;
use mtg_engine::casting::Illegal;
use mtg_engine::decision::Decision;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn supported(name: &str) {
    assert!(card(name).is_fully_supported(), "{name} is supported");
}

/// The candidates of the most recent target choice asked of `p`.
fn offered(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .expect("a target choice")
}

#[test]
fn an_effect_on_all_attacking_creatures_looks_at_the_player_each_attacks() {
    cr!("508.5", "508.5a", "802.2a");
    // "Each attacking creature gets +1/+0 until end of turn for each nonbasic land
    // defending player controls."
    supported("Mercadia's Downfall");
    let mut t = TestGame::new(3);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Seat of the Synod");
    t.lands(P2, "Seat of the Synod", 2);
    t.lands(P2, "Forest", 1);
    t.lands(P0, "Mountain", 3);
    let c = t.hand(P0, "Mercadia's Downfall");
    declare(&mut t, &[(a, Entity::Player(P1)), (b, Entity::Player(P2))]);
    go_to(&mut t, Step::DeclareAttackers);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!((t.pt(a), t.pt(b)), ((3 + 1, 3), (3 + 2, 3)));
}

/// P0 attacks P1 with the first creature returned and P2 with the second; P1 and P2 each
/// control one of the other two, which block them if `step` is the declare blockers step.
fn two_attacked(name: &str, land: &str, step: Step) -> (TestGame, ObjectId, [ObjectId; 4]) {
    supported(name);
    let mut t = TestGame::new(3);
    t.lands(P0, land, 3);
    let c = t.hand(P0, name);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    let x = t.battlefield(P1, "Craw Wurm");
    let y = t.battlefield(P2, "Craw Wurm");
    declare(&mut t, &[(a, Entity::Player(P1)), (b, Entity::Player(P2))]);
    if step == Step::DeclareBlockers {
        block(&mut t, P1, &[(x, a)]);
        block(&mut t, P2, &[(y, b)]);
    }
    go_to(&mut t, step);
    (t, c, [a, b, x, y])
}

#[test]
fn the_controller_of_a_spell_chooses_the_defending_player_with_its_target() {
    cr!("508.5a", "802.2a", "115.1", "601.2c");
    // "Target creature defending player controls": the spell refers to no attacking
    // creature, so its controller chooses one of the defending players.
    for second in [false, true] {
        // "... gets +3/+0 until end of turn. That creature can block up to two additional
        // creatures this turn."
        let (mut t, c, [a, b, x, y]) = two_attacked("Yare", "Plains", Step::DeclareAttackers);
        let (to, not) = if second { (y, x) } else { (x, y) };
        t.cast(P0, c).target(to).go();
        let o = offered(&t, P0);
        assert!(o.contains(&obj(x)) && o.contains(&obj(y)), "{o:?}");
        assert!(!o.contains(&obj(a)) && !o.contains(&obj(b)), "{o:?}");
        t.resolve_all();
        assert_eq!((t.pt(to), t.pt(not)), ((6 + 3, 4), (6, 4)));
        // "... can block any number of creatures this turn. It blocks each attacking
        // creature this turn if able."
        let (mut t, c, [_, _, x, y]) =
            two_attacked("Blaze of Glory", "Plains", Step::DeclareAttackers);
        t.cast(P0, c).target(if second { y } else { x }).go();
        let o = offered(&t, P0);
        assert!(o.contains(&obj(x)) && o.contains(&obj(y)), "{o:?}");
        t.resolve_all();
        // Neither player declares a block of their own accord.
        block(&mut t, P1, &[]);
        block(&mut t, P2, &[]);
        go_to(&mut t, Step::DeclareBlockers);
        assert_eq!((t.g.is_blocking(x), t.g.is_blocking(y)), (!second, second));
        // "Remove target creature defending player controls from combat. ..."
        let (mut t, c, [a, b, x, y]) =
            two_attacked("False Orders", "Mountain", Step::DeclareBlockers);
        assert!(t.g.is_blocking(x) && t.g.is_blocking(y));
        t.answer_yes(P0, false);
        t.cast(P0, c).target(if second { y } else { x }).go();
        let o = offered(&t, P0);
        assert!(o.contains(&obj(x)) && o.contains(&obj(y)), "{o:?}");
        assert!(!o.contains(&obj(a)) && !o.contains(&obj(b)), "{o:?}");
        t.resolve_all();
        assert_eq!((t.g.is_blocking(x), t.g.is_blocking(y)), (second, !second));
    }
    // Not a player who isn't a defending player: without the attack multiple players option
    // the attacking player chose one opponent (CR 506.2a).
    cr!("506.2a");
    let config = GameConfig {
        attack_multiple_players: false,
        ..GameConfig::default()
    };
    let mut t = TestGame::with_config(3, config);
    t.lands(P0, "Plains", 3);
    let c = t.hand(P0, "Yare");
    let x = t.battlefield(P1, "Craw Wurm");
    let y = t.battlefield(P2, "Craw Wurm");
    t.answer_choose(P0, &[Entity::Player(P2)]);
    t.set_step(P0, Step::BeginningOfCombat);
    t.cast(P0, c).target(y).go();
    let o = offered(&t, P0);
    assert!(o.contains(&obj(y)) && !o.contains(&obj(x)), "{o:?}");
}

#[test]
fn a_flagbearer_that_must_be_the_target_says_which_defending_player() {
    // Coalition Honor Guard: "While an opponent is choosing targets as part of casting a spell
    // they control or activating an ability they control, that player must choose at least one
    // Flagbearer on the battlefield if able."
    cr!("508.5a", "601.2c", "608.2b");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    supported("Coalition Honor Guard");
    for callaphe in [false, true] {
        let (mut t, c, [_, _, x, _]) = two_attacked("Yare", "Plains", Step::DeclareAttackers);
        let guard = t.battlefield(P2, "Coalition Honor Guard");
        if callaphe {
            // "Creatures and enchantments you control have "Spells your opponents cast that
            // target this permanent cost {1} more to cast."" (A cost that depends on the
            // target: the engine takes any legal target for an answer, then replaces it.)
            t.battlefield(P2, "Callaphe, Beloved of the Sea");
            t.lands(P0, "Plains", 1);
        }
        // P0 chooses P1's creature, but P2's Flagbearer must be chosen: P2 is the defending
        // player meant, and the target is still legal as Yare resolves.
        let spell = t.cast(P0, c).target(x).go();
        let targets = &t.obj(spell).stack.as_ref().unwrap().chosen[0].targets;
        assert_eq!(*targets, [[obj(guard)]]);
        t.resolve_all();
        assert_eq!((t.pt(guard), t.pt(x)), ((2 + 3, 4), (6, 4)));
    }
}

#[test]
fn a_copy_means_the_same_defending_player() {
    // Twincast: "Copy target instant or sorcery spell. You may choose new targets for the
    // copy."
    cr!("508.5a", "707.10", "707.10c");
    interp!("copy-keeps-the-defending-player");
    supported("Twincast");
    let (mut t, c, [_, _, x, y]) = two_attacked("Yare", "Plains", Step::DeclareAttackers);
    let other = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    let yare = t.cast(P0, c).target(x).go();
    let twincast = t.hand(P0, "Twincast");
    t.cast(P0, twincast).target(yare).go();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(other)]);
    t.resolve();
    // P1's creatures, not P2's.
    let o = offered(&t, P0);
    assert!(o.contains(&obj(other)) && !o.contains(&obj(y)), "{o:?}");
    t.resolve_all();
    assert_eq!((t.pt(other), t.pt(x), t.pt(y)), ((5, 2), (9, 4), (6, 4)));
}

#[test]
fn an_attacking_creatures_own_ability_means_the_player_it_attacks() {
    cr!("508.5", "802.2a");
    // "{R}: This creature deals 1 damage to target creature defending player controls.
    // Activate only if this creature is attacking."
    supported("Ancient Hellkite");
    for (attacked, x_ok) in [(P1, true), (P2, false)] {
        let mut t = TestGame::new(3);
        let h = t.battlefield(P0, "Ancient Hellkite");
        let g = t.battlefield(P0, "Hill Giant");
        let x = t.battlefield(P1, "Craw Wurm");
        let y = t.battlefield(P2, "Craw Wurm");
        t.lands(P0, "Mountain", 1);
        let other = if attacked == P1 { P2 } else { P1 };
        declare(
            &mut t,
            &[(h, Entity::Player(attacked)), (g, Entity::Player(other))],
        );
        go_to(&mut t, Step::DeclareAttackers);
        t.activate(P0, h, 0, &[obj(if x_ok { x } else { y })])
            .unwrap();
        let o = offered(&t, P0);
        assert_eq!((o.contains(&obj(x)), o.contains(&obj(y))), (x_ok, !x_ok));
    }
}

#[test]
fn an_activation_condition_about_the_defending_player_may_be_true_of_any_of_them() {
    cr!("508.5a", "602.5b", "802.2a");
    // Arcum's Sleigh: "Activate only during combat and only if defending player controls a
    // snow land." Kjeldoran Guard: "... and only if defending player controls no snow
    // lands." The ability's controller chooses the defending player it means.
    let activate = |name: &str, snow: &[PlayerId]| -> Result<(), Illegal> {
        supported(name);
        let mut t = TestGame::new(3);
        let s = t.battlefield(P0, name);
        let a = t.battlefield(P0, "Hill Giant");
        t.lands(P0, "Snow-Covered Forest", 2);
        for p in snow {
            t.battlefield(*p, "Snow-Covered Forest");
        }
        declare(&mut t, &[(a, Entity::Player(P1))]);
        go_to(&mut t, Step::DeclareAttackers);
        t.activate(P0, s, 0, &[obj(a)])?;
        t.resolve_all();
        let o = t.obj_now(a);
        assert!(o.has_keyword(KeywordKind::Vigilance) || t.pt(a) == (4, 4));
        Ok(())
    };
    for (snow, sleigh, guard) in [
        (&[][..], false, true),
        (&[P1], true, true),
        (&[P2], true, true),
        (&[P1, P2], true, false),
    ] {
        assert_eq!(activate("Arcum's Sleigh", snow).is_ok(), sleigh, "{snow:?}");
        assert_eq!(activate("Kjeldoran Guard", snow).is_ok(), guard, "{snow:?}");
    }
}

#[test]
fn the_defending_player_chosen_with_a_target_is_that_player_until_the_spell_resolves() {
    cr!("508.5a", "802.2a", "608.2b");
    // P0 chooses P1 by targeting P1's creature. In response P2, another defending player,
    // gains control of it (Ray of Command: "Untap target creature an opponent controls and
    // gain control of it until end of turn."): it's no longer a creature the defending
    // player controls, and the spell doesn't resolve.
    for taken in [false, true] {
        let (mut t, c, [_, _, x, _]) = two_attacked("Yare", "Plains", Step::DeclareAttackers);
        t.lands(P2, "Island", 4);
        let ray = t.hand(P2, "Ray of Command");
        t.cast(P0, c).target(x).go();
        if taken {
            t.cast(P2, ray).target(x).go();
            t.resolve();
            assert_eq!(t.obj_now(x).controller, P2);
        }
        t.resolve_all();
        assert_eq!(t.pt(x), (if taken { 6 } else { 9 }, 4), "taken: {taken}");
        assert!(t.in_graveyard(P0, "Yare"));

        let (mut t, c, [_, _, x, _]) =
            two_attacked("False Orders", "Mountain", Step::DeclareAttackers);
        go_to(&mut t, Step::DeclareBlockers);
        t.lands(P2, "Island", 4);
        let ray = t.hand(P2, "Ray of Command");
        let before = t.asked().len();
        t.cast(P0, c).target(x).go();
        if taken {
            t.cast(P2, ray).target(x).go();
            t.resolve();
        }
        t.resolve_all();
        // "You may have it block an attacking creature of your choice" is reached only if
        // the spell resolves.
        let may = t.asked()[before..]
            .iter()
            .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }));
        assert_eq!(may, !taken, "taken: {taken}");
    }
}
