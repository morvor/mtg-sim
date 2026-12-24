//! cards7-names: cards that call themselves by a title and a surname ("Captain Kirk" on
//! Captain James T. Kirk, CR 201.5c), and modes whose names have commas (CR 207.2d).

use super::structure_seed_common::supported;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn modes(t: &mut TestGame, p: PlayerId, m: &[usize]) {
    t.answer(p, DecisionKind::Modes, Answer::Indices(m.to_vec()));
}

/// The last choice of modes: the least and the most of them, those that could be chosen, and
/// whether one could be chosen more than once.
fn last_modes(t: &TestGame) -> (u32, u32, Vec<usize>, bool) {
    t.asked()
        .iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                allow_repeat,
                ..
            } => Some((*min, *max, available.clone(), *allow_repeat)),
            _ => None,
        })
        .expect("no modes were chosen")
}

fn last_target_candidates(t: &TestGame) -> Vec<Entity> {
    t.asked()
        .iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .expect("no targets were chosen")
}

fn bolt(t: &mut TestGame, p: PlayerId, target: ObjectId) {
    t.lands(p, "Mountain", 1);
    let b = t.hand(p, "Lightning Bolt");
    t.cast(p, b).target(target).go();
    t.resolve_all();
}

const MCCOY: &str = "Dr. Leonard \"Bones\" McCoy";

#[test]
fn bones_mccoy_returns_a_non_doctor_card() {
    cr!("201.5", "201.5c");
    supported(MCCOY);
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let land = t.graveyard(P0, "Forest");
    let doctor = t.graveyard(P0, "Dr. Beverly Crusher");
    let instant = t.graveyard(P0, "Lightning Bolt");
    let theirs = t.graveyard(P1, "Hill Giant");
    modes(&mut t, P0, &[0]);
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, MCCOY);
    t.resolve_all();
    let c = last_target_candidates(&t);
    for yes in [bears, land] {
        assert!(c.contains(&yes.into()), "{c:?}");
    }
    for no in [doctor, instant, theirs] {
        assert!(!c.contains(&no.into()), "{c:?}");
    }
    assert!(t.in_hand(P0, "Grizzly Bears"));
    // Another player's Dr. McCoy isn't this one: only their own ability triggers.
    modes(&mut t, P1, &[1]);
    t.enter(P1, MCCOY);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.obj_now(t.g.stack[0]).controller, P1);
}

/// P0's Dr. McCoy enters, with the second mode for `creature`.
fn bones_watches(t: &mut TestGame, creature: ObjectId) {
    modes(t, P0, &[1]);
    t.answer_targets(P0, &[creature.into()]);
    let mccoy = t.enter(P0, MCCOY);
    t.resolve_all();
    assert!(
        !last_target_candidates(t).contains(&mccoy.into()),
        "\"other\" target creature"
    );
}

/// The second mode for P1's Hill Giant, which dies in `step` of P0's turn.
fn bones_second_mode(step: Step) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    bones_watches(&mut t, giant);
    if step != Step::PrecombatMain {
        t.advance_to(P0, step);
        t.resolve_all();
    }
    bolt(&mut t, P0, giant);
    assert!(t.in_graveyard(P1, "Hill Giant"));
    (t, giant)
}

#[test]
fn bones_mccoy_returns_the_creature_at_the_next_end_step() {
    cr!("201.5c", "400.7", "603.7", "603.7b");
    // It dies in the main phase: back at the beginning of this turn's end step, not before,
    // with the counter.
    let (mut t, giant) = bones_second_mode(Step::PrecombatMain);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(t.in_graveyard(P1, "Hill Giant"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Hill Giant");
    assert_eq!(back.len(), 1);
    assert_ne!(back[0], giant);
    assert_eq!(t.obj_now(back[0]).controller, P1);
    assert_eq!(t.counters(back[0], "+1/+1"), 1);
    assert_eq!(t.pt(back[0]), (4, 4));
    // It's a new object: dying again this turn, it stays in the graveyard.
    t.g.destroy(back[0], None);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Hill Giant"));
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
}

#[test]
fn bones_mccoy_returns_it_under_its_owners_control() {
    cr!("110.2a", "603.7");
    // P0 controls P1's Hill Giant (Act of Treason) as it dies.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Mountain", 3);
    let act = t.hand(P0, "Act of Treason");
    t.cast(P0, act).target(giant).go();
    t.resolve_all();
    assert_eq!(t.obj_now(giant).controller, P0);
    bones_watches(&mut t, giant);
    bolt(&mut t, P0, giant);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Hill Giant");
    assert_eq!(back.len(), 1);
    assert_eq!(t.obj_now(back[0]).controller, P1);
}

#[test]
fn bones_mccoy_doesnt_return_a_token_or_a_card_that_left_the_graveyard() {
    cr!("111.7", "400.7", "603.7c");
    // Out of the graveyard and back into it: another object.
    let (mut t, giant) = bones_second_mode(Step::PrecombatMain);
    for to in [Zone::Hand(P1), Zone::Graveyard(P1)] {
        let card = t.g.current(giant);
        t.g.move_object(card, to, events::MoveCause::Effect, None);
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Hill Giant"));
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
    // One of Dragon Fodder's two Goblin tokens.
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 2);
    let fodder = t.hand(P0, "Dragon Fodder");
    t.cast(P0, fodder).go();
    t.resolve_all();
    let goblin = t.named_on_battlefield("Goblin Token")[0];
    bones_watches(&mut t, goblin);
    bolt(&mut t, P0, goblin);
    assert_eq!(t.named_on_battlefield("Goblin Token").len(), 1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Goblin Token").len(), 1);
}

#[test]
fn bones_mccoy_waits_for_the_following_turn_after_the_end_step_began() {
    cr!("513.2", "603.7b");
    ruling!(
        "Dr. Leonard \"Bones\" McCoy",
        "if the chosen creature dies after the end step of the turn begins (including during the cleanup step of that turn), the delayed triggered ability that returns it to the battlefield will trigger at the beginning of the end step of the following turn"
    );
    let (mut t, _) = bones_second_mode(Step::End);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
    t.advance_to(P1, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Hill Giant");
    assert_eq!(back.len(), 1);
    assert_eq!(t.counters(back[0], "+1/+1"), 1);
}

#[test]
fn bones_mccoy_sees_the_creature_die_in_the_cleanup_step() {
    cr!("514.2", "514.3a", "603.7b");
    interp!("this-turn-delayed-triggers-end-with-until-end-of-turn-effects");
    ruling!(
        "Dr. Leonard \"Bones\" McCoy",
        "including during the cleanup step of that turn"
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    bones_watches(&mut t, giant);
    // Giant Growth and three -1/-1 counters: a 3/3 that is 0/0 once the Growth ends.
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(giant).go();
    t.resolve_all();
    let put = event_causes::CounterPut::rule(P0);
    t.g.put_counters(Entity::Object(giant), "-1/-1", 3, put);
    t.settle();
    assert_eq!(t.pt(giant), (3, 3));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    // It dies in the cleanup step, after P0's end step: back at the beginning of P1's.
    t.advance_to(P1, Step::PostcombatMain);
    assert!(t.in_graveyard(P1, "Hill Giant"));
    t.advance_to(P1, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Hill Giant");
    assert_eq!(back.len(), 1);
    assert_eq!(t.pt(back[0]), (4, 4));
}

#[test]
fn bones_mccoy_only_watches_this_turn_and_the_second_mode_needs_no_target() {
    cr!("115.6", "603.7b", "700.2b");
    // The next turn, it's too late.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    bones_watches(&mut t, giant);
    t.advance_to(P1, Step::PrecombatMain);
    bolt(&mut t, P1, giant);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
    // "Up to one": none is enough. With no card to return, the first mode can't be chosen.
    let mut t = TestGame::new(2);
    modes(&mut t, P0, &[1]);
    t.enter(P0, MCCOY);
    t.settle();
    assert_eq!(last_modes(&t), (1, 1, vec![1], false));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
}

#[test]
fn captain_kirk_chooses_one_or_more_with_an_empty_hand() {
    cr!("201.5c", "700.2b", "700.2d");
    ruling!(
        "Captain James T. Kirk",
        "If you have no cards in hand as the first mode happens, you'll simply draw a card."
    );
    supported("Captain James T. Kirk");
    // A card in hand: exactly one mode.
    let mut t = TestGame::new(2);
    t.hand(P0, "Forest");
    modes(&mut t, P0, &[1]);
    let kirk = t.enter(P0, "Captain James T. Kirk");
    t.resolve_all();
    assert_eq!(last_modes(&t), (1, 1, vec![0, 1, 2], false));
    let tokens = t.named_on_battlefield("Officer Token");
    assert_eq!(tokens.len(), 1);
    let o = t.obj_now(tokens[0]);
    assert_eq!((t.pt(tokens[0]), o.controller), ((1, 1), P0));
    assert_eq!(o.chars.colors, ColorSet::single(Color::Red));
    assert_eq!(t.pt(kirk), (2, 2), "the third mode wasn't chosen");
    // No cards in hand: up to all three, each once, in the order written: the discard first
    // (nothing), then a card is drawn; the token is there for the third.
    let mut t = TestGame::new(2);
    modes(&mut t, P0, &[0, 1, 2]);
    let kirk = t.enter(P0, "Captain James T. Kirk");
    t.resolve_all();
    assert_eq!(last_modes(&t), (1, 3, vec![0, 1, 2], false));
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.graveyard_size(P0), 0);
    let token = t.named_on_battlefield("Officer Token")[0];
    assert_eq!(t.pt(kirk), (3, 2));
    assert_eq!(t.pt(token), (2, 1));
    // Cast as the last card in hand, he leaves none there. An opponent's hand is theirs.
    let mut t = TestGame::new(2);
    t.hand(P1, "Forest");
    t.lands(P0, "Mountain", 3);
    let card = t.hand(P0, "Captain James T. Kirk");
    t.cast(P0, card).go();
    modes(&mut t, P0, &[1, 2]);
    t.resolve_all();
    assert_eq!(last_modes(&t).1, 3);
    let token = t.named_on_battlefield("Officer Token")[0];
    assert_eq!((t.pt(token), t.hand_size(P0)), ((2, 1), 0));
}

#[test]
fn captain_kirk_also_when_he_attacks() {
    cr!("201.5c", "508.1m");
    let mut t = TestGame::new(2);
    let kirk = t.battlefield(P0, "Captain James T. Kirk");
    let other = t.battlefield(P0, "Hill Giant");
    let card = t.hand(P0, "Forest");
    modes(&mut t, P0, &[0]);
    t.attack(&[(kirk, P1.into()), (other, P1.into())], &[]);
    assert_eq!(t.zone(card), Zone::Graveyard(P0), "discarded, then drew");
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.life(P1), 20 - 2 - 3);
    // Another creature's attack isn't his.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Captain James T. Kirk");
    let other = t.battlefield(P0, "Hill Giant");
    t.attack(&[(other, P1.into())], &[]);
    assert!(t.named_on_battlefield("Officer Token").is_empty());
    assert_eq!(t.hand_size(P0), 0);
}

#[test]
fn commander_musiker_exiles_or_investigates() {
    cr!("201.5c", "608.2b", "115.6");
    ruling!(
        "Commander Raffi Musiker",
        "You don't have to choose a target for the first mode. However, if you do and the target card is an illegal target as the ability tries to resolve, it won't resolve and none of its effects will happen. You won't gain life."
    );
    supported("Commander Raffi Musiker");
    let enter = |m: usize, target: Option<&str>| {
        let mut t = TestGame::new(2);
        let c = target.map(|n| t.graveyard(P1, n));
        modes(&mut t, P0, &[m]);
        t.answer_targets(P0, &c.map(Entity::from).into_iter().collect::<Vec<_>>());
        t.enter(P0, "Commander Raffi Musiker");
        t.settle();
        (t, c)
    };
    let (mut t, card) = enter(0, Some("Forest"));
    t.resolve_all();
    assert_eq!(t.zone(card.unwrap()), Zone::Exile);
    assert_eq!(t.life(P0), 22);
    // No target: still the life.
    let (mut t, _) = enter(0, None);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // The target has left the graveyard: nothing.
    let (mut t, card) = enter(0, Some("Forest"));
    t.g.move_object(
        card.unwrap(),
        Zone::Hand(P1),
        events::MoveCause::Effect,
        None,
    );
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    // The second mode: a Clue, and 2 life lost.
    let (mut t, _) = enter(1, None);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Clue Token").len(), 1);
    assert_eq!((t.life(P0), t.life(P1)), (18, 20));
}

#[test]
fn lieutenant_sulu_explores_as_he_becomes_tapped() {
    cr!("201.5c", "603.2e", "701.26a", "701.44a");
    ruling!(
        "Lieutenant Hikaru Sulu",
        "If it's a land card, they'll put it into their hand. Otherwise, they'll put a +1/+1 counter on that creature, then choose to either leave that card on top of their library or put it into their graveyard."
    );
    supported("Lieutenant Hikaru Sulu");
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Lieutenant Hikaru Sulu");
    let forest = t.library_top(P0, "Forest");
    t.attack(&[(sulu, P1.into())], &[]);
    assert_eq!(t.zone(forest), Zone::Hand(P0));
    assert_eq!((t.counters(sulu, "+1/+1"), t.life(P1)), (0, 17));
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Lieutenant Hikaru Sulu");
    let other = t.battlefield(P0, "Hill Giant");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.g.tap(other);
    t.resolve_all();
    assert_eq!(t.counters(sulu, "+1/+1"), 0, "another creature tapped");
    t.g.tap(sulu);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.counters(sulu, "+1/+1"), 1);
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    // Already tapped, he doesn't become tapped; nor does he as he enters tapped (Kismet).
    t.g.tap(sulu);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Kismet");
    let sulu = t.enter(P0, "Lieutenant Hikaru Sulu");
    t.settle();
    assert!(t.obj_now(sulu).tapped);
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn lieutenant_sulus_second_ability_gets_a_creature_past_blockers() {
    cr!("509.1b", "514.2");
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Lieutenant Hikaru Sulu");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.lands(P0, "Island", 3);
    t.activate(P0, sulu, 0, &[giant.into()]).unwrap();
    t.resolve_all();
    // Whether P1's Craw Wurm could block the Hill Giant and the Grizzly Bears attacking.
    let could_block = |t: &mut TestGame| {
        let attackers = vec![(giant, P1.into()), (bears, P1.into())];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attackers));
        t.advance_to(P0, Step::DeclareAttackers);
        let options = combat::block_options(&t.g, &[P1]);
        [giant, bears].map(|a| combat::block_declaration_legal(&t.g, &options, &[(wurm, a)]))
    };
    assert_eq!(could_block(&mut t), [false, true]);
    // Only this turn.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(could_block(&mut t), [true, true]);
}

#[test]
fn lieutenant_sulu_explores_without_being_a_creature_or_there() {
    cr!("701.44a", "701.44b", "701.44c");
    ruling!(
        "Lieutenant Hikaru Sulu",
        "if Lieutenant Sulu stops being a creature and then becomes tapped, he can still explore. You'll take all the same actions, and you may end up putting a +1/+1 counter on Lieutenant Sulu."
    );
    ruling!(
        "Lieutenant Hikaru Sulu",
        "If a resolving spell or ability instructs a specific creature to explore but that creature has left the battlefield, the creature still explores. If you reveal a nonland card this way, you won't put a +1/+1 counter on anything, but you may put the revealed card into your graveyard. Effects that trigger \"whenever a creature explores\" trigger as appropriate."
    );
    ruling!(
        "Lieutenant Hikaru Sulu",
        "If no card is revealed, most likely because that player's library is empty, the exploring creature receives a +1/+1 counter."
    );
    // Swift Reconfiguration: "Enchanted permanent is a Vehicle artifact with crew 5 and it
    // loses all other card types." He keeps his ability.
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Lieutenant Hikaru Sulu");
    t.library_top(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 1);
    let aura = t.hand(P0, "Swift Reconfiguration");
    t.cast(P0, aura).target(sulu).go();
    t.resolve_all();
    assert!(!t.obj_now(sulu).chars.is(CardType::Creature));
    t.g.tap(sulu);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.counters(sulu, "+1/+1"), 1);
    // He has left: he explores all the same (Wildgrowth Walker sees it), with no counter.
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Lieutenant Hikaru Sulu");
    let walker = t.battlefield(P0, "Wildgrowth Walker");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.g.tap(sulu);
    t.settle();
    bolt(&mut t, P1, sulu);
    assert_eq!(t.zone(bears), Zone::Library(P0));
    assert_eq!(t.counters(walker, "+1/+1"), 1);
    assert_eq!(t.life(P0), 23);
    assert!(t.in_graveyard(P0, "Lieutenant Hikaru Sulu"));
    // An empty library: a counter.
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Lieutenant Hikaru Sulu");
    t.g.players[0].library.clear();
    t.g.tap(sulu);
    t.resolve_all();
    assert_eq!(t.counters(sulu, "+1/+1"), 1);
}

#[test]
fn captain_archer_creates_porthos() {
    cr!("111.4", "111.9", "201.5c");
    supported("Captain Jonathan Archer");
    let mut t = TestGame::new(2);
    t.enter(P0, "Captain Jonathan Archer");
    t.resolve_all();
    let porthos = t.named_on_battlefield("Porthos");
    assert_eq!(porthos.len(), 1);
    let o = t.obj_now(porthos[0]);
    assert!(o.chars.is(CardType::Creature) && o.chars.supertypes.contains(Supertype::Legendary));
    assert!(o.chars.has_subtype("Dog"));
    assert_eq!(o.chars.colors, ColorSet::single(Color::Green));
    assert_eq!(t.pt(porthos[0]), (1, 1));
    // Another creature entering isn't Captain Archer.
    t.enter(P0, "Grizzly Bears");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Porthos").len(), 1);
}

#[test]
fn captain_archers_federation_ability() {
    cr!("207.2c", "514.2", "602.5d", "608.2h");
    let mut t = TestGame::new(2);
    let archer = t.battlefield(P0, "Captain Jonathan Archer");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Goblin Piker");
    t.lands(P0, "Forest", 1);
    t.activate(P0, archer, 0, &[bears.into()]).unwrap();
    // The creature types are counted as it resolves: Human, Officer, Bear, Elf and Druid.
    t.battlefield(P0, "Llanowar Elves");
    t.resolve_all();
    assert_eq!(t.pt(bears), (7, 7));
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.pt(bears), (2, 2));
    // Only as a sorcery.
    let mut t = TestGame::new(2);
    let archer = t.battlefield(P0, "Captain Jonathan Archer");
    t.lands(P0, "Forest", 1);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert!(t.activate(P0, archer, 0, &[archer.into()]).is_err());
}

#[test]
fn federation_counts_the_creature_types_of_creatures_that_arent_borg() {
    cr!("205.3m", "608.2h");
    ruling!(
        "Captain Jonathan Archer",
        "if you control a Borg Noble and a Human Noble, the number of creature types among non-Borg creatures you control is two (Human and Noble)"
    );
    ruling!(
        "Hoshi Sato, Exolinguist",
        "Don't consider Borg creatures at all when counting creature types for federation abilities, even if they have additional creature types."
    );
    ruling!(
        "Saavik, Stoic Student",
        "a Borg having another creature type doesn't mean that type can't be counted, as long as a non-Borg also has it"
    );
    // P0 controls The Borg Queen (Borg Noble) and, if `human`, Kenrith, the Returned King
    // (Human Noble).
    let start = |human: bool| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Borg Queen");
        if human {
            t.battlefield(P0, "Kenrith, the Returned King");
        }
        t
    };
    // Captain Archer (Human Officer) has left before his ability resolves: Human and Noble.
    let mut t = start(true);
    let kenrith = t.named_on_battlefield("Kenrith, the Returned King")[0];
    let archer = t.battlefield(P0, "Captain Jonathan Archer");
    t.lands(P0, "Forest", 1);
    t.activate(P0, archer, 0, &[kenrith.into()]).unwrap();
    t.g.destroy(archer, None);
    t.resolve_all();
    assert_eq!(t.pt(kenrith), (7, 7));
    for (human, types) in [(false, 2), (true, 3)] {
        // Human and Officer, and the Human Noble's Noble.
        let mut t = start(human);
        let archer = t.battlefield(P0, "Captain Jonathan Archer");
        t.lands(P0, "Forest", 1);
        t.activate(P0, archer, 0, &[archer.into()]).unwrap();
        t.resolve_all();
        assert_eq!(t.pt(archer), (3 + types, 3 + types));
        // Hoshi Sato: Human and Scientist, and Noble. She looks at that many cards.
        supported("Hoshi Sato, Exolinguist");
        let mut t = start(human);
        t.enter(P0, "Hoshi Sato, Exolinguist");
        t.resolve_all();
        let looked_at = t.asked().iter().rev().find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
            _ => None,
        });
        assert_eq!(looked_at, Some(types as usize));
        assert_eq!(t.hand_size(P0), 1);
    }
    // Saavik: Vulcan and Advisor, and the Human Noble's Human and Noble.
    supported("Saavik, Stoic Student");
    for (human, types) in [(false, 2), (true, 4)] {
        let mut t = start(human);
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.set_step(P1, Step::PrecombatMain);
        t.answer(
            P1,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(wurm, P0.into())]),
        );
        t.advance_to(P1, Step::DeclareAttackers);
        t.answer_targets(P0, &[wurm.into()]);
        t.enter(P0, "Saavik, Stoic Student");
        t.settle();
        t.resolve();
        // (Four damage destroys the 6/4 Craw Wurm.)
        assert_eq!(t.on_battlefield(wurm), types < 4);
        if types < 4 {
            assert_eq!(t.obj_now(wurm).damage, types);
        }
    }
}

#[test]
fn captain_burnhams_second_landfall_adds_a_counter() {
    cr!("201.5c", "603.2");
    ruling!(
        "Captain Michael Burnham",
        "A landfall ability triggers whenever a land you control enters for any reason."
    );
    ruling!(
        "Captain Michael Burnham",
        "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land."
    );
    supported("Captain Michael Burnham");
    let mut t = TestGame::new(3);
    let burnham = t.battlefield(P0, "Captain Michael Burnham");
    let land = t.hand(P0, "Forest");
    t.play_land(P0, land).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 19, 19));
    assert_eq!(t.counters(burnham, "+1/+1"), 0);
    // Put onto the battlefield, not played.
    t.enter(P0, "Forest");
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (18, 18));
    assert_eq!(t.counters(burnham, "+1/+1"), 1);
    // The third time: no counter. An opponent's land: nothing.
    t.enter(P0, "Forest");
    t.resolve_all();
    t.enter(P1, "Forest");
    t.resolve_all();
    assert_eq!((t.life(P1), t.counters(burnham, "+1/+1")), (17, 1));
    // A permanent that becomes a land.
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 3);
    let song = t.hand(P0, "Song of the Dryads");
    t.cast(P0, song).target(bears).go();
    t.resolve_all();
    assert!(t.obj_now(bears).chars.is(CardType::Land));
    assert_eq!(t.life(P1), 17);
}

#[test]
fn captain_burnhams_damage_is_hers() {
    cr!("201.5", "120.3a");
    // Two Captain Burnhams of different players: each is the source of her own damage, and
    // her counter goes on herself.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Captain Michael Burnham");
    let theirs = t.battlefield(P1, "Captain Michael Burnham");
    for _ in 0..2 {
        t.enter(P1, "Forest");
        t.resolve_all();
    }
    assert_eq!((t.life(P0), t.life(P1)), (18, 20));
    assert_eq!(
        (t.counters(mine, "+1/+1"), t.counters(theirs, "+1/+1")),
        (0, 1)
    );
}

#[test]
fn captain_janeway_has_creatures_explore() {
    cr!("201.5c", "305.2", "701.44a", "701.44c");
    ruling!(
        "Captain Kathryn Janeway",
        "The effect of Captain Janeway's first ability is cumulative with similar effects."
    );
    ruling!(
        "Captain Kathryn Janeway",
        "If a resolving spell or ability instructs a specific creature to explore but that creature has left the battlefield, the creature still explores."
    );
    supported("Captain Kathryn Janeway");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Grizzly Bears");
    t.answer_yes(P0, false);
    let janeway = t.enter(P0, "Captain Kathryn Janeway");
    t.resolve_all();
    assert_eq!(t.counters(janeway, "+1/+1"), 1);
    t.answer_yes(P0, true);
    let elk = t.enter(P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(
        (t.counters(elk, "+1/+1"), t.counters(janeway, "+1/+1")),
        (1, 1)
    );
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    // Neither an opponent's creature nor a noncreature permanent.
    let theirs = t.enter(P1, "Hill Giant");
    t.enter(P0, "Mind Stone");
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.counters(theirs, "+1/+1"), 0);
    // The creature has left before the ability resolves.
    let forest = t.library_top(P0, "Forest");
    let gone = t.enter(P0, "Hill Giant");
    t.settle();
    bolt(&mut t, P1, gone);
    assert_eq!(t.zone(forest), Zone::Hand(P0));
    // Three lands with Exploration.
    t.battlefield(P0, "Exploration");
    for n in 0..4 {
        let land = t.hand(P0, "Island");
        assert_eq!(t.play_land(P0, land).is_ok(), n < 3, "land {n}");
    }
}

#[test]
fn captain_janeways_creature_explores_as_whatever_it_has_become() {
    cr!("608.2h", "701.44a");
    ruling!(
        "Captain Kathryn Janeway",
        "if a creature you control enters but it's somehow not a creature by the time Captain Janeway's ability resolves, it can still explore. You'll take all the same actions, and you may end up putting a +1/+1 counter on that permanent."
    );
    ruling!(
        "Captain Kathryn Janeway",
        "If an ability instructs a creature to explore, its controller reveals the top card of their library."
    );
    // A Hill Giant enters, and `spell` is cast on it with the ability on the stack.
    let respond = |p: PlayerId, land: &str, n: usize, spell: &str| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Captain Kathryn Janeway");
        let giant = t.enter(P0, "Hill Giant");
        t.settle();
        t.lands(p, land, n);
        let spell = t.hand(p, spell);
        t.cast(p, spell).target(giant).go();
        t.resolve();
        assert_eq!(t.stack_len(), 1, "her ability");
        (t, giant)
    };
    // Swift Reconfiguration: a Vehicle, not a creature.
    let (mut t, giant) = respond(P0, "Plains", 1, "Swift Reconfiguration");
    assert!(!t.obj_now(giant).chars.is(CardType::Creature));
    t.library_top(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.counters(giant, "+1/+1"), 1);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    // Ray of Command: P1 controls it, so it's P1's library.
    let (mut t, giant) = respond(P1, "Island", 4, "Ray of Command");
    assert_eq!(t.obj_now(giant).controller, P1);
    let (mine, theirs) = (t.library_top(P0, "Forest"), t.library_top(P1, "Forest"));
    t.resolve_all();
    assert_eq!(t.zone(theirs), Zone::Hand(P1));
    assert_eq!(t.zone(mine), Zone::Library(P0));
}

#[test]
fn ensign_kim_compares_power_twice() {
    cr!("201.5c", "603.4", "608.2h");
    ruling!(
        "Ensign Harry Kim, Operations",
        "If a creature you control with power less than or equal to Ensign Kim's power enters, Ensign Kim's first ability doesn't trigger at all. Raising that creature's power or lowering Ensign Kim's power after that creature enters won't cause Ensign Kim's ability to trigger."
    );
    ruling!(
        "Ensign Harry Kim, Operations",
        "use the creature's power after applying any static abilities (such as that of Locutus, the One Who Speaks) that modify its power"
    );
    ruling!(
        "Ensign Harry Kim, Operations",
        "If the entering creature leaves the battlefield while Ensign Kim's first ability is still on the stack, use its power as it last existed on the battlefield"
    );
    ruling!(
        "Ensign Harry Kim, Operations",
        "it'll check to see if the power of the creature that entered is still greater than Ensign Kim's power. If it isn't, the ability won't resolve."
    );
    supported("Ensign Harry Kim, Operations");
    let mut t = TestGame::new(2);
    let kim = t.battlefield(P0, "Ensign Harry Kim, Operations");
    t.enter(P0, "Grizzly Bears");
    t.resolve_all();
    assert_eq!(t.counters(kim, "+1/+1"), 1, "2 is greater than 1");
    let bears = t.enter(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(t.stack_len(), 0, "2 isn't greater than 2");
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve_all();
    assert_eq!((t.pt(bears), t.counters(kim, "+1/+1")), ((5, 5), 1));
    t.enter(P1, "Hill Giant");
    t.settle();
    assert_eq!(t.stack_len(), 0, "an opponent's");
    // Goblin King's +1/+1 counts for the entering Goblin.
    t.battlefield(P0, "Goblin King");
    t.enter(P0, "Raging Goblin");
    t.settle();
    assert_eq!(t.stack_len(), 0, "1 and the King's 1 aren't more than 2");
    t.battlefield(P0, "Goblin King");
    t.enter(P0, "Raging Goblin");
    t.resolve_all();
    assert_eq!(t.counters(kim, "+1/+1"), 2);
    // The creature has left: its last power (6) is still greater than Ensign Kim's 3.
    let wurm = t.enter(P0, "Craw Wurm");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.destroy(wurm, None);
    t.resolve_all();
    assert_eq!(t.counters(kim, "+1/+1"), 3);
    // Not greater any more as it resolves (6 and Ensign Kim's 7), whether or not the creature
    // is still there.
    for leaves in [false, true] {
        t.advance_to_step(Step::PrecombatMain);
        let wurm = t.enter(P0, "Craw Wurm");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.lands(P0, "Forest", 1);
        let growth = t.hand(P0, "Giant Growth");
        t.cast(P0, growth).target(kim).go();
        t.resolve();
        if leaves {
            t.g.destroy(wurm, None);
        }
        assert_eq!(t.pt(kim), (7, 8));
        t.resolve_all();
        assert_eq!(t.counters(kim, "+1/+1"), 3);
        // (The Growth wears off with the turn.)
        t.advance_to_step(Step::Upkeep);
        assert_eq!(t.pt(kim), (4, 5));
    }
}

#[test]
fn ensign_kims_second_ability_removes_counters_from_any_of_your_creatures() {
    cr!("118.3", "602.2b");
    let mut t = TestGame::new(2);
    let kim = t.battlefield(P0, "Ensign Harry Kim, Operations");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    let put = |t: &mut TestGame, c: ObjectId| {
        let cause = event_causes::CounterPut::rule(P0);
        t.g.put_counters(Entity::Object(c), "+1/+1", 1, cause);
        t.settle();
    };
    put(&mut t, kim);
    put(&mut t, theirs);
    assert!(
        t.activate(P0, kim, 0, &[]).is_err(),
        "one counter among his creatures"
    );
    put(&mut t, bears);
    t.activate(P0, kim, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    let left = [kim, bears, theirs].map(|c| t.counters(c, "+1/+1"));
    assert_eq!(left, [0, 0, 1]);
}

#[test]
fn dr_crushers_counter_goes_on_her() {
    cr!("201.5", "201.5c");
    // Her other ability ("If you gaining life causes a triggered ability ... to trigger, ...")
    // is cards7-statics'; this is hers without it.
    let mut chars = card("Dr. Beverly Crusher").front().chars.clone();
    chars
        .abilities
        .retain(|a| a.text.starts_with("Whenever you gain life"));
    assert_eq!(chars.abilities.len(), 1);
    assert!(matches!(
        chars.abilities[0].kind,
        ability::AbilityKind::Triggered(_)
    ));
    let mut t = TestGame::new(2);
    let mine = t.custom(P0, card::CardDef::custom(chars.clone()), Zone::Battlefield);
    let theirs = t.custom(P1, card::CardDef::custom(chars), Zone::Battlefield);
    let counters = |t: &TestGame| [mine, theirs].map(|c| t.counters(c, "+1/+1"));
    t.g.gain_life(P0, 3);
    t.resolve_all();
    assert_eq!(counters(&t), [1, 0]);
    t.g.gain_life(P1, 1);
    t.resolve_all();
    assert_eq!(counters(&t), [1, 1]);
}

#[test]
fn test_of_loyaltys_modes() {
    cr!("207.2d", "700.2a", "608.2b");
    ruling!(
        "Test of Loyalty",
        "If the first mode is chosen and the target card is an illegal target as Test of Loyalty tries to resolve, it won't resolve and none of its effects will happen. You won't draw a card."
    );
    supported("Test of Loyalty");
    let start = |m: usize| {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", 1);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let land = t.graveyard(P1, "Forest");
        let s = t.hand(P0, "Test of Loyalty");
        t.cast(P0, s)
            .modes(&[m])
            .target(if m == 0 { land } else { bears })
            .go();
        let c = last_target_candidates(&t);
        assert_eq!(c.contains(&land.into()), m == 0);
        assert!(c.contains(&bears.into()));
        (t, bears, land)
    };
    let (mut t, _, land) = start(0);
    t.resolve_all();
    assert_eq!(t.zone(land), Zone::Exile);
    assert_eq!(t.hand_size(P0), 1);
    let (mut t, _, land) = start(0);
    t.g.move_object(land, Zone::Hand(P1), events::MoveCause::Effect, None);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0, "no card drawn");
    let (mut t, bears, land) = start(1);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    assert_eq!(t.zone(land), Zone::Graveyard(P1));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn dathon_and_picards_modes() {
    cr!("207.2d", "700.2a", "701.21a", "514.2");
    supported("Dathon and Picard at El-Adrel");
    let mut t = TestGame::new(3);
    t.lands(P0, "Forest", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let s = t.hand(P0, "Dathon and Picard at El-Adrel");
    t.cast(P0, s).modes(&[0]).target(bears).go();
    t.resolve_all();
    assert_eq!(t.pt(bears), (5, 5));
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Trample));
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.pt(bears), (2, 2));
    assert!(!t.obj_now(bears).has_keyword(KeywordKind::Trample));
    // The second mode: each opponent, a nontoken artifact or enchantment they choose.
    let mut t = TestGame::new(3);
    t.lands(P0, "Forest", 3);
    let mine = t.battlefield(P0, "Mind Stone");
    let stone = t.battlefield(P1, "Mind Stone");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let giant = t.battlefield(P1, "Hill Giant");
    let spec = tokens::predefined("Treasure").expect("Treasure token");
    let tc = replacement::TokenCreate {
        chars: tokens::token_characteristics(&spec),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let token = t.g.create_tokens(P2, tc, 1, None)[0];
    let s = t.hand(P0, "Dathon and Picard at El-Adrel");
    t.cast(P0, s).modes(&[1]).go();
    t.answer_choose(P1, &[anthem.into()]);
    t.resolve_all();
    assert!(t.on_battlefield(mine) && t.on_battlefield(stone) && t.on_battlefield(giant));
    assert!(!t.on_battlefield(anthem));
    assert!(t.on_battlefield(token), "a token can't be the one");
}
