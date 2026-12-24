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

/// The least and the most modes of the last choice of modes, and those that could be chosen.
fn last_modes(t: &TestGame) -> (u32, u32, Vec<usize>) {
    t.asked()
        .iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                ..
            } => Some((*min, *max, available.clone())),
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

#[test]
fn bones_mccoy_returns_a_non_doctor_card() {
    cr!("201.5", "201.5c", "700.2b");
    supported("Dr. Leonard \"Bones\" McCoy");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let doctor = t.graveyard(P0, "Dr. Beverly Crusher");
    let instant = t.graveyard(P0, "Lightning Bolt");
    let theirs = t.graveyard(P1, "Hill Giant");
    modes(&mut t, P0, &[0]);
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, "Dr. Leonard \"Bones\" McCoy");
    t.resolve_all();
    let c = last_target_candidates(&t);
    assert!(c.contains(&bears.into()));
    for no in [doctor, instant, theirs] {
        assert!(!c.contains(&no.into()), "{c:?}");
    }
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

/// The second mode, with the target dying in `step` of P0's turn, and where the card is once
/// P0's own end step and P1's end step have passed.
fn bones_second_mode(step: Step) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    modes(&mut t, P0, &[1]);
    t.answer_targets(P0, &[giant.into()]);
    let mccoy = t.enter(P0, "Dr. Leonard \"Bones\" McCoy");
    t.resolve_all();
    assert!(
        !last_target_candidates(&t).contains(&mccoy.into()),
        "\"other\" target creature"
    );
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
    cr!("201.5c", "603.7b", "513.1");
    // It dies in the main phase: back at the beginning of this turn's end step, under its
    // owner's control, with the counter.
    let (mut t, giant) = bones_second_mode(Step::PrecombatMain);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Hill Giant");
    assert_eq!(back.len(), 1);
    assert_ne!(back[0], giant);
    assert_eq!(t.obj_now(back[0]).controller, P1);
    assert_eq!(t.counters(back[0], "+1/+1"), 1);
    assert_eq!(t.pt(back[0]), (4, 4));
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
fn bones_mccoy_only_watches_this_turn_and_the_second_mode_needs_no_target() {
    cr!("115.6", "603.7b");
    // The next turn, it's too late.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    modes(&mut t, P0, &[1]);
    t.answer_targets(P0, &[giant.into()]);
    t.enter(P0, "Dr. Leonard \"Bones\" McCoy");
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    bolt(&mut t, P1, giant);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
    // "Up to one": none, with the first mode impossible.
    let mut t = TestGame::new(2);
    modes(&mut t, P0, &[1]);
    t.enter(P0, "Dr. Leonard \"Bones\" McCoy");
    t.settle();
    assert_eq!(last_modes(&t).2, vec![1]);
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
    assert_eq!((last_modes(&t).0, last_modes(&t).1), (1, 1));
    let tokens = t.named_on_battlefield("Officer Token");
    assert_eq!(tokens.len(), 1);
    let o = t.obj_now(tokens[0]);
    assert_eq!((t.pt(tokens[0]), o.controller), ((1, 1), P0));
    assert_eq!(o.chars.colors, ColorSet::single(Color::Red));
    assert_eq!(t.pt(kirk), (2, 2), "the third mode wasn't chosen");
    // No cards in hand: all three, in the order written: the discard first (nothing), then a
    // card is drawn; the token is there for the third.
    let mut t = TestGame::new(2);
    modes(&mut t, P0, &[0, 1, 2]);
    let kirk = t.enter(P0, "Captain James T. Kirk");
    t.resolve_all();
    assert_eq!((last_modes(&t).0, last_modes(&t).1), (1, 3));
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.graveyard_size(P0), 0);
    let token = t.named_on_battlefield("Officer Token")[0];
    assert_eq!(t.pt(kirk), (3, 2));
    assert_eq!(t.pt(token), (2, 1));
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
    cr!("201.5c", "701.44a", "701.26a");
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
    cr!("201.5c", "111.4", "111.10");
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
    cr!("201.5c", "305.2", "701.44a", "701.44b");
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
fn ensign_kim_compares_power_twice() {
    cr!("201.5c", "603.4", "608.2h");
    ruling!(
        "Ensign Harry Kim, Operations",
        "If a creature you control with power less than or equal to Ensign Kim's power enters, Ensign Kim's first ability doesn't trigger at all."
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
    t.enter(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(t.stack_len(), 0, "2 isn't greater than 2");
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
    // The creature has left: its last power (3) isn't greater than Ensign Kim's 3 but
    // Craw Wurm's 6 is.
    let wurm = t.enter(P0, "Craw Wurm");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.destroy(wurm, None);
    t.resolve_all();
    assert_eq!(t.counters(kim, "+1/+1"), 3);
    // Not greater any more as it resolves.
    t.enter(P0, "Craw Wurm");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(kim).go();
    t.resolve_all();
    assert_eq!(t.pt(kim), (7, 8));
    assert_eq!(t.counters(kim, "+1/+1"), 3);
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
