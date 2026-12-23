//! CR 508.1d: a conditional attack requirement ("if a creature an opponent controls attacks,
//! all creatures that opponent controls attack if able") asks nothing of a creature that
//! couldn't attack along with the others: its controller isn't required to pay a cost for
//! it to attack, and no restriction may be disobeyed to obey a requirement. Found by the
//! comparison with the clean-room combat reference (item diff-triage-1).

use mtg_engine::combat::{attack_declaration_legal, attack_options};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether each of these creatures attacking P1, and no others, is a legal declaration.
fn legal(t: &TestGame, attackers: &[ObjectId]) -> bool {
    let decl: Vec<_> = attackers.iter().map(|a| (*a, Entity::Player(P1))).collect();
    attack_declaration_legal(&t.g, &attack_options(&t.g), &decl)
}

fn counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.dirty = true;
}

#[test]
fn a_creature_with_an_unpaid_cost_to_attack_doesnt_hold_back_the_others() {
    cr!("508.1d");
    interp!("conditional-attack-requirement-of-a-creature-that-cant-join");
    // Magnetic Web: "If a creature with a magnet counter on it attacks, all creatures with
    // magnet counters on them attack if able." Phyrexian Marauder: "This creature can't
    // attack unless you pay {1} for each +1/+1 counter on it."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Magnetic Web");
    let recluse = t.battlefield(P0, "Funnel-Web Recluse");
    let marauder = t.battlefield(P0, "Phyrexian Marauder");
    counters(&mut t, marauder, "+1/+1", 2);
    counters(&mut t, marauder, "magnet", 1);
    counters(&mut t, recluse, "magnet", 1);
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    assert!(legal(&t, &[]));
    // P0 isn't required to pay for the Marauder, so the Recluse may attack without it.
    assert!(legal(&t, &[recluse]));
    assert!(legal(&t, &[recluse, marauder]));
    // The Recluse can attack for free: the Marauder doesn't attack without it.
    assert!(!legal(&t, &[marauder]));
    // The declaration is made: the Recluse deals its 3 damage.
    t.attack(&[(recluse, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 17);
}

#[test]
fn a_cost_to_attack_may_be_declined_and_the_requirement_ignored() {
    cr!("508.1d");
    interp!("conditional-attack-requirement-of-a-creature-that-cant-join");
    ruling!(
        "Qal Sisma Behemoth",
        "you can choose not to pay the associated cost and ignore that requirement. Players are never forced to pay a cost to attack or block."
    );
    // War's Toll: "If a creature an opponent controls attacks, all creatures that opponent
    // controls attack if able." Qal Sisma Behemoth: "This creature can't attack or block
    // unless you pay {2}."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    let behemoth = t.battlefield(P0, "Qal Sisma Behemoth");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[bears, elves]));
    assert!(legal(&t, &[bears, elves, behemoth]));
    assert!(!legal(&t, &[bears]));
    // Paying for the Behemoth doesn't let the others stay home.
    assert!(!legal(&t, &[behemoth]));
    assert!(!legal(&t, &[behemoth, bears]));

    // Propaganda: "Creatures can't attack you unless their controller pays {2} for each
    // creature they control that's attacking you." Each creature's cost is its own.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Propaganda");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.set_step(P0, Step::BeginningOfCombat);
    for d in [&[][..], &[bears], &[elves], &[bears, elves]] {
        assert!(legal(&t, d), "{d:?}");
    }
}

#[test]
fn a_creature_whose_cost_is_declined_excuses_no_other_requirement() {
    cr!("508.1d");
    interp!("conditional-attack-requirement-of-a-creature-that-cant-join");
    // Deathbellow Raider attacks each combat if able. The Behemoth, which wouldn't attack
    // along with it for free, doesn't make staying home obey as many requirements.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    let raider = t.battlefield(P0, "Deathbellow Raider");
    let behemoth = t.battlefield(P0, "Qal Sisma Behemoth");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(!legal(&t, &[]));
    assert!(legal(&t, &[raider]));
    assert!(legal(&t, &[raider, behemoth]));
    assert!(!legal(&t, &[behemoth]));
}

#[test]
fn a_creature_a_restriction_keeps_out_doesnt_hold_back_the_others() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirement-of-a-creature-that-cant-join");
    // Silent Arbiter: "No more than one creature can attack each combat."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Silent Arbiter");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[]));
    assert!(legal(&t, &[bears]));
    assert!(legal(&t, &[elves]));
    assert!(!legal(&t, &[bears, elves]));

    // Ekundu Cyclops: "If a creature you control attacks, this creature also attacks if
    // able."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Silent Arbiter");
    let cyclops = t.battlefield(P0, "Ekundu Cyclops");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[bears]));
    assert!(legal(&t, &[cyclops]));
}

#[test]
fn the_most_requirements_are_found_when_a_limit_keeps_creatures_out() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirement-of-a-creature-that-cant-join");
    // Crawlspace: "No more than two creatures can attack you each combat." Two Deathbellow
    // Raiders must attack; the three Bears can't join them then, though they could join
    // one of them alone.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Crawlspace");
    let bears: Vec<ObjectId> = (0..3)
        .map(|_| t.battlefield(P0, "Grizzly Bears"))
        .collect();
    let a = t.battlefield(P0, "Deathbellow Raider");
    let b = t.battlefield(P0, "Deathbellow Raider");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[a, b]));
    assert!(!legal(&t, &[]));
    assert!(!legal(&t, &[a]));
    assert!(!legal(&t, &[a, bears[0]]));
    assert!(!legal(&t, &[bears[0], bears[1]]));
}
