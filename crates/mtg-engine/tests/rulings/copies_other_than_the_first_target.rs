//! Abilities that copy the spell (or ability) they triggered on for something *other* than what it
//! targeted: "Whenever you cast an instant or sorcery spell that targets only Zada, copy that
//! spell for each other creature you control that the spell could target." The others are other
//! than the target the trigger condition speaks of, whatever the spell targets by the time the
//! ability resolves (as "that creature" is, CR 608.2k), and a spell that has left the stack is
//! copied as it last existed there (CR 608.2h). Found reviewing item rulings-notes-2.

use crate::r_s01_common::supported;
use crate::r_s19_common::{planechase_game, start_planar_deck};
use crate::r_s25_common::cast_new;
use crate::r_s26_common::{spell_copies, targets_on_stack};
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn sorted(mut v: Vec<Entity>) -> Vec<Entity> {
    v.sort_by_key(|x| format!("{x:?}"));
    v
}

/// What the copies on the stack target.
fn copied_for(t: &TestGame) -> Vec<Entity> {
    let of = |c: &ObjectId| targets_on_stack(t, *c);
    sorted(spell_copies(t).iter().flat_map(of).collect())
}

/// P0 casts Redirect ("You may choose new targets for target spell.") on `spell`, which targets
/// `to` from then on.
fn redirect(t: &mut TestGame, spell: ObjectId, to: Entity) {
    t.g.turn.priority = Some(P0);
    cast_new(t, P0, "Redirect", &[e(spell)]);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[to]);
    t.resolve();
    assert_eq!(targets_on_stack(t, spell), vec![to]);
}

/// The objects P0 was asked to choose one of since `from`.
fn offered(t: &TestGame, from: usize) -> Vec<Entity> {
    let choice = |(p, d): (PlayerId, Decision)| match d {
        Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
        _ => None,
    };
    let mut asked = t.offered_since(from).into_iter().filter_map(choice);
    let first = asked.next().unwrap_or_default();
    assert_eq!(asked.next(), None);
    sorted(first)
}

#[test]
fn each_other_creature_is_other_than_the_one_the_ability_triggered_on() {
    cr!("608.2k", "707.10d", "115.7d");
    // Giant Growth at the first creature, which now targets the second as the ability resolves:
    // copies for the second and the third.
    for name in [
        "Zada, Hedron Grinder",
        "Mirrorwing Dragon",
        "Precursor Golem",
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let it = t.enter(P0, name);
        t.resolve_all();
        let (first, second, third) = if name == "Precursor Golem" {
            // "... that targets only a single Golem, ... for each other Golem": a token.
            let golems = t.named_on_battlefield("Golem Token");
            assert_eq!(golems.len(), 2);
            (golems[0], golems[1], it)
        } else {
            let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
            (it, a, b)
        };
        let before = t.pt(first);
        let growth = cast_new(&mut t, P0, "Giant Growth", &[e(first)]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        redirect(&mut t, growth, e(second));
        t.resolve();
        assert_eq!(copied_for(&t), sorted(vec![e(second), e(third)]), "{name}");
        t.resolve_all();
        assert_eq!(t.pt(first), before);
    }
}

#[test]
fn each_other_player_or_object_is_other_than_the_one_the_plane_triggered_on() {
    // "Whenever a player casts an instant or sorcery spell with a single target, that player
    // copies that spell for each other spell, permanent, card not on the battlefield, and/or
    // player the spell could target.": a Bolt at P1, which now targets the Bears.
    cr!("608.2k", "707.10d", "115.9a");
    supported("Glimmervoid Basin");
    let mut t = planechase_game(2);
    start_planar_deck(&mut t, P0, &["Glimmervoid Basin"]);
    let [bears, elves] = ["Grizzly Bears", "Llanowar Elves"].map(|n| t.battlefield(P1, n));
    let bolt = cast_new(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.g.turn.priority = Some(P0);
    // (Redirect has a single target too, and no other spell it could target: no copies.)
    cast_new(&mut t, P0, "Redirect", &[e(bolt)]);
    t.settle();
    assert_eq!(t.stack_len(), 4);
    t.resolve();
    assert_eq!(t.stack_len(), 3);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(bears)]);
    t.resolve();
    assert_eq!(targets_on_stack(&t, bolt), vec![e(bears)]);
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    let want = vec![Entity::Player(P0), e(bears), e(elves)];
    assert_eq!(copied_for(&t), sorted(want));
}

#[test]
fn agrus_kos_gets_no_copy_of_an_ability_that_now_targets_another() {
    // "Whenever Agrus Kos becomes the target of an ability that targets only it, you may pay
    // {1}{R/W}. If you do, copy that ability for each other creature you control that ability
    // could target." Spellskite: "{U/P}: Change a target of target spell or ability to this
    // creature."
    cr!("608.2k", "707.10d", "115.7b");
    for name in ["Agrus Kos, Eternal Soldier", "Spellskite"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let agrus = t.battlefield(P0, "Agrus Kos, Eternal Soldier");
    let [skite, wall] = ["Spellskite", "Wall of Stone"].map(|n| t.battlefield(P0, n));
    let pinger = t.battlefield(P1, "Prodigal Pyromancer");
    t.lands(P0, "Plains", 2);
    t.set_step(P1, Step::PrecombatMain);
    t.activate(P1, pinger, 0, &[e(agrus)]).unwrap();
    t.settle();
    let [ping, _] = t.g.stack[..] else {
        panic!("{:?}", t.g.stack)
    };
    t.g.turn.priority = Some(P0);
    t.activate(P0, skite, 0, &[e(ping)]).unwrap();
    t.resolve();
    assert_eq!(targets_on_stack(&t, ping), vec![e(skite)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    let damage = [agrus, skite, wall].map(|id| t.obj_now(id).damage);
    assert_eq!(damage, [0, 2, 1]);
}

#[test]
fn one_or_more_other_creatures_are_other_than_beamsplitter_mage() {
    // "... that targets only this creature, if you control one or more other creatures that
    // spell could target, choose one of those creatures."
    cr!("608.2k", "603.4", "707.10e");
    supported("Beamsplitter Mage");
    for giant in [false, true] {
        let mut t = TestGame::new(2);
        let [mage, bears] = ["Beamsplitter Mage", "Grizzly Bears"].map(|n| t.battlefield(P0, n));
        let mut others = vec![e(bears)];
        if giant {
            others.push(e(t.battlefield(P0, "Hill Giant")));
        }
        let growth = cast_new(&mut t, P0, "Giant Growth", &[e(mage)]);
        t.settle();
        redirect(&mut t, growth, e(bears));
        let from = t.asked().len();
        t.answer_choose(P0, &[e(bears)]);
        t.resolve();
        if giant {
            assert_eq!(offered(&t, from), sorted(others));
        }
        assert_eq!(copied_for(&t), vec![e(bears)]);
        t.resolve_all();
        assert_eq!((t.pt(mage), t.pt(bears)), ((2, 2), (8, 8)));
    }
}

#[test]
fn another_opponent_is_other_than_the_one_exterminator_magmarch_triggered_on() {
    // "... that targets only a single nonland permanent an opponent controls, if another opponent
    // controls one or more nonland permanents that spell could target, choose one of those
    // permanents."
    cr!("608.2k", "608.2h", "603.4", "707.10e");
    supported("Exterminator Magmarch");
    for redirected in [false, true] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Exterminator Magmarch");
        let [bears, wurm] = ["Grizzly Bears", "Craw Wurm"].map(|n| t.battlefield(P1, n));
        let [giant, elves] = ["Hill Giant", "Llanowar Elves"].map(|n| t.battlefield(P2, n));
        let bolt = cast_new(&mut t, P0, "Lightning Bolt", &[e(bears)]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if redirected {
            redirect(&mut t, bolt, e(giant));
        } else {
            // What it targeted has left: P1 is still not "another" opponent.
            t.g.destroy(bears, None);
            t.g.flush_events();
        }
        let from = t.asked().len();
        t.answer_choose(P0, &[e(elves)]);
        t.resolve();
        assert_eq!(offered(&t, from), sorted(vec![e(giant), e(elves)]));
        assert_eq!(copied_for(&t), vec![e(elves)]);
        t.resolve_all();
        assert!(t.on_battlefield(wurm));
        assert_eq!(t.on_battlefield(giant), !redirected);
    }
}

#[test]
fn each_other_opponent_is_other_than_the_one_zevlor_triggered_on() {
    // "When you next cast an instant or sorcery spell that targets only a single opponent or a
    // single permanent an opponent controls this turn, for each other opponent, choose that
    // player or a permanent they control, copy that spell, and the copy targets the chosen
    // player or permanent."
    cr!("608.2k", "707.10e", "603.7c");
    supported("Zevlor, Elturel Exile");
    for permanent in [false, true] {
        let mut t = TestGame::new(4);
        let zevlor = t.battlefield(P0, "Zevlor, Elturel Exile");
        t.lands(P0, "Mountain", 2);
        t.activate(P0, zevlor, 0, &[]).unwrap();
        t.resolve_all();
        let first = match permanent {
            true => e(t.battlefield(P1, "Grizzly Bears")),
            false => Entity::Player(P1),
        };
        let bolt = cast_new(&mut t, P0, "Lightning Bolt", &[first]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        redirect(&mut t, bolt, Entity::Player(P2));
        t.resolve();
        let others = [P2, P3].map(Entity::Player).to_vec();
        assert_eq!(copied_for(&t), sorted(others));
        t.resolve_all();
        assert_eq!([P1, P2, P3].map(|p| t.life(p)), [20, 14, 17]);
    }
}

#[test]
fn a_countered_spell_could_still_target_others() {
    cr!("608.2h", "603.4", "707.10", "707.10e");
    ruling!(
        "Exterminator Magmarch",
        "The copy is created even if the spell that caused the ability to trigger has been countered by the time the ability resolves."
    );
    // Giant Growth at the first creature is countered, and the copy is for P2's Bears (Magmarch)
    // or P0's: what it could target is judged by what it was on the stack.
    for (name, first, other) in [
        ("Exterminator Magmarch", P1, P2),
        ("Beamsplitter Mage", P0, P0),
        ("Feather, Radiant Arbiter", P0, P0),
        ("Zada, Hedron Grinder", P0, P0),
    ] {
        supported(name);
        let mut t = TestGame::new(3);
        let it = t.battlefield(P0, name);
        let at = match first {
            P0 => it,
            p => t.battlefield(p, "Hill Giant"),
        };
        let bears = t.battlefield(other, "Grizzly Bears");
        t.lands(P0, "Wastes", 2);
        let growth = cast_new(&mut t, P0, "Giant Growth", &[e(at)]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        t.g.turn.priority = Some(P1);
        cast_new(&mut t, P1, "Counterspell", &[e(growth)]);
        t.resolve();
        assert!(t.in_graveyard(P0, "Giant Growth"));
        let before = t.pt(at);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(bears)]);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(copied_for(&t), vec![e(bears)], "{name}");
        t.resolve_all();
        assert_eq!((t.pt(bears), t.pt(at)), ((5, 5), before), "{name}");
    }
}
