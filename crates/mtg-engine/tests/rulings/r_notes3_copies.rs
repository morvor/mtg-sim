//! Notes on Marvel Super Heroes (item rulings-notes-3): tokens that are copies of permanents
//! (Council of Reeds, Living Laser, Loki, the Deceiver), copies of abilities (Mister
//! Fantastic), copies of kicked spells (Batroc the Leaper), and the "legend rule".

use crate::r_notes1_common::*;
use crate::r_p021_common::{dress, has_subtype};
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s25_common::{abilities_from, legendary, name_now, spell_copies, targets_of};
use crate::r_s26_common::{chosen_of, fresh, modes_on_stack, modify_until_eot};
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The permanent becomes a copy of `what` until end of turn, as a resolving effect would make
/// it (CR 707.4), with nothing else changed.
fn becomes(t: &mut TestGame, id: ObjectId, what: ObjectId) {
    // Cytoshape: "Choose a nonlegendary creature on the battlefield. Target creature becomes a
    // copy of that creature until end of turn."
    rich(t, P1);
    let card = t.hand(P1, "Cytoshape");
    t.answer_choose(P1, &[e(what)]);
    t.cast(P1, card).target(id).go();
    t.resolve();
    assert_eq!(name_now(t, id), name_now(t, what));
}

// --- Council of Reeds ------------------------------------------------------------------------------

const COUNCIL: &str = "Council of Reeds";

/// P0 casts a noncreature spell, and combat begins: `council`'s ability is on the stack.
fn reeds(t: &mut TestGame) {
    cast_rich(t, P0, "Angel's Mercy", &[]);
    t.resolve_all();
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
}

#[test]
fn council_of_reeds_token_is_the_card_as_printed_and_makes_more() {
    cr!("707.2", "613.2a", "111.1");
    release_note!("Council of Reeds", "291869e2");
    release_note!("Council of Reeds", "2a7dcdd6");
    supported(COUNCIL);
    for dressed in [false, true] {
        let mut t = TestGame::new(2);
        let council = t.battlefield(P0, COUNCIL);
        if dressed {
            dress(&mut t, P0, council);
            assert_ne!(t.pt(council), (2, 2));
        }
        reeds(&mut t);
        assert_eq!(t.g.stack, abilities_from(&t, council));
        t.resolve_all();
        let token = tokens(&t, P0);
        assert_eq!(token.len(), 1);
        let token = token[0];
        assert!(fresh(&t, token));
        assert_eq!(t.pt(token), (2, 2));
        assert_eq!(name_now(&t, token), COUNCIL);
        assert!(legendary(&t, token) && legendary(&t, council));
        let colors = t.obj_now(token).chars.colors;
        assert!(colors.contains(Color::Blue) && colors.count() == 1);
        assert_eq!(t.g.mana_value_of(token), 3);
        for ty in ["Human", "Scientist", "Hero"] {
            assert!(has_subtype(&t, token, ty));
        }
        // Next turn both make one: four in all, and the legend rule leaves them alone.
        t.advance_to(P0, Step::PrecombatMain);
        reeds(&mut t);
        assert_eq!(t.stack_len(), 2);
        assert_eq!(waiting(&t, token), 1);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(COUNCIL).len(), 4);
        // The token's own first ability goes on working without the card.
        destroy(&mut t, council);
        assert_eq!(t.named_on_battlefield(COUNCIL).len(), 3);
    }
}

#[test]
fn council_of_reeds_copies_itself_as_it_last_was() {
    cr!("608.2h", "707.2b", "113.7a", "707.2");
    release_note!("Council of Reeds", "67b2faa3");
    release_note!("Council of Reeds", "3e2791c0");
    supported("Cytoshape");
    // Whether it has become a copy of a Hill Giant when the ability resolves, whether it's gone
    // by then, and with counters and an effect that aren't copied.
    for copy in [false, true] {
        for gone in [None, Some(Zone::Graveyard(P0)), Some(Zone::Exile)] {
            let mut t = TestGame::new(2);
            let council = t.battlefield(P0, COUNCIL);
            let giant = t.battlefield(P1, "Hill Giant");
            grow(&mut t, P1, giant, 1);
            reeds(&mut t);
            assert_eq!(waiting(&t, council), 1);
            grow(&mut t, P0, council, 2);
            if copy {
                becomes(&mut t, council, giant);
                assert_eq!(t.pt(council), (5, 5));
            }
            if let Some(zone) = gone {
                move_to(&mut t, council, zone);
            }
            t.resolve();
            let made = tokens(&t, P0);
            let case = format!("{copy} {gone:?}");
            assert_eq!(made.len(), 1, "{case}");
            let (name, pt) = if copy {
                ("Hill Giant", (3, 3))
            } else {
                (COUNCIL, (2, 2))
            };
            assert_eq!(name_now(&t, made[0]), name, "{case}");
            assert_eq!(t.pt(made[0]), pt, "{case}");
            assert!(fresh(&t, made[0]), "{case}");
            if copy {
                // Council of Reeds is itself again after the turn; the token stays a Hill Giant.
                t.advance_to(P1, Step::Upkeep);
                assert_eq!(name_now(&t, made[0]), "Hill Giant");
                if gone.is_none() {
                    assert_eq!(name_now(&t, council), COUNCIL);
                }
            }
        }
    }
}

/// How many permanents `p` was offered in each choice of the legend rule since `from`.
fn legend_choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<Entity>> {
    (t.offered_since(from).iter())
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *q == p => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_legend_rule_spares_creatures_while_the_council_is_there() {
    cr!("704.5j", "704.3");
    release_note!("Council of Reeds", "5de8894a");
    release_note!("Council of Reeds", "f8e7c5cd");
    const ISAMARU: &str = "Isamaru, Hound of Konda";
    let mut t = TestGame::new(2);
    let council = t.battlefield(P0, COUNCIL);
    let dogs: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, ISAMARU)).collect();
    let lokis: Vec<ObjectId> = (0..2).map(|_| t.battlefield(P0, "Kid Loki")).collect();
    let from = t.asked().len();
    t.settle();
    assert!(dogs.iter().chain(&lokis).all(|d| t.on_battlefield(*d)));
    assert!(legend_choices(&t, P0, from).is_empty());
    // P1's creatures aren't spared.
    let theirs = [t.battlefield(P1, ISAMARU), t.battlefield(P1, ISAMARU)];
    t.answer_choose(P1, &[e(theirs[1])]);
    t.settle();
    assert_eq!(theirs.map(|d| t.on_battlefield(d)), [false, true]);
    // The council leaves: at once P0 keeps one of each name, and the others go to the graveyard.
    t.answer_choose(P0, &[e(dogs[2])]);
    t.answer_choose(P0, &[e(lokis[0])]);
    let from = t.asked().len();
    move_to(&mut t, council, Zone::Hand(P0));
    let mut choices = legend_choices(&t, P0, from);
    choices.sort_by_key(|c| c.len());
    assert_eq!(choices.iter().map(|c| c.len()).collect::<Vec<_>>(), [2, 4]);
    let kept: Vec<ObjectId> = (dogs.iter().chain(&lokis).copied())
        .filter(|d| t.on_battlefield(*d))
        .collect();
    assert_eq!(kept, vec![dogs[2], lokis[0]]);
    assert_eq!(t.graveyard_size(P0), 4);
    // The council losing its abilities ends it, too.
    let mut t = TestGame::new(2);
    let council = t.battlefield(P0, COUNCIL);
    for _ in 0..2 {
        t.battlefield(P0, ISAMARU);
    }
    t.settle();
    assert_eq!(t.named_on_battlefield(ISAMARU).len(), 2);
    modify_until_eot(&mut t, council, vec![Modification::RemoveAllAbilities]);
    assert_eq!(t.named_on_battlefield(ISAMARU).len(), 1);
}

#[test]
fn the_legend_rule_compares_only_the_noncreatures_while_the_council_is_there() {
    cr!("704.5j");
    release_note!("Council of Reeds", "747a0240");
    release_note!("Council of Reeds", "69eb0c40");
    // The Fantasticar, a legendary Vehicle: some of them made creatures until end of turn.
    const CAR: &str = "The Fantasticar";
    for (creatures, others) in [(1, 1), (3, 1), (1, 2), (2, 3), (0, 2), (3, 0)] {
        for with_council in [true, false] {
            let mut t = TestGame::new(2);
            let council = t.battlefield(P0, COUNCIL);
            let animated: Vec<ObjectId> = (0..creatures)
                .map(|_| {
                    let id = t.battlefield(P0, CAR);
                    let creature = Modification::AddTypes(vec![CardType::Creature]);
                    modify_until_eot(&mut t, id, vec![creature]);
                    id
                })
                .collect();
            let plain: Vec<ObjectId> = (0..others).map(|_| t.battlefield(P0, CAR)).collect();
            // P1's of the same name is P1's matter.
            t.battlefield(P1, CAR);
            if !with_council {
                silence(&mut t, council);
            }
            let all: Vec<ObjectId> = animated.iter().chain(&plain).copied().collect();
            // Which are compared.
            let compared = if with_council {
                plain.clone()
            } else {
                all.clone()
            };
            let from = t.asked().len();
            if compared.len() > 1 {
                t.answer_choose(P0, &[e(*compared.last().unwrap())]);
            }
            t.settle();
            let case = format!("{creatures} {others} {with_council}");
            let offered = legend_choices(&t, P0, from);
            if compared.len() > 1 {
                let want: Vec<Entity> = compared.iter().map(|c| e(*c)).collect();
                assert_eq!(offered, vec![want], "{case}");
            } else {
                assert!(offered.is_empty(), "{case}");
            }
            for id in &all {
                let kept = !compared.contains(id) || compared.last() == Some(id);
                assert_eq!(t.on_battlefield(*id), kept, "{case}");
            }
            assert_eq!(t.in_graveyard(P0, CAR), compared.len() > 1, "{case}");
            assert!(!t.in_graveyard(P1, CAR));
        }
    }
    // Asked to keep a creature, P0 keeps one of the others all the same.
    let mut t = TestGame::new(2);
    t.battlefield(P0, COUNCIL);
    let creature = t.battlefield(P0, CAR);
    modify_until_eot(
        &mut t,
        creature,
        vec![Modification::AddTypes(vec![CardType::Creature])],
    );
    let plain = [t.battlefield(P0, CAR), t.battlefield(P0, CAR)];
    t.answer_choose(P0, &[e(creature)]);
    t.settle();
    assert!(t.on_battlefield(creature));
    assert_eq!(plain.iter().filter(|c| t.on_battlefield(**c)).count(), 1);
    // As the turn ends it's no longer a creature, and one of the two goes.
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.g.find_in_zone(Zone::Battlefield, CAR).len(), 1);
}

/// The permanent loses all abilities until end of turn; state-based actions wait.
fn silence(t: &mut TestGame, id: ObjectId) {
    let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
    ctx.targets = vec![vec![e(id)]];
    t.g.exec(
        &Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::RemoveAllAbilities],
            duration: Duration::EndOfTurn,
        },
        &mut ctx,
    );
    t.g.recompute();
}

// --- Living Laser ------------------------------------------------------------------------------------

const LASER: &str = "Living Laser";

/// P0's Living Laser attacks P1 after `n` cards were discarded this turn: his ability is on the
/// stack.
fn laser(t: &mut TestGame, n: usize) -> ObjectId {
    supported(LASER);
    let id = t.battlefield(P0, LASER);
    for _ in 0..n {
        let c = t.hand(P0, "Forest");
        t.g.discard(P0, c, None);
    }
    t.settle();
    attack_with(t, &[(id, P1.into())]);
    assert_eq!(waiting(t, id), 1);
    id
}

/// The tokens are nonlegendary copies of the printed `name`, tapped and attacking P1.
fn beams(t: &mut TestGame, n: usize, name: &str, pt: (i32, i32)) {
    let made = tokens(t, P0);
    assert_eq!(made.len(), n, "{name}");
    for id in made {
        assert_eq!(name_now(t, id), name);
        assert_eq!(t.pt(id), pt);
        assert!(!legendary(t, id));
        assert!(tapped(t, id) && t.g.is_attacking(id));
        assert!(t.obj_now(id).counters.is_empty());
        assert!(t.g.attachments_of(e(id)).is_empty());
    }
}

#[test]
fn living_lasers_tokens_are_him_as_printed_but_not_legendary() {
    cr!("707.2", "707.9b", "508.4");
    release_note!("Living Laser", "1d60cd3f");
    release_note!("Living Laser", "2400b40b");
    for dressed in [false, true] {
        let mut t = TestGame::new(2);
        let id = laser(&mut t, 2);
        if dressed {
            dress(&mut t, P0, id);
            assert_ne!(t.pt(id), (4, 4));
        }
        t.resolve();
        beams(&mut t, 2, LASER, (4, 4));
        // He stays legendary, and no legend rule applies.
        assert!(legendary(&t, id) && t.on_battlefield(id));
        for token in tokens(&t, P0) {
            assert!(has_subtype(&t, token, "Elemental") && has_subtype(&t, token, "Villain"));
            assert!(has_kw(&t, token, KeywordKind::Haste));
            assert_eq!(
                t.obj_now(token).chars.abilities.len(),
                t.obj_now(id).chars.abilities.len()
            );
            assert_eq!(t.g.mana_value_of(token), 5);
        }
        // Their own attack abilities didn't trigger.
        assert!(t.g.stack.is_empty());
        // What copies one of them isn't legendary either.
        let token = tokens(&t, P0)[0];
        let clone = crate::r_p017_common::enter_copying(&mut t, P0, "Clone", Some(token));
        assert_eq!(name_now(&t, clone), LASER);
        assert!(!legendary(&t, clone));
        assert!(t.on_battlefield(id) && t.on_battlefield(token) && t.on_battlefield(clone));
    }
}

#[test]
fn living_lasers_tokens_copy_what_he_last_was() {
    cr!("608.2h", "707.2", "113.7a");
    release_note!("Living Laser", "efceacc8");
    release_note!("Living Laser", "b7895dc2");
    for copy in [false, true] {
        for gone in [None, Some(Zone::Graveyard(P0)), Some(Zone::Hand(P0))] {
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P1, "Hill Giant");
            let id = laser(&mut t, 2);
            grow(&mut t, P0, id, 1);
            if copy {
                becomes(&mut t, id, giant);
                assert_eq!(t.pt(id), (4, 4));
            }
            if let Some(zone) = gone {
                move_to(&mut t, id, zone);
            }
            t.resolve();
            if copy {
                beams(&mut t, 2, "Hill Giant", (3, 3));
            } else {
                beams(&mut t, 2, LASER, (4, 4));
            }
            // Exiled at the next end step, whatever they are.
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(tokens(&t, P0).is_empty(), "{copy} {gone:?}");
        }
    }
    // A copy of a legendary creature loses that supertype, too: the exception is still there.
    let mut t = TestGame::new(2);
    let isamaru = t.battlefield(P1, "Isamaru, Hound of Konda");
    let id = laser(&mut t, 1);
    let mut ctx = mtg_engine::eval::Ctx::new(None, P1);
    ctx.targets = vec![vec![e(id)], vec![e(isamaru)]];
    t.g.exec(
        &Effect::BecomeCopy {
            what: Sel::Target(0),
            of: Sel::Target(1),
            duration: Duration::EndOfTurn,
        },
        &mut ctx,
    );
    t.settle();
    assert_eq!(name_now(&t, id), "Isamaru, Hound of Konda");
    t.resolve();
    beams(&mut t, 1, "Isamaru, Hound of Konda", (2, 2));
}

// --- Loki, the Deceiver ----------------------------------------------------------------------------------

const LOKI: &str = "Loki, the Deceiver";

/// P0's Loki attacks P1, targeting `villain`; returns the token.
fn deceive(t: &mut TestGame, villain: ObjectId, response: impl Fn(&mut TestGame)) -> ObjectId {
    supported(LOKI);
    let before = tokens(t, P0);
    let loki = t.battlefield(P0, LOKI);
    t.answer_targets(P0, &[e(villain)]);
    attack_with(t, &[(loki, P1.into())]);
    assert_eq!(abilities(t), vec![(loki, vec![e(villain)])]);
    response(t);
    t.resolve();
    let made: Vec<ObjectId> = (tokens(t, P0).into_iter())
        .filter(|i| !before.contains(i))
        .collect();
    assert_eq!(made.len(), 1);
    let token = made[0];
    assert!(tapped(t, token) && t.g.is_attacking(token));
    assert!(!legendary(t, token) && has_subtype(t, token, "Illusion"));
    assert!(t.obj_now(token).counters.is_empty() && t.g.attachments_of(e(token)).is_empty());
    token
}

#[test]
fn lokis_illusion_copies_the_villain_as_printed() {
    cr!("707.2", "707.9b");
    release_note!("Loki, the Deceiver", "9c43c1d7");
    const ZEMO: &str = "Helmut Zemo, Mastermind";
    for dressed in [false, true] {
        let mut t = TestGame::new(2);
        let zemo = t.battlefield(P0, ZEMO);
        let token = deceive(&mut t, zemo, |t| {
            if dressed {
                dress(t, P0, zemo);
                assert_ne!(t.pt(zemo), (2, 2));
            }
        });
        assert_eq!(name_now(&t, token), ZEMO);
        assert_eq!(t.pt(token), (2, 2));
        let colors = t.obj_now(token).chars.colors;
        assert!(colors.contains(Color::Blue) && colors.count() == 1);
        for ty in ["Human", "Noble", "Villain"] {
            assert!(has_subtype(&t, token, ty), "{ty}");
        }
        assert_eq!(t.g.mana_value_of(token), 3);
        // Both stay: only one is legendary. So does a copy of the token, another Illusion.
        let clone = crate::r_p017_common::enter_copying(&mut t, P0, "Clone", Some(token));
        assert_eq!(name_now(&t, clone), ZEMO);
        assert!(!legendary(&t, clone) && has_subtype(&t, clone, "Illusion"));
        assert!(legendary(&t, zemo) && t.on_battlefield(zemo));
        assert!(t.on_battlefield(token) && t.on_battlefield(clone));
    }
    // The Villain is copying something: the token copies what it copies.
    let mut t = TestGame::new(2);
    let zemo = t.battlefield(P1, ZEMO);
    let clone = crate::r_p017_common::enter_copying(&mut t, P0, "Clone", Some(zemo));
    assert_eq!(t.obj_now(clone).card.as_ref().unwrap().name, "Clone");
    dress(&mut t, P0, clone);
    let token = deceive(&mut t, clone, |_| {});
    assert_eq!(name_now(&t, token), ZEMO);
    assert_eq!(t.g.mana_value_of(token), 3);
    assert_eq!(t.pt(token), (2, 2));
}

#[test]
fn lokis_illusion_of_a_token_is_as_that_token_was_created() {
    cr!("707.2", "111.3", "707.9b");
    release_note!("Loki, the Deceiver", "47ed8cbb");
    // Red Ghost's 3/3 red Ape Villain with haste, dressed up; Endless Ranks of HYDRA's 2/1 black
    // Villain with menace.
    for (maker, pt, color, ty, kw) in [
        (
            "Red Ghost, Intangible Genius",
            (3, 3),
            Color::Red,
            "Ape",
            KeywordKind::Haste,
        ),
        (
            "Endless Ranks of HYDRA",
            (2, 1),
            Color::Black,
            "Villain",
            KeywordKind::Menace,
        ),
    ] {
        let mut t = TestGame::new(2);
        if maker.starts_with("Red Ghost") {
            t.battlefield(P0, maker);
            t.g.draw_cards(P0, 2);
            t.g.flush_events();
        } else {
            cast_rich(&mut t, P0, maker, &[]);
        }
        t.resolve_all();
        let original = tokens(&t, P0)[0];
        let token = deceive(&mut t, original, |t| dress(t, P0, original));
        assert_eq!(t.pt(token), pt, "{maker}");
        let colors = t.obj_now(token).chars.colors;
        assert!(colors.contains(color) && colors.count() == 1, "{maker}");
        assert!(has_subtype(&t, token, ty) && has_subtype(&t, token, "Villain"));
        assert!(has_kw(&t, token, kw), "{maker}");
        assert_eq!(t.obj_now(token).chars.abilities.len(), 1, "{maker}");
        // Named after its subtypes (111.4), as the original is: "Illusion" isn't part of it.
        assert_eq!(name_now(&t, token), name_now(&t, original));
        assert_eq!(t.g.mana_value_of(token), 0);
    }
}

// --- Mister Fantastic --------------------------------------------------------------------------------------

const FANTASTIC: &str = "Mister Fantastic";

/// P0's Mister Fantastic (new) copies the triggered ability `what`; `new` are the new targets,
/// one list for each copy (none: the copy keeps its targets). Returns the copies, bottom first.
fn stretch(t: &mut TestGame, what: ObjectId, new: &[Option<&[Entity]>]) -> Vec<ObjectId> {
    supported(FANTASTIC);
    let id = t.battlefield(P0, FANTASTIC);
    rich(t, P0);
    t.answer_targets(P0, &[e(what)]);
    activate_containing(t, P0, id, "Copy target").unwrap();
    t.clear_answers();
    let before = t.g.stack.clone();
    for n in new {
        t.answer_yes(P0, n.is_some());
        for target in n.unwrap_or_default() {
            t.answer_targets(P0, &[*target]);
        }
    }
    t.resolve();
    t.clear_answers();
    let copies: Vec<ObjectId> = (t.g.stack.iter().copied())
        .filter(|i| !before.contains(i))
        .collect();
    assert_eq!(copies.len(), 2);
    // Above the ability they copy.
    assert_eq!(t.g.stack[t.g.stack.len() - 2..], copies[..]);
    copies
}

#[test]
fn mister_fantastics_copies_are_instances_from_the_same_source_that_resolve_first() {
    cr!("707.10", "707.10b", "113.7a", "405.5");
    release_note!("Mister Fantastic", "efc2b439");
    release_note!("Mister Fantastic", "e47a75b0");
    release_note!("Mister Fantastic", "4450a382");
    release_note!("Mister Fantastic", "91b30d8c");
    // Flametongue Kavu: "When this creature enters, it deals 4 damage to target creature."
    let mut t = TestGame::new(2);
    let wall = t.battlefield(P1, "Colossal Dreadmaw");
    grow(&mut t, P1, wall, 10);
    t.answer_targets(P0, &[e(wall)]);
    let kavu = enter(&mut t, P0, "Flametongue Kavu");
    let trigger = abilities_from(&t, kavu)[0];
    let own = |t: &TestGame, id| t.obj_now(id).chars.abilities.len();
    let had = own(&t, kavu);
    let copies = stretch(&mut t, trigger, &[None, None]);
    let mister = t.named_on_battlefield(FANTASTIC)[0];
    assert_eq!(abilities(&t), vec![(kavu, vec![e(wall)]); 3]);
    // Neither he nor the Kavu gained an ability.
    assert_eq!(own(&t, kavu), had);
    let fresh_one = t.battlefield(P1, FANTASTIC);
    assert_eq!(own(&t, mister), own(&t, fresh_one));
    for left in [&[trigger, copies[0]][..], &[trigger], &[]] {
        t.resolve();
        assert_eq!(t.g.stack, left);
    }
    let sources: Vec<(ObjectId, u32)> = (t.turn_events.iter())
        .filter_map(|ev| match ev {
            Event::Damage { source, amount, .. } => Some((*source, *amount)),
            _ => None,
        })
        .collect();
    assert_eq!(sources, vec![(kavu, 4); 3]);
    // An ability without targets: Elvish Visionary's "draw a card".
    let mut t = TestGame::new(2);
    let elf = enter(&mut t, P0, "Elvish Visionary");
    let trigger = abilities_from(&t, elf)[0];
    let hand = t.hand_size(P0);
    stretch(&mut t, trigger, &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 3);
    // Only a triggered ability, and only P0's.
    let mut t = TestGame::new(2);
    let mister = t.battlefield(P0, FANTASTIC);
    let tim = t.battlefield(P0, "Prodigal Sorcerer");
    let mine = enter(&mut t, P0, "Elvish Visionary");
    let mine = abilities_from(&t, mine)[0];
    let theirs = enter(&mut t, P1, "Elvish Visionary");
    let theirs = abilities_from(&t, theirs)[0];
    let ping = t.activate(P0, tim, 0, &[P1.into()]).unwrap().unwrap();
    rich(&mut t, P0);
    let can = crate::r_s04_common::ability_targets(&mut t, mister, 0);
    assert!(can.contains(&e(mine)));
    assert!(!can.contains(&e(theirs)) && !can.contains(&e(ping)));
}

#[test]
fn each_of_mister_fantastics_copies_can_have_new_targets() {
    cr!("707.10c", "115.7d");
    release_note!("Mister Fantastic", "cff2da0d");
    // Flametongue Kavu's one target: one copy gets a new one, the other keeps it.
    let mut t = TestGame::new(2);
    let kinds = ["Hill Giant", "Craw Wurm", "Air Elemental"];
    let theirs: Vec<ObjectId> = kinds.iter().map(|n| t.battlefield(P1, n)).collect();
    t.answer_targets(P0, &[e(theirs[0])]);
    let kavu = enter(&mut t, P0, "Flametongue Kavu");
    let trigger = abilities_from(&t, kavu)[0];
    let copies = stretch(&mut t, trigger, &[Some(&[e(theirs[1])]), None]);
    let mut targets: Vec<Vec<Entity>> = copies.iter().map(|c| targets_of(&t, *c)).collect();
    targets.sort();
    let mut want = vec![vec![e(theirs[0])], vec![e(theirs[1])]];
    want.sort();
    assert_eq!(targets, want);
    assert_eq!(targets_of(&t, trigger), vec![e(theirs[0])]);
    t.resolve_all();
    assert!(!t.on_battlefield(theirs[0]) && !t.on_battlefield(theirs[1]));
    assert!(t.on_battlefield(theirs[2]));
    // Several targets: Tri-Sentinel's "for each opponent, ... up to one target creature that
    // player controls". All, one, or none of them are changed.
    for change in [[false, false], [true, false], [false, true], [true, true]] {
        let mut t = TestGame::new(3);
        let first = [
            t.battlefield(P1, "Craw Wurm"),
            t.battlefield(P2, "Craw Wurm"),
        ];
        let second = [
            t.battlefield(P1, "Colossal Dreadmaw"),
            t.battlefield(P2, "Colossal Dreadmaw"),
        ];
        for f in first {
            t.answer_targets(P0, &[e(f)]);
        }
        let robot = enter(&mut t, P0, "Tri-Sentinel, Act of Vengeance");
        let trigger = abilities_from(&t, robot)[0];
        assert_eq!(targets_of(&t, trigger), first.map(e).to_vec());
        let new: Vec<Entity> = (0..2)
            .map(|i| e(if change[i] { second[i] } else { first[i] }))
            .collect();
        let copies = stretch(&mut t, trigger, &[Some(&new), None]);
        let mut got: Vec<Vec<Entity>> = copies.iter().map(|c| targets_of(&t, *c)).collect();
        assert!(got.contains(&first.map(e).to_vec()), "{change:?}");
        got.retain(|g| *g != first.map(e).to_vec());
        let changed = change != [false, false];
        assert_eq!(got, if changed { vec![new] } else { vec![] }, "{change:?}");
    }
    // The target is illegal by now and there's no other: it stays the target.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[e(giant)]);
    let kavu = enter(&mut t, P0, "Flametongue Kavu");
    let trigger = abilities_from(&t, kavu)[0];
    hexproof(&mut t, giant);
    move_to(&mut t, kavu, Zone::Hand(P0));
    let mister_target = [e(giant)];
    // (Mister Fantastic himself would be a legal target: P0 is asked, and keeps the Giant.)
    let copies = stretch(&mut t, trigger, &[Some(&mister_target), None]);
    for c in copies {
        assert_eq!(targets_of(&t, c), vec![e(giant)]);
    }
    t.resolve_all();
    assert_eq!(crate::r_s07_common::damage_on(&t, giant), 0);
    // No creature can be a new target (Mister Fantastic has left in response): P0 wants new
    // targets and nothing changes.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[e(giant)]);
    let kavu = enter(&mut t, P0, "Flametongue Kavu");
    let trigger = abilities_from(&t, kavu)[0];
    hexproof(&mut t, giant);
    move_to(&mut t, kavu, Zone::Hand(P0));
    let mister = t.battlefield(P0, FANTASTIC);
    rich(&mut t, P0);
    t.answer_targets(P0, &[e(trigger)]);
    activate_containing(&mut t, P0, mister, "Copy target").unwrap();
    move_to(&mut t, mister, Zone::Hand(P0));
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(abilities(&t), vec![(kavu, vec![e(giant)]); 3]);
    // One of two targets can't be changed and is illegal: the other one is changed all the same.
    let mut t = TestGame::new(3);
    let first = [
        t.battlefield(P1, "Craw Wurm"),
        t.battlefield(P2, "Craw Wurm"),
    ];
    let other = t.battlefield(P1, "Colossal Dreadmaw");
    for f in first {
        t.answer_targets(P0, &[e(f)]);
    }
    let robot = enter(&mut t, P0, "Tri-Sentinel, Act of Vengeance");
    let trigger = abilities_from(&t, robot)[0];
    hexproof(&mut t, first[1]);
    let copies = stretch(&mut t, trigger, &[Some(&[e(other)]), None]);
    let mut got: Vec<Vec<Entity>> = copies.iter().map(|c| targets_of(&t, *c)).collect();
    got.sort_by_key(|g| g[0] == e(first[0]));
    assert_eq!(
        got,
        vec![vec![e(other), e(first[1])], first.map(e).to_vec()]
    );
    t.resolve_all();
    let damage = |id| crate::r_s07_common::damage_on(&t, id);
    assert_eq!(
        [damage(first[0]), damage(other), damage(first[1])],
        [0, 3, 0]
    );
}

/// `id` has hexproof until end of turn.
fn hexproof(t: &mut TestGame, id: ObjectId) {
    let kw = mtg_engine::keywords::Keyword::new(KeywordKind::Hexproof);
    modify_until_eot(t, id, vec![Modification::AddKeyword(kw)]);
}

#[test]
fn mister_fantastics_copies_keep_the_mode_and_make_their_own_choices() {
    cr!("707.10", "700.2g", "608.2d", "603.12");
    release_note!("Mister Fantastic", "92d1b295");
    release_note!("Mister Fantastic", "17b3bed9");
    // Typhoid Mary's "choose one": the mode is the same three times, and nothing is asked.
    for mode in 0..3 {
        let mut t = TestGame::new(2);
        let mary = t.battlefield(P0, "Typhoid Mary, Fractured");
        let card = t.hand(P0, "Forest");
        t.g.discard(P0, card, None);
        t.settle();
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![mode]));
        attack_with(&mut t, &[(mary, P1.into())]);
        let trigger = abilities_from(&t, mary)[0];
        let from = t.asked().len();
        let copies = stretch(&mut t, trigger, &[]);
        assert!(
            !(t.offered_since(from).iter()).any(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
        );
        for c in [copies[0], copies[1], trigger] {
            assert_eq!(modes_on_stack(&t, c), vec![mode]);
            assert_eq!(chosen_of(&t, c).len(), 1);
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        let got = (tokens(&t, P0).len(), t.hand_size(P0) - hand, t.life(P1));
        assert_eq!(got, [(3, 0, 20), (0, 3, 20), (0, 0, 14)][mode]);
    }
    // Mister Fantastic doesn't pay for the copies: Invisible Woman's "you may pay {R}{G}{W}{U}.
    // When you do, ..." is paid for each that resolves, or not.
    for pay in [
        [true, true, true],
        [true, false, true],
        [false, true, false],
    ] {
        let mut t = TestGame::new(2);
        let woman = t.battlefield(P0, "Invisible Woman");
        let giant = t.battlefield(P0, "Hill Giant");
        attack_with(&mut t, &[(woman, P1.into())]);
        let trigger = abilities_from(&t, woman)[0];
        let from = t.asked().len();
        stretch(&mut t, trigger, &[]);
        assert!(yes_no(&t, P0, from).is_empty());
        only_mana(&mut t, P0, "RRRGGGWWWUUU");
        let mut left = 12;
        for (n, p) in pay.into_iter().enumerate() {
            t.answer_yes(P0, p);
            t.answer_targets(P0, &[e(giant)]);
            t.resolve();
            left -= if p { 4 } else { 0 };
            assert_eq!(mana_left(&t, P0), left, "{pay:?}");
            // Whatever is left of the three, and the ability that this one brought.
            assert_eq!(t.stack_len(), 2 - n + usize::from(p), "{pay:?}");
            if p {
                // The reflexive ability it brought.
                t.resolve();
            }
            t.clear_answers();
        }
        assert!(t.g.stack.is_empty());
        // +1/+0 for each of the three creatures, each time.
        let times = pay.iter().filter(|p| **p).count() as i32;
        assert_eq!(t.pt(giant), (3 + 3 * times, 3), "{pay:?}");
    }
}

// --- Batroc the Leaper --------------------------------------------------------------------------------------

const BATROC: &str = "Batroc the Leaper";
/// "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast."
const SUNS: &str = "Fist of Suns";

/// P0 casts Batroc from their hand, kicked `n` times, with `mana` in the pool.
fn cast_batroc(t: &mut TestGame, n: usize, mana: &str) -> Option<ObjectId> {
    supported(BATROC);
    only_mana(t, P0, mana);
    let card = t.hand(P0, BATROC);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(n as i64));
    let r = t.cast(P0, card).try_go().ok();
    t.clear_answers();
    r
}

#[test]
fn a_multikicked_spell_is_kicked_and_so_is_its_copy() {
    cr!("702.33d", "702.33c", "707.10", "707.10f");
    release_note!("Batroc the Leaper", "ae2845bf");
    release_note!("Batroc the Leaper", "1a096695");
    // Hallar, the Firefletcher: "Whenever you cast a spell, if that spell was kicked, put a +1/+1
    // counter on Hallar, then ...". Double Major: "Copy target creature spell you control, except
    // it isn't legendary if the spell is legendary."
    supported("Hallar, the Firefletcher");
    supported("Double Major");
    for n in 0..=3 {
        let mut t = TestGame::new(2);
        let hallar = t.battlefield(P0, "Hallar, the Firefletcher");
        let spell = cast_batroc(&mut t, n, "RCCCCCCCCC").unwrap();
        t.settle();
        assert_eq!(mana_left(&t, P0) as usize, 10 - 2 - 2 * n);
        assert_eq!(waiting(&t, hallar), usize::from(n > 0), "kicked {n} times");
        while t.g.stack.last() != Some(&spell) {
            t.resolve();
        }
        cast_rich(&mut t, P0, "Double Major", &[e(spell)]);
        t.settle();
        t.resolve();
        assert_eq!(spell_copies(&t).len(), 1);
        // A copy isn't cast: Hallar doesn't trigger.
        assert_eq!(waiting(&t, hallar), 0);
        // The copy becomes a token with as many counters, whose ability has as many targets.
        let marks = [P1.into(), e(hallar), P0.into()];
        t.answer_targets(P0, &marks[..n]);
        let before = t.life(P1);
        t.resolve();
        let token = tokens(&t, P0)[0];
        assert_eq!(name_now(&t, token), BATROC);
        assert_eq!(plus1(&t, token), n as u32);
        assert_eq!(t.pt(token), (2 + n as i32, 2 + n as i32));
        let ability = abilities_from(&t, token);
        assert_eq!(ability.len(), 1);
        assert_eq!(targets_of(&t, ability[0]), marks[..n].to_vec());
        t.resolve();
        let hit = if n > 0 { 2 + n as i32 } else { 0 };
        assert_eq!(before - t.life(P1), hit);
        // Then the card, kicked as often.
        t.resolve();
        let all = t.named_on_battlefield(BATROC);
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|b| plus1(&t, *b) == n as u32));
    }
}

#[test]
fn a_permanent_that_wasnt_cast_cant_be_kicked() {
    cr!("702.33a", "601.2b");
    release_note!("Batroc the Leaper", "f034b9a3");
    let mut t = TestGame::new(2);
    rich(&mut t, P0);
    let from = t.asked().len();
    let batroc = enter(&mut t, P0, BATROC);
    assert!(
        !(t.offered_since(from).iter()).any(|(_, d)| matches!(d, Decision::OptionalCost { .. }))
    );
    assert_eq!((t.pt(batroc), plus1(&t, batroc)), ((2, 2), 0));
    let mana = mana_left(&t, P0);
    t.resolve_all();
    assert_eq!((t.life(P1), mana_left(&t, P0)), (20, mana));
    // Cast, the same Batroc can be: the question is asked.
    let from = t.asked().len();
    cast_batroc(&mut t, 0, "RCCC").unwrap();
    assert!((t.offered_since(from).iter()).any(|(_, d)| matches!(d, Decision::OptionalCost { .. })));
}

#[test]
fn increases_come_before_reductions_and_the_mana_value_stays() {
    cr!("601.2f", "118.9c", "118.9d", "202.3", "702.33c", "702.41a");
    release_note!("Batroc the Leaper", "5c7d92c8");
    release_note!("Panther Robot", "b7861929");
    // Batroc ({1}{R}, multikicker {2}), with effects that make P0's red spells cost {1}
    // less (Nightscape Familiar: "Blue spells and red spells you
    // cast cost {1} less to cast") and with P1's Sphere of Resistance ("Spells cost {1} more to
    // cast").
    for (kicks, cheaper, dearer, total) in [
        (0usize, 0usize, 0usize, 2usize),
        (2, 0, 0, 6),
        (2, 1, 0, 5),
        // {1}{R} less {3}: only the generic mana. Kicked once, {3}{R} less {3}.
        (0, 3, 0, 1),
        (1, 3, 0, 1),
        (1, 3, 2, 3),
        (2, 3, 0, 3),
        (0, 1, 1, 2),
    ] {
        for short in [true, false] {
            let mut t = TestGame::new(2);
            for _ in 0..cheaper {
                t.battlefield(P0, "Nightscape Familiar");
            }
            for _ in 0..dearer {
                t.battlefield(P1, "Sphere of Resistance");
            }
            let mana = format!(
                "R{}",
                "C".repeat(total - 1 - usize::from(short && total > 1))
            );
            if total == 1 && short {
                continue;
            }
            let spell = cast_batroc(&mut t, kicks, &mana);
            let case = format!("{kicks} {cheaper} {dearer}");
            if short {
                // One mana too few: not kicked so often, or not at all.
                let kicked = spell.map(|_| {
                    t.resolve();
                    plus1(&t, t.named_on_battlefield(BATROC)[0]) as usize
                });
                assert!(kicked.is_none_or(|k| k < kicks), "{case}");
                continue;
            }
            let spell = spell.expect("payable");
            assert_eq!(mana_left(&t, P0), 0, "{case}");
            assert_eq!(t.g.mana_value_of(spell), 2, "{case}");
            t.resolve();
            assert_eq!(plus1(&t, t.named_on_battlefield(BATROC)[0]) as usize, kicks);
        }
    }
    // Paid for with an alternative cost: {W}{U}{B}{R}{G} (Fist of Suns), or nothing (Omniscience).
    for (enabler, robot, n, cheaper, dearer, generic) in [
        (SUNS, false, 0usize, 0usize, 0usize, 0usize),
        (SUNS, false, 2, 1, 0, 3),
        (SUNS, false, 0, 3, 0, 0),
        (SUNS, false, 1, 3, 2, 1),
        ("Omniscience", false, 0, 1, 0, 0),
        ("Omniscience", false, 2, 1, 0, 3),
        ("Omniscience", false, 1, 3, 2, 1),
        // (Fist of Suns is an artifact.)
        (SUNS, true, 0, 0, 0, 0),
        (SUNS, true, 1, 0, 3, 1),
        ("Omniscience", true, 0, 0, 0, 0),
        ("Omniscience", true, 0, 0, 2, 2),
        ("Omniscience", true, 2, 0, 3, 1),
    ] {
        let case = format!("{enabler} {robot} {n} {cheaper} {dearer}");
        let setting = |t: &mut TestGame| {
            supported(enabler);
            t.battlefield(P0, enabler);
            // How often Batroc is kicked, or how many more artifacts P0 has.
            for _ in 0..if robot { n } else { 0 } {
                t.battlefield(P0, "Ornithopter");
            }
            for _ in 0..cheaper {
                t.battlefield(P0, "Nightscape Familiar");
            }
            for _ in 0..dearer {
                t.battlefield(P1, "Sphere of Resistance");
            }
            t.hand(P0, if robot { "Panther Robot" } else { BATROC })
        };
        let colors = if enabler == SUNS { "WUBRG" } else { "" };
        for short in [true, false] {
            let mut t = TestGame::new(2);
            let card = setting(&mut t);
            let mut mana = format!("{}{colors}", "C".repeat(generic));
            if short && mana.is_empty() {
                continue;
            }
            mana = mana[usize::from(short)..].to_string();
            only_mana(&mut t, P0, &mana);
            let how = crate::r_s07_common::cast_methods(&mut t, P0, card)
                .into_iter()
                .find(|m| *m != object::CastMethod::Normal);
            if !robot {
                t.answer(P0, DecisionKind::OptionalCost, Answer::Number(n as i64));
            }
            let spell = how.and_then(|how| t.cast(P0, card).method(how).try_go().ok());
            t.clear_answers();
            let kicked = |t: &mut TestGame| {
                t.resolve();
                let batroc = t.named_on_battlefield(BATROC);
                batroc.first().map_or(0, |b| plus1(t, *b) as usize)
            };
            if short {
                // One mana too few: not kicked so often, or not cast.
                assert!(spell.is_none() || !robot && kicked(&mut t) < n, "{case}");
                continue;
            }
            let spell = spell.unwrap_or_else(|| panic!("payable: {case}"));
            assert_eq!(mana_left(&t, P0), 0, "{case}");
            assert_eq!(t.g.mana_value_of(spell), if robot { 10 } else { 2 });
            assert_eq!(kicked(&mut t), if robot { 0 } else { n }, "{case}");
        }
    }
    // Panther Robot ({10}, affinity for artifacts).
    for (artifacts, dearer, total) in [
        (0, 0, 10),
        (4, 0, 6),
        (4, 2, 8),
        (10, 0, 0),
        (12, 1, 0),
        (12, 3, 1),
    ] {
        let mut t = TestGame::new(2);
        for _ in 0..artifacts {
            t.battlefield(P0, "Ornithopter");
        }
        for _ in 0..dearer {
            t.battlefield(P1, "Sphere of Resistance");
        }
        let robot = t.hand(P0, "Panther Robot");
        if total > 0 {
            only_mana(&mut t, P0, &"C".repeat(total - 1));
            assert!(t.cast(P0, robot).try_go().is_err());
        }
        only_mana(&mut t, P0, &"C".repeat(total));
        let spell = t.cast(P0, robot).go();
        assert_eq!(mana_left(&t, P0), 0, "{artifacts} {dearer}");
        assert_eq!(t.g.mana_value_of(spell), 10);
    }
}
