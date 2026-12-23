//! Abilities about who attacked, with shared team turns (CR 805.10): the player who controls
//! the attacking creatures attacked, not the one who declares attackers for the team (CR
//! 508.3c-e, 805.10a), and an ability that names no attacking player ("whenever enchanted
//! player is attacked") triggers once for the declaration (CR 508.3b, 805.10b). P0 and P1
//! attack P2 and P3; P0 declares. The last tests are about an attacker someone took.

use crate::r506_common::go_to;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::object::StackKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const P3: PlayerId = PlayerId(3);

fn thg() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

/// Hill Giants of the named players attack as given; what triggered is on the stack.
fn attack(t: &mut TestGame, attackers: &[(PlayerId, Entity)]) -> Vec<ObjectId> {
    let decl: Vec<(ObjectId, Entity)> = attackers
        .iter()
        .map(|(p, e)| (t.battlefield(*p, "Hill Giant"), *e))
        .collect();
    let giants = decl.iter().map(|x| x.0).collect();
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(decl));
    go_to(t, Step::DeclareAttackers);
    t.settle();
    giants
}

/// How many triggered abilities of `src` are on the stack.
fn triggers_of(t: &TestGame, src: ObjectId) -> usize {
    t.g.stack
        .iter()
        .filter(|s| {
            matches!(t.g.obj(**s).stack.as_deref().map(|i| &i.kind),
                Some(StackKind::Triggered { source, .. }) if *source == src)
        })
        .count()
}

/// Whether `p` was asked which attacking player is meant.
fn asked_for_the_attacking_player(t: &TestGame, p: PlayerId) -> bool {
    t.asked().iter().any(|(q, d)| {
        *q == p
            && matches!(d, Decision::ChooseEntities { prompt, .. }
                if prompt.contains("attacking player"))
    })
}

/// "Whenever one or more of your opponents are attacked" (508.3b) doesn't name an
/// attacking player, so it triggers once for the declaration, not for each player who
/// attacked (508.3e).
#[test]
fn party_dude_triggers_once_when_both_teammates_attack() {
    cr!("508.3b", "805.10b");
    let mut t = thg();
    let dude = t.battlefield(P0, "Party Dude");
    mtg_engine::classes::set_level(&mut t.g, dude, 3);
    t.g.recompute();
    t.hand(P0, "Island");
    t.hand(P0, "Island");
    let giants = attack(
        &mut t,
        &[(P0, Entity::Player(P2)), (P1, Entity::Player(P2))],
    );
    assert_eq!(triggers_of(&t, dude), 1, "one combined attack");
    t.answer_targets(P0, &[Entity::Object(giants[0])]);
    t.resolve_all();
}

/// Each Curse of Commander 2017: "Whenever enchanted player is attacked, ...".
fn curse_triggers(name: &str) -> usize {
    let mut t = thg();
    let curse = t.battlefield(P0, name);
    t.g.obj_mut(curse).attached_to = Some(Entity::Player(P2));
    t.g.recompute();
    attack(
        &mut t,
        &[(P0, Entity::Player(P2)), (P1, Entity::Player(P2))],
    );
    triggers_of(&t, curse)
}

#[test]
fn the_curses_trigger_once_when_both_teammates_attack_the_enchanted_player() {
    cr!("508.3b", "805.10b");
    ruling!(
        "Curse of Vitality",
        "Each Curse’s ability triggers only once, no matter how many creatures are attacking the enchanted player."
    );
    ruling!(
        "Curse of Disturbance",
        "Each Curse’s ability triggers only once, no matter how many creatures are attacking the enchanted player."
    );
    ruling!(
        "Curse of Bounty",
        "Each Curse’s ability triggers only once, no matter how many creatures are attacking the enchanted player."
    );
    ruling!(
        "Curse of Opulence",
        "Each Curse's ability triggers only once, no matter how many creatures are attacking the enchanted player."
    );
    ruling!(
        "Curse of Verbosity",
        "Each Curse's ability triggers only once, no matter how many creatures are attacking the enchanted player."
    );
    let n: Vec<(&str, usize)> = [
        "Curse of Vitality",
        "Curse of Disturbance",
        "Curse of Bounty",
        "Curse of Opulence",
        "Curse of Verbosity",
    ]
    .iter()
    .map(|c| (*c, curse_triggers(c)))
    .collect();
    assert!(n.iter().all(|x| x.1 == 1), "{n:?}");
}

/// "When you attack enchanted opponent or a planeswalker they control or when they attack
/// you or a planeswalker you control, sacrifice this Aura." `owner` controls Tenuous Truce
/// on `enchanted`, and a creature of `attacker` attacks `defender`: is it still there?
fn truce_stays(
    owner: PlayerId,
    enchanted: PlayerId,
    attacker: PlayerId,
    defender: PlayerId,
) -> bool {
    let mut t = thg();
    let truce = t.battlefield(owner, "Tenuous Truce");
    t.g.obj_mut(truce).attached_to = Some(Entity::Player(enchanted));
    t.g.recompute();
    attack(&mut t, &[(attacker, Entity::Player(defender))]);
    t.resolve_all();
    t.on_battlefield(truce)
}

/// Each player whose creatures attack is the one who attacks (508.3d-e, 805.10a), not the
/// player who declares attackers for the team (P0).
#[test]
fn tenuous_truce_ends_when_the_enchanted_teammate_attacks_you() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    assert!(!truce_stays(P2, P1, P1, P2), "P1 attacked P2");
}

#[test]
fn tenuous_truce_stays_when_only_the_enchanted_players_teammate_attacks_you() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    assert!(truce_stays(P2, P0, P1, P2), "P0 attacked no one");
}

#[test]
fn tenuous_truce_ends_when_you_attack_as_the_second_player_of_the_team() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    assert!(!truce_stays(P1, P2, P1, P2), "P1 attacked P2");
}

#[test]
fn tenuous_truce_stays_when_only_your_teammate_attacks_the_enchanted_opponent() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    assert!(truce_stays(P0, P2, P1, P2), "P0 attacked no one");
}

/// "You gain 3 life for each creature attacking you": no attacking player is referred to,
/// so there's nothing to choose (`Filter::AttackingPlayer`, "attacking [a player]", isn't
/// `PlayerRef::AttackingPlayer`, "the attacking player").
#[test]
fn blessed_reversal_asks_for_no_attacking_player() {
    cr!("805.10c");
    interp!("questions-only-for-a-choice");
    let mut t = thg();
    let spell = t.hand(P2, "Blessed Reversal");
    t.lands(P2, "Plains", 2);
    attack(
        &mut t,
        &[(P0, Entity::Player(P2)), (P1, Entity::Player(P2))],
    );
    let life = t.life(P2);
    t.cast(P2, spell).go();
    t.resolve_all();
    assert_eq!(t.life(P2), life + 6);
    assert!(!asked_for_the_attacking_player(&t, P2));
}

/// "Whenever another player attacks with two or more creatures, they draw a card if none of
/// those creatures attacked you."
#[test]
fn firemane_commando_asks_for_no_attacking_player() {
    cr!("508.3c", "805.10a", "805.10c");
    interp!("questions-only-for-a-choice");
    let mut t = thg();
    t.battlefield(P2, "Firemane Commando");
    let hand = t.hand_size(P0);
    attack(
        &mut t,
        &[
            (P0, Entity::Player(P3)),
            (P0, Entity::Player(P3)),
            (P1, Entity::Player(P2)),
        ],
    );
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert!(!asked_for_the_attacking_player(&t, P2));
}

/// A creature of `attacker` attacks alone, and the game goes on to the postcombat main phase.
fn after_an_attack_by(attacker: PlayerId, set_up: impl FnOnce(&mut TestGame)) -> TestGame {
    let mut t = thg();
    set_up(&mut t);
    attack(&mut t, &[(attacker, Entity::Player(P2))]);
    go_to(&mut t, Step::PostcombatMain);
    t
}

/// "When this creature enters, if you attacked this turn, create a 1/1 white Human Soldier
/// creature token.": a player attacked if creatures that player controls were declared as
/// attackers (508.3d), so P1 did and P0 didn't.
#[test]
fn raid_looks_at_the_player_whose_creature_attacked() {
    cr!("508.3d", "805.10a");
    ruling!(
        "Deadeye Rig-Hauler",
        "Raid abilities care only that you attacked with a creature."
    );
    let token = |who: PlayerId| {
        let mut t = after_an_attack_by(P1, |_| ());
        t.enter(who, "Nightsquad Commando");
        t.resolve_all();
        let made = t.g.permanents().any(|o| o.is_token());
        made
    };
    assert_eq!((token(P0), token(P1)), (false, true));
}

/// "Each opponent who attacked with a creature this turn can't cast spells."
#[test]
fn angelic_arbiter_stops_only_the_player_who_attacked() {
    cr!("508.3d", "805.10a");
    ruling!(
        "Angelic Arbiter",
        "last ability applies if an opponent attacked with at least one creature during the current turn."
    );
    let can_cast = |who: PlayerId| {
        let mut t = after_an_attack_by(P1, |t| {
            t.battlefield(P2, "Angelic Arbiter");
        });
        t.lands(who, "Mountain", 1);
        let shock = t.hand(who, "Shock");
        t.cast(who, shock)
            .target(Entity::Player(P2))
            .try_go()
            .is_ok()
    };
    assert_eq!((can_cast(P0), can_cast(P1)), (true, false));
}

/// "Fire and Brimstone deals 4 damage to target player who attacked this turn and 4 damage
/// to you."
#[test]
fn fire_and_brimstone_targets_only_the_player_who_attacked() {
    cr!("508.3d", "805.10a", "115.1a");
    let mut t = thg();
    t.lands(P2, "Plains", 5);
    let spell = t.hand(P2, "Fire and Brimstone");
    attack(&mut t, &[(P1, Entity::Player(P2))]);
    t.cast(P2, spell).go();
    let offered = t.asked().iter().find_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
        _ => None,
    });
    assert_eq!(offered, Some(vec![Entity::Player(P1)]));
}

/// "Whenever you attack a player or planeswalker with one or more creatures with power 1 or
/// less, draw a card."
#[test]
fn rigo_draws_only_when_its_controller_attacks() {
    cr!("508.3e", "805.10a");
    let drawn = |attacker: PlayerId| {
        let mut t = thg();
        t.battlefield(P0, "Rigo, Streetwise Mentor");
        let elves = t.battlefield(attacker, "Llanowar Elves");
        let hand = t.hand_size(P0);
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(elves, Entity::Player(P2))]),
        );
        go_to(&mut t, Step::DeclareAttackers);
        t.resolve_all();
        t.hand_size(P0) - hand
    };
    assert_eq!((drawn(P0), drawn(P1)), (1, 0));
}

/// "Whenever you attack with Merry and another legendary creature, draw a card.": a creature
/// its controller's teammate attacks with isn't one "you attack with" (508.3c).
#[test]
fn merry_needs_another_legendary_creature_of_its_controller() {
    cr!("508.3c", "805.10a");
    let drawn = |other: PlayerId| {
        let mut t = thg();
        let merry = t.battlefield(P0, "Merry, Esquire of Rohan");
        let hound = t.battlefield(other, "Isamaru, Hound of Konda");
        let hand = t.hand_size(P0);
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![
                (merry, Entity::Player(P2)),
                (hound, Entity::Player(P2)),
            ]),
        );
        go_to(&mut t, Step::DeclareAttackers);
        t.resolve_all();
        t.hand_size(P0) - hand
    };
    assert_eq!((drawn(P0), drawn(P1)), (1, 0));
}

/// `attackers` of `p` attack; what triggered is on the stack; then the player attacked takes
/// `taken`, one of them, with Ray of Command, which resolves alone.
fn attack_and_lose(
    t: &mut TestGame,
    p: PlayerId,
    attackers: &[(ObjectId, PlayerId)],
    taken: ObjectId,
) {
    let thief = attackers.iter().find(|(a, _)| *a == taken).unwrap().1;
    t.lands(thief, "Island", 4);
    let ray = t.hand(thief, "Ray of Command");
    t.set_step(p, Step::BeginningOfCombat);
    let decl = attackers
        .iter()
        .map(|(a, d)| (*a, Entity::Player(*d)))
        .collect();
    t.answer(p, DecisionKind::Attackers, Answer::Attackers(decl));
    go_to(t, Step::DeclareAttackers);
    t.settle();
    t.cast(thief, ray).target(Entity::Object(taken)).go();
    t.resolve();
    assert_eq!(t.g.obj(taken).controller, thief);
}

fn tokens(t: &TestGame) -> usize {
    t.g.permanents().filter(|o| o.is_token()).count()
}

/// Raid: "if you attacked this turn", for the player who attacked and for the one who now
/// controls the attacker.
#[test]
fn raid_remembers_who_attacked_with_a_creature_someone_took() {
    cr!("508.3d", "608.2i");
    ruling!(
        "Nightsquad Commando",
        "checks only whether you declared an attacking creature during the turn"
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    attack_and_lose(&mut t, P0, &[(giant, P1)], giant);
    go_to(&mut t, Step::PostcombatMain);
    t.enter(P1, "Nightsquad Commando");
    t.resolve_all();
    assert_eq!(tokens(&t), 0, "P1 didn't attack");
    t.enter(P0, "Nightsquad Commando");
    t.resolve_all();
    assert_eq!(tokens(&t), 1, "P0 did");
}

/// Whether `p`, given priority, may do something `f` accepts.
fn offered(t: &mut TestGame, p: PlayerId, f: impl Fn(&Action) -> bool) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p).iter().any(f)
}

/// "If you attacked with two or more creatures this turn": Boros Strike-Captain, Minas Tirith, Ojer Taq,
/// Wedding Announcement, Windbrisk Heights.
#[test]
fn creatures_you_attacked_with_include_one_someone_took() {
    cr!("508.3c", "608.2i");
    // "If you attacked with two or more creatures this turn, draw a card. Otherwise, create
    // a 1/1 white Human creature token."
    ruling!(
        "Wedding Announcement // Wedding Festivity",
        "If you attacked with at least two creatures this turn, you will draw a card as the ability resolves"
    );
    let mut t = TestGame::new(2);
    t.library_top(P0, "Island");
    t.battlefield(P0, "Wedding Announcement");
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    attack_and_lose(&mut t, P0, &[(a, P1), (b, P1)], a);
    let hand = t.hand_size(P0);
    go_to(&mut t, Step::End);
    t.resolve_all();
    let announcement = (t.hand_size(P0) - hand, tokens(&t));

    // "Activate only if you attacked with two or more creatures this turn."
    let mut t = TestGame::new(2);
    let tirith = t.battlefield(P0, "Minas Tirith");
    t.lands(P0, "Plains", 2);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    attack_and_lose(&mut t, P0, &[(a, P1), (b, P1)], a);
    go_to(&mut t, Step::PostcombatMain);
    let may = offered(
        &mut t,
        P0,
        |x| matches!(x, Action::Activate { source, .. } if *source == tirith),
    );
    assert_eq!((announcement, may), ((1, 0), true));
}

/// `kw/melee.rs`: every creature with melee, and Custodi Soulcaller's X.
#[test]
fn melee_counts_an_opponent_attacked_with_a_creature_someone_took() {
    cr!("702.121a", "608.2i");
    ruling!(
        "Wings of the Guard",
        "doesn’t matter if the attacking creatures are still attacking"
    );
    let mut t = TestGame::new(3);
    let giant = t.battlefield(P0, "Hill Giant");
    let wings = t.battlefield(P0, "Wings of the Guard");
    attack_and_lose(&mut t, P0, &[(giant, P1), (wings, P2)], giant);
    t.resolve_all();
    assert_eq!(
        t.pt(wings),
        (3, 3),
        "a 1/1 that attacked with a giant, two opponents attacked"
    );
}

/// `kw/pack_tactics.rs`: "if you attacked with creatures with total power 6 or greater this
/// combat", eight cards.
#[test]
fn pack_tactics_counts_the_power_of_an_attacker_someone_took() {
    cr!("508.3c", "603.4", "608.2i");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    let goblin = t.battlefield(P0, "Battle Cry Goblin");
    attack_and_lose(&mut t, P0, &[(a, P1), (b, P1), (goblin, P1)], a);
    t.resolve_all();
    assert_eq!(tokens(&t), 1, "3 + 3 + 2 power attacked");
}

/// `Filter::AttackedThisCombat` with `ControlledBy(You)`: Creepy Puppeteer.
#[test]
fn creepy_puppeteer_attacked_with_a_creature_someone_took() {
    cr!("508.3c", "603.4", "608.2i");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let puppeteer = t.battlefield(P0, "Creepy Puppeteer");
    attack_and_lose(&mut t, P0, &[(bears, P1), (puppeteer, P1)], bears);
    t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
    t.resolve_all();
    assert_eq!(
        t.pt(bears),
        (4, 3),
        "\"that creature's base power and toughness\""
    );
}

/// `PlayerFilter::AttackRelation { past: true }` (`eval.rs`): Ever-Watching Threshold,
/// Sandswirl Wanderglyph, Faramir, Prince of Ithilien.
#[test]
fn an_opponent_attacked_you_though_you_took_the_attacker() {
    cr!("508.6", "608.2i");
    // "Whenever an opponent attacks, if they attacked you and/or a planeswalker you control,
    // draw a card."
    let mut t = TestGame::new(2);
    t.library_top(P0, "Island");
    t.battlefield(P0, "Ever-Watching Threshold");
    let giant = t.battlefield(P1, "Hill Giant");
    attack_and_lose(&mut t, P1, &[(giant, P0)], giant);
    let hand = t.hand_size(P0);
    t.resolve_all();
    let drawn = t.hand_size(P0) - hand;

    // "Each opponent who attacked you or a planeswalker you control this turn can't cast
    // spells."
    let mut t = TestGame::new(2);
    let glyph = t.battlefield(P0, "Unstable Glyphbridge // Sandswirl Wanderglyph");
    mtg_engine::dfc::transform(&mut t.g, glyph);
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    let giant = t.battlefield(P1, "Hill Giant");
    attack_and_lose(&mut t, P1, &[(giant, P0)], giant);
    go_to(&mut t, Step::PostcombatMain);
    let may = offered(
        &mut t,
        P1,
        |x| matches!(x, Action::Cast { card, .. } if *card == shock),
    );
    assert_eq!((drawn, may), (1, false));
}
