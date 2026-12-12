//! CR 109.2, 109.2b, 115.1d: which objects a "target ... spell" slot describes. "Up to one
//! other target creature or spell" (Aang, Swift Savior) describes creature permanents as
//! well as spells, under the qualifier the two alternatives share ("other"): its compiled
//! filter is `And([Or([creature, spell]), other])`. "Target artifact or enchantment spell"
//! describes spells only, however its filter is written.

use mtg_engine::ability::*;
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const AANG: &str = "Aang, Swift Savior // Aang and La, Ocean's Fury";

/// The candidates of the first target decision asked.
fn first_candidates(t: &TestGame) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{:?}\n{}", t.asked(), t.dump_log()))
}

#[test]
fn aang_airbends_another_creature_on_the_battlefield() {
    cr!("109.2", "115.1d", "603.3d", "701.65a");
    ruling!(
        "Aang, Swift Savior // Aang and La, Ocean's Fury",
        "To airbend one or more permanents and/or spells means to exile each of those objects."
    );
    // P1's Grizzly Bears is a legal target of Aang's enters ability ("airbend up to one
    // other target creature or spell"); Aang itself isn't (it's not "other"), nor is P1's
    // Forest ("creature" alone is a creature permanent, CR 109.2).
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let forest = t.battlefield(P1, "Forest");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    let aang = t.enter(P0, AANG);
    t.settle();
    let candidates = first_candidates(&t);
    assert!(
        candidates.contains(&Entity::Object(bears)),
        "{candidates:?}"
    );
    assert!(!candidates.contains(&Entity::Object(t.g.current(aang))));
    assert!(!candidates.contains(&Entity::Object(forest)));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    let exiled = t.g.current(bears);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert!(t.on_battlefield(t.g.current(aang)));
    assert!(t.on_battlefield(forest));
}

#[test]
fn a_spell_target_described_without_the_word_in_its_filter_is_still_only_spells() {
    cr!("109.2b", "601.2c");
    // Hand-built: Annul ("Counter target artifact or enchantment spell.") with its target
    // filter written without the `Spell` the compiler puts in every "target ... spell"
    // filter, `TargetKind::Spell(Or([Type(Artifact), Type(Enchantment)]))`: the target kind
    // says it's a spell, and alternatives none of which mentions a spell describe the
    // spell, not permanents. P1's Sol Ring isn't a legal target; the Ornithopter spell is.
    let mut def = (*card("Annul")).clone();
    let mut replaced = 0;
    for a in def.faces[0].chars.abilities.iter_mut() {
        let mut x = (**a).clone();
        if let AbilityKind::Spell(s) = &mut x.kind {
            for spec in s.body.targets.iter_mut() {
                if let TargetKind::Spell(Filter::And(parts)) = &spec.what {
                    let rest: Vec<Filter> = parts
                        .iter()
                        .filter(|p| !matches!(p, Filter::Spell))
                        .cloned()
                        .collect();
                    assert!(
                        rest.len() == 1 && matches!(rest[0], Filter::Or(_)),
                        "{parts:?}"
                    );
                    spec.what = TargetKind::Spell(rest[0].clone());
                    replaced += 1;
                }
            }
        }
        *a = std::sync::Arc::new(x);
    }
    assert_eq!(replaced, 1);
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let ring = t.battlefield(P1, "Sol Ring");
    let orn = t.hand(P1, "Ornithopter");
    let spell = t.cast(P1, orn).go();
    let annul = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Island", 1);
    t.cast(P0, annul).target(spell).go();
    assert_eq!(first_candidates(&t), vec![Entity::Object(spell)]);
    t.resolve();
    assert!(t.in_graveyard(P1, "Ornithopter"));
    assert!(t.on_battlefield(ring));
}
