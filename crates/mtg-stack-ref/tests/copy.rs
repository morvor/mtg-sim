//! Copies of spells and their targets (CR 707.10, 707.10c, 707.10e, 700.2g, 115.9).

mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

fn pick_copy(g: &mut Game, original: ObjId, want: &[Vec<TargetRef>]) {
    pick_copy_as(g, original, P0, None, want)
}

/// Scripts the policy to pick the copy's option whose final targets are `want`: the options
/// are computed for the copy as it is made, so find the index on a dry run.
fn pick_copy_as(
    g: &mut Game,
    original: ObjId,
    controller: PlayerId,
    color: Option<Color>,
    want: &[Vec<TargetRef>],
) {
    let mut dry = g.clone();
    dry.policy = Policy::First;
    let copy = dry.copy_spell(original, controller, false, color);
    let opts = dry.new_target_options(copy, true);
    let idx = opts
        .iter()
        .position(|o| o.iter().map(|c| c.targets.clone()).collect::<Vec<_>>() == want)
        .expect("the wanted targets are an option");
    g.policy = Policy::Scripted(vec![idx].into());
}

fn copy_of(ev: &[Event]) -> ObjId {
    ev.iter()
        .find_map(|e| match e {
            Event::Copied { copy, .. } => Some(*copy),
            _ => None,
        })
        .expect("a copy was made")
}

#[test]
fn fork_copies_emerald_charms_mode_and_the_copy_is_red() {
    cr!("707.10", "700.2g", "702.16b", "608.2b");
    cr_example!("707.10", "Fork, targeting an Emerald Charm");
    ruling!(
        "Fork",
        "but will be red rather than whatever color that mana cost would have made it"
    );
    let mut g = Game::new(2);
    // Emerald Charm (green) untaps P1's Paladin en-Vec, which has protection from red.
    let paladin = g.add_permanent(P1, cards::paladin_en_vec());
    g.obj_mut(paladin).tapped = true;
    let charm = cast(
        &mut g,
        P1,
        cards::emerald_charm(),
        Announcement::targets(ts(&[o(paladin)])).modes(&[0]),
    );
    let fork = cast(
        &mut g,
        P0,
        cards::fork(),
        Announcement::targets(ts(&[o(charm)])),
    );
    let ev = g.resolve(fork);
    let copy = copy_of(&ev);
    assert_eq!(g.item(copy).modes, vec![0]);
    assert_eq!(g.obj(copy).chars.colors, vec![Color::Red]);
    assert_eq!(g.item(copy).controller, P0);
    assert!(g.item(copy).is_copy);
    // The copy kept the target, which is illegal for a red spell: it doesn't resolve and
    // ceases to exist; the green original still untaps the Paladin.
    let ev = g.resolve(copy);
    assert!(ev.contains(&Event::DidNotResolve(copy)));
    assert!(!g.obj(copy).exists);
    assert!(
        !g.objects.iter().any(|x| x.previous == Some(copy)),
        "a copy leaves no card behind"
    );
    let ev = g.resolve(charm);
    assert!(ev.contains(&Event::Untapped(paladin)));
}

#[test]
fn a_copy_of_fling_uses_the_original_sacrifice() {
    cr!("707.10");
    cr_example!("707.10", "Fling is an instant that reads");
    ruling!("Reverberate", "if a player sacrifices a 3/3 creature to cast Fling, and you copy it with Reverberate, the copy of Fling will also deal 3 damage to its target.");
    let mut g = Game::new(2);
    // P1 sacrifices a 3/3 (a pumped Grizzly Bears) to cast Fling.
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    g.obj_mut(bear).pt_mod = (1, 1);
    g.move_to(bear, Zone::Graveyard);
    let fling = cast(
        &mut g,
        P1,
        cards::fling(),
        Announcement::targets(ts(&[p(P0)])).sacrificed(bear),
    );
    let rev = cast(
        &mut g,
        P0,
        cards::reverberate(),
        Announcement::targets(ts(&[o(fling)])),
    );
    pick_copy(&mut g, fling, &[vec![p(P1)]]);
    let ev = g.resolve(rev);
    let copy = copy_of(&ev);
    let ev = g.resolve(copy);
    assert_eq!(damage_to(&ev, p(P1)), 3);
}

#[test]
fn a_copy_keeps_the_division_x_and_mode_and_may_move_targets() {
    cr!("707.10", "707.10c", "115.7f", "700.2g");
    ruling!("Twincast", "If the spell has damage divided as it was cast, the division can't be changed, although the targets receiving that damage still can.");
    ruling!(
        "Twincast",
        "the copy will have the same mode. A different mode can't be chosen."
    );
    ruling!("Twincast", "If the spell that's copied has an X whose value was determined as it was cast, the copy will have the same value of X.");
    ruling!("Reverberate", "the copy has the same value of X.");
    ruling!(
        "Fork",
        "Forking a spell with an X in the cost requires you to use the same X value."
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let ann = Announcement::targets(ts(&[o(bear), p(P0)])).division(vec![vec![2, 1]]);
    let arc = cast(&mut g, P1, cards::arc_lightning(), ann);
    let tc = cast(
        &mut g,
        P0,
        cards::twincast(),
        Announcement::targets(ts(&[o(arc)])),
    );
    pick_copy(&mut g, arc, &[vec![p(P1), o(bear)]]);
    let copy = copy_of(&g.resolve(tc));
    assert_eq!(g.item(copy).chosen[0].division, vec![2, 1]);
    let ev = g.resolve(copy);
    assert_eq!(damage_to(&ev, p(P1)), 2);
    assert_eq!(damage_to(&ev, o(bear)), 1);
    // X: a copy of Fireball with X = 4 at one target deals 4.
    let fb = cast(
        &mut g,
        P1,
        cards::fireball(),
        Announcement::targets(ts(&[p(P0)])).x(4),
    );
    let rev = cast(
        &mut g,
        P0,
        cards::reverberate(),
        Announcement::targets(ts(&[o(fb)])),
    );
    pick_copy(&mut g, fb, &[vec![p(P1)]]);
    let copy = copy_of(&g.resolve(rev));
    assert_eq!(damage_to(&g.resolve(copy), p(P1)), 4);
    // Mode: a copy of Abzan Charm's draw mode draws for the copy's controller.
    let ac = cast(
        &mut g,
        P1,
        cards::abzan_charm(),
        Announcement::default().modes(&[1]),
    );
    let tc = cast(
        &mut g,
        P0,
        cards::twincast(),
        Announcement::targets(ts(&[o(ac)])),
    );
    let copy = copy_of(&g.resolve(tc));
    assert_eq!(g.item(copy).modes, vec![1]);
    g.resolve(copy);
    assert_eq!(g.players[P0].cards_drawn, 2);
}

#[test]
fn a_copys_targets_stay_unless_new_ones_are_chosen_even_if_illegal() {
    cr!("707.10c", "702.11b", "608.2b");
    ruling!("Twincast", "If, for one of the targets, you can't choose a new legal target, then it remains unchanged (even if the current target is illegal).");
    ruling!(
        "Twincast",
        "The copy will have the same targets as the spell it's copying unless you choose new ones."
    );
    ruling!(
        "Reverberate",
        "The copy will have the same targets as the spell it's copying unless you choose new ones."
    );
    let mut g = Game::new(2);
    // P1 pumps their own hexproof Scout; P0's copy keeps that target, illegal for P0.
    let scout = g.add_permanent(P1, cards::gladecover_scout());
    let mot = cast(
        &mut g,
        P1,
        cards::moment_of_triumph(),
        Announcement::targets(ts(&[o(scout)])),
    );
    let tc = cast(
        &mut g,
        P0,
        cards::twincast(),
        Announcement::targets(ts(&[o(mot)])),
    );
    // The only creature is the Scout: no new legal target, so no choice is offered.
    let n = g.decisions.len();
    let copy = copy_of(&g.resolve(tc));
    assert_eq!(g.decisions.len(), n);
    assert_eq!(g.item(copy).all_targets(), vec![o(scout)]);
    let ev = g.resolve(copy);
    assert!(ev.contains(&Event::DidNotResolve(copy)));
    assert_eq!(g.players[P0].life, 20);
}

#[test]
fn a_copy_of_a_kicked_spell_is_kicked_and_has_its_extra_target() {
    cr!("707.10");
    ruling!(
        "Rushing River",
        "If you copy a kicked spell on the stack, the copy is also kicked."
    );
    ruling!(
        "Fork",
        "If the targeted spell was kicked, then the copy will be kicked as well."
    );
    let mut g = Game::new(2);
    let a = g.add_permanent(P0, cards::grizzly_bears());
    let b = g.add_permanent(P0, cards::llanowar_elves());
    let c = g.add_permanent(P1, cards::runeclaw_bear());
    let d = g.add_permanent(P1, cards::ornithopter());
    let rr = cast(
        &mut g,
        P1,
        cards::rushing_river(),
        Announcement::targets(vec![vec![o(a)], vec![o(b)]]).kicks(1),
    );
    let fork = cast(
        &mut g,
        P0,
        cards::fork(),
        Announcement::targets(ts(&[o(rr)])),
    );
    pick_copy_as(&mut g, rr, P0, Some(Color::Red), &[vec![o(c)], vec![o(d)]]);
    let copy = copy_of(&g.resolve(fork));
    assert_eq!(g.item(copy).kicks, 1);
    let ev = g.resolve(copy);
    assert!(ev.contains(&Event::ReturnedToHand(c)) && ev.contains(&Event::ReturnedToHand(d)));
}

#[test]
fn you_on_a_copy_is_the_copys_controller() {
    cr!("707.10", "115.10b");
    ruling!(
        "Reverberate",
        "it affects the controller of the copy, not the controller of the original spell"
    );
    let mut g = Game::new(2);
    let pb = cast(
        &mut g,
        P1,
        cards::psionic_blast(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let rev = cast(
        &mut g,
        P0,
        cards::reverberate(),
        Announcement::targets(ts(&[o(pb)])),
    );
    pick_copy(&mut g, pb, &[vec![p(P1)]]);
    let copy = copy_of(&g.resolve(rev));
    let ev = g.resolve(copy);
    // The copy is a spell, the source of its damage.
    assert!(ev.contains(&Event::Damage {
        source: copy,
        to: p(P1),
        amount: 4
    }));
    assert!(ev.contains(&Event::Damage {
        source: copy,
        to: p(P0),
        amount: 2
    }));
    assert_eq!(g.players[P1].life, 16);
    assert_eq!(g.players[P0].life, 18);
}

#[test]
fn a_copied_counterspell_may_target_fork_and_keeps_its_number_of_targets() {
    cr!("707.10c", "608.2b", "115.5");
    ruling!(
        "Fork",
        "it is possible to target Fork itself since Fork is still on the stack"
    );
    ruling!("Fork", "For spells that can have a variable number of targets, the controller of the copy must use the same number of targets the original spell did.");
    let mut g = Game::new(2);
    let bolt = cast(
        &mut g,
        P0,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P1)])),
    );
    let cancel = cast(
        &mut g,
        P1,
        cards::cancel(),
        Announcement::targets(ts(&[o(bolt)])),
    );
    let fork = cast(
        &mut g,
        P0,
        cards::fork(),
        Announcement::targets(ts(&[o(cancel)])),
    );
    // The copy may target Fork or the original Cancel, never itself.
    let mut dry = g.clone();
    let dry_copy = dry.copy_spell(cancel, P0, false, Some(Color::Red));
    let opts: Vec<Vec<TargetRef>> = dry
        .new_target_options(dry_copy, true)
        .into_iter()
        .map(|x| x[0].targets.clone())
        .collect();
    assert!(opts.contains(&vec![o(fork)]) && opts.contains(&vec![o(cancel)]));
    assert!(!opts.contains(&vec![o(dry_copy)]));
    pick_copy_as(&mut g, cancel, P0, Some(Color::Red), &[vec![o(fork)]]);
    let copy = copy_of(&g.resolve(fork));
    assert_eq!(copy, dry_copy);
    assert_eq!(g.item(copy).all_targets(), vec![o(fork)]);
    assert!(g.resolve(copy).contains(&Event::DidNotResolve(copy)));
    // Arc Lightning with two targets: every option for the copy has two.
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let arc = cast(
        &mut g,
        P1,
        cards::arc_lightning(),
        Announcement::targets(ts(&[o(bear), p(P0)])).division(vec![vec![1, 2]]),
    );
    let mut dry = g.clone();
    let copy = dry.copy_spell(arc, P0, false, None);
    assert!(dry
        .new_target_options(copy, true)
        .iter()
        .all(|o| o[0].targets.len() == 2));
}

#[test]
fn a_copy_putting_targets_on_ward_creatures_triggers_ward() {
    // Reading: a copy's targets "become the target" as the copy is put on the stack.
    cr!("707.10c", "702.21a");
    let mut g = Game::new(2);
    let aer = g.add_permanent(P1, cards::waterfall_aerialist());
    let shock = cast(
        &mut g,
        P1,
        cards::shock(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let tc = cast(
        &mut g,
        P0,
        cards::twincast(),
        Announcement::targets(ts(&[o(shock)])),
    );
    pick_copy(&mut g, shock, &[vec![o(aer)]]);
    let ev = g.resolve(tc);
    let copy = copy_of(&ev);
    assert!(ev.contains(&Event::TargetTriggered {
        permanent: aer,
        trigger: "ward {2}".into(),
        item: copy
    }));
}

#[test]
fn frontline_heroism_copies_with_the_token_as_every_target() {
    cr!("707.10e", "115.9c", "115.9b");
    cr_example!("707.10e", "Frontline Heroism is an enchantment");
    ruling!("Frontline Heroism", "If you cast a spell that has multiple targets but all of them are the same creature you control, Frontline Heroism's last ability will trigger. In that case, the copy's targets will all be the token created by the ability.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let other = g.add_permanent(P0, cards::llanowar_elves());
    let triggers = |g: &Game, spell: ObjId| match g.only_target(spell) {
        Some(TargetRef::Object(x)) => {
            let ob = g.obj(x);
            ob.chars.is(CardType::Creature) && ob.controller == g.item(spell).controller
        }
        _ => false,
    };
    let mot = cast(
        &mut g,
        P0,
        cards::moment_of_triumph(),
        Announcement::targets(ts(&[o(bear)])),
    );
    assert!(triggers(&g, mot));
    let soldier = g.add_permanent(
        P0,
        Characteristics::creature("Soldier", &[Color::Red], 1, 1),
    );
    let copy = g.copy_with_target(mot, P0, o(soldier)).unwrap();
    assert_eq!(g.item(copy).all_targets(), vec![o(soldier)]);
    // Seeds of Strength at one creature three times: triggers; every copy target is the token.
    let seeds = cast(
        &mut g,
        P0,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(bear)]; 3]),
    );
    assert!(triggers(&g, seeds));
    let copy = g.copy_with_target(seeds, P0, o(soldier)).unwrap();
    assert_eq!(g.item(copy).all_targets(), vec![o(soldier); 3]);
    // Two different creatures: not "only a single creature".
    let seeds2 = cast(
        &mut g,
        P0,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(bear)], vec![o(other)], vec![o(bear)]]),
    );
    assert!(!triggers(&g, seeds2));
}

#[test]
fn a_copy_with_a_specified_target_isnt_made_if_it_cant_target_it_for_every_instance() {
    cr!("707.10e");
    let mut g = Game::new(2);
    let arbor = g.add_permanent(P0, cards::dryad_arbor());
    let spores = cast(
        &mut g,
        P0,
        cards::plague_spores(),
        Announcement::targets(vec![vec![o(arbor)], vec![o(arbor)]]),
    );
    assert_eq!(g.only_target(spores), Some(o(arbor)));
    assert_eq!(g.number_of_targets(spores), 2);
    let soldier = g.add_permanent(
        P0,
        Characteristics::creature("Soldier", &[Color::Red], 1, 1),
    );
    let n = g.objects.len();
    assert!(g.copy_with_target(spores, P0, o(soldier)).is_none());
    assert_eq!(g.objects.len(), n);
    assert!(matches!(
        g.events.last(),
        Some(Event::CopyNotCreated { .. })
    ));
}

#[test]
fn what_other_objects_see_of_a_spells_targets() {
    cr!("115.9a", "115.9b", "115.9c");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let seeds = cast(
        &mut g,
        P1,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(bear)]; 3]),
    );
    assert_eq!(g.number_of_targets(seeds), 3);
    assert_eq!(g.only_target(seeds), Some(o(bear)));
    g.move_to(bear, Zone::Hand);
    // The target left its zone: ignored, no last known information.
    assert_eq!(g.current_targets(seeds), vec![]);
    assert_eq!(g.only_target(seeds), None);
    assert_eq!(g.number_of_targets(seeds), 3);
}

#[test]
fn a_copys_new_targets_cant_make_an_unchanged_target_illegal() {
    // Reading: 115.7d's "must not cause any unchanged targets to become illegal" holds for a
    // copy's new targets too (707.10c doesn't repeat it; Shifting Loyalties' ruling covers
    // copies).
    cr!("707.10c", "115.7e");
    ruling!(
        "Shifting Loyalties",
        "perhaps copy it and choose new targets for the copy"
    );
    // A copy of Arc Trail: changing only its first target to the second one's would make the
    // unchanged "any other target" illegal; swapping them is fine.
    let mut g = Game::new(3);
    let bear = g.add_permanent(P0, cards::runeclaw_bear());
    let elves = g.add_permanent(P0, cards::llanowar_elves());
    let trail = cast(
        &mut g,
        P1,
        cards::arc_trail(),
        Announcement::targets(vec![vec![o(bear)], vec![o(elves)]]),
    );
    let mut dry = g.clone();
    let copy = dry.copy_spell(trail, P0, false, None);
    let opts: Vec<Vec<Vec<TargetRef>>> = dry
        .new_target_options(copy, true)
        .into_iter()
        .map(|x| x.into_iter().map(|c| c.targets).collect())
        .collect();
    assert!(!opts.contains(&vec![vec![o(elves)], vec![o(elves)]]));
    assert!(opts.contains(&vec![vec![o(elves)], vec![o(bear)]]));
    assert!(opts.contains(&vec![vec![o(bear)], vec![p(P1)]]));
    // A copy of Shifting Loyalties: the final set must still share a card type.
    let mine = g.add_permanent(P0, cards::grizzly_bears());
    let theirs = g.add_permanent(P1, cards::runeclaw_bear());
    let stone1 = g.add_permanent(P1, cards::mind_stone());
    let other = g.add_permanent(P2, cards::llanowar_elves());
    let stone2 = g.add_permanent(P2, cards::mind_stone());
    let sl = cast(
        &mut g,
        P1,
        cards::shifting_loyalties(),
        Announcement::targets(ts(&[o(mine), o(theirs)])),
    );
    let mut dry = g.clone();
    let copy = dry.copy_spell(sl, P0, false, None);
    let opts: Vec<Vec<TargetRef>> = dry
        .new_target_options(copy, true)
        .into_iter()
        .map(|x| x[0].targets.clone())
        .collect();
    assert_eq!(opts[0], vec![o(mine), o(theirs)]);
    assert!(!opts.contains(&vec![o(mine), o(stone1)]));
    assert!(opts.contains(&vec![o(mine), o(other)]));
    assert!(opts.contains(&vec![o(stone1), o(stone2)]));
}

#[test]
fn a_copys_opponent_is_an_opponent_of_the_copys_controller() {
    cr!("707.10", "707.10c");
    ruling!(
        "Reverberate",
        "it affects an opponent of the copy's controller, not an opponent of the original spell's controller"
    );
    let mut g = Game::new(2);
    // P0's Fiery Justice: 5 damage to P1, and P1 is the target opponent.
    let fj = cast(
        &mut g,
        P0,
        cards::fiery_justice(),
        Announcement::targets(vec![vec![p(P1)], vec![p(P1)]]).division(vec![vec![5], vec![]]),
    );
    let rev = cast(
        &mut g,
        P1,
        cards::reverberate(),
        Announcement::targets(ts(&[o(fj)])),
    );
    // For P1's copy the target opponent can be P0, not P1.
    let mut dry = g.clone();
    let copy = dry.copy_spell(fj, P1, false, None);
    assert_eq!(dry.candidates(copy, 1, None), vec![p(P0)]);
    let opts = dry.new_target_options(copy, true);
    assert!(opts.iter().any(|x| x[1].targets == vec![p(P0)]));
    // P1 leaves the targets unchanged: P1 isn't an opponent of the copy's controller, so only
    // the damage happens.
    let copy = copy_of(&g.resolve(rev));
    assert_eq!(g.item(copy).controller, P1);
    let ev = g.resolve(copy);
    assert!(resolved(&ev, copy));
    assert_eq!(damage_to(&ev, p(P1)), 5);
    assert!(!ev.iter().any(|e| matches!(e, Event::LifeGained { .. })));
}
