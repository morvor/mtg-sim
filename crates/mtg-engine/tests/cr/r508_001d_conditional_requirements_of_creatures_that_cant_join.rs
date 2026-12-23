//! CR 508.1d: a conditional attack requirement ("if a creature an opponent controls attacks,
//! all creatures that opponent controls attack if able") binds the declarations that meet
//! its condition, which must obey as many such requirements as they could: no one is
//! required to pay a cost for a creature to attack, and no restriction may be disobeyed to
//! obey a requirement, but a limit on attackers leaves out the creatures nothing requires
//! to attack first. Found by the comparison with the clean-room combat reference (item
//! diff-triage-1).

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
    interp!("conditional-attack-requirements-in-force");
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
    interp!("conditional-attack-requirements-in-force");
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
    // Question 7 of Isaac King's "Step By Step: Declaring Attackers"
    // (https://outsidetheasylum.blog/declaring-attackers/): "You can attack with any number
    // of Glory Seekers, paying the necessary amount of mana to Propaganda."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Propaganda");
    let seekers = [(); 3].map(|_| t.battlefield(P0, "Glory Seeker"));
    for _ in 0..6 {
        t.battlefield(P0, "Plains");
    }
    t.set_step(P0, Step::BeginningOfCombat);
    for n in 0..=3 {
        assert!(legal(&t, &seekers[..n]), "{n} attackers");
    }
}

#[test]
fn a_creature_whose_cost_is_declined_excuses_no_other_requirement() {
    cr!("508.1d");
    interp!("conditional-attack-requirements-in-force");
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
    interp!("conditional-attack-requirements-in-force");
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

    // Crawlspace: "No more than two creatures can attack you each combat." Two attack, or
    // none.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Crawlspace");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let giant = t.battlefield(P0, "Hill Giant");
    t.set_step(P0, Step::BeginningOfCombat);
    for d in [&[][..], &[bears, elves], &[bears, giant], &[elves, giant]] {
        assert!(legal(&t, d), "{d:?}");
    }
    for d in [&[bears][..], &[elves], &[giant], &[bears, elves, giant]] {
        assert!(!legal(&t, d), "{d:?}");
    }

    // Caverns of Despair: "No more than two creatures can attack each combat." "If the
    // opponent wants to attack with any creatures at all in this example then the legal
    // number is 2" (the accepted answer of
    // https://tappedout.net/mtg-questions/wars-toll-and-caverns-of-despair-interaction/).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Caverns of Despair");
    let bears = [(); 4].map(|_| t.battlefield(P0, "Grizzly Bears"));
    t.set_step(P0, Step::BeginningOfCombat);
    for n in 0..=4 {
        assert_eq!(legal(&t, &bears[..n]), n == 0 || n == 2, "{n} attackers");
    }
}

#[test]
fn a_limited_attack_goes_to_the_creatures_required_to_attack() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    interp!("required-attacker-takes-a-limited-place");
    // Ekundu Cyclops: "If a creature you control attacks, this creature also attacks if
    // able." As in 508.1d's example, the other creature can't attack in its place.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Silent Arbiter");
    let cyclops = t.battlefield(P0, "Ekundu Cyclops");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[]));
    assert!(legal(&t, &[cyclops]));
    assert!(!legal(&t, &[bears]));

    // Crazed Goblin attacks each combat if able, and the second place Crawlspace leaves is
    // the Cyclops's: with the Bears instead, one requirement is obeyed where two could be.
    // The same with a Magnetic Web and magnet counters on the Cyclops and the Bears: the
    // two attacking without the Goblin obey as many as the Goblin and the Cyclops, but
    // the Goblin must attack whatever else does.
    for web in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Crawlspace");
        let goblin = t.battlefield(P0, "Crazed Goblin");
        let cyclops = t.battlefield(P0, "Ekundu Cyclops");
        let bears = t.battlefield(P0, "Grizzly Bears");
        if web {
            t.battlefield(P0, "Magnetic Web");
            counters(&mut t, cyclops, "magnet", 1);
            counters(&mut t, bears, "magnet", 1);
        }
        t.set_step(P0, Step::BeginningOfCombat);
        t.g.recompute();
        assert!(legal(&t, &[goblin, cyclops]), "web={web}");
        for d in [&[][..], &[goblin], &[goblin, bears], &[cyclops, bears]] {
            assert!(!legal(&t, d), "web={web} {d:?}");
        }
        // An illegal declaration is undone, and the legal one made.
        t.attack(
            &[(goblin, Entity::Player(P1)), (bears, Entity::Player(P1))],
            &[],
        );
        assert_eq!(t.life(P1), 20 - 1 - 3, "web={web}");
    }

    // A creature without a magnet counter can attack alone, or not at all, but not in the
    // place of one with a counter once another with one attacks.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Crawlspace");
    t.battlefield(P0, "Magnetic Web");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let giant = t.battlefield(P0, "Hill Giant");
    counters(&mut t, bears, "magnet", 1);
    counters(&mut t, elves, "magnet", 1);
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    for d in [&[][..], &[giant], &[bears, elves]] {
        assert!(legal(&t, d), "{d:?}");
    }
    for d in [&[bears][..], &[bears, giant], &[elves, giant]] {
        assert!(!legal(&t, d), "{d:?}");
    }

    // With a second Magnetic Web, the two with counters obey four requirements, and Ekundu
    // Cyclops in the place of one of them obeys only three; with one Web, as many. (King's
    // procedure, step by step, allows it with two: see the register entry.)
    for webs in [1, 2] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Crawlspace");
        for _ in 0..webs {
            t.battlefield(P0, "Magnetic Web");
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        let elves = t.battlefield(P0, "Llanowar Elves");
        let cyclops = t.battlefield(P0, "Ekundu Cyclops");
        counters(&mut t, bears, "magnet", 1);
        counters(&mut t, elves, "magnet", 1);
        t.set_step(P0, Step::BeginningOfCombat);
        t.g.recompute();
        for d in [&[][..], &[cyclops], &[bears, elves]] {
            assert!(legal(&t, d), "{webs} Webs: {d:?}");
        }
        for d in [[cyclops, bears], [cyclops, elves]] {
            assert_eq!(legal(&t, &d), webs == 1, "{webs} Webs: {d:?}");
        }
    }

    // The two with counters attacking together would obey more requirements in all than
    // Crazed Goblin and one of them, but not the Goblin's, which applies whatever attacks:
    // they can't attack without it, and don't keep one of them from attacking with it.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Crawlspace");
    t.battlefield(P0, "Magnetic Web");
    t.battlefield(P0, "Magnetic Web");
    let goblin = t.battlefield(P0, "Crazed Goblin");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    counters(&mut t, bears, "magnet", 1);
    counters(&mut t, elves, "magnet", 1);
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    for d in [&[goblin][..], &[goblin, bears], &[goblin, elves]] {
        assert!(legal(&t, d), "{d:?}");
    }
    for d in [&[][..], &[bears], &[bears, elves]] {
        assert!(!legal(&t, d), "{d:?}");
    }

    // Master of Cruelties: "This creature can only attack alone." The two others together
    // obey more of War's Toll's requirements; one other alone, as many.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    let master = t.battlefield(P0, "Master of Cruelties");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[master]));
    assert!(legal(&t, &[bears]));
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.g.recompute();
    assert!(!legal(&t, &[master]));
    assert!(legal(&t, &[bears, elves]));
}

#[test]
fn a_creature_that_attacks_only_alone_isnt_excused_from_leaving_room() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    interp!("required-attacker-takes-a-limited-place");
    // The three questions about these cards in Cranial Insertion's "Legally Blocked"
    // (https://www.cranial-insertion.com/article/58, 2006-02-20). With Ekundu Cyclops and
    // Hurloon Minotaur, "attacking with only the Minotaur is illegal, but anything else goes."
    let mut t = TestGame::new(2);
    let cyclops = t.battlefield(P0, "Ekundu Cyclops");
    let minotaur = t.battlefield(P0, "Hurloon Minotaur");
    t.set_step(P0, Step::BeginningOfCombat);
    for d in [&[][..], &[cyclops], &[cyclops, minotaur]] {
        assert!(legal(&t, d), "{d:?}");
    }
    assert!(!legal(&t, &[minotaur]));
    // With Errantry on the Minotaur ("Enchanted creature gets +3/+0 and can only attack
    // alone."), "attacking with both creatures is now also illegal as it conflicts with the
    // new restriction, but nothing else changes."
    let errantry = t.battlefield(P0, "Errantry");
    t.g.attach(errantry, Entity::Object(minotaur));
    t.g.recompute();
    assert!(legal(&t, &[]));
    assert!(legal(&t, &[cyclops]));
    assert!(!legal(&t, &[minotaur]));
    assert!(!legal(&t, &[cyclops, minotaur]));

    // Dueling Grounds: "No more than one creature can attack each combat." Bullwhip: "...
    // That creature attacks this turn if able.", on Viashino Bey: "our only option is to
    // attack with the Bey".
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Dueling Grounds");
    let whip = t.battlefield(P1, "Bullwhip");
    t.lands(P1, "Mountain", 2);
    let bey = t.battlefield(P0, "Viashino Bey");
    let a = t.battlefield(P0, "Viashino Warrior");
    let b = t.battlefield(P0, "Viashino Warrior");
    t.set_step(P0, Step::BeginningOfCombat);
    for d in [&[][..], &[bey], &[a], &[b]] {
        assert!(legal(&t, d), "{d:?}");
    }
    t.activate(P1, whip, 0, &[Entity::Object(bey)]).unwrap();
    t.resolve_all();
    assert!(legal(&t, &[bey]));
    for d in [&[][..], &[a], &[b], &[bey, a, b]] {
        assert!(!legal(&t, d), "{d:?}");
    }
}

#[test]
fn a_cost_paid_brings_its_creatures_requirements_in() {
    cr!("508.1d", "701.15b");
    interp!("conditional-attack-requirements-in-force");
    interp!("attack-requirements-once-a-cost-is-paid");
    // Question 26 of Isaac King's "Step By Step: Declaring Attackers"
    // (https://outsidetheasylum.blog/declaring-attackers/), its seven options in order. P1
    // controls Propaganda, P2 War's Toll; P0 controls Mogg Flunkies ("can't attack or block
    // alone") goaded by P1, and Bear Cub with Brainwash ("Enchanted creature can't attack
    // unless its controller pays {3}.").
    let mut t = TestGame::with_config(
        3,
        mtg_engine::game::GameConfig {
            attack_multiple_players: true,
            ..Default::default()
        },
    );
    t.battlefield(P1, "Propaganda");
    t.battlefield(P2, "War's Toll");
    let flunkies = t.battlefield(P0, "Mogg Flunkies");
    let cub = t.battlefield(P0, "Bear Cub");
    let brainwash = t.battlefield(P1, "Brainwash");
    t.g.attach(brainwash, Entity::Object(cub));
    t.g.objects[flunkies.0 as usize].goaded_by = vec![P1];
    t.g.dirty = true;
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    let options = attack_options(&t.g);
    let (p1, p2) = (Entity::Player(P1), Entity::Player(P2));
    for (n, decl, expected) in [
        (1, vec![], true),
        (2, vec![(cub, p1)], false),
        (3, vec![(cub, p2)], false),
        (4, vec![(flunkies, p1), (cub, p1)], false),
        (5, vec![(flunkies, p2), (cub, p2)], true),
        (6, vec![(flunkies, p1), (cub, p2)], false),
        (7, vec![(flunkies, p2), (cub, p1)], true),
    ] {
        let legal = attack_declaration_legal(&t.g, &options, &decl);
        assert_eq!(legal, expected, "option {n}");
    }
}

#[test]
fn a_creature_that_attacks_only_with_others_joins_if_they_can_too() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    // Orcish Conscripts: "This creature can't attack unless at least two other creatures
    // attack." Neither could join the Bears by itself, but all three may attack.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let a = t.battlefield(P0, "Orcish Conscripts");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[bears]));
    let b = t.battlefield(P0, "Orcish Conscripts");
    t.g.recompute();
    assert!(!legal(&t, &[bears]));
    assert!(legal(&t, &[bears, a, b]));
    assert!(legal(&t, &[]));

    // Scarred Puma: "This creature can't attack unless a black or green creature also
    // attacks." With magnet counters on it and the Giant, the Giant's attack requires the
    // Puma's, and so the green Bears', which nothing else requires.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Magnetic Web");
    let giant = t.battlefield(P0, "Hill Giant");
    let puma = t.battlefield(P0, "Scarred Puma");
    counters(&mut t, giant, "magnet", 1);
    counters(&mut t, puma, "magnet", 1);
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    assert!(legal(&t, &[giant]));
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.recompute();
    assert!(!legal(&t, &[giant]));
    assert!(legal(&t, &[bears]));
    assert!(legal(&t, &[giant, puma, bears]));
}

#[test]
fn a_creature_attacks_another_player_to_leave_room_for_one_that_cant() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    interp!("required-attacker-takes-a-limited-place");
    // P1 controls War's Toll and Crawlspace; P2's Vow of Duty on the Giant: "Enchanted
    // creature ... can't attack you or planeswalkers you control." The Giant can attack
    // only P1, whom two others attack: one of them could attack P2 instead.
    let mut t = TestGame::with_config(
        3,
        mtg_engine::game::GameConfig {
            attack_multiple_players: true,
            ..Default::default()
        },
    );
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Crawlspace");
    let vow = t.battlefield(P2, "Vow of Duty");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.g.attach(vow, Entity::Object(giant));
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    let options = attack_options(&t.g);
    let (p1, p2) = (Entity::Player(P1), Entity::Player(P2));
    let giants = options.iter().find(|(c, _)| *c == giant).unwrap();
    assert_eq!(giants.1, vec![p1]);
    let legal = |d: &[(ObjectId, Entity)]| attack_declaration_legal(&t.g, &options, d);
    assert!(!legal(&[(bears, p1), (elves, p1)]));
    assert!(legal(&[(giant, p1), (bears, p1), (elves, p2)]));
    assert!(legal(&[(giant, p1), (bears, p2), (elves, p2)]));
}

#[test]
fn a_creature_had_to_attack_only_if_the_condition_was_met() {
    cr!("506.7", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    ruling!(
        "Firkraag, Cunning Instigator",
        "checks to see if there were any requirements to attack that were applying to that particular creature at the time it was declared as an attacker"
    );
    // Viashino Bey: "If this creature attacks, all creatures you control attack if able."
    // Firkraag: "Whenever a creature deals combat damage to one of your opponents, if that
    // creature had to attack this combat, you put a +1/+1 counter on Firkraag and you draw
    // a card."
    for bey_attacks in [false, true] {
        let mut t = TestGame::new(2);
        let firkraag = t.battlefield(P0, "Firkraag, Cunning Instigator");
        let bey = t.battlefield(P0, "Viashino Bey");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.set_step(P0, Step::BeginningOfCombat);
        let hand = t.hand_size(P0);
        let mut decl = vec![(bears, Entity::Player(P1))];
        if bey_attacks {
            decl.extend([(bey, Entity::Player(P1)), (firkraag, Entity::Player(P1))]);
        }
        t.attack(&decl, &[]);
        t.resolve_all();
        // The Bears' and Firkraag's damage: nothing required the Bey itself to attack.
        let had_to = if bey_attacks { 2 } else { 0 };
        assert_eq!(t.counters(firkraag, "+1/+1"), had_to, "{bey_attacks}");
        assert_eq!(t.hand_size(P0), hand + had_to as usize, "{bey_attacks}");
    }
}

#[test]
fn the_most_requirements_are_found_when_a_limit_keeps_creatures_out() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    // Crawlspace: "No more than two creatures can attack you each combat." Two Deathbellow
    // Raiders must attack; the three Bears can't join them then, though they could join
    // one of them alone.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "War's Toll");
    t.battlefield(P1, "Crawlspace");
    let bears: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
    let a = t.battlefield(P0, "Deathbellow Raider");
    let b = t.battlefield(P0, "Deathbellow Raider");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(legal(&t, &[a, b]));
    assert!(!legal(&t, &[]));
    assert!(!legal(&t, &[a]));
    assert!(!legal(&t, &[a, bears[0]]));
    assert!(!legal(&t, &[bears[0], bears[1]]));
}
