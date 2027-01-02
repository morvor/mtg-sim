//! Season of the Witch: a creature could have attacked if some legal declaration of
//! attackers includes it: with the companions it can't attack without, which must be able to
//! attack too (CR 508.1c), and obeying as many requirements as possible (CR 508.1d).

use crate::combat2_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 controls `creatures` and attacks with `attackers` (their places in the list); which of
/// the creatures, untapped again after combat, are on the battlefield after the end step's
/// trigger.
fn survivors_of_an_attack(
    creatures: &[&str],
    attackers: &[usize],
    also: impl FnOnce(&mut TestGame),
) -> Vec<bool> {
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Season of the Witch");
    let ids: Vec<ObjectId> = creatures
        .iter()
        .map(|c| {
            supported(c);
            t.battlefield(P0, c)
        })
        .collect();
    also(&mut t);
    let decl: Vec<(ObjectId, Entity)> = attackers
        .iter()
        .map(|i| (ids[*i], Entity::Player(P1)))
        .collect();
    t.attack(&decl, &[]);
    assert_eq!(t.g.history.attackers.len(), decl.len(), "{}", t.dump_log());
    for c in &ids {
        t.g.untap(*c);
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    ids.iter().map(|c| t.on_battlefield(*c)).collect()
}

/// P0 controls `creatures` and doesn't attack; which of them are on the battlefield after
/// the end step's trigger.
fn survivors(creatures: &[&str], also: impl FnOnce(&mut TestGame)) -> Vec<bool> {
    supported("Season of the Witch");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Season of the Witch");
    let ids: Vec<ObjectId> = creatures
        .iter()
        .map(|c| {
            supported(c);
            t.battlefield(P0, c)
        })
        .collect();
    also(&mut t);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    ids.iter().map(|c| t.on_battlefield(*c)).collect()
}

#[test]
fn a_creature_that_cant_attack_alone_couldnt_attack_without_a_companion() {
    cr!("508.1a", "508.1c");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    ruling!(
        "Season of the Witch",
        "A creature won’t be destroyed if it was unable to attack that turn"
    );
    ruling!(
        "Ember Beast",
        "two Ember Beasts can attack or block together"
    );
    // Alone, or with a creature that couldn't attack either (defender).
    assert_eq!(survivors(&["Mogg Flunkies"], |_| ()), [true]);
    assert_eq!(
        survivors(&["Ember Beast", "Wall of Stone"], |_| ()),
        [true, true]
    );
    // With a creature that could attack, or another that can't attack alone.
    assert_eq!(
        survivors(&["Mogg Flunkies", "Grizzly Bears"], |_| ()),
        [false, false]
    );
    assert_eq!(
        survivors(&["Ember Beast", "Mogg Flunkies"], |_| ()),
        [false, false]
    );
    // Silent Arbiter: "No more than one creature can attack each combat."
    assert_eq!(
        survivors(&["Mogg Flunkies", "Grizzly Bears"], |t| {
            t.battlefield(P1, "Silent Arbiter");
        }),
        [true, false]
    );
}

#[test]
fn a_creature_that_couldnt_have_joined_the_attack_made_is_spared() {
    cr!("508.1a", "508.1c", "508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    ruling!(
        "Season of the Witch",
        "A creature won’t be destroyed if it was unable to attack that turn"
    );
    let limit = |name: &'static str| {
        move |t: &mut TestGame| {
            t.battlefield(P1, name);
        }
    };
    let three = ["Grizzly Bears", "Hill Giant", "Gray Ogre"];
    // Silent Arbiter: "No more than one creature can attack each combat." The one that
    // attacked left no room for another; if nobody attacked, each could have.
    assert_eq!(
        survivors_of_an_attack(&three, &[0], limit("Silent Arbiter")),
        [true, true, true]
    );
    assert_eq!(
        survivors_of_an_attack(&three, &[], limit("Silent Arbiter")),
        [false, false, false]
    );
    // Crawlspace: "No more than two creatures can attack you each combat."
    assert_eq!(
        survivors_of_an_attack(&three, &[0], limit("Crawlspace")),
        [true, false, false]
    );
    assert_eq!(
        survivors_of_an_attack(&three, &[0, 1], limit("Crawlspace")),
        [true, true, true]
    );
    // Another attack, on the planeswalker P1 controls, was possible: Crawlspace limits
    // attacks on P1 only.
    assert_eq!(
        survivors_of_an_attack(&three, &[0, 1], |t| {
            t.battlefield(P1, "Crawlspace");
            t.battlefield(P1, "Jace Beleren");
        }),
        [true, true, false]
    );
    // No limit.
    assert_eq!(
        survivors_of_an_attack(&three, &[0], |_| ()),
        [true, false, false]
    );
    // Errantry: "Enchanted creature gets +3/+0 and can only attack alone." Whichever
    // attacked, the others couldn't have joined.
    supported("Errantry");
    let errantry = |t: &mut TestGame| {
        let giant = t.named_on_battlefield("Hill Giant")[0];
        let aura = t.battlefield(P1, "Errantry");
        t.g.attach(aura, Entity::Object(giant));
    };
    assert_eq!(
        survivors_of_an_attack(&three, &[1], errantry),
        [true, true, true]
    );
    assert_eq!(
        survivors_of_an_attack(&three, &[0], errantry),
        [true, true, false]
    );
}

#[test]
fn a_creature_that_could_have_joined_the_attack_with_another_that_stayed_home_isnt_spared() {
    cr!("508.1c", "508.1h");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    // Mogg Flunkies ("can't attack or block alone") and Orcish Conscripts ("can't attack
    // unless at least two other creatures attack") could have joined the Bears, the
    // Conscripts only with the Flunkies.
    assert_eq!(
        survivors_of_an_attack(
            &["Grizzly Bears", "Mogg Flunkies", "Orcish Conscripts"],
            &[0],
            |_| ()
        ),
        [true, false, false]
    );
    assert_eq!(
        survivors_of_an_attack(&["Grizzly Bears", "Orcish Conscripts"], &[0], |_| ()),
        [true, true]
    );
    // An attack for which a cost was paid: Hill Giant would have needed a payment of its
    // own to join.
    assert_eq!(
        survivors_of_an_attack(&["Grizzly Bears", "Hill Giant"], &[0], |t| {
            t.battlefield(P1, "Propaganda");
            t.lands(P0, "Forest", 6);
        }),
        [true, true]
    );
    // Oppressive Rays: "Enchanted creature can't attack or block unless its controller
    // pays {3}." Hill Giant could have joined the enchanted Bears for nothing.
    assert_eq!(
        survivors_of_an_attack(&["Grizzly Bears", "Hill Giant"], &[0], |t| {
            let bears = t.named_on_battlefield("Grizzly Bears")[0];
            let aura = t.battlefield(P1, "Oppressive Rays");
            t.g.attach(aura, Entity::Object(bears));
            t.lands(P0, "Forest", 6);
        }),
        [true, false]
    );
    // Viashino Bey: "If this creature attacks, all creatures you control attack if able."
    // It could have joined, with the others.
    let bears = [&["Viashino Bey"][..], &["Grizzly Bears"; 6]].concat();
    let mut alive = vec![false; 7];
    alive[1] = true;
    assert_eq!(survivors_of_an_attack(&bears, &[1], |_| ()), alive);
}

#[test]
fn a_creature_that_needs_two_others_couldnt_attack_with_one() {
    cr!("508.1c");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    assert_eq!(
        survivors(&["Orcish Conscripts", "Grizzly Bears"], |_| ()),
        [true, false]
    );
    assert_eq!(
        survivors(
            &["Orcish Conscripts", "Grizzly Bears", "Hill Giant"],
            |_| ()
        ),
        [false, false, false]
    );
    // Mogg Flunkies can attack with the other two.
    assert_eq!(
        survivors(
            &["Orcish Conscripts", "Mogg Flunkies", "Hill Giant"],
            |_| ()
        ),
        [false, false, false]
    );
    assert_eq!(
        survivors(&["Orcish Conscripts", "Orcish Conscripts"], |_| ()),
        [true, true]
    );
}

#[test]
fn a_creature_that_needs_a_black_or_green_attacker_couldnt_attack_without_one() {
    cr!("508.1c");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    assert_eq!(
        survivors(&["Scarred Puma", "Hill Giant"], |_| ()),
        [true, false]
    );
    assert_eq!(
        survivors(&["Scarred Puma", "Hill Giant", "Grizzly Bears"], |_| ()),
        [false, false, false]
    );
}

#[test]
fn a_creature_whose_attack_would_disobey_a_requirement_couldnt_attack() {
    cr!("508.1c", "508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    ruling!(
        "Season of the Witch",
        "every creature that could have been declared as an attacker during that turn’s Declare Attackers Step but wasn’t will be destroyed"
    );
    // The example of 508.1d: "The only legal attack is for just the creature that 'attacks
    // if able' to attack." Juggernaut attacks; Grizzly Bears couldn't.
    assert_eq!(
        survivors(&["Juggernaut", "Grizzly Bears"], |t| {
            t.battlefield(P1, "Silent Arbiter");
        }),
        [true, true]
    );
    // Nor could Master of Cruelties ("This creature can only attack alone.").
    ruling!(
        "Master of Cruelties",
        "that creature must attack and Master of Cruelties won't be able to"
    );
    assert_eq!(
        survivors(&["Juggernaut", "Master of Cruelties"], |_| ()),
        [true, true]
    );
    // One of two Juggernauts attacked; the other couldn't have joined it, nor the Bears.
    assert_eq!(
        survivors(&["Juggernaut", "Juggernaut", "Grizzly Bears"], |t| {
            t.battlefield(P1, "Dueling Grounds");
        }),
        [true, true, true]
    );
    // Two attackers: both Juggernauts.
    supported("Crawlspace");
    assert_eq!(
        survivors(&["Juggernaut", "Juggernaut", "Grizzly Bears"], |t| {
            t.battlefield(P1, "Crawlspace");
        }),
        [true, true, true]
    );
}

#[test]
fn which_of_the_attacks_that_could_be_required_was_made_decides_who_could_join_it() {
    cr!("508.1c", "508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    // Master of Cruelties ("can only attack alone") enchanted with Furor of the Bitten
    // ("attacks each combat if able"): either it attacks alone, or Juggernaut does, which the
    // Bears could have joined.
    supported("Furor of the Bitten");
    let creatures = ["Juggernaut", "Grizzly Bears", "Master of Cruelties"];
    for (attacker, alive) in [(0, [true, false, true]), (2, [true, true, true])] {
        let survivors = survivors_of_an_attack(&creatures, &[attacker], |t| {
            let master = t.named_on_battlefield("Master of Cruelties")[0];
            let furor = t.battlefield(P0, "Furor of the Bitten");
            t.g.attach(furor, Entity::Object(master));
        });
        assert_eq!(survivors, alive, "{}", creatures[attacker]);
    }
}

#[test]
fn a_creature_that_could_attack_only_with_all_the_others_could_have_attacked() {
    cr!("508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    // War's Toll: "If a creature an opponent controls attacks, all creatures that opponent
    // controls attack if able." No creature had to attack, but all of them could have.
    supported("War's Toll");
    let wars_toll = |creatures: &[&str]| {
        survivors(creatures, |t| {
            t.battlefield(P1, "War's Toll");
        })
    };
    for n in [1, 2, 30] {
        assert_eq!(wars_toll(&vec!["Grizzly Bears"; n]), vec![false; n]);
    }
    assert_eq!(
        wars_toll(&[
            "Mogg Flunkies",
            "Grizzly Bears",
            "Hill Giant",
            "Wall of Stone"
        ]),
        [false, false, false, true]
    );
    assert_eq!(wars_toll(&["Mogg Flunkies", "Wall of Stone"]), [true, true]);
    // Viashino Bey: "If this creature attacks, all creatures you control attack if able."
    // Ekundu Cyclops: "If a creature you control attacks, this creature also attacks if
    // able."
    for creature in ["Viashino Bey", "Ekundu Cyclops"] {
        assert_eq!(
            survivors(&["Grizzly Bears", creature, "Hill Giant"], |_| ()),
            [false, false, false],
            "{creature}"
        );
    }
}

#[test]
fn a_limit_on_attackers_leaves_room_first_for_those_required_to_attack() {
    cr!("508.1c", "508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    interp!("conditional-attack-requirements-in-force");
    // War's Toll with Silent Arbiter: any one creature could have attacked; with Crawlspace
    // ("No more than two creatures can attack you each combat."), any two.
    for limit in ["Silent Arbiter", "Crawlspace"] {
        supported(limit);
        for creatures in [
            &["Grizzly Bears"; 3][..],
            &["Grizzly Bears", "Hill Giant", "Gray Ogre"],
        ] {
            assert_eq!(
                survivors(creatures, |t| {
                    t.battlefield(P1, "War's Toll");
                    t.battlefield(P1, limit);
                }),
                [false, false, false],
                "{limit}"
            );
        }
    }
    // If the Bears attack, so does Ekundu Cyclops if able, so with Silent Arbiter only the
    // Cyclops could have attacked; with Crawlspace each of the others with it, but not
    // beside two of them.
    let cyclops = |creatures: &[&str], limit: &str| {
        survivors(creatures, |t| {
            t.battlefield(P1, limit);
        })
    };
    let one = ["Ekundu Cyclops", "Grizzly Bears", "Hill Giant"];
    assert_eq!(cyclops(&one, "Silent Arbiter"), [false, true, true]);
    assert_eq!(cyclops(&one, "Crawlspace"), [false, false, false]);
    let two = ["Ekundu Cyclops", "Grizzly Bears", "Ekundu Cyclops"];
    assert_eq!(cyclops(&two, "Crawlspace"), [false, true, false]);
}

#[test]
fn a_creature_whose_companions_attack_only_for_a_cost_couldnt_attack() {
    cr!("508.1c", "508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    // "Enchanted creature can't attack or block unless its controller pays {3}.", on the only
    // creature Mogg Flunkies could attack with; Pacifism. With another companion it could.
    for aura in ["Oppressive Rays", "Pacifism"] {
        supported(aura);
        let enchant = |t: &mut TestGame| {
            let bears = t.named_on_battlefield("Grizzly Bears")[0];
            let aura = t.battlefield(P1, aura);
            t.g.attach(aura, Entity::Object(bears));
            t.lands(P0, "Forest", 6);
        };
        assert_eq!(
            survivors(&["Grizzly Bears", "Mogg Flunkies"], enchant),
            [true, true],
            "{aura}"
        );
        assert_eq!(
            survivors(&["Grizzly Bears", "Mogg Flunkies", "Hill Giant"], enchant),
            [true, false, false],
            "{aura}"
        );
    }
    // Propaganda taxes only the attacks on P1: both could have attacked Jace for nothing.
    for (jace, alive) in [(false, [true, true]), (true, [false, false])] {
        assert_eq!(
            survivors(&["Grizzly Bears", "Mogg Flunkies"], |t| {
                t.battlefield(P1, "Propaganda");
                t.lands(P0, "Forest", 6);
                if jace {
                    t.battlefield(P1, "Jace Beleren");
                }
            }),
            alive,
            "planeswalker: {jace}"
        );
    }
}

#[test]
fn who_could_attack_is_found_on_a_big_board() {
    cr!("508.1c", "508.1h");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    // With 30 creatures, not by trying every set of attackers.
    let alive = |creature: &str, also: fn(&mut TestGame)| {
        let alive = survivors(&[creature; 30], also);
        alive.into_iter().filter(|x| *x).count()
    };
    assert_eq!(
        alive("Mogg Flunkies", |t| {
            t.battlefield(P1, "Silent Arbiter");
        }),
        30
    );
    assert_eq!(
        alive("Grizzly Bears", |t| {
            t.battlefield(P1, "Propaganda");
            t.lands(P0, "Forest", 30);
        }),
        30
    );
    assert_eq!(alive("Mogg Flunkies", |_| ()), 0);
}

#[test]
fn a_creature_that_could_have_attacked_in_a_second_combat_phase_isnt_spared() {
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    cr!("500.8", "508.1c");
    ruling!(
        "Season of the Witch",
        "A creature won’t be destroyed if it was unable to attack that turn"
    );
    supported("Relentless Assault");
    // Silent Arbiter: "No more than one creature can attack each combat." The Bears attack, so
    // the Giant couldn't in that combat; in a second one, in which nothing attacks, it could.
    for second in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Season of the Witch");
        t.battlefield(P1, "Silent Arbiter");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        t.lands(P0, "Mountain", 4);
        let assault = t.hand(P0, "Relentless Assault");
        t.attack(&[(bears, Entity::Player(P1))], &[]);
        t.advance_to(P0, Step::PostcombatMain);
        if second {
            // "Untap all creatures that attacked this turn. After this main phase, there is an
            // additional combat phase followed by an additional main phase."
            t.cast(P0, assault).go();
            t.resolve_all();
        } else {
            t.g.untap(bears);
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.on_battlefield(bears), "attacked");
        assert_eq!(t.on_battlefield(giant), !second, "{}", t.dump_log());
    }
}
