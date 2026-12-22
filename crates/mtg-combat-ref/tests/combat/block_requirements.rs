//! Blocking requirements on the attacker (509.1c): "must be blocked by [a creature with a
//! quality] if able", "must be blocked by two or more creatures if able", "must be blocked by
//! exactly one creature if able".

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn by(filter: Filter, at_least: u32, at_most: Option<u32>) -> Ability {
    Ability::MustBeBlockedBy {
        filter,
        at_least,
        at_most,
    }
}

/// Slayer's Cleaver: "Equipped creature ... must be blocked by an Eldrazi if able."
#[test]
fn slayers_cleaver() {
    ruling!(
        "Slayer's Cleaver",
        "Only one Eldrazi is required to block the equipped creature. Other Eldrazi and non-Eldrazi creatures may also block that creature, and are free to block other creatures or not block at all."
    );
    ruling!(
        "Slayer's Cleaver",
        "One creature equipped with multiple Slayer’s Cleavers only requires a single Eldrazi to block it."
    );
    ruling!(
        "Slayer's Cleaver",
        "If each Eldrazi that could block the equipped creature is tapped or is affected by a spell or ability that says it can’t block, then none of them block."
    );
    ruling!(
        "Slayer's Cleaver",
        "The defending player, not the attacking player, chooses which Eldrazi blocks the equipped creature."
    );
    cr!("509.1c");
    let eldrazi = || by(Filter::Subtype("Eldrazi".into()), 1, None);
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 6, 4).with(eldrazi()).with(eldrazi()),
            creature(11, P1, 2, 2),
            creature(20, P2, 3, 3).sub("Eldrazi"),
            creature(21, P2, 3, 3).sub("Eldrazi"),
            creature(22, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    // One Eldrazi obeys both instances; the rest are free.
    let one = check_block(&s, &c, &block(&[(21, &[10])]));
    assert!(one.legal, "{:?}", one.violations);
    assert_eq!((one.obeyed, one.max_obeyable), (2, 2));
    assert!(legal_block(
        &s,
        &c,
        &block(&[(20, &[10]), (21, &[11]), (22, &[10])])
    ));
    assert!(!legal_block(&s, &c, &block(&[(22, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[])));
    // No Eldrazi able to block: nothing required.
    for id in [20, 21] {
        s.permanent_mut(id).unwrap().tapped = true;
    }
    assert!(legal_block(&s, &c, &block(&[])));
    // A cost to block isn't forced either.
    for id in [20, 21] {
        s.permanent_mut(id).unwrap().tapped = false;
    }
    s.effects.push(block_tax(1));
    assert!(legal_block(&s, &c, &block(&[])));
}

/// Ace's Baseball Bat: "As long as equipped creature is attacking, it ... must be blocked by a
/// Dalek if able."
#[test]
fn aces_baseball_bat() {
    ruling!(
        "Ace's Baseball Bat",
        "Only one Dalek is required to block the equipped creature."
    );
    ruling!(
        "Ace's Baseball Bat",
        "If there's a cost associated with having each of those creatures block, its controller isn't forced to pay the cost"
    );
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 3).with(Ability::FirstStrike).with(by(
                Filter::Subtype("Dalek".into()),
                1,
                None,
            )),
            creature(20, P2, 3, 3)
                .sub("Dalek")
                .with(Ability::BlockCost(1.into())),
            creature(21, P2, 3, 3),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
    s.permanent_mut(20).unwrap().abilities.clear();
    assert!(!legal_block(&s, &c, &block(&[(21, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
}

/// Gorm the Great: "Gorm must be blocked if able, and Gorm must be blocked by two or more
/// creatures if able."
#[test]
fn gorm_the_great() {
    ruling!(
        "Gorm the Great",
        "If only one creature can block Gorm the Great, that creature does so."
    );
    ruling!(
        "Gorm the Great",
        "If there's a cost associated with having it block Gorm, the player isn't forced to pay that cost"
    );
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 7)
                .with(Ability::Vigilance)
                .with(Ability::MustBeBlockedIfAble)
                .with(by(Filter::Any, 2, None)),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    let two = check_block(&s, &c, &block(&[(20, &[10]), (21, &[10])]));
    assert!(two.legal);
    assert_eq!(two.max_obeyable, 2);
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    // Only one able: it blocks alone.
    s.permanent_mut(21).unwrap().tapped = true;
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[])));
    // That one can block only at a cost: it needn't, and then Gorm isn't blocked.
    s.permanent_mut(20)
        .unwrap()
        .abilities
        .push(Ability::BlockCost(1.into()));
    assert!(legal_block(&s, &c, &block(&[])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
}

/// Nacatl War-Pride: "This creature must be blocked by exactly one creature if able."
#[test]
fn nacatl_war_pride() {
    ruling!(
        "Nacatl War-Pride",
        "If it's impossible for Nacatl War-Pride to be blocked by exactly one creature, then the defending player may block it with multiple creatures or may leave it unblocked."
    );
    cr!("509.1c", "702.111b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(by(Filter::Any, 1, Some(1))),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
    // With menace it can't be blocked by exactly one: two or none.
    s.permanent_mut(10).unwrap().abilities.push(Ability::Menace);
    assert!(legal_block(&s, &c, &block(&[])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
}
