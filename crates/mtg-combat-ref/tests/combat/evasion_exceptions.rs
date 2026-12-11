//! Exceptions to evasion for a blocker or for every blocker (509.1b, 609.4): "can block
//! [attackers] as though they didn't have [ability]", "can block [attackers] as though it
//! had [ability]", "creatures with [ability] can be blocked as though they didn't have it",
//! and "can block as though it were untapped".

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn shadow_lacking() -> Ability {
    Ability::CanBlockAsThoughLacking {
        ability: AbilityRef::Exact(Box::new(Ability::Shadow)),
        attackers: Filter::Any,
    }
}

/// Aetherflame Wall: "This creature can block creatures with shadow as though they didn't
/// have shadow."
#[test]
fn aetherflame_wall() {
    ruling!(
        "Aetherflame Wall",
        "Aetherflame Wall can block creatures with shadow and creatures without shadow."
    );
    ruling!(
        "Aetherflame Wall",
        "If Aetherflame Wall gains shadow, it won't be able to block any creatures (not even those with shadow)."
    );
    cr!("509.1b", "702.28b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Shadow),
            creature(11, P1, 2, 2),
            creature(20, P2, 0, 4)
                .with(Ability::Defender)
                .with(shadow_lacking()),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
    // Only the Wall has the exception.
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(21, &[10])])),
        |v| { matches!(v, Violation::Shadow { .. }) }
    ));
    // With shadow itself, it can block neither.
    s.permanent_mut(20).unwrap().abilities.push(Ability::Shadow);
    for a in [10, 11] {
        let chk = check_block(&s, &c, &block(&[(20, &[a])]));
        assert!(
            has_violation(&chk, |v| matches!(v, Violation::Shadow { .. })),
            "{a}"
        );
    }
}

/// Aether Web: "Enchanted creature gets +1/+1, has reach, and can block creatures with shadow
/// as though they didn't have shadow."
#[test]
fn aether_web() {
    ruling!(
        "Aether Web",
        "The enchanted creature can block creatures with shadow and creatures without shadow."
    );
    ruling!(
        "Aether Web",
        "If the enchanted creature has shadow, it won’t be able to block any creatures (not even those with shadow)."
    );
    cr!("509.1b", "702.28b", "702.9b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2)
                .with(Ability::Shadow)
                .with(Ability::Flying),
            creature(20, P2, 3, 3)
                .with(Ability::Reach)
                .with(shadow_lacking()),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    // A Lure on the shadow creature: the enchanted creature is able to block it, so it must.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::AllAbleMustBlock);
    cr!("509.1c");
    assert!(!legal_block(&s, &c, &block(&[])));
}

/// Heartwood Dryad, Wall of Diffusion: "This creature can block creatures with shadow as
/// though it had shadow."
#[test]
fn heartwood_dryad() {
    cr!("509.1b", "702.28b", "609.4");
    let mut s = game();
    let dryad = Ability::CanBlockAsThoughHad {
        ability: Box::new(Ability::Shadow),
        attackers: Filter::Has("shadow".into()),
    };
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Shadow),
            creature(11, P1, 2, 2),
            creature(20, P2, 2, 4).with(dryad),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
    // Unlike Aetherflame Wall, with shadow of its own it still blocks shadow creatures (and
    // no longer the others).
    s.permanent_mut(20).unwrap().abilities.push(Ability::Shadow);
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[11])])));
}

/// Dragon Hunter: "This creature can block Dragons as though it had reach."
#[test]
fn dragon_hunter() {
    cr!("509.1b", "702.9b", "702.17b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4).with(Ability::Flying).sub("Dragon"),
            creature(11, P1, 2, 2).with(Ability::Flying).sub("Bird"),
            creature(20, P2, 2, 1)
                .with(Ability::Protection(Filter::Subtype("Dragon".into())))
                .with(Ability::CanBlockAsThoughHad {
                    ability: Box::new(Ability::Reach),
                    attackers: Filter::Subtype("Dragon".into()),
                }),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    let bird = check_block(&s, &c, &block(&[(20, &[11])]));
    assert_eq!(
        bird.violations,
        vec![Violation::Flying {
            attacker: 11,
            blocker: 20
        }]
    );
}

/// Street Savvy: "Enchanted creature ... can block creatures with landwalk abilities as
/// though they didn't have those abilities."
#[test]
fn street_savvy() {
    ruling!(
        "Street Savvy",
        "“Landwalk abilities” are abilities such as “forestwalk” or “legendary landwalk” that have “walk” in the name."
    );
    cr!("509.1b", "702.14c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Landwalk(Filter::Subtype("Forest".into()))),
            creature(11, P1, 2, 2).with(Ability::Landwalk(Filter::Supertype("Legendary".into()))),
            land(30, P2, &["Forest"]).sup("Legendary"),
            creature(20, P2, 1, 3).with(Ability::CanBlockAsThoughLacking {
                ability: AbilityRef::Name("landwalk".into()),
                attackers: Filter::Any,
            }),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
    assert!(!legal_block(&s, &c, &block(&[(21, &[10])])));
}

/// Quagmire, Lord Magnus, Staff of the Ages: "Creatures with [swamp/plains/forest]walk (with
/// landwalk abilities) can be blocked as though they didn't have [it]", for every blocker.
#[test]
fn landwalk_blockable_for_everyone() {
    ruling!(
        "Lord Magnus",
        "applies to all creatures on the battlefield blocking them, and not just to Lord Magnus"
    );
    ruling!(
        "Staff of the Ages",
        "It just makes creatures with landwalk blockable as if they did not have the ability."
    );
    cr!("509.1b", "702.14c", "702.14d");
    let swampwalk = Ability::Landwalk(Filter::Subtype("Swamp".into()));
    let islandwalk = Ability::Landwalk(Filter::Subtype("Island".into()));
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(swampwalk.clone()),
            creature(11, P1, 2, 2)
                .with(swampwalk.clone())
                .with(islandwalk.clone()),
            land(30, P2, &["Swamp", "Island"]),
            creature(20, P2, 1, 3),
            creature(21, P2, 1, 3).with(islandwalk),
        ],
    );
    // Quagmire: swampwalk only.
    s.effects.push(Effect::BlockableAsThoughLacking {
        ability: AbilityRef::Exact(Box::new(swampwalk)),
        attackers: Filter::Any,
        blockers: Filter::Any,
    });
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    // The islandwalk still applies, even to a blocker with islandwalk of its own (702.14d:
    // landwalk abilities don't cancel one another).
    for b in [20, 21] {
        assert!(
            has_violation(&check_block(&s, &c, &block(&[(b, &[11])])), |v| {
                matches!(v, Violation::Landwalk { attacker: 11, .. })
            }),
            "{b}"
        );
    }
    // Staff of the Ages: every landwalk.
    s.effects[0] = Effect::BlockableAsThoughLacking {
        ability: AbilityRef::Name("landwalk".into()),
        attackers: Filter::Any,
        blockers: Filter::Any,
    };
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
}

/// Masako the Humorless: "Tapped creatures you control can block as though they were
/// untapped."
#[test]
fn masako_the_humorless() {
    ruling!(
        "Masako the Humorless",
        "Masako allows tapped creatures to block only if they could otherwise block."
    );
    cr!("509.1a", "509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Flying),
            creature(11, P1, 2, 2),
            creature(20, P2, 2, 2)
                .tapped()
                .with(Ability::CanBlockAsThoughUntapped),
            creature(21, P2, 2, 2)
                .tapped()
                .with(Ability::CanBlockAsThoughUntapped)
                .with(Ability::CantBlock),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[(21, &[11])])));
}
