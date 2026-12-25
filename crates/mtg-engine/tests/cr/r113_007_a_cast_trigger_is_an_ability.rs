//! Whether what is choosing targets is a spell or an ability is asked of itself; its other
//! qualities are those of the ability's source (CR 113.7). A "When you cast this spell"
//! trigger's source is a spell on the stack, and the trigger is an ability: "can't be the target
//! of spells" doesn't stop it, "can't be the target of abilities" does.

use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
        let u = c.unsupported_text();
    assert!(u.is_empty(), "{name}: {u:?}");
}

/// A creature P0 controls, enchanted by the Aura if one is named.
fn creature(t: &mut TestGame, name: &str, aura: Option<&str>) -> ObjectId {
    supported(name);
    let c = t.battlefield(P0, name);
    if let Some(a) = aura {
        supported(a);
        let a = t.battlefield(P0, a);
        assert!(t.g.attach(a, Entity::Object(c)));
        t.settle();
    }
    c
}

/// What the "When you cast this spell" trigger of `spell`, cast by P1 with `lands`, may target.
fn trigger_candidates(t: &mut TestGame, spell: &str, lands: &[(&str, usize)]) -> Vec<Entity> {
    supported(spell);
    for (land, n) in lands {
        t.lands(P1, land, *n);
    }
    t.set_step(P1, turn::Step::PrecombatMain);
    let s = t.hand(P1, spell);
    // (An Aura's own target.)
    let own = t.battlefield(P1, "Memnite");
    let from = t.asked().len();
    if card(spell).name == "Supernatural Rescue" {
        t.cast(P1, s).target(own).go();
    } else {
        t.cast(P1, s).go();
    }
    t.settle();
    let asked = t.asked();
    let last = asked[from..].iter().rev().find_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
        _ => None,
    });
    last.expect("the trigger's targets are chosen")
}

#[test]
fn cant_be_the_target_of_spells_lets_a_cast_trigger_target() {
    cr!("113.7", "115.4");
    ruling!(
        "Spectral Shield",
        "The enchanted creature can still be the target of abilities."
    );
    // Spectral Shield: "Enchanted creature ... can't be the target of spells."
    let mut t = TestGame::new(2);
    let bears = creature(&mut t, "Grizzly Bears", Some("Spectral Shield"));
    let c = trigger_candidates(&mut t, "Ulamog, the Infinite Gyre", &[("Wastes", 11)]);
    assert!(c.contains(&Entity::Object(bears)));
    // Dense Foliage: "Creatures can't be the targets of spells."
    let mut t = TestGame::new(2);
    supported("Dense Foliage");
    t.battlefield(P0, "Dense Foliage");
    let bears = creature(&mut t, "Grizzly Bears", None);
    let c = trigger_candidates(&mut t, "Ulamog, the Infinite Gyre", &[("Wastes", 11)]);
    assert!(c.contains(&Entity::Object(bears)));
    // Karplusan Strider: "can't be the target of blue or black spells"; the trigger's source is
    // a black and red spell.
    let mut t = TestGame::new(2);
    let strider = creature(&mut t, "Karplusan Strider", None);
    let beast = [("Swamp", 2), ("Mountain", 2)];
    let c = trigger_candidates(&mut t, "The Beast, Deathless Prince", &beast);
    assert!(c.contains(&Entity::Object(strider)));
}

#[test]
fn cant_be_the_target_of_aura_spells_lets_an_aura_spells_cast_trigger_target() {
    cr!("113.7", "115.4");
    ruling!(
        "Tetsuo Umezawa",
        "Tetsuo Umezawa can be targeted by abilities from Auras."
    );
    let mut t = TestGame::new(2);
    let tetsuo = creature(&mut t, "Tetsuo Umezawa", None);
    let c = trigger_candidates(&mut t, "Supernatural Rescue", &[("Plains", 4)]);
    assert!(c.contains(&Entity::Object(tetsuo)));
}

#[test]
fn cant_be_the_target_of_abilities_stops_a_cast_trigger() {
    cr!("113.7", "115.4");
    // Shanna: "can't be the target of abilities your opponents control."
    let mut t = TestGame::new(2);
    let shanna = creature(&mut t, "Shanna, Sisay's Legacy", None);
    let bears = creature(&mut t, "Grizzly Bears", None);
    let c = trigger_candidates(&mut t, "Ulamog, the Infinite Gyre", &[("Wastes", 11)]);
    assert!(c.contains(&Entity::Object(bears)));
    assert!(!c.contains(&Entity::Object(shanna)));
    // Species 8472: "can't be the target of abilities from artifact sources your opponents
    // control"; Artifact Ward: "can't be the target of abilities from artifact sources".
    for (name, aura) in [
        ("Species 8472", None),
        ("Grizzly Bears", Some("Artifact Ward")),
    ] {
        let mut t = TestGame::new(2);
        let c = creature(&mut t, name, aura);
        let v = trigger_candidates(&mut t, "Cityscape Leveler", &[("Wastes", 8)]);
        assert!(!v.contains(&Entity::Object(c)), "{name}");
        // An ability from a source that isn't an artifact can.
        let mut t = TestGame::new(2);
        let c = creature(&mut t, name, aura);
        let v = trigger_candidates(&mut t, "Ulamog, the Infinite Gyre", &[("Wastes", 11)]);
        assert!(v.contains(&Entity::Object(c)), "{name}");
    }
}

#[test]
fn protection_looks_at_the_abilitys_source() {
    cr!("702.16b", "113.7");
    // "... and can't be targeted by abilities from a source with the stated quality": the source
    // of the trigger is a spell that's one or more colors.
    let mut t = TestGame::new(2);
    let emrakul = creature(&mut t, "Emrakul, the Aeons Torn", None);
    let bears = creature(&mut t, "Grizzly Bears", None);
    let beast = [("Swamp", 2), ("Mountain", 2)];
    let c = trigger_candidates(&mut t, "The Beast, Deathless Prince", &beast);
    assert!(c.contains(&Entity::Object(bears)));
    assert!(!c.contains(&Entity::Object(emrakul)));
}
