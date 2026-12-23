//! Structure-coverage tests (item `verified-gap-5`): static abilities that change power and
//! toughness, part C — lords, "during your turn" pumps, and Auras and Equipment that grant
//! keywords or quoted abilities — each alone keeping a round-trip card from being verified.
//! Each case checks the affected objects, a decoy for every qualifier, what the granted
//! abilities do, and the end of the effect.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_common::has_trigger;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{subtype_lists, CardType, Color};
use mtg_engine::*;

use KeywordKind as K;

/// Whether `id` has the subtype `s` after recomputing characteristics.
fn sub(t: &mut TestGame, id: ObjectId, s: &str) -> bool {
    t.g.recompute();
    t.obj_now(id).chars.has_subtype(s)
}

/// Marks `id` as its owner's commander.
fn commander(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].is_commander = true;
    t.g.dirty = true;
    t.g.recompute();
}

/// Casts `name` bestowed on `to` from P0's hand with exactly `lands`, and resolves it.
fn bestow(t: &mut TestGame, name: &str, lands: &[(&str, usize)], to: ObjectId) -> ObjectId {
    for (l, n) in lands {
        t.lands(P0, l, *n);
    }
    let c = t.hand(P0, name);
    t.cast(P0, c)
        .method(CastMethod::Keyword(K::Bestow))
        .target(to)
        .go();
    t.resolve_all();
    let c = t.g.current(c);
    assert_eq!(
        t.obj_now(c).attached_to,
        Some(obj(to)),
        "{name} is bestowed"
    );
    c
}

/// P0 attacks P1 with `a`, blocked as `blocks` says; stops in the declare blockers step with
/// its triggers resolved.
pub fn to_blocks(t: &mut TestGame, a: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let atk: Vec<_> = a.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &atk);
    block(t, P1, blocks);
    t.advance_to(P0, Step::DeclareBlockers);
    t.resolve_all();
}

/// Checks that P0's `a` has a working menace: P1's `x` alone can't block it (it deals its
/// damage to P1), and on P0's next turn `x` and `y` together can. Stops in that combat's
/// declare blockers step.
pub fn menace(t: &mut TestGame, a: ObjectId, x: ObjectId, y: ObjectId) {
    let life = t.life(P1);
    let power = pt(t, a).0;
    to_blocks(t, &[a], &[(x, a)]);
    assert!(!t.g.is_blocking(x), "menace: one creature can't block");
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), life - power, "unblocked");
    t.clear_answers();
    t.advance_to(P0, Step::Upkeep);
    to_blocks(t, &[a], &[(x, a), (y, a)]);
    assert!(t.g.is_blocking(x) && t.g.is_blocking(y), "two can");
}

/// Checks that P0's `c` (toughness 3 or more) has ward {`n`}: P1's Shock at it is countered
/// if P1 can't pay or doesn't, and deals its damage if P1 pays all of it; P0's own spell
/// isn't affected.
pub fn ward(t: &mut TestGame, c: ObjectId, n: usize) {
    let before = damage(t, c);
    let shock = |t: &mut TestGame, pays: bool| {
        t.battlefield(P1, "Mountain");
        let s = t.hand(P1, "Shock");
        t.cast(P1, s).target(c).go();
        t.answer_yes(P1, pays);
        t.resolve_all();
        t.clear_answers();
    };
    t.lands(P1, "Wastes", n - 1);
    shock(t, true);
    assert_eq!(damage(t, c), before, "one mana short of the ward cost");
    assert_eq!(untapped(t, P1, "Wastes"), n - 1);
    t.battlefield(P1, "Wastes");
    shock(t, false);
    assert_eq!(damage(t, c), before, "P1 doesn't pay");
    assert_eq!(untapped(t, P1, "Wastes"), n);
    shock(t, true);
    assert_eq!(damage(t, c), before + 2, "P1 pays");
    assert_eq!(untapped(t, P1, "Wastes"), 0, "ward {{{n}}} was paid");
    let g = pay(t, P0, "Giant Growth");
    let was = pt(t, c);
    t.cast(P0, g).target(c).go();
    t.settle();
    assert_eq!(waiting(t), 1, "ward doesn't trigger for P0's own spell");
    t.resolve_all();
    assert_eq!(pt(t, c), (was.0 + 3, was.1 + 3));
}

#[test]
fn static_pumps_lords_and_your_turn() {
    cr!("604.2", "611.3a", "611.3b", "613.4c", "613.1f", "109.5");
    cases(&[
        // "Commander creatures you control get +1/+1 and have lifelink."
        ("Everett K. Ross, Hapless Attaché", |t, n| {
            let e = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Isamaru, Hound of Konda");
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let bg = t.battlefield(P0, "Inspiring Leader");
            commander(t, mine);
            commander(t, theirs);
            commander(t, bg);
            assert_eq!((pt(t, mine), pt(t, theirs)), ((3, 3), (2, 2)));
            assert_eq!((pt(t, bear), pt(t, e)), ((2, 2), (1, 3)), "not commanders");
            assert!(kw(t, mine, K::Lifelink) && !kw(t, theirs, K::Lifelink));
            assert!(!kw(t, bear, K::Lifelink) && !kw(t, e, K::Lifelink));
            assert!(!kw(t, bg, K::Lifelink), "a commander that isn't a creature");
            t.g.deal_damage(mine, pl(P1), 3, false);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17), "lifelink");
            // Whoever owns it, a commander counts for the player who controls it.
            commander(t, e);
            assert_eq!(pt(t, e), (2, 4), "Everett himself, once a commander");
            t.g.move_object(mine, Zone::Exile, MoveCause::Effect, None);
            on(t, "Control Magic", theirs);
            assert_eq!(pt(t, theirs), (3, 3), "P1's commander, controlled by P0");
            assert!(kw(t, theirs, K::Lifelink));
            t.g.move_object(e, Zone::Exile, MoveCause::Effect, None);
            assert_eq!(pt(t, theirs), (2, 2), "Everett left");
            assert!(!kw(t, theirs, K::Lifelink));
        }),
        // "Commander creatures you own have "Creature tokens you control get +2/+2.""
        ("Inspiring Leader", |t, n| {
            ruling!("Inspiring Leader", "If you control a Background that grants an ability to commander creatures you own, and you own more than one commander creature, each of them will have that ability.");
            // (The Background is a commander too: not a creature.)
            let leader = t.battlefield(P0, n);
            commander(t, leader);
            let knight = etb(t, P0, "Attended Knight");
            let tok = all_tokens(t, P0)[0];
            etb(t, P1, "Attended Knight");
            let theirs = all_tokens(t, P1)[0];
            let their_cmdr = t.battlefield(P1, "Jasmine Boreal");
            commander(t, their_cmdr);
            let isa = t.battlefield(P0, "Isamaru, Hound of Konda");
            assert_eq!(pt(t, tok), (1, 1), "Isamaru isn't a commander");
            assert_eq!(pt(t, theirs), (1, 1), "P1's commander isn't yours");
            commander(t, isa);
            assert_eq!(pt(t, tok), (3, 3));
            assert_eq!((pt(t, knight), pt(t, isa)), ((2, 2), (2, 2)), "nontoken");
            assert_eq!(pt(t, theirs), (1, 1), "a token you don't control");
            let second = t.battlefield(P0, "Barktooth Warbeard");
            commander(t, second);
            assert_eq!(pt(t, tok), (5, 5), "two commander creatures you own");
            // "You own": the ability stays with a commander another player controls, and its
            // "you" is that player.
            let cm = t.battlefield(P1, "Control Magic");
            assert!(t.g.attach(cm, obj(isa)));
            assert_eq!((pt(t, tok), pt(t, theirs)), ((3, 3), (3, 3)));
            kill(t, leader);
            assert_eq!((pt(t, tok), pt(t, theirs)), ((1, 1), (1, 1)), "it left");
        }),
        // "Creatures you control get +X/+X, where X is the number of cards you've drawn this
        // turn."
        ("Knowledge Is Power", |t, n| {
            let e = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            t.g.draw_cards(P1, 1);
            assert_eq!(pt(t, a), (2, 2), "an opponent's draw");
            t.g.draw_cards(P0, 3);
            assert_eq!((pt(t, a), pt(t, x)), ((5, 5), (2, 2)));
            after_turn(t);
            assert_eq!(pt(t, a), (2, 2), "this turn only");
            t.g.draw_cards(P0, 1);
            assert_eq!(pt(t, a), (3, 3), "drawn in an opponent's turn");
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Creatures you control of the chosen color get +1/+0."
        ("Heraldic Banner", |t, n| {
            ruling!(
                "Heraldic Banner",
                "You must choose white, blue, black, red, or green for Heraldic Banner's ability."
            );
            let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(green));
            let e = etb(t, P0, n);
            assert_eq!(last_options(t), ["white", "blue", "black", "red", "green"]);
            let g = t.battlefield(P0, "Grizzly Bears");
            let gw = t.battlefield(P0, "Grizzled Leotau");
            let w = t.battlefield(P0, "Savannah Lions");
            let none = t.battlefield(P0, "Metallic Sliver");
            let x = t.battlefield(P1, "Grizzly Bears");
            assert_eq!((pt(t, g), pt(t, gw)), ((3, 2), (2, 5)));
            assert_eq!((pt(t, w), pt(t, none)), ((2, 1), (1, 1)));
            assert_eq!(pt(t, x), (2, 2), "an opponent's green creature");
            kill(t, e);
            assert_eq!(pt(t, g), (2, 2));
            // No color was chosen.
            ruling!("Heraldic Banner", "If there is somehow no chosen color, Heraldic Banner's static ability has no effect, and its mana ability produces no mana if you activate it. Colorless creatures won't get +1/+0");
            let e = t.battlefield(P0, n);
            assert_eq!((pt(t, g), pt(t, w), pt(t, none)), ((2, 2), (2, 1), (1, 1)));
            act(t, P0, e, "add", &[]).unwrap();
            assert!(tapped(t, e));
            assert!(t.g.player(P0).mana_pool.is_empty());
        }),
        // "Creatures you control that are equipped get +1/+0."
        ("Hexgold Hoverwings", |t, n| {
            let e = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            on(t, "Swiftfoot Boots", a);
            on(t, "Swiftfoot Boots", x);
            on(t, "Flight", b);
            assert_eq!(pt(t, a), (3, 2), "equipped with another Equipment");
            assert_eq!(pt(t, b), (2, 2), "enchanted, not equipped");
            assert_eq!(pt(t, x), (2, 2), "an opponent's equipped creature");
            on(t, "Cobbled Wings", a);
            assert_eq!(pt(t, a), (3, 2), "once, however many Equipment");
            assert!(t.g.attach(e, obj(b)));
            assert_eq!((pt(t, a), pt(t, b)), ((3, 2), (3, 2)));
            kill(t, e);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (2, 2)));
        }),
        // "Bear Form — During your turn, this creature is a Bear with base power and
        // toughness 4/2. (It loses all other creature types.)"
        ("Circle of the Moon Druid", |t, n| {
            cr!("205.1a", "613.4b", "613.1d");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            assert_eq!(pt(t, c), (4, 2));
            assert!(sub(t, c, "Bear"));
            for s in ["Human", "Elf", "Druid"] {
                assert!(!sub(t, c, s), "loses {s}");
            }
            assert!(is_a(t, c, CardType::Creature));
            assert_eq!(
                t.obj_now(c).chars.colors.iter().collect::<Vec<_>>(),
                [Color::Green]
            );
            assert!(!sub(t, b, "Bear"));
            assert_eq!(pt(t, b), (3, 3));
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            assert_eq!(pt(t, c), (5, 3), "base power and toughness");
            t.set_step(P1, Step::PrecombatMain);
            assert_eq!(pt(t, c), (3, 5), "an opponent's turn");
            assert!(!sub(t, c, "Bear"));
            for s in ["Human", "Elf", "Druid"] {
                assert!(sub(t, c, s), "{s} again");
            }
        }),
        // "During your turn, equipped creature gets +1/+1 and has first strike."
        ("Hook Swords", |t, n| {
            let e = etb(t, P0, n);
            let ally = all_tokens(t, P0)[0];
            let other = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            assert_eq!((pt(t, ally), pt(t, other)), ((2, 2), (2, 2)));
            assert!(!kw(t, other, K::FirstStrike));
            works(t, ally, &[K::FirstStrike]);
            t.set_step(P1, Step::PrecombatMain);
            assert_eq!(pt(t, ally), (1, 1), "an opponent's turn");
            assert!(!kw(t, ally, K::FirstStrike));
            // "Your turn" is the Equipment's controller's, whoever controls the creature.
            assert!(t.g.attach(e, obj(x)));
            assert_eq!(pt(t, x), (2, 2));
            assert!(!kw(t, x, K::FirstStrike));
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!((pt(t, x), pt(t, ally)), ((3, 3), (1, 1)));
            assert!(kw(t, x, K::FirstStrike));
            kill(t, e);
            assert_eq!(pt(t, x), (2, 2));
            assert!(!kw(t, x, K::FirstStrike));
        }),
        // "During your turn, other creatures you control get +1/+0."
        ("Memorial Team Leader", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            assert_eq!((pt(t, a), pt(t, x)), ((3, 2), (2, 2)));
            assert_eq!(pt(t, c), (4, 3), "other creatures");
            t.set_step(P1, Step::PrecombatMain);
            assert_eq!((pt(t, a), pt(t, x)), ((2, 2), (2, 2)), "P1's turn");
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(pt(t, a), (3, 2));
            kill(t, c);
            assert_eq!(pt(t, a), (2, 2));
        }),
    ]);
}

#[test]
fn static_pumps_becomes_blocked_by_a_creature() {
    cr!("604.2", "613.1f", "509.3d", "514.2");
    cases(&[
        // "Creatures you control have "Whenever this creature becomes blocked by a creature,
        // this creature gets +1/+1 until end of turn.""
        ("Retaliation", |t, n| {
            let e = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Kami of Old Stone");
            assert!(has_trigger(t, a, "becomes blocked"));
            assert!(!has_trigger(t, e, "becomes blocked"), "not a creature");
            let b = t.battlefield(P0, "Dwarven Trader");
            let x = t.battlefield(P1, "Horned Turtle");
            let y = t.battlefield(P1, "Horned Turtle");
            to_blocks(t, &[a, b], &[(x, a), (y, a)]);
            assert!(t.g.is_blocking(x) && t.g.is_blocking(y));
            assert_eq!(pt(t, a), (3, 9), "once for each creature blocking it");
            assert_eq!(pt(t, b), (1, 1), "unblocked");
            after_turn(t);
            assert_eq!(pt(t, a), (1, 7), "until end of turn");
            // An opponent's creature becomes blocked by one of yours: neither triggers.
            t.g.untap(a);
            declare(t, &[(x, pl(P0))]);
            block(t, P0, &[(a, x)]);
            t.advance_to(P1, Step::DeclareBlockers);
            t.resolve_all();
            assert!(t.g.is_blocking(a));
            assert_eq!((pt(t, x), pt(t, a)), ((1, 4), (1, 7)));
            // Without Retaliation.
            let mut t2 = TestGame::new(2);
            let e = t2.battlefield(P0, n);
            let a = t2.battlefield(P0, "Kami of Old Stone");
            let x = t2.battlefield(P1, "Horned Turtle");
            declared(&mut t2, &[a]);
            kill(&mut t2, e);
            block(&mut t2, P1, &[(x, a)]);
            t2.advance_to(P0, Step::DeclareBlockers);
            t2.resolve_all();
            assert!(t2.g.is_blocking(x));
            assert_eq!(pt(&mut t2, a), (1, 7));
        }),
    ]);
}

#[test]
fn static_pumps_bestowed() {
    cr!("604.2", "611.3b", "613.4c", "613.1f", "702.103a");
    cases(&[
        // "Enchanted creature gets +4/+1 and blocks each combat if able."
        ("Spirespine", |t, n| {
            cr!("509.1c");
            let k = t.battlefield(P1, "Kami of Old Stone");
            let other = t.battlefield(P1, "Horned Turtle");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = bestow(t, n, &[("Forest", 1), ("Wastes", 4)], k);
            assert_eq!((pt(t, k), pt(t, other)), ((5, 8), (1, 4)));
            // P1 would rather not block.
            to_blocks(t, &[a], &[]);
            assert!(t.g.is_blocking(k), "it must block");
            assert!(!t.g.is_blocking(other), "only the enchanted creature");
            t.clear_answers();
            kill(t, e);
            assert_eq!(pt(t, k), (1, 7));
            t.advance_to(P0, Step::Upkeep);
            to_blocks(t, &[b], &[]);
            assert!(!t.g.is_blocking(k), "Spirespine left");
        }),
        // "Enchanted creature gets +1/+1 and has double strike."
        ("Ghostblade Eidolon", |t, n| {
            cr!("702.4b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = bestow(t, n, &[("Plains", 1), ("Wastes", 5)], a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (2, 2)));
            assert!(kw(t, a, K::DoubleStrike) && !kw(t, b, K::DoubleStrike));
            attack_p1(t, &[a, b]);
            assert_eq!(t.life(P1), 12, "3 damage twice and 2 once");
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!kw(t, a, K::DoubleStrike));
        }),
        // "Enchanted creature gets +4/+4 and has flying, first strike, vigilance, trample,
        // and lifelink."
        ("Chromanticore", |t, n| {
            cr!("702.9b", "702.7b", "702.20b", "702.19b", "702.15b");
            let five = [
                K::Flying,
                K::FirstStrike,
                K::Vigilance,
                K::Trample,
                K::Lifelink,
            ];
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let bat = t.battlefield(P1, "Dakmor Bat");
            let lands = ["Plains", "Island", "Swamp", "Mountain", "Forest"].map(|l| (l, 1));
            t.lands(P0, "Wastes", 2);
            let e = bestow(t, n, &lands, a);
            assert_eq!((pt(t, a), pt(t, b)), ((6, 6), (2, 2)));
            for k in five {
                assert!(kw(t, a, k) && !kw(t, b, k), "{k:?}");
            }
            declared(t, &[a]);
            assert!(!tapped(t, a), "vigilance");
            assert!(!t.g.can_block(ground, a) && t.g.can_block(bat, a), "flying");
            block(t, P1, &[(bat, a)]);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 5]));
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Dakmor Bat"));
            assert_eq!(damage(t, a), 0, "first strike");
            assert_eq!((t.life(P1), t.life(P0)), (15, 26), "trample and lifelink");
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            for k in five {
                assert!(!kw(t, a, k), "{k:?}");
            }
        }),
    ]);
}

#[test]
fn static_pumps_auras() {
    cr!("604.2", "611.3a", "611.3b", "613.4c", "613.1f");
    cases(&[
        // "Enchanted creature gets +1/+1 and has menace and trample."
        ("Demonic Ruckus", |t, n| {
            cr!("702.111b", "702.19b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Muck Rats");
            let y = t.battlefield(P1, "Muck Rats");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (2, 2)));
            assert!(!kw(t, b, K::Menace) && !kw(t, b, K::Trample));
            menace(t, a, x, y);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1, 1]));
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.life(P1), 16, "1 of the 3 damage tramples over");
            assert!(!t.on_battlefield(x) && !t.on_battlefield(y));
            after_turn(t);
            let hand = t.hand_size(P0);
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!kw(t, a, K::Menace) && !kw(t, a, K::Trample));
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1, "draw a card");
        }),
        // "Enchanted creature gets +1/+1 and has protection from enchantments. This effect
        // doesn't remove this Aura."
        ("Tattoo Ward", |t, n| {
            cr!("702.16b", "702.16c", "702.16e", "702.16f", "702.16n");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let hs = on(t, "Holy Strength", a);
            on(t, "Bonesplitter", a);
            assert_eq!(pt(t, a), (5, 4));
            cast_resolve(t, P0, n, &[obj(a)]);
            let e = t.named_on_battlefield(n)[0];
            assert!(
                !t.on_battlefield(hs),
                "another Aura is put into the graveyard"
            );
            assert_eq!(t.obj_now(e).attached_to, Some(obj(a)), "this one isn't");
            assert_eq!(
                (pt(t, a), pt(t, b)),
                ((5, 3), (2, 2)),
                "the Equipment stays"
            );
            let ench = t.battlefield(P1, "Nyxborn Courser");
            let bear = t.battlefield(P1, "Grizzly Bears");
            t.g.deal_damage(ench, obj(a), 1, false);
            assert_eq!(damage(t, a), 0, "damage from an enchantment is prevented");
            t.g.deal_damage(bear, obj(a), 1, false);
            assert_eq!(damage(t, a), 1);
            cast_resolve(t, P0, "Flight", &[obj(b)]);
            offers(t, &[obj(b)], &[obj(a)]);
            declared(t, &[a, b]);
            assert!(!t.g.can_block(ench, a) && t.g.can_block(bear, a));
            kill(t, e);
            assert_eq!(pt(t, a), (4, 2));
            assert!(t.g.can_block(ench, a), "no protection any more");
            assert!(!kw(t, a, K::Protection));
        }),
        // "Enchanted creature gets +2/+1 and has "{S}: This creature can't be blocked this
        // turn except by snow creatures.""
        ("Rime Transfusion", |t, n| {
            cr!("107.4h", "509.1b", "514.2");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Boreal Druid");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 3), (2, 2)));
            t.battlefield(P0, "Swamp");
            assert!(
                act(t, P0, a, "can't be blocked", &[]).is_err(),
                "nonsnow mana"
            );
            let l = t.battlefield(P0, "Snow-Covered Swamp");
            act(t, P0, a, "can't be blocked", &[]).unwrap();
            assert!(tapped(t, l));
            t.resolve_all();
            declared(t, &[a, b]);
            assert!(
                !t.g.can_block(x, a) && t.g.can_block(s, a),
                "but by snow creatures"
            );
            assert!(t.g.can_block(x, b), "only the enchanted creature");
            t.advance_to(P0, Step::Upkeep);
            declared(t, &[a]);
            assert!(t.g.can_block(x, a), "that turn only");
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Enchanted creature gets +4/+4 and has trample and ward {1}."
        ("Super Strength", |t, n| {
            cr!("702.19b", "702.21a");
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Muck Rats");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((7, 7), (3, 3)));
            assert!(!kw(t, b, K::Trample) && !kw(t, b, K::Ward));
            to_blocks(t, &[a], &[(x, a)]);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 6]));
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.life(P1), 14, "trample");
            ward(t, a, 1);
            after_turn(t);
            kill(t, e);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, K::Trample) && !kw(t, a, K::Ward));
        }),
        // "Threshold — Enchanted creature gets +3/+0 as long as there are seven or more cards
        // in your graveyard."
        ("Kamahl's Desire", |t, n| {
            // "Your" graveyard is the Aura's controller's, whoever controls the creature.
            let x = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, x);
            for _ in 0..6 {
                t.graveyard(P0, "Forest");
            }
            for _ in 0..7 {
                t.graveyard(P1, "Forest");
            }
            assert_eq!(pt(t, x), (2, 2), "six cards in your graveyard");
            t.graveyard(P0, "Forest");
            assert_eq!((pt(t, x), pt(t, b)), ((5, 2), (2, 2)));
            kill(t, e);
            assert_eq!(pt(t, x), (2, 2));
        }),
        // "Enchanted creature gets +1/+1 for each Wolf you control."
        ("Raised by Wolves", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            let w = assert_tokens(
                t,
                P0,
                2,
                "Wolf",
                Some((2, 2)),
                &[Color::Green],
                CardType::Creature,
            );
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (2, 2)));
            t.battlefield(P0, "Watchwolf");
            assert_eq!(pt(t, a), (5, 5));
            t.battlefield(P1, "Watchwolf");
            assert_eq!(pt(t, a), (5, 5), "an opponent's Wolf");
            kill(t, w[0]);
            assert_eq!(pt(t, a), (4, 4));
            let e = t.named_on_battlefield(n)[0];
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Enchanted creature gets +2/+2, has reach, and is every creature type."
        ("Arachnoform", |t, n| {
            cr!("702.17b", "205.3d", "613.1d");
            let x = t.battlefield(P1, "Horned Turtle");
            let y = t.battlefield(P1, "Horned Turtle");
            let bat = t.battlefield(P0, "Dakmor Bat");
            let e = on(t, n, x);
            assert_eq!((pt(t, x), pt(t, y)), ((3, 6), (1, 4)));
            t.g.recompute();
            let types = &subtype_lists().creature;
            assert!(types.len() > 250);
            let o = t.obj_now(x);
            assert!(types.iter().all(|s| o.chars.has_subtype(s)));
            for s in ["Forest", "Equipment", "Aura", "Jace"] {
                assert!(!o.chars.has_subtype(s), "{s} isn't a creature type");
            }
            assert!(!sub(t, y, "Elf"));
            declared(t, &[bat]);
            assert!(t.g.can_block(x, bat) && !t.g.can_block(y, bat), "reach");
            kill(t, e);
            assert_eq!(pt(t, x), (1, 4));
            assert!(sub(t, x, "Turtle") && !sub(t, x, "Elf") && !kw(t, x, K::Reach));
        }),
        // "Enchanted creature has "You have no maximum hand size" and "Whenever this creature
        // attacks, if you have ten or more cards in hand, it gets +10/+10 until end of turn.""
        ("Nerd Rage", |t, n| {
            cr!("402.2", "514.1", "508.3a", "603.4", "514.2");
            let game = |t: &mut TestGame, cards: usize| {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Grizzly Bears");
                on(t, n, a);
                for _ in 0..cards {
                    t.hand(P0, "Forest");
                }
                (a, b)
            };
            let (a, b) = game(t, 10);
            assert_eq!(pt(t, a), (2, 2), "not attacking");
            declared(t, &[a, b]);
            assert_eq!((pt(t, a), pt(t, b)), ((12, 12), (2, 2)));
            after_turn(t);
            assert_eq!(pt(t, a), (2, 2), "until end of turn");
            assert_eq!(t.hand_size(P0), 10, "no maximum hand size");
            let (a, _) = game(t, 9);
            declare(t, &[(a, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.settle();
            assert!(t.g.is_attacking(a));
            assert_eq!(waiting(t), 0, "nine cards: it doesn't trigger");
            // The condition is checked again as the ability resolves.
            let (a, _) = game(t, 10);
            declare(t, &[(a, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.settle();
            assert_eq!(waiting(t), 1);
            let c = hand_ids(t, P0)[0];
            t.g.move_object(c, Zone::Graveyard(P0), MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(pt(t, a), (2, 2), "nine cards on resolution");
            // "You" is the enchanted creature's controller.
            *t = TestGame::new(2);
            let x = t.battlefield(P1, "Grizzly Bears");
            on(t, n, x);
            for _ in 0..9 {
                t.hand(P0, "Forest");
                t.hand(P1, "Forest");
            }
            after_turn(t);
            assert_eq!(t.hand_size(P0), 7, "P0 has a maximum hand size");
            declare(t, &[(x, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert_eq!(t.hand_size(P1), 10, "nine and the turn's draw");
            assert_eq!(pt(t, x), (12, 12));
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.hand_size(P1), 10, "P1 has none");
        }),
    ]);
}

#[test]
fn static_pumps_equipment_keywords() {
    cr!("301.5a", "604.2", "611.3b", "613.4c", "613.1f");
    cases(&[
        // "Equipped creature gets +3/+3 and has "At the beginning of your end step, tap this
        // creature.""
        ("Cement Shoes", |t, n| {
            cr!("603.2b", "301.5d");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            let e = on(t, n, a);
            on(t, n, x);
            assert_eq!((pt(t, a), pt(t, b), pt(t, x)), ((5, 5), (2, 2), (5, 5)));
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            assert!(!tapped(t, a), "not before the end step");
            p0_end(t);
            assert!(tapped(t, a) && !tapped(t, b));
            assert!(
                !tapped(t, x),
                "\"your\" end step: the creature's controller's"
            );
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(tapped(t, x));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Equipped creature gets +1/+1 and has flying and ward {1}."
        ("Falcon's Wing Harness", |t, n| {
            cr!("702.9b", "702.21a");
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let bat = t.battlefield(P1, "Dakmor Bat");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (3, 3)));
            assert!(!kw(t, b, K::Ward));
            declared(t, &[a, b]);
            assert!(!t.g.can_block(ground, a) && t.g.can_block(bat, a), "flying");
            assert!(t.g.can_block(ground, b));
            ward(t, a, 1);
            after_turn(t);
            kill(t, e);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, K::Flying) && !kw(t, a, K::Ward));
        }),
        // "Equipped creature gets +1/+0 and has haste and ward {1}."
        ("Lavaspur Boots", |t, n| {
            cr!("702.10b", "702.21a");
            let a = t.battlefield_sick(P0, "Hill Giant");
            let b = t.battlefield_sick(P0, "Hill Giant");
            assert!(!t.g.can_attack(a), "summoning sick");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 3), (3, 3)));
            assert!(t.g.can_attack(a) && !t.g.can_attack(b), "haste");
            assert!(!kw(t, b, K::Ward));
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 16);
            ward(t, a, 1);
            after_turn(t);
            kill(t, e);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, K::Haste) && !kw(t, a, K::Ward));
        }),
        // "Equipped creature gets +1/+1 and has reach and "Whenever this creature attacks,
        // tap target creature an opponent controls.""
        ("Web-Shooters", |t, n| {
            cr!("508.3a", "115.1", "702.17b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let bat = t.battlefield(P1, "Dakmor Bat");
            let ring = t.battlefield(P1, "Sol Ring");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (2, 2)));
            t.answer_targets(P0, &[obj(x)]);
            declared(t, &[a, b]);
            assert_eq!(
                target_choices(t, P0).len(),
                1,
                "only the equipped creature's"
            );
            offers(t, &[obj(x), obj(bat)], &[obj(a), obj(b), obj(ring)]);
            assert!(tapped(t, x) && !tapped(t, bat));
            // The attackers untapped again for P1's turn.
            after_turn(t);
            t.g.untap(a);
            t.g.untap(b);
            declare(t, &[(bat, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert!(t.g.can_block(a, bat) && !t.g.can_block(b, bat), "reach");
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!t.g.can_block(a, bat));
        }),
        // "Equipped creature gets +2/+0 and has shroud."
        ("Cloak and Dagger", |t, n| {
            cr!("702.18a");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 2), (2, 2)));
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            offers(t, &[obj(b)], &[obj(a)]);
            cast_resolve(t, P1, "Shock", &[obj(b)]);
            let theirs = target_choices(t, P1).pop().unwrap();
            assert!(theirs.contains(&obj(b)) && !theirs.contains(&obj(a)));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            cast_resolve(t, P0, "Giant Growth", &[obj(a)]);
            assert_eq!(pt(t, a), (5, 5), "no shroud any more");
        }),
        // "Equipped creature gets +0/+2 and has toxic 1."
        ("Prosthetic Injector", |t, n| {
            cr!("702.164a", "702.164c");
            ruling!(
                "Prosthetic Injector",
                "Toxic doesn't change the amount of combat damage a creature deals."
            );
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 5), (2, 2)));
            attack_p1(t, &[a]);
            assert_eq!((t.life(P1), t.g.player(P1).poison()), (17, 1));
            t.advance_to(P0, Step::Upkeep);
            attack_p1(t, &[b]);
            assert_eq!(t.life(P1), 15);
            assert_eq!(t.g.player(P1).poison(), 1, "only the equipped creature");
            kill(t, e);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, K::Toxic));
            // Damage to a creature, and noncombat damage, give no poison counters.
            ruling!("Prosthetic Injector", "If a creature with toxic deals combat damage to a creature or planeswalker, or if it deals noncombat damage, toxic has no effect");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Horned Turtle");
            on(t, n, a);
            t.g.deal_damage(a, pl(P1), 1, false);
            assert_eq!((t.life(P1), t.g.player(P1).poison()), (19, 0));
            to_blocks(t, &[a], &[(x, a)]);
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(damage(t, x), 3);
            assert_eq!(t.g.player(P1).poison(), 0);
            // Toxic is cumulative.
            ruling!(
                "Prosthetic Injector",
                "Multiple instances of toxic are cumulative."
            );
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Pestilent Syphoner");
            on(t, n, a);
            attack_p1(t, &[a]);
            assert_eq!((t.life(P1), t.g.player(P1).poison()), (19, 2));
        }),
        // "Equipped creature gets +1/+1 and has vigilance and "{3}, {T}: Tap target
        // creature.""
        ("Wrench", |t, n| {
            cr!("702.20b", "602.2", "302.6");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (2, 2)));
            declared(t, &[a, b]);
            assert!(!tapped(t, a) && tapped(t, b), "vigilance");
            t.lands(P0, "Wastes", 2);
            assert!(act(t, P0, a, "tap target creature", &[]).is_err(), "{{3}}");
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            act(t, P0, a, "tap target creature", &[obj(x)]).unwrap();
            assert!(tapped(t, a), "{{T}}");
            assert_eq!(untapped(t, P0, "Wastes"), 0);
            offers(t, &[obj(x), obj(a), obj(b)], &[obj(ring)]);
            t.resolve_all();
            assert!(tapped(t, x));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!kw(t, a, K::Vigilance));
            // {T} is a cost of the creature's own: summoning sickness applies.
            let s = t.battlefield_sick(P0, "Grizzly Bears");
            on(t, n, s);
            t.lands(P0, "Wastes", 3);
            assert!(act(t, P0, s, "tap target creature", &[obj(b)]).is_err());
        }),
        // "Equipped creature gets +1/+2 and has "Whenever this creature attacks, another
        // target attacking creature gains indestructible until end of turn.""
        ("Iconic Shield", |t, n| {
            cr!("508.3a", "115.1", "702.12b", "514.2");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 4), (2, 2)));
            t.answer_targets(P0, &[obj(b)]);
            declared(t, &[a, b, c]);
            assert_eq!(target_choices(t, P0).len(), 1);
            offers(t, &[obj(b), obj(c)], &[obj(a), obj(home), obj(x)]);
            assert!(!kw(t, a, K::Indestructible) && !kw(t, c, K::Indestructible));
            kill(t, b);
            kill(t, c);
            assert!(
                t.on_battlefield(b) && !t.on_battlefield(c),
                "indestructible"
            );
            after_turn(t);
            assert!(!kw(t, b, K::Indestructible));
            kill(t, b);
            assert!(!t.on_battlefield(b), "until end of turn");
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Equipped creature gets +2/+0 and has "Whenever this creature attacks, it gains
        // your choice of trample or deathtouch until end of turn.""
        ("Hunter's Axe", |t, n| {
            cr!("508.3a", "514.2");
            let mut gained = vec![];
            for i in 0..2 {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Grizzly Bears");
                let e = on(t, n, a);
                assert_eq!((pt(t, a), pt(t, b)), ((4, 2), (2, 2)));
                assert!(!kw(t, a, K::Trample) && !kw(t, a, K::Deathtouch));
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                declared(t, &[a, b]);
                let o = last_options(t);
                assert_eq!(o.len(), 2);
                let trample = o[i].to_lowercase().contains("trample");
                assert_eq!(o[i].to_lowercase().contains("deathtouch"), !trample);
                assert_eq!(kw(t, a, K::Trample), trample);
                assert_eq!(kw(t, a, K::Deathtouch), !trample);
                works(t, a, &[if trample { K::Trample } else { K::Deathtouch }]);
                assert!(!kw(t, b, K::Trample) && !kw(t, b, K::Deathtouch));
                gained.push(trample);
                after_turn(t);
                assert!(!kw(t, a, K::Trample) && !kw(t, a, K::Deathtouch));
                kill(t, e);
                assert_eq!(pt(t, a), (2, 2));
            }
            assert_ne!(gained[0], gained[1], "each can be chosen");
        }),
    ]);
}
