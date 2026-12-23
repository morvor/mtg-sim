//! Structure-coverage tests (item `verified-gap-5`): static abilities that grant keywords,
//! abilities or restrictions, part B3 — grants to attacking creatures, tokens, commanders,
//! creatures of a chosen color or type, creatures you or your opponents control — each alone
//! keeping a round-trip card from being verified. Each case checks the affected objects, a
//! decoy for every qualifier, what the granted ability does in play, and the end of the
//! effect.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_static_keywords_b::*;
use super::vg5_static_keywords_b2::legal_attack;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

/// `p`'s Soldier tokens after `p` creates two 1/1 white Soldiers.
fn soldiers(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    cast_resolve(t, p, "Raise the Alarm", &[]);
    subtype_ids(t, p, "Soldier")
        .into_iter()
        .filter(|s| t.obj_now(*s).is_token())
        .collect()
}

/// A Treasure token of P0's: a token that isn't a creature.
fn treasure(t: &mut TestGame) -> ObjectId {
    cast_resolve(t, P0, "Strike It Rich", &[]);
    subtype_ids(t, P0, "Treasure")[0]
}

/// P1's turn, from its upkeep: P1 attacks P0 with `a`; stops in the declare attackers step.
fn p1_declares(t: &mut TestGame, a: &[ObjectId]) {
    t.advance_to(P1, Step::Upkeep);
    let atk: Vec<_> = a.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &atk);
    t.advance_to(P1, Step::DeclareAttackers);
    t.resolve_all();
    for c in a {
        assert!(t.g.is_attacking(*c));
    }
}

// ---------------------------------------------------------------------------
// Attacking creatures and tokens
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_attacking_creatures_and_tokens() {
    cr!("604.2", "611.3a", "613.1f", "111.1", "702.2b", "702.7b", "702.15b", "702.9b", "702.20b");
    cases(&[
        // "When Okoye enters, create two 1/1 white Soldier creature tokens. Attacking creature
        // tokens you control have first strike."
        ("Okoye, Dora Milaje Leader", |t, n| {
            let okoye = etb(t, P0, n);
            let toks = tokens(t, P0, "Soldier");
            assert_eq!(toks.len(), 2);
            let wizard = t.battlefield(P0, "Fugitive Wizard");
            let theirs = soldiers(t, P1);
            p0_next_turn(t);
            let g: Vec<_> = (0..2).map(|_| t.battlefield(P1, "Raging Goblin")).collect();
            to_blocks(t, &[toks[0], wizard], &[(g[0], toks[0]), (g[1], wizard)]);
            assert!(kw(t, toks[0], K::FirstStrike));
            t.g.tap(toks[1]);
            assert!(!kw(t, toks[1], K::FirstStrike), "tapped, but not attacking");
            t.g.untap(toks[1]);
            assert!(!kw(t, wizard, K::FirstStrike), "not a token");
            finish_combat(t);
            assert!(!t.on_battlefield(g[0]) && t.on_battlefield(toks[0]));
            assert!(!t.on_battlefield(g[1]) && !t.on_battlefield(wizard));
            // P1's attacking tokens don't have it; neither does P0's blocking one.
            p1_declares(t, &[theirs[0]]);
            assert!(!kw(t, theirs[0], K::FirstStrike), "not P0's");
            block(t, P0, &[(toks[1], theirs[0])]);
            finish_combat(t);
            assert!(!t.on_battlefield(theirs[0]) && !t.on_battlefield(toks[1]));
            p0_next_turn(t);
            declared(t, &[toks[0]]);
            assert!(kw(t, toks[0], K::FirstStrike));
            leaves(t, okoye);
            assert!(!kw(t, toks[0], K::FirstStrike), "Okoye left");
        }),
        // "Mobilize 2. Attacking tokens you control have deathtouch."
        ("Bone-Cairn Butcher", |t, n| {
            let b = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let home = soldiers(t, P0);
            let theirs = soldiers(t, P1);
            let w: Vec<_> = (0..2).map(|_| t.battlefield(P1, "Craw Wurm")).collect();
            declared(t, &[b, bear]);
            let warriors = tokens(t, P0, "Warrior");
            assert_eq!(warriors.len(), 2, "mobilize 2");
            for x in &warriors {
                assert!(t.g.is_attacking(*x) && kw(t, *x, K::Deathtouch));
            }
            for x in [b, bear, home[0]] {
                assert!(!kw(t, x, K::Deathtouch), "an attacking token only");
            }
            block(t, P1, &[(w[0], warriors[0]), (w[1], bear)]);
            finish_combat(t);
            assert!(!t.on_battlefield(w[0]), "1 deathtouch damage to a 6/4");
            assert!(t.on_battlefield(w[1]) && damage(t, w[1]) == 2);
            assert_eq!(t.life(P1), 20 - 4 - 1);
            t.advance_to(P0, Step::PostcombatMain);
            assert!(!kw(t, warriors[1], K::Deathtouch), "no longer attacking");
            p1_declares(t, &[theirs[0]]);
            assert!(!kw(t, theirs[0], K::Deathtouch), "not P0's");
        }),
        // "Attacking Vampires you control have deathtouch and lifelink. Whenever a Vampire you
        // control dies, you may pay 2 life. If you do, draw a card."
        ("Crossway Troublemakers", |t, n| {
            let c = t.battlefield(P0, n);
            let v = t.battlefield(P0, "Barony Vampire");
            let m = t.battlefield(P0, "Canyon Minotaur");
            let theirs = t.battlefield(P1, "Barony Vampire");
            let w: Vec<_> = (0..2).map(|_| t.battlefield(P1, "Craw Wurm")).collect();
            to_blocks(t, &[v, m], &[(w[0], v), (w[1], m)]);
            assert!(kw(t, v, K::Deathtouch) && kw(t, v, K::Lifelink));
            t.g.tap(c);
            assert!(
                !kw(t, c, K::Deathtouch) && !kw(t, c, K::Lifelink),
                "tapped, but not attacking"
            );
            assert!(!kw(t, m, K::Deathtouch) && !kw(t, m, K::Lifelink));
            let hand = t.hand_size(P0);
            t.answer_yes(P0, false);
            finish_combat(t);
            assert!(!t.on_battlefield(w[0]), "3 deathtouch damage to a 6/4");
            assert!(t.on_battlefield(w[1]) && damage(t, w[1]) == 3);
            assert_eq!(t.life(P0), 23, "the Vampire's 3 damage only");
            assert_eq!(t.hand_size(P0), hand, "declined");
            p1_declares(t, &[theirs]);
            assert!(!kw(t, theirs, K::Deathtouch) && !kw(t, theirs, K::Lifelink));
            finish_combat(t);
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            // The Troublemakers are Vampires too.
            p0_next_turn(t);
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (25, 15));
            // Paying 2 life draws a card; an opponent's Vampire dying doesn't ask.
            let hand = t.hand_size(P0);
            t.answer_yes(P0, true);
            kill(t, theirs);
            assert_eq!((t.life(P0), t.hand_size(P0)), (25, hand));
            kill(t, c);
            assert_eq!((t.life(P0), t.hand_size(P0)), (23, hand + 1));
        }),
        // "When Gothmog enters, amass Orcs 1. Creature tokens you control have deathtouch."
        ("Gothmog, Morgul Lieutenant", |t, n| {
            let g = etb(t, P0, n);
            let army = tokens(t, P0, "Army")[0];
            assert_eq!(pt(t, army), (1, 1));
            let gold = treasure(t);
            let theirs = soldiers(t, P1);
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, army, K::Deathtouch));
            for x in [g, gold, theirs[0], bear] {
                assert!(!kw(t, x, K::Deathtouch), "creature tokens of P0's only");
            }
            // Blocking as well as attacking.
            let w: Vec<_> = (0..2).map(|_| t.battlefield(P1, "Craw Wurm")).collect();
            p1_declares(t, &w);
            block(t, P0, &[(army, w[0]), (bear, w[1])]);
            finish_combat(t);
            assert!(!t.on_battlefield(w[0]), "1 deathtouch damage to a 6/4");
            assert!(t.on_battlefield(w[1]) && damage(t, w[1]) == 2);
            let s = soldiers(t, P0);
            assert!(kw(t, s[0], K::Deathtouch));
            leaves(t, g);
            assert!(!kw(t, s[0], K::Deathtouch), "Gothmog left");
        }),
        // "Creature tokens you control have flying and vigilance."
        ("Aven Wind Guide", |t, n| {
            let a = t.battlefield(P0, n);
            let toks = soldiers(t, P0);
            let gold = treasure(t);
            let theirs = soldiers(t, P1);
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, toks[0], K::Flying) && kw(t, toks[0], K::Vigilance));
            for x in [gold, theirs[0], bear] {
                assert!(!kw(t, x, K::Flying) && !kw(t, x, K::Vigilance));
            }
            p0_next_turn(t);
            let ground = t.battlefield(P1, "Craw Wurm");
            let drake = t.battlefield(P1, "Wind Drake");
            declared(t, &[toks[0], toks[1], bear]);
            assert!(!tapped(t, toks[0]) && tapped(t, bear), "vigilance");
            assert!(!legal_blocks(t, P1, &[(ground, toks[0])]), "flying");
            assert!(legal_blocks(t, P1, &[(drake, toks[0]), (ground, bear)]));
            leaves(t, a);
            assert!(!kw(t, toks[0], K::Flying) && !kw(t, toks[0], K::Vigilance));
            assert!(legal_blocks(t, P1, &[(ground, toks[0])]));
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Commander creatures you own
// ---------------------------------------------------------------------------

/// Whether `p` can cast a Shivan Dragon ({4}{R}{R}) with exactly `n` Mountains; it resolves
/// if so, and the Mountains are used up or removed.
fn shivan(t: &mut TestGame, p: PlayerId, n: usize) -> bool {
    let m = t.lands(p, "Mountain", n);
    let c = t.hand(p, "Shivan Dragon");
    let ok = t.cast(p, c).try_go().is_ok();
    if ok {
        for x in &m {
            assert!(tapped(t, *x), "all {n} were needed");
        }
        t.resolve_all();
        assert!(t.on_battlefield(c));
    }
    for x in m {
        leaves(t, x);
    }
    ok
}

#[test]
fn static_keywords_commander_creatures_you_own() {
    cr!("604.2", "613.1f", "109.2", "601.2f", "108.3", "109.5", "702.4b");
    cases(&[
        // "Commander creatures you own have 'The first Dragon spell you cast each turn costs
        // {2} less to cast.'"
        ("Acolyte of Bahamut", |t, n| {
            let a = t.battlefield(P0, n);
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let in_zone = t.command(P0, "Jasmine Boreal");
            commander(t, a);
            commander(t, in_zone);
            assert!(!shivan(t, P0, 5), "no commander creature");
            commander(t, dog);
            // A spell that isn't a Dragon neither costs less nor counts.
            let f = t.battlefield(P0, "Forest");
            let bears = t.hand(P0, "Grizzly Bears");
            assert!(t.cast(P0, bears).try_go().is_err(), "not a Dragon spell");
            let f2 = t.battlefield(P0, "Forest");
            t.cast(P0, bears).go();
            t.resolve_all();
            leaves(t, f);
            leaves(t, f2);
            assert!(!shivan(t, P0, 3), "only {{2}} less");
            assert!(shivan(t, P0, 4), "the first Dragon spell");
            assert!(!shivan(t, P0, 5), "the second costs {{4}}{{R}}{{R}}");
            assert!(shivan(t, P0, 6));
            // Each turn has a first one. P1 gets nothing from its own commander.
            t.advance_to(P1, Step::PrecombatMain);
            let foreign = t.battlefield(P1, "Isamaru, Hound of Konda");
            commander(t, foreign);
            assert!(!shivan(t, P1, 5), "P0 doesn't own P1's commander");
            // P1 controls P0's commander: "you" is then P1.
            let steal = t.battlefield(P1, "Control Magic");
            leaves(t, foreign);
            assert!(t.g.attach(steal, obj(dog)));
            t.g.recompute();
            assert!(shivan(t, P1, 4), "P1 controls the commander P0 owns");
            leaves(t, steal);
            t.advance_to(P0, Step::PrecombatMain);
            ruling!(
                "Acolyte of Bahamut",
                "If you control a Background that grants an ability to commander creatures you own, and you own more than one commander creature, each of them will have that ability."
            );
            let second = t.battlefield(P0, "Kytheon, Hero of Akros");
            commander(t, second);
            assert!(!shivan(t, P0, 1), "{{R}}{{R}} isn't reduced");
            assert!(shivan(t, P0, 2), "{{2}} less twice");
            assert!(!shivan(t, P0, 5), "the turn's second Dragon spell");
        }),
        // "Commander creatures you own have 'Whenever this creature attacks, it gains double
        // strike until end of turn.'"
        ("Flaming Fist", |t, n| {
            let f = t.battlefield(P0, n);
            commander(t, f);
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let jas = t.battlefield(P0, "Jasmine Boreal");
            let home = t.battlefield(P0, "Kytheon, Hero of Akros");
            let bear = t.battlefield(P0, "Hill Giant");
            for c in [dog, jas, home] {
                commander(t, c);
            }
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            commander(t, theirs);
            assert!(!kw(t, dog, K::DoubleStrike), "only when it attacks");
            ruling!(
                "Flaming Fist",
                "If you control a Background that grants an ability to commander creatures you own, and you own more than one commander creature, each of them will have that ability."
            );
            declared(t, &[dog, jas, bear]);
            assert!(kw(t, dog, K::DoubleStrike) && kw(t, jas, K::DoubleStrike));
            assert!(!kw(t, home, K::DoubleStrike), "it didn't attack");
            assert!(!kw(t, bear, K::DoubleStrike), "not a commander");
            finish_combat(t);
            assert_eq!(t.life(P1), 20 - 2 * 2 - 2 * 4 - 3);
            t.advance_to(P0, Step::PostcombatMain);
            assert!(kw(t, dog, K::DoubleStrike), "until end of turn");
            // P1's turn: P1's own commander, and P0's that P1 controls.
            let steal = t.battlefield(P1, "Control Magic");
            assert!(t.g.attach(steal, obj(jas)));
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, dog, K::DoubleStrike), "the turn ended");
            t.g.untap(jas);
            p1_declares(t, &[jas, theirs]);
            assert!(kw(t, jas, K::DoubleStrike), "P0 owns it");
            assert!(!kw(t, theirs, K::DoubleStrike), "P1 owns it");
            finish_combat(t);
            assert_eq!(t.life(P0), 20 - 2 * 4 - 2);
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Chosen colors and types, landwalk
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_chosen_qualities_and_landwalk() {
    cr!("614.12a", "607.2d", "508.1c", "702.18a", "509.1b", "609.4", "702.14c", "702.9b");
    cases(&[
        // "As this enchantment enters, choose a color. Creatures of the chosen color without
        // flying can't attack you."
        ("Teferi's Moat", |t, n| {
            *t = TestGame::new(3);
            pick_color(t, P0, ManaType::R);
            let m = t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 0);
            let mine = t.battlefield(P0, "Hill Giant");
            let jace = t.battlefield(P0, "Jace Beleren");
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(
                legal_attack(t, &[(mine, pl(P1))]),
                "attacking another player"
            );
            t.advance_to(P1, Step::Upkeep);
            let red = t.battlefield(P1, "Hill Giant");
            let gold = t.battlefield(P1, "Woolly Thoctar");
            let flyer = t.battlefield(P1, "Goblin Sky Raider");
            let green = t.battlefield(P1, "Grizzly Bears");
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(red, pl(P0))]), "red without flying");
            assert!(!legal_attack(t, &[(gold, pl(P0))]), "red among others");
            assert!(legal_attack(t, &[(flyer, pl(P0))]), "red with flying");
            assert!(legal_attack(t, &[(green, pl(P0))]), "not red");
            assert!(legal_attack(t, &[(red, pl(P2))]), "another player");
            ruling!(
                "Teferi's Moat",
                "Unless some effect explicitly says otherwise, a creature that can't attack you can still attack a planeswalker you control."
            );
            t.attack(&[(red, obj(jace)), (flyer, pl(P0)), (green, pl(P0))], &[]);
            t.resolve_all();
            assert!(!t.on_battlefield(jace), "3 damage to loyalty 3");
            assert_eq!(t.life(P0), 17);
            leaves(t, m);
            t.advance_to(P2, Step::Upkeep);
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(legal_attack(t, &[(red, pl(P0)), (gold, pl(P0))]));
        }),
        // "As this enchantment enters, choose a creature type. Creatures of the chosen type
        // have shroud."
        ("Steely Resolve", |t, n| {
            let mine = t.battlefield(P0, "Llanowar Elves");
            let theirs = t.battlefield(P1, "Llanowar Elves");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            // An Elf that's no creature.
            let prowess = t.battlefield(P0, "Prowess of the Fair");
            pick_type(t, P0, "Elf");
            let s = t.enter(P0, n);
            let later = t.battlefield(P0, "Woodland Changeling");
            assert!(!kw(t, prowess, K::Shroud), "creatures");
            for p in [P0, P1] {
                targetable(t, p, &[bear, their_bear], &[mine, theirs, later]);
            }
            leaves(t, s);
            targetable(t, P1, &[mine, theirs, later], &[]);
        }),
        // "Creatures with mountainwalk can be blocked as though they didn't have
        // mountainwalk."
        ("Crevasse", |t, n| {
            let goat = t.battlefield(P0, "Mountain Goat");
            let flying_goat = t.battlefield(P0, "Mountain Goat");
            on(t, "Flight", flying_goat);
            let wraith = t.battlefield(P0, "Bog Wraith");
            t.battlefield(P1, "Mountain");
            t.battlefield(P1, "Swamp");
            let g = t.battlefield(P1, "Hill Giant");
            let drake = t.battlefield(P1, "Wind Drake");
            declared(t, &[goat, flying_goat, wraith]);
            assert!(!legal_blocks(t, P1, &[(g, goat)]), "mountainwalk");
            assert!(!legal_blocks(t, P1, &[(drake, flying_goat)]));
            let c = t.battlefield(P0, n);
            assert!(kw(t, goat, K::Landwalk), "it still has mountainwalk");
            assert!(
                !legal_blocks(t, P1, &[(g, wraith)]),
                "swampwalk still works"
            );
            assert!(!legal_blocks(t, P1, &[(g, flying_goat)]), "so does flying");
            assert!(legal_blocks(t, P1, &[(drake, flying_goat)]));
            leaves(t, c);
            assert!(!legal_blocks(t, P1, &[(g, goat)]));
            t.battlefield(P0, n);
            block(t, P1, &[(g, goat)]);
            finish_combat(t);
            assert!(!t.on_battlefield(goat), "the Giant blocked it");
            assert_eq!(t.life(P1), 20 - 1 - 3);
            // Whoever controls the creature.
            t.battlefield(P0, "Mountain");
            let theirs = t.battlefield(P1, "Mountain Goat");
            let h = t.battlefield(P0, "Hill Giant");
            p1_declares(t, &[theirs]);
            assert!(legal_blocks(t, P0, &[(h, theirs)]));
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Creatures you control, creatures your opponents control
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_creatures_a_player_controls() {
    cr!(
        "604.2", "611.3a", "611.3b", "613.1f", "113.11", "605.1a", "602.5a", "702.4b", "702.11b",
        "702.19b", "702.20b"
    );
    cases(&[
        // "Creatures you control have '{T}: Add {G}.'"
        ("Citanul Hierophants", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Hill Giant");
            let text = "{t}: add {g}";
            assert!(!has_act(t, theirs, text), "an opponent's creature");
            assert!(!has_act(t, ring, text), "not a creature");
            taps_for(t, P0, b, text, ManaType::G, 1);
            assert!(tapped(t, b));
            assert!(act(t, P0, b, text, &[]).is_err(), "tapped");
            taps_for(t, P0, c, text, ManaType::G, 1);
            assert!(has_act(t, sick, text));
            assert!(act(t, P0, sick, text, &[]).is_err(), "summoning sick");
            // In P1's turn, too.
            t.set_step(P1, Step::Upkeep);
            t.g.untap(b);
            taps_for(t, P0, b, text, ManaType::G, 1);
            leaves(t, c);
            assert!(!has_act(t, b, text), "the Hierophants left");
        }),
        // "Creatures you control have vigilance as long as this creature is enchanted."
        ("Gate Hound", |t, n| {
            let h = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            on(t, "Holy Strength", b);
            on(t, "Bonesplitter", h);
            assert!(!kw(t, h, K::Vigilance) && !kw(t, b, K::Vigilance));
            // Any Aura, whoever controls it.
            let aura = t.battlefield(P1, "Holy Strength");
            assert!(t.g.attach(aura, obj(h)));
            assert!(kw(t, h, K::Vigilance), "itself too");
            assert!(!kw(t, theirs, K::Vigilance), "not an opponent's");
            assert!(!kw(t, aura, K::Vigilance));
            let key = t.battlefield(P0, "Voltaic Key");
            assert!(!kw(t, key, K::Vigilance), "creatures");
            declared(t, &[h, b]);
            assert!(!tapped(t, h) && !tapped(t, b), "vigilance");
            finish_combat(t);
            assert_eq!(t.life(P1), 20 - 4 - 4);
            leaves(t, aura);
            assert!(!kw(t, h, K::Vigilance) && !kw(t, b, K::Vigilance));
            p0_next_turn(t);
            declared(t, &[h, b]);
            assert!(tapped(t, h) && tapped(t, b), "no longer enchanted");
        }),
        // "Flash. Haste. Flesh Hooks — Creatures you control that entered this turn have
        // double strike."
        ("Deathleaper, Terror Weapon", |t, n| {
            let old = t.battlefield(P0, "Hill Giant");
            p0_next_turn(t);
            let d = t.enter(P0, n);
            let new = t.enter(P0, "Raging Goblin");
            let theirs = t.enter(P1, "Hill Giant");
            assert!(kw(t, d, K::DoubleStrike) && kw(t, new, K::DoubleStrike));
            assert!(!kw(t, old, K::DoubleStrike), "it entered last turn");
            assert!(!kw(t, theirs, K::DoubleStrike), "an opponent's");
            let ring = t.enter(P0, "Sol Ring");
            assert!(!kw(t, ring, K::DoubleStrike), "creatures");
            // It entered this turn, whoever controlled it then.
            on(t, "Control Magic", theirs);
            assert!(kw(t, theirs, K::DoubleStrike));
            attack_p1(t, &[d, new, old]);
            assert_eq!(t.life(P1), 20 - 6 - 2 - 3);
            next_turn(t);
            for c in [d, new, theirs] {
                assert!(!kw(t, c, K::DoubleStrike), "the turn is over");
            }
            let late = t.enter(P0, "Grizzly Bears");
            assert!(kw(t, late, K::DoubleStrike), "in any player's turn");
            leaves(t, d);
            assert!(!kw(t, late, K::DoubleStrike));
        }),
        // "Creatures you control have trample. Creatures your opponents control lose trample
        // and can't have or gain trample."
        ("Archetype of Aggression", |t, n| {
            let a = t.battlefield(P0, n);
            let own = t.battlefield(P1, "Yavimaya Wurm");
            let strong = t.battlefield(P1, "Hill Giant");
            let rancored = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Rancor");
            assert!(t.g.attach(r, obj(rancored)));
            let mine = t.battlefield(P0, "Yavimaya Wurm");
            assert!(!kw(t, own, K::Trample), "it loses trample");
            let vehicle = t.battlefield(P1, "Ovalchase Dragster");
            assert!(kw(t, vehicle, K::Trample), "it isn't a creature");
            assert!(!kw(t, rancored, K::Trample), "it can't have trample");
            assert_eq!(pt(t, rancored), (4, 2), "Rancor's +2/+0 applies");
            assert!(kw(t, mine, K::Trample), "P0's creatures keep it");
            let gains = t.battlefield(P0, "Grizzly Bears");
            works(t, gains, &[K::Trample]);
            t.advance_to(P1, Step::Upkeep);
            cast_resolve(t, P1, "Brute Strength", &[obj(strong)]);
            assert_eq!(pt(t, strong), (6, 4));
            assert!(!kw(t, strong, K::Trample), "it can't gain trample");
            ruling!(
                "Archetype of Aggression",
                "applies to each creature controlled by any of your opponents, no matter when it entered the battlefield."
            );
            let later = t.battlefield(P1, "Yavimaya Wurm");
            assert!(!kw(t, later, K::Trample));
            let w: Vec<_> = (0..3)
                .map(|_| t.battlefield(P0, "Fugitive Wizard"))
                .collect();
            t.attack(
                &[(own, pl(P0)), (strong, pl(P0)), (rancored, pl(P0))],
                &[(w[0], own), (w[1], strong), (w[2], rancored)],
            );
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "no trample damage");
            assert!(w.iter().all(|x| !t.on_battlefield(*x)));
            leaves(t, a);
            ruling!(
                "Archetype of Aggression",
                "a spell cast by an opponent that gives creatures they control first strike wouldn’t cause the creatures to have first strike, even if later in the turn Archetype of Courage left the battlefield."
            );
            assert_eq!(pt(t, strong), (6, 4), "still this turn");
            assert!(
                !kw(t, strong, K::Trample),
                "Brute Strength's trample never began"
            );
            ruling!(
                "Archetype of Aggression",
                "continuous effects generated by static abilities (such as an Aura that granted the appropriate ability) would resume applying if the Archetype left the battlefield."
            );
            assert!(kw(t, rancored, K::Trample) && kw(t, own, K::Trample));
            ruling!(
                "Archetype of Aggression",
                "If you and an opponent each control the same Archetype, no creature controlled by any player will have the appropriate ability."
            );
            t.battlefield(P0, n);
            t.battlefield(P1, n);
            for c in [mine, own, rancored, later] {
                assert!(!kw(t, c, K::Trample));
            }
        }),
        // "During turns other than yours, tapped creatures you control have hexproof."
        ("Oak Street Innkeeper", |t, n| {
            let i = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let up = t.battlefield(P0, "Hill Giant");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Hill Giant");
            for c in [b, land, theirs] {
                t.g.tap(c);
            }
            targetable(t, P1, &[i, b, up, land, theirs], &[]);
            assert!(!kw(t, b, K::Hexproof), "P0's own turn");
            t.advance_to(P1, Step::Upkeep);
            t.g.tap(theirs);
            targetable(t, P1, &[i, up, land, theirs], &[b]);
            targetable(t, P0, &[b, theirs], &[]);
            t.g.tap(i);
            assert!(kw(t, i, K::Hexproof), "itself too");
            t.g.untap(b);
            targetable(t, P1, &[b], &[i]);
            leaves(t, i);
            t.g.tap(b);
            targetable(t, P1, &[b], &[]);
        }),
    ]);
}
