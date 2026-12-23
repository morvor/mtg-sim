//! Structure-coverage tests (item `verified-gap-5`): static abilities that grant keywords,
//! abilities or restrictions, part B2 — "as long as ..." grants to an enchanted or equipped
//! creature, to the creature itself and to groups — each alone keeping a round-trip card from
//! being verified. Each case checks the condition true and false (at its boundary), a decoy
//! for every qualifier, and what the granted ability does in combat or against a spell.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_static_keywords_b::*;
use mtg_engine::combat::{attack_declaration_legal, attack_options};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::storied::has_enduring_story;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

use KeywordKind as K;

/// Moves an Equipment or Aura of P0's to `to`.
fn move_to(t: &mut TestGame, e: ObjectId, to: ObjectId) {
    assert!(t.g.attach(e, obj(to)));
    t.g.recompute();
}

/// Whether the attack `decl` would be a legal declaration for the active player now.
pub fn legal_attack(t: &mut TestGame, decl: &[(ObjectId, Entity)]) -> bool {
    t.g.recompute();
    let o = attack_options(&t.g);
    attack_declaration_legal(&t.g, &o, decl)
}

/// In the declare attackers step, checks that P1 needs two creatures to block `a` (menace),
/// with `x` and `y` to block it, while `x` alone can block `plain`.
fn menaces(t: &mut TestGame, a: ObjectId, plain: ObjectId, x: ObjectId, y: ObjectId) {
    assert!(!legal_blocks(t, P1, &[(x, a)]), "menace: not by one");
    assert!(!legal_blocks(t, P1, &[(y, a)]));
    assert!(legal_blocks(t, P1, &[(x, a), (y, a)]), "menace: by two");
    assert!(legal_blocks(t, P1, &[(x, plain)]), "without menace, by one");
}

/// Checks that P0's `c` (toughness 3 or more, with no damage) has ward {1}: P1's Shock at it
/// is countered if P1 can't pay or doesn't, and deals its damage if P1 pays; P0's own spell
/// isn't affected.
pub fn ward_1(t: &mut TestGame, c: ObjectId) {
    let shock = |t: &mut TestGame, pays: bool| {
        t.battlefield(P1, "Mountain");
        let s = t.hand(P1, "Shock");
        t.cast(P1, s).target(c).go();
        t.answer_yes(P1, pays);
        t.resolve_all();
        t.clear_answers();
    };
    assert_eq!((untapped(t, P1, "Wastes"), damage(t, c)), (0, 0));
    shock(t, true);
    assert_eq!(damage(t, c), 0, "P1 can't pay {{1}}");
    t.battlefield(P1, "Wastes");
    shock(t, false);
    assert_eq!(damage(t, c), 0, "P1 doesn't pay");
    assert_eq!(untapped(t, P1, "Wastes"), 1);
    shock(t, true);
    assert_eq!(damage(t, c), 2, "P1 pays");
    assert_eq!(untapped(t, P1, "Wastes"), 0, "{{1}} was paid");
    let g = pay(t, P0, "Giant Growth");
    t.cast(P0, g).target(c).go();
    t.settle();
    assert_eq!(waiting(t), 1, "P0's own spell doesn't trigger ward");
    t.resolve_all();
}

/// How many ward triggers P1's Boomerang at `id` puts on the stack (removed again).
pub fn ward_triggers(t: &mut TestGame, id: ObjectId) -> usize {
    let c = pay(t, P1, "Boomerang");
    let s = t.cast(P1, c).target(id).go();
    t.settle();
    let n = t.stack_len() - 1;
    t.g.move_object(s, Zone::Exile, MoveCause::Effect, None);
    t.resolve_all();
    assert!(t.on_battlefield(id));
    n
}

// ---------------------------------------------------------------------------
// Everyone's or your creatures
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_attack_if_able_and_afflict() {
    cr!("508.1d", "702.4b", "702.130a", "611.3a", "613.1f");
    cases(&[
        // "All creatures have double strike and attack each combat if able."
        ("Avatar of Slaughter", |t, n| {
            t.g.players[1].life = 60;
            let a = t.battlefield(P0, n);
            let giant = t.battlefield(P0, "Hill Giant");
            let tapped_one = t.battlefield(P0, "Hill Giant");
            t.g.tap(tapped_one);
            let held = t.battlefield(P0, "Hill Giant");
            on(t, "Pacifism", held);
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            for c in [a, giant, theirs, sick] {
                assert!(kw(t, c, K::DoubleStrike), "all creatures");
            }
            let vehicle = t.battlefield(P0, "Ovalchase Dragster");
            assert!(!kw(t, vehicle, K::DoubleStrike), "not a creature");
            ruling!(
                "Avatar of Slaughter",
                "a creature is tapped, is affected by a spell or ability that says it can't attack, or hasn't been under that player's control continuously since the turn began (and doesn't have haste), then it doesn't attack."
            );
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(a, pl(P1))]), "the Giant has to attack");
            assert!(!legal_attack(t, &[(giant, pl(P1))]));
            assert!(legal_attack(t, &[(a, pl(P1)), (giant, pl(P1))]));
            // P0 declares nothing: the only legal declaration is made.
            declared(t, &[]);
            let mut attackers = t.g.attackers();
            attackers.sort();
            assert_eq!(attackers, vec![a, giant]);
            finish_combat(t);
            assert_eq!(t.life(P1), 60 - 2 * 8 - 2 * 3, "double strike");
            // P1's creature must attack in P1's turn.
            t.advance_to(P1, Step::DeclareAttackers);
            assert_eq!(t.g.attackers(), vec![theirs]);
            finish_combat(t);
            assert_eq!(t.life(P0), 16);
            leaves(t, a);
            assert!(!kw(t, giant, K::DoubleStrike) && !kw(t, theirs, K::DoubleStrike));
            p0_next_turn(t);
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(legal_attack(t, &[]), "no longer required");
        }),
        // "Artifact creatures you control have afflict 3."
        ("Cyberman Patrol", |t, n| {
            let p = t.battlefield(P0, n);
            let sliver = t.battlefield(P0, "Metallic Sliver");
            let free = t.battlefield(P0, "Bronze Sable");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bronze Sable");
            let w: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Craw Wurm")).collect();
            let ring = t.battlefield(P0, "Sol Ring");
            assert!(!kw(t, theirs, K::Afflict) && !kw(t, bear, K::Afflict));
            assert!(!kw(t, ring, K::Afflict), "artifact creatures");
            to_blocks(
                t,
                &[p, sliver, bear, free],
                &[(w[0], p), (w[1], sliver), (w[2], bear)],
            );
            assert_eq!(t.life(P1), 20 - 3 - 3, "two artifact creatures blocked");
            assert_eq!(t.life(P0), 20);
            finish_combat(t);
            assert_eq!(t.life(P1), 12, "the unblocked Sable's 2 damage");
            // Not an opponent's artifact creature.
            let p = t.battlefield(P0, n);
            t.advance_to(P1, Step::Upkeep);
            let wall = t.battlefield(P0, "Craw Wurm");
            t.attack(&[(theirs, pl(P0))], &[(wall, theirs)]);
            assert!(!t.on_battlefield(theirs), "it was blocked");
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 12));
            assert!(kw(t, free, K::Afflict));
            leaves(t, p);
            assert!(!kw(t, free, K::Afflict), "the Patrol left");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Enchanted and equipped creatures
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_as_long_as_enchanted_or_equipped_creature() {
    cr!("611.3a", "613.1f", "702.15b", "702.19b", "702.111b", "702.7b", "702.10b", "509.1c");
    cases(&[
        // "Enchanted creature gets +3/+3. As long as enchanted creature is a Human, it has
        // trample."
        ("Equestrian Skill", |t, n| {
            let human = t.battlefield(P0, "Elite Vanguard");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Elite Vanguard");
            let aura = on(t, n, human);
            assert_eq!(pt(t, human), (5, 4));
            assert!(kw(t, human, K::Trample) && !kw(t, other, K::Trample));
            let b = t.battlefield(P1, "Grizzly Bears");
            to_blocks(t, &[human], &[(b, human)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 17, "5 damage, 2 of it to the Bears");
            p0_next_turn(t);
            move_to(t, aura, bear);
            assert!(!kw(t, bear, K::Trample) && !kw(t, human, K::Trample));
            let b = t.battlefield(P1, "Grizzly Bears");
            to_blocks(t, &[bear], &[(b, bear)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 17, "a Bear isn't a Human");
            assert!(!t.on_battlefield(b));
        }),
        // "Equipped creature gets +3/+0. As long as equipped creature is a Human, it has
        // lifelink."
        ("Butcher's Cleaver", |t, n| {
            let human = t.battlefield(P0, "Elite Vanguard");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, human);
            assert_eq!(pt(t, human), (5, 1));
            assert!(!kw(t, bear, K::Lifelink));
            attack_p1(t, &[human, bear]);
            assert_eq!((t.life(P0), t.life(P1)), (25, 13), "the Human's 5");
            p0_next_turn(t);
            move_to(t, e, bear);
            assert_eq!(pt(t, bear), (5, 2));
            attack_p1(t, &[human, bear]);
            assert_eq!((t.life(P0), t.life(P1)), (25, 6), "a Bear isn't a Human");
        }),
        // "When this creature dies, return it to the battlefield transformed under your
        // control." // "Equipped creature gets +1/+1. As long as equipped creature is a Human,
        // it has menace. Equip {2}"
        ("Harvest Hand // Scrounged Scythe", |t, n| {
            let human = t.battlefield(P0, "Elite Vanguard");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let h = dies(t, n);
            let s = t.g.current(h);
            assert_eq!(t.obj_now(s).chars.name.as_str(), "Scrounged Scythe");
            t.lands(P0, "Wastes", 2);
            act(t, P0, s, "equip", &[obj(human)]).unwrap();
            t.resolve_all();
            assert_eq!(pt(t, human), (3, 2));
            alone(t, human);
            let x = t.battlefield(P1, "Craw Wurm");
            let y = t.battlefield(P1, "Craw Wurm");
            declared(t, &[human, bear]);
            menaces(t, human, bear, x, y);
            // On a Bear it gives only +1/+1.
            move_to(t, s, bear);
            assert_eq!(pt(t, bear), (3, 3));
            assert!(legal_blocks(t, P1, &[(x, bear)]));
            assert!(legal_blocks(t, P1, &[(x, human)]), "no longer equipped");
        }),
        // "As long as equipped creature is attacking, it has first strike and must be blocked
        // if able."
        ("The Masamune", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, b);
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(y);
            assert!(!kw(t, b, K::FirstStrike), "not attacking");
            declared(t, &[b, other]);
            assert!(kw(t, b, K::FirstStrike) && !kw(t, other, K::FirstStrike));
            assert!(!legal_blocks(t, P1, &[]), "it must be blocked");
            assert!(!legal_blocks(t, P1, &[(x, other)]), "it, not the other");
            assert!(legal_blocks(t, P1, &[(x, b)]));
            // P1 declares no blocks: the only able creature blocks the equipped one.
            t.advance_to(P0, Step::DeclareBlockers);
            assert_eq!(t.g.blockers(), vec![x]);
            finish_combat(t);
            assert!(!t.on_battlefield(x), "first strike");
            assert!(t.on_battlefield(b) && damage(t, b) == 0);
            assert_eq!(t.life(P1), 18, "the other one's 2");
            // Blocking, it has no first strike.
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, b, K::FirstStrike));
            t.g.untap(b);
            t.attack(&[(y, pl(P0))], &[(b, y)]);
            t.resolve_all();
            assert!(!t.on_battlefield(b) && !t.on_battlefield(y), "a trade");
            // An attacker without The Masamune needn't be blocked; no able creature, no block.
            p0_next_turn(t);
            let z = t.battlefield(P1, "Grizzly Bears");
            declared(t, &[other]);
            assert!(legal_blocks(t, P1, &[]));
            move_to(t, e, other);
            assert!(!legal_blocks(t, P1, &[]));
            t.g.tap(z);
            assert!(legal_blocks(t, P1, &[]), "if able");
        }),
        // "Equipped creature gets +3/+0. As long as equipped creature is legendary, it has
        // menace."
        ("Gimli's Axe", |t, n| {
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, dog);
            assert_eq!(pt(t, dog), (5, 2));
            let x = t.battlefield(P1, "Craw Wurm");
            let y = t.battlefield(P1, "Craw Wurm");
            declared(t, &[dog, bear]);
            menaces(t, dog, bear, x, y);
            move_to(t, e, bear);
            assert_eq!(pt(t, bear), (5, 2));
            assert!(legal_blocks(t, P1, &[(x, bear)]), "not legendary");
        }),
        // "Equipped creature gets +2/+1. As long as equipped creature is legendary, it has
        // trample and haste."
        ("Hero's Heirloom", |t, n| {
            let dog = t.battlefield_sick(P0, "Isamaru, Hound of Konda");
            let bear = t.battlefield_sick(P0, "Grizzly Bears");
            let e = on(t, n, bear);
            assert_eq!(pt(t, bear), (4, 3));
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(bear, pl(P1))]), "not legendary");
            assert!(!legal_attack(t, &[(dog, pl(P1))]), "not equipped");
            assert!(!kw(t, bear, K::Trample));
            move_to(t, e, dog);
            assert_eq!(pt(t, dog), (4, 3));
            assert!(legal_attack(t, &[(dog, pl(P1))]), "haste");
            alone(t, dog);
            let w = t.battlefield(P1, "Fugitive Wizard");
            to_blocks(t, &[dog], &[(w, dog)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 17, "trample: 4 damage, 1 of it to the Wizard");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// The creature itself
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_as_long_as_for_itself() {
    cr!(
        "611.3a", "613.1f", "702.111b", "702.2b", "702.7b", "702.15b", "702.9b", "603.6a",
        "611.2c", "702.16b", "121.1"
    );
    cases(&[
        // "As long as there are four or more creature cards in your graveyard, this creature
        // has menace and deathtouch."
        ("Gray Slaad // Entropic Decay", |t, n| {
            let s = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Craw Wurm");
            let y = t.battlefield(P1, "Craw Wurm");
            for _ in 0..3 {
                t.graveyard(P0, "Grizzly Bears");
                t.graveyard(P0, "Shock");
                t.graveyard(P1, "Grizzly Bears");
            }
            assert!(!kw(t, s, K::Menace) && !kw(t, s, K::Deathtouch), "three");
            ruling!(
                "Gray Slaad // Entropic Decay",
                "An adventurer card is a permanent card in every zone except the stack"
            );
            // A creature card, though Entropic Decay is a sorcery.
            let fourth = t.graveyard(P0, n);
            assert!(kw(t, s, K::Menace) && kw(t, s, K::Deathtouch), "four");
            assert!(!kw(t, bear, K::Menace), "only this creature");
            declared(t, &[s, bear]);
            menaces(t, s, bear, x, y);
            block(t, P1, &[(x, s), (y, s)]);
            t.answer(
                P0,
                DecisionKind::Damage,
                mtg_engine::decision::Answer::Numbers(vec![1, 3]),
            );
            finish_combat(t);
            assert!(!t.on_battlefield(x), "1 deathtouch damage to a 6/4");
            assert!(!t.on_battlefield(y), "3 deathtouch damage to a 6/4");
            let s = t.battlefield(P0, n);
            // The one that died makes it five: two have to go.
            assert_eq!(count_creature_cards(t, P0), 5);
            assert!(kw(t, s, K::Menace) && kw(t, s, K::Deathtouch), "five");
            leaves(t, fourth);
            assert!(kw(t, s, K::Menace));
            let last = *gy(t, P0).last().unwrap();
            leaves(t, last);
            assert_eq!(count_creature_cards(t, P0), 3);
            assert!(!kw(t, s, K::Menace) && !kw(t, s, K::Deathtouch));
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature has 'When this creature enters, creatures you control gain protection from
        // black until end of turn.'"
        ("Teroh's Vanguard", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            for i in 0..6 {
                t.graveyard(P0, if i % 2 == 0 { "Forest" } else { "Shock" });
                t.graveyard(P1, "Forest");
            }
            t.graveyard(P1, "Forest");
            let v = t.enter(P0, n);
            t.settle();
            assert_eq!(waiting(t), 0, "six cards: no ability");
            // Threshold reached after it entered is too late.
            t.graveyard(P0, "Forest");
            t.settle();
            assert_eq!(waiting(t), 0);
            assert!(!kw(t, v, K::Protection));
            let v2 = t.enter(P0, n);
            t.settle();
            assert_eq!(waiting(t), 1, "seven cards");
            t.resolve_all();
            t.graveyard(P0, "Forest");
            t.enter(P0, n);
            t.settle();
            assert_eq!(waiting(t), 1, "eight cards");
            t.resolve_all();
            let late = t.battlefield(P0, "Hill Giant");
            // Doom Blade (black) can't target P0's creatures; Shock (red) can.
            let black = pay(t, P1, "Doom Blade");
            t.cast(P1, black).target(theirs).go();
            let o = target_choices(t, P1).pop().unwrap();
            for c in [b, v, v2] {
                assert!(!o.contains(&obj(c)), "protection from black");
            }
            assert!(o.contains(&obj(theirs)), "not an opponent's");
            assert!(o.contains(&obj(late)), "it came later");
            assert!(!kw(t, ring, K::Protection), "creatures");
            // Protection, not hexproof: P0's black spells can't target them either.
            let mine = pay(t, P0, "Doom Blade");
            t.cast(P0, mine).target(theirs).go();
            let o = target_choices(t, P0).pop().unwrap();
            assert!(o.contains(&obj(late)) && !o.contains(&obj(b)));
            let red = pay(t, P1, "Shock");
            t.cast(P1, red).target(b).go();
            t.resolve_all();
            assert!(!t.on_battlefield(b), "only from black");
            after_turn(t);
            let black = pay(t, P1, "Doom Blade");
            t.cast(P1, black).target(v).go();
            t.resolve_all();
            assert!(!t.on_battlefield(v), "until end of turn");
        }),
        // "As long as you control a Plains, this creature has first strike and lifelink."
        ("Sejiri Merfolk", |t, n| {
            let m = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Coral Merfolk");
            t.battlefield(P0, "Island");
            t.battlefield(P1, "Plains");
            assert!(!kw(t, m, K::FirstStrike) && !kw(t, m, K::Lifelink));
            // Any land with the subtype, basic or not.
            let land = t.battlefield(P0, "Hallowed Fountain");
            assert!(kw(t, m, K::FirstStrike) && kw(t, m, K::Lifelink));
            assert!(!kw(t, other, K::FirstStrike) && !kw(t, other, K::Lifelink));
            let x = t.battlefield(P1, "Grizzly Bears");
            to_blocks(t, &[m], &[(x, m)]);
            finish_combat(t);
            assert!(!t.on_battlefield(x) && t.on_battlefield(m), "first strike");
            assert_eq!(t.life(P0), 22, "lifelink");
            leaves(t, land);
            assert!(!kw(t, m, K::FirstStrike) && !kw(t, m, K::Lifelink));
        }),
        // "As long as you control a Tezzeret planeswalker, this creature has menace."
        ("Tezzeret's Strider", |t, n| {
            let s = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Craw Wurm");
            let y = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Jace Beleren");
            t.battlefield(P1, "Tezzeret the Seeker");
            declared(t, &[s, bear]);
            assert!(legal_blocks(t, P1, &[(x, s)]), "a Jace, and P1's Tezzeret");
            let tez = t.battlefield(P0, "Tezzeret, Agent of Bolas");
            menaces(t, s, bear, x, y);
            leaves(t, tez);
            assert!(legal_blocks(t, P1, &[(x, s)]));
        }),
        // "As long as you control a Yanling planeswalker, this creature has flying."
        ("Moon-Eating Dog", |t, n| {
            let d = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let ground = t.battlefield(P1, "Craw Wurm");
            let drake = t.battlefield(P1, "Wind Drake");
            t.battlefield(P0, "Jiang Yanggu");
            t.battlefield(P1, "Mu Yanling");
            declared(t, &[d, bear]);
            assert!(legal_blocks(t, P1, &[(ground, d)]), "no Yanling of P0's");
            let y = t.battlefield(P0, "Mu Yanling, Sky Dancer");
            assert!(!legal_blocks(t, P1, &[(ground, d)]), "flying");
            assert!(legal_blocks(t, P1, &[(drake, d)]));
            assert!(legal_blocks(t, P1, &[(ground, bear)]));
            block(t, P1, &[(ground, bear)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 17, "the Dog wasn't blocked");
            leaves(t, y);
            assert!(!kw(t, d, K::Flying));
        }),
        // "As long as you've drawn two or more cards this turn, this creature has lifelink and
        // menace."
        ("Foggy Swamp Hunters", |t, n| {
            let h = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Craw Wurm");
            let y = t.battlefield(P1, "Craw Wurm");
            t.g.draw_cards(P1, 2);
            t.g.draw_cards(P0, 1);
            assert!(!kw(t, h, K::Menace) && !kw(t, h, K::Lifelink), "one card");
            t.g.draw_cards(P0, 1);
            assert!(kw(t, h, K::Menace) && kw(t, h, K::Lifelink), "two cards");
            assert!(!kw(t, bear, K::Menace) && !kw(t, bear, K::Lifelink));
            declared(t, &[h, bear]);
            menaces(t, h, bear, x, y);
            finish_combat(t);
            assert_eq!((t.life(P0), t.life(P1)), (23, 15), "lifelink");
            // "This turn": the count starts over.
            next_turn(t);
            assert!(!kw(t, h, K::Menace) && !kw(t, h, K::Lifelink));
            // P0's draw step gives one card, a second drawn that turn makes two.
            t.advance_to(P0, Step::PrecombatMain);
            assert!(!kw(t, h, K::Menace), "the card of the draw step");
            t.g.draw_cards(P0, 1);
            assert!(kw(t, h, K::Menace) && kw(t, h, K::Lifelink));
            t.g.draw_cards(P0, 1);
            assert!(kw(t, h, K::Menace) && kw(t, h, K::Lifelink), "three cards");
        }),
    ]);
}

fn count_creature_cards(t: &TestGame, p: PlayerId) -> usize {
    gy(t, p)
        .iter()
        .filter(|c| t.obj_now(**c).chars.is(CardType::Creature))
        .count()
}

// ---------------------------------------------------------------------------
// Groups of creatures
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_as_long_as_for_a_group() {
    cr!(
        "611.3a", "613.1f", "702.9b", "702.121a", "903.3d", "702.21a", "702.195a", "702.195b",
        "508.1c", "726.2"
    );
    cases(&[
        // "When Toby enters, create a 4/4 white Beast creature token. As long as you control
        // four or more creature tokens, creature tokens you control have flying."
        ("Toby, Beastie Befriender", |t, n| {
            let toby = etb(t, P0, n);
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            // Three creature tokens; a Treasure isn't a creature, P1's aren't P0's.
            cast_resolve(t, P0, "Strike It Rich", &[]);
            assert_eq!(all_tokens(t, P0).len(), 4);
            let three: Vec<_> = subtype_ids(t, P0, "Soldier");
            assert!(!kw(t, three[0], K::Flying), "three creature tokens");
            let beast = subtype_ids(t, P0, "Beast")[0];
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            let soldiers = subtype_ids(t, P0, "Soldier");
            assert_eq!(soldiers.len(), 4);
            assert!(kw(t, beast, K::Flying), "five creature tokens");
            let one = soldiers[3];
            kill(t, one);
            // Exactly four now.
            for c in [beast, soldiers[0], soldiers[1], soldiers[2]] {
                assert!(kw(t, c, K::Flying), "four creature tokens");
            }
            let treasure = subtype_ids(t, P0, "Treasure")[0];
            let theirs = subtype_ids(t, P1, "Soldier")[0];
            for c in [toby, treasure, theirs] {
                assert!(!kw(t, c, K::Flying), "only creature tokens of P0's");
            }
            p0_next_turn(t);
            let ground = t.battlefield(P1, "Craw Wurm");
            let drake = t.battlefield(P1, "Wind Drake");
            declared(t, &[beast, toby, soldiers[0]]);
            assert!(!legal_blocks(t, P1, &[(ground, beast)]), "flying");
            assert!(legal_blocks(t, P1, &[(drake, beast)]));
            assert!(legal_blocks(t, P1, &[(ground, toby)]));
            kill(t, soldiers[1]);
            assert!(!kw(t, beast, K::Flying), "three again");
            assert!(legal_blocks(t, P1, &[(ground, beast)]));
        }),
        // "Lieutenant — As long as you control your commander, other creatures you control
        // have melee."
        ("Skyhunter Strike Force", |t, n| {
            *t = TestGame::new(3);
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let legend = t.battlefield(P0, "Jasmine Boreal");
            assert!(!kw(t, b, K::Melee), "no commander");
            // P0's commander, but P1 controls it.
            let boss = t.battlefield(P0, "Isamaru, Hound of Konda");
            commander(t, boss);
            assert!(kw(t, b, K::Melee) && !kw(t, theirs, K::Melee));
            let key = t.battlefield(P0, "Voltaic Key");
            assert!(!kw(t, key, K::Melee), "creatures");
            let steal = t.battlefield(P1, "Control Magic");
            assert!(t.g.attach(steal, obj(boss)));
            assert!(!kw(t, b, K::Melee), "P1 controls it");
            leaves(t, steal);
            assert!(kw(t, b, K::Melee) && kw(t, boss, K::Melee));
            p0_next_turn(t);
            ruling!(
                "Skyhunter Strike Force",
                "It doesn't matter how many creatures you attacked a player with, only that you attacked a player with at least one creature."
            );
            declare(t, &[(s, pl(P1)), (b, pl(P1)), (boss, pl(P2))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.settle();
            assert_eq!(waiting(t), 3, "each attacker once, the Strike Force too");
            t.resolve_all();
            // Two opponents were attacked.
            assert_eq!(pt(t, b), (5, 5));
            assert_eq!(pt(t, boss), (4, 4));
            assert_eq!(pt(t, s), (4, 4), "only its own melee");
            assert_eq!(pt(t, legend), (4, 5), "it didn't attack");
            after_turn(t);
            assert_eq!(pt(t, b), (3, 3), "until end of turn");
            // Someone else's commander under P0's control isn't P0's commander.
            leaves(t, boss);
            assert!(!kw(t, b, K::Melee));
            let foreign = t.battlefield(P1, "Isamaru, Hound of Konda");
            commander(t, foreign);
            on(t, "Control Magic", foreign);
            assert_eq!(t.obj_now(foreign).controller, P0);
            assert!(!kw(t, b, K::Melee), "P1's commander");
        }),
        // "Storied. As long as you have an enduring story, artifacts and creatures you control
        // have ward {1}."
        ("Thorin Oakenshield", |t, n| {
            let giant = t.battlefield(P0, "Craw Wurm");
            let ench = t.battlefield(P0, "Glorious Anthem");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Bronze Sable");
            let thorin = etb(t, P0, n);
            let ring = t.enter(P0, "Mind Stone");
            t.settle();
            assert!(!has_enduring_story(&t.g, P0), "two legendaries/artifacts");
            assert!(!kw(t, giant, K::Ward) && !kw(t, ring, K::Ward));
            assert_eq!(ward_triggers(t, ring), 0);
            let sliver = t.enter(P0, "Metallic Sliver");
            t.settle();
            assert!(has_enduring_story(&t.g, P0));
            for c in [giant, thorin, ring, sliver] {
                assert!(kw(t, c, K::Ward), "artifacts and creatures");
            }
            for (c, x) in [(ring, 1), (sliver, 1), (ench, 0), (land, 0), (theirs, 0)] {
                assert_eq!(ward_triggers(t, c), x);
            }
            assert!(!kw(t, theirs, K::Ward), "you control");
            ward_1(t, giant);
            ruling!(
                "Thorin Oakenshield",
                "Once you have an enduring story, you have it for the rest of the game, even if you lose control of some or all of your storied permanents."
            );
            leaves(t, sliver);
            leaves(t, thorin);
            assert!(has_enduring_story(&t.g, P0));
            assert!(!kw(t, giant, K::Ward), "Thorin gives the ward");
            // Thorin alone (one legendary) is enough now.
            leaves(t, ring);
            let thorin = etb(t, P0, n);
            assert!(kw(t, giant, K::Ward) && kw(t, thorin, K::Ward));
        }),
        // "When Queen Mother Ramonda enters, you become the monarch. As long as you're the
        // monarch, creatures with power 2 or less can't attack you."
        ("Queen Mother Ramonda", |t, n| {
            *t = TestGame::new(3);
            let q = etb(t, P0, n);
            assert_eq!(t.g.monarch, Some(P0));
            let jace = t.battlefield(P0, "Jace Beleren");
            t.advance_to(P1, Step::Upkeep);
            let two = t.battlefield(P1, "Grizzly Bears");
            let one = t.battlefield(P1, "Llanowar Elves");
            let three = t.battlefield(P1, "Hill Giant");
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(two, pl(P0))]), "power 2");
            assert!(!legal_attack(t, &[(one, pl(P0))]), "power 1");
            assert!(legal_attack(t, &[(three, pl(P0))]), "power 3");
            assert!(legal_attack(t, &[(two, pl(P2))]), "another player");
            assert!(
                legal_attack(t, &[(two, obj(jace))]),
                "a planeswalker isn't you"
            );
            t.answer_choose(P1, &[pl(P0)]);
            let siege = t.enter(P1, "Invasion of Segovia");
            t.resolve_all();
            assert!(legal_attack(t, &[(two, obj(siege))]), "nor is a battle");
            // Its power counts as it is now.
            t.g.add_counters(obj(two), "+1/+1", 1, None);
            assert!(legal_attack(t, &[(two, pl(P0))]));
            t.g.remove_counters(obj(two), "+1/+1", 1);
            // The Giant's combat damage makes P1 the monarch.
            t.attack(&[(three, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!((t.life(P0), t.g.monarch), (17, Some(P1)));
            t.advance_to(P2, Step::Upkeep);
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(legal_attack(t, &[(two, pl(P0))]), "no longer the monarch");
            mtg_engine::designations::become_monarch(&mut t.g, P0);
            assert!(!legal_attack(t, &[(two, pl(P0))]));
            leaves(t, q);
            assert!(legal_attack(t, &[(two, pl(P0))]), "Ramonda left");
        }),
    ]);
}
