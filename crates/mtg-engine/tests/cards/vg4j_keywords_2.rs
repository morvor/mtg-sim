//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that give control of
//! something or grant keywords at the beginning of an upkeep, as a chapter ability, when an
//! Attraction is visited, when a card is cast or cycled, or when a permanent is turned face
//! up, each alone keeping a round-trip card from being verified.

use super::vg4j_common::*;

/// "At the beginning of your upkeep, if a player controls more [`unit`s] than each other
/// player, the player who controls the most [`unit`s] gains control of this creature", with
/// `own` such permanents of P0's to begin with and `not` a permanent that isn't one.
fn most(n: &str, unit: &str, not: &str, own: usize) {
    let mut t = TestGame::new(3);
    let c = t.battlefield(P0, n);
    t.lands(P2, not, 6);
    t.lands(P0, unit, 1 - own);
    // One each: nobody has more than each other player.
    let one = t.battlefield(P1, unit);
    t.battlefield(P2, unit);
    trigger_at(&mut t, P0, Step::Upkeep, 0);
    next_main(&mut t, P0);
    // P1 has two when it triggers, but as many as P2 as it resolves.
    t.battlefield(P1, unit);
    t.advance_to(P1, Step::Upkeep);
    stacked(&mut t, 0, "P1's upkeep, not its controller's");
    trigger_at(&mut t, P0, Step::Upkeep, 1);
    vanish(&mut t, one);
    t.resolve_all();
    assert_eq!(whose(&t, c), P0, "tied as it resolves");
    // The player with the most as it resolves, not as it triggered.
    t.advance_to(P0, Step::PrecombatMain);
    t.battlefield(P1, unit);
    trigger_after(&mut t, P0, 1);
    t.lands(P2, unit, 3);
    t.resolve_all();
    assert_eq!(whose(&t, c), P2, "P2 has four, P1 two");
    assert_eq!(t.obj_now(c).owner, P0);
    // It lasts (no duration), and "your upkeep" is P2's from now on.
    t.lands(P0, unit, 8);
    trigger_after(&mut t, P1, 0);
    assert_eq!(whose(&t, c), P2);
    trigger_at(&mut t, P2, Step::Upkeep, 1);
    t.resolve_all();
    assert_eq!(whose(&t, c), P0, "back to P0, who has the most");
    // Its controller having the most, nothing changes. (The others tie.)
    t.lands(P1, unit, 2);
    trigger_at(&mut t, P0, Step::Upkeep, 1);
    t.resolve_all();
    assert_eq!(whose(&t, c), P0);
}

/// The next upkeep of `p` begins (from another step); exactly `n` abilities trigger.
fn trigger_after(t: &mut TestGame, p: PlayerId, n: usize) {
    t.advance_to(p, Step::Upkeep);
    stacked(t, n, "an upkeep began");
}

#[test]
fn an_upkeep_begins_and_control_changes() {
    cr!("603.2b", "611.2a", "613.1b", "110.2");
    cases(&[
        // "At the beginning of your upkeep, if a player controls more Wizards than each other
        // player, the player who controls the most Wizards gains control of this creature."
        ("Thoughtbound Primoc", |_, n| {
            cr!("603.4", "608.2h");
            most(n, "Fugitive Wizard", "Grizzly Bears", 0);
        }),
        // "At the beginning of your upkeep, if a player controls more creatures than each
        // other player, the player who controls the most creatures gains control of this
        // creature."
        ("Wild Mammoth", |_, n| {
            cr!("603.4", "608.2h");
            most(n, "Grizzly Bears", "Sol Ring", 1);
        }),
        // "At the beginning of your upkeep, untap enchanted land. You gain control of that
        // land until end of turn."
        ("Wellspring", |t, n| {
            cr!("514.2");
            let w = t.battlefield(P0, n);
            let l = t.battlefield(P1, "Forest");
            let other = t.battlefield(P1, "Forest");
            attach(t, w, l);
            next_main(t, P1);
            tap(t, l);
            tap(t, other);
            trigger_at(t, P0, Step::Upkeep, 1);
            assert_eq!((whose(t, l), tapped(t, l)), (P1, true));
            t.resolve_all();
            assert_eq!((whose(t, l), tapped(t, l)), (P0, false));
            assert_eq!((whose(t, other), tapped(t, other)), (P1, true));
            t.activate(P0, l, 0, &[]).expect("P0 taps it for mana");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 1);
            t.advance_to(P0, Step::End);
            assert_eq!(whose(t, l), P0);
            trigger_at(t, P1, Step::Upkeep, 0);
            assert_eq!(whose(t, l), P1, "until end of turn");
            // Without the Aura, "until end of turn" is still true.
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            ruling!(
                "Wellspring",
                "If Wellspring leaves the battlefield, the control effect still lasts until end of turn."
            );
            moves(t, w, Zone::Graveyard(P0));
            assert_eq!(whose(t, l), P0);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(whose(t, l), P1);
        }),
        // "At the beginning of your upkeep, you may untap target creature and gain control of
        // it until end of turn. That creature gains haste until end of turn."
        ("Bringer of the Red Dawn", |t, n| {
            cr!("603.5", "115.1d", "608.2c", "702.10b", "514.2");
            interp!("sentence-after-a-declined-may-still-applies");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            next_main(t, P1);
            let g = t.battlefield(P1, "Hill Giant");
            tap(t, g);
            aim(t, g);
            t.answer_yes(P0, false);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            only_targets(t, &[c, b, g]);
            assert_eq!(asked_yes(t, P0), 1);
            // "You may" covers the first sentence only.
            assert_eq!((whose(t, g), tapped(t, g)), (P1, true), "declined");
            assert!(kw(t, g, K::Haste) && !kw(t, b, K::Haste) && !kw(t, c, K::Haste));
            trigger_at(t, P1, Step::Upkeep, 0);
            assert!(!kw(t, g, K::Haste));
            t.advance_to(P1, Step::PrecombatMain);
            tap(t, g);
            aim(t, g);
            t.answer_yes(P0, true);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            assert_eq!((whose(t, g), tapped(t, g)), (P0, false));
            assert!(kw(t, g, K::Haste) && !kw(t, b, K::Haste));
            t.advance_to(P0, Step::PrecombatMain);
            swing(t, P1, &[g]);
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, g, (3, 3), (3, 3), &[K::Haste]);
            assert_eq!(whose(t, g), P1);
        }),
    ]);
}

#[test]
fn a_chapter_or_a_visit_grants_keywords() {
    cr!("611.2a", "514.2", "702.31b", "702.9b", "702.7b", "702.15b");
    cases(&[
        // "III — Target creature you control with the greatest power gains flying, first
        // strike, and lifelink until end of turn."
        ("Triumph of Gerrard", |t, n| {
            cr!("715.2b", "715.3c", "715.4", "608.2b", "115.1d");
            let s = t.battlefield(P0, n);
            lore(t, s, 2);
            let c = t.battlefield(P0, "Centaur Courser");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            // (An uncrewed Vehicle, 8/6, isn't a creature.)
            t.battlefield(P0, "Aradara Express");
            t.battlefield(P1, "Craw Wurm");
            let theirs = t.battlefield(P1, "Hill Giant");
            aim(t, g);
            t.advance_to(P1, Step::Upkeep);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            only_targets(t, &[c, g]);
            t.resolve_all();
            ruling!(
                "Triumph of Gerrard",
                "the Saga’s controller sacrifices it as soon as its chapter ability has left the stack"
            );
            assert!(!t.on_battlefield(s), "sacrificed after III");
            let all = [K::Flying, K::FirstStrike, K::Lifelink];
            for k in all {
                assert_eq!((kw(t, g, k), kw(t, c, k)), (true, false), "{k:?}");
            }
            let flier = t.battlefield(P1, "Wind Drake");
            assert_eq!(clash(t, g, flier), (true, false));
            assert!(!block_offered(t, theirs, g), "flying");
            assert_eq!(damage(t, g), 0, "first strike");
            assert_eq!(lives(t), [23, 20], "lifelink");
            wears_off(t, g, (3, 3), (3, 3), &all);
            // No longer the greatest power as it resolves: an illegal target.
            ruling!(
                "Triumph of Gerrard",
                "If the power of another creature you control becomes greater before that ability resolves, the target is illegal."
            );
            next_main(t, P0);
            let s = t.battlefield(P0, n);
            lore(t, s, 2);
            aim(t, g);
            t.advance_to(P1, Step::Upkeep);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            with_p1p1_on(t, c, 1);
            t.resolve_all();
            assert!(all.iter().all(|k| !kw(t, g, *k) && !kw(t, c, *k)));
        }),
        // "Visit — Creatures you control with power 2 or less gain horsemanship until end of
        // turn." (Lit up: 2 and 6.)
        ("Merry-Go-Round", |t, n| {
            cr!("701.52a", "718.5", "611.2c");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let one = t.battlefield(P0, "Memnite");
            let g = t.battlefield(P0, "Hill Giant");
            // (An uncrewed Vehicle, 2/3, isn't a creature.)
            let ship = t.battlefield(P0, "Cargo Ship");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            for r in [1, 3, 4, 5] {
                visit(t, r);
                assert!(!kw(t, b, K::Horsemanship), "{r} isn't lit up");
            }
            visit(t, 2);
            let late = t.battlefield(P0, "Memnite");
            with_p1p1_on(t, b, 1);
            let has = [b, one, g, ship, theirs, late].map(|x| kw(t, x, K::Horsemanship));
            assert_eq!(has, [true, true, false, false, false, false]);
            let shu = t.battlefield(P1, "Shu Cavalry");
            combat(t, &[(b, pl(P1)), (g, pl(P1))], &[(theirs, g)]);
            assert!(!block_offered(t, theirs, b), "horsemanship");
            assert!(block_offered(t, shu, b), "another creature with it can");
            wear_off(
                t,
                &[
                    (b, (3, 3), (3, 3), &[K::Horsemanship]),
                    (one, (1, 1), (1, 1), &[K::Horsemanship]),
                ],
            );
            next_main(t, P0);
            visit(t, 6);
            assert_eq!([b, one].map(|x| kw(t, x, K::Horsemanship)), [false, true]);
        }),
    ]);
}

#[test]
fn a_card_is_cast_or_cycled_and_creatures_gain_keywords() {
    cr!("611.2a", "514.2");
    cases(&[
        // "When you cast this spell, gain control of target creature until end of turn. Untap
        // that creature. Until end of turn, it has base power and toughness 10/10 and gains
        // trample, annihilator 2, and haste."
        ("Flayer of Loyalties", |t, n| {
            cr!("603.2", "115.1d", "613.1b", "613.4b", "702.19b", "702.86a", "702.10b");
            let w = t.battlefield(P1, "Hill Giant");
            with_p1p1_on(t, w, 1);
            tap(t, w);
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Forest Bear");
            enters(t, P0, n, 0);
            let f = t.named_on_battlefield(n)[0];
            aim(t, w);
            let s = cast_n(t, P0, n, &[], 1);
            only_targets(t, &[w, b, mine, f]);
            t.resolve();
            assert_eq!(t.zone(s), Zone::Stack, "the spell is still there");
            cast_n(t, P0, "Opt", &[], 0);
            assert_eq!((whose(t, w), tapped(t, w)), (P0, false));
            assert_eq!(t.pt(w), (11, 11), "10/10 and a +1/+1 counter");
            t.resolve_all();
            // Annihilator 2, before blockers are declared.
            ruling!(
                "Flayer of Loyalties",
                "Annihilator abilities trigger and resolve during the declare attackers step. The defending player chooses and sacrifices the required number of permanents before they declare blockers."
            );
            let ring = t.battlefield(P1, "Sol Ring");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let land = t.battlefield(P1, "Forest");
            t.answer_choose(P1, &[obj(b), obj(ring)]);
            attack_as(t, &[(w, pl(P1))], 1);
            t.resolve_all();
            assert_eq!(
                [b, ring, ox, land].map(|x| t.on_battlefield(x)),
                [false, false, true, true]
            );
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![4, 7]));
            block_n(t, &[(ox, w)], 0);
            end_combat(t);
            assert_eq!(lives(t), [20, 13], "trample");
            wears_off(
                t,
                w,
                (11, 11),
                (4, 4),
                &[K::Trample, K::Annihilator, K::Haste],
            );
            assert_eq!(whose(t, w), P1);
        }),
        // "When you cycle this card, Cats you control gain hexproof and indestructible until
        // end of turn."
        ("Basri, Tomorrow's Champion", |t, n| {
            cr!("702.29c", "702.11b", "702.12b", "611.2c");
            let l = t.battlefield(P0, "Savannah Lions");
            let c = t.battlefield(P0, "Silvercoat Lion");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Savannah Lions");
            discards_plainly(t, n);
            let h = t.hand_size(P0);
            cycle(t, n, &["Wastes", "Wastes", "Plains"]);
            assert_eq!(t.stack_len(), 2, "the cycling ability and the trigger");
            t.resolve();
            assert_eq!((t.stack_len(), t.hand_size(P0)), (1, h));
            let late = t.battlefield(P0, "Savannah Lions");
            let all: &[K] = &[K::Hexproof, K::Indestructible];
            for k in all {
                let has = [l, c, b, theirs, late].map(|x| kw(t, x, *k));
                assert_eq!(has, [true, true, false, false, false], "{k:?}");
            }
            t.resolve_all();
            assert_eq!(t.hand_size(P0), h + 1, "a card for cycling");
            is_hexproof(t, l, P1);
            cant_be_destroyed(t, l);
            wear_off(t, &[(l, (2, 1), (2, 1), all), (c, (2, 2), (2, 2), all)]);
            assert!(can_aim(t, P1, l));
            dying(t, l, 0);
        }),
        // "When you cycle this card, Wizard creatures gain flying until end of turn."
        ("Gempalm Sorcerer", |t, n| {
            cr!("702.29c", "702.9b", "611.2c");
            let w = t.battlefield(P0, "Fugitive Wizard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Tolarian Scholar");
            let g = t.battlefield(P1, "Hill Giant");
            // (A noncreature Wizard.)
            let core = t.battlefield(P0, "Firdoch Core");
            discards_plainly(t, n);
            let h = t.hand_size(P0);
            cycle(t, n, &["Island", "Wastes", "Wastes"]);
            assert_eq!(t.stack_len(), 2);
            ruling!(
                "Gempalm Sorcerer",
                "The triggered ability will resolve before you draw a card from the cycling ability."
            );
            t.resolve();
            assert_eq!((t.stack_len(), t.hand_size(P0)), (1, h));
            let late = t.battlefield(P0, "Fugitive Wizard");
            let has = [w, theirs, b, g, late, core].map(|x| kw(t, x, K::Flying));
            assert_eq!(has, [true, true, false, false, false, false]);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), h + 1);
            combat(t, &[(w, pl(P1))], &[(theirs, w)]);
            assert!(!block_offered(t, g, w) && !t.on_battlefield(w));
            wears_off(t, theirs, (2, 3), (2, 3), &[K::Flying]);
            next_main(t, P0);
            let h = t.hand_size(P0);
            cycles_again(t, n);
            assert_eq!(t.stack_len(), 2);
            ruling!(
                "Gempalm Sorcerer",
                "If the triggered ability doesn't resolve (because, for example, it has been countered, or all of its targets have become illegal), the cycling ability will still resolve, and you'll draw a card."
            );
            counter_top(t);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), kw(t, late, K::Flying)), (h + 1, false));
        }),
    ]);
}

/// "When this creature is turned face up, [target] ...": counts what triggers when `n` is
/// turned face up for its cost (`up`) and for the near misses: it enters face up or face
/// down, another permanent is turned face up, it dies face down. Leaves the ability of the
/// `n` returned on the stack, targeting `at`.
fn turned_up(t: &mut TestGame, n: &str, k: K, up: &[&str], at: ObjectId) -> ObjectId {
    let c = enters(t, P0, n, 0);
    let other = face_down(t, "Scornful Egotist", K::Morph, 0);
    turn_up(t, P0, other, &["Island"], 0);
    vanish(t, other);
    vanish(t, c);
    let f = face_down(t, n, k, 0);
    dying(t, f, 0);
    let f = face_down(t, n, k, 0);
    aim(t, at);
    turn_up(t, P0, f, up, 1);
    f
}

#[test]
fn a_creature_is_turned_face_up_and_a_target_gains_a_keyword() {
    cr!("708.8", "116.2b", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "When this creature is turned face up, another target creature you control gains
        // lifelink until end of turn." (Disguise {W/B}{W/B})
        ("Sanguine Savior", |t, n| {
            cr!("702.168d", "702.15b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            let c = turned_up(t, n, K::Disguise, &["Plains", "Swamp"], b);
            only_targets(t, &[b, g]);
            assert_eq!(t.pt(c), (2, 1));
            t.resolve_all();
            assert!(!kw(t, g, K::Lifelink));
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [22, 18]);
            wears_off(t, b, (2, 2), (2, 2), &[K::Lifelink]);
        }),
        // "When this creature is turned face up, creatures you control gain hexproof until end
        // of turn. Untap them." (Disguise {2}{W})
        ("Essence of Antiquity", |t, n| {
            cr!("702.168d", "702.11b", "611.2c");
            let c = enters(t, P0, n, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let other = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, other, &["Island"], 0);
            vanish(t, c);
            let c = face_down(t, n, K::Disguise, 0);
            for x in [b, ring, theirs, c] {
                tap(t, x);
            }
            turn_up(t, P0, c, &["Wastes", "Wastes", "Plains"], 1);
            ruling!(
                "Essence of Antiquity",
                "Turning a permanent face up or face down doesn't change whether that permanent is tapped or untapped."
            );
            assert!(tapped(t, c));
            t.resolve_all();
            let late = t.battlefield(P0, "Memnite");
            assert_eq!(
                [b, g, c, ring, theirs].map(|x| tapped(t, x)),
                [false, false, false, true, true]
            );
            assert_eq!(
                [b, g, c, ring, theirs, late].map(|x| kw(t, x, K::Hexproof)),
                [true, true, true, false, false, false]
            );
            is_hexproof(t, b, P1);
            assert_eq!(t.pt(c), (1, 10));
            let hx: &[K] = &[K::Hexproof];
            wear_off(t, &[(b, (2, 2), (2, 2), hx), (c, (1, 10), (1, 10), hx)]);
            assert!(can_aim(t, P1, b));
        }),
        // "When this creature is turned face up, target creature gains first strike until end
        // of turn." (Morph {2}{W})
        ("Wingbeat Warrior", |t, n| {
            cr!("702.37e", "702.7b");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = turned_up(t, n, K::Morph, &["Wastes", "Wastes", "Plains"], b);
            only_targets(t, &[b, theirs, c]);
            t.resolve_all();
            assert!(!kw(t, c, K::FirstStrike));
            assert_eq!(clash(t, b, theirs), (true, false));
            wears_off(t, b, (2, 2), (2, 2), &[K::FirstStrike]);
            // Turned face up by an effect: "Turn target face-down creature an opponent
            // controls face up."
            ruling!(
                "Wingbeat Warrior",
                "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield."
            );
            let (t, _) = only_when_itself_turned_up(n);
            assert_eq!(aimed(&t), 1);
        }),
        // "When this creature is turned face up, target creature gains haste until end of
        // turn." (Megamorph {R})
        ("Kolaghan Stormsinger", |t, n| {
            cr!("702.37e", "702.10b", "302.6");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let g = t.battlefield_sick(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = turned_up(t, n, K::Morph, &["Mountain"], b);
            only_targets(t, &[b, g, theirs, c]);
            assert!(!legal_attack(t, &[(b, pl(P1))]));
            t.resolve_all();
            assert_eq!((t.pt(c), n1(t, c)), ((2, 2), 1), "megamorph's counter");
            assert!(!legal_attack(t, &[(g, pl(P1))]));
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 18]);
            wears_off(t, b, (2, 2), (2, 2), &[K::Haste]);
            // Turned face up by an effect, it gets no counter, but the ability triggers.
            ruling!(
                "Kolaghan Stormsinger",
                "If a face-down creature with megamorph is turned face up some other way"
            );
            next_main(t, P0);
            let f = face_down(t, n, K::Morph, 0);
            cast_n(t, P1, "Break Open", &[obj(f)], 0);
            aim(t, theirs);
            t.resolve();
            stacked(t, 1, "an effect turned it face up");
            t.resolve_all();
            assert_eq!((t.pt(f), kw(t, theirs, K::Haste)), ((1, 1), true));
        }),
        // "When this creature is turned face up, target creature gains trample until end of
        // turn." (Morph {2}{G}{G})
        ("Woodcloaker", |t, n| {
            cr!("702.37e", "702.19b");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let up = ["Wastes", "Wastes", "Forest", "Forest"];
            let c = turned_up(t, n, K::Morph, &up, g);
            only_targets(t, &[g, bear, c]);
            t.resolve_all();
            assert_eq!(t.pt(c), (3, 3));
            assert!(!kw(t, c, K::Trample));
            assert_eq!(tramples(t, g, bear, 2), 1);
            wears_off(t, g, (3, 3), (3, 3), &[K::Trample]);
            let bear = t.battlefield(P1, "Grizzly Bears");
            next_main(t, P0);
            assert_eq!(tramples(t, g, bear, 2), 0);
        }),
        // "When this creature is turned face up, target creature gains trample until end of
        // turn." (Morph—Reveal a green card in your hand.)
        ("Temur Charger", |t, n| {
            cr!("702.37e", "702.19b");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let f = face_down(t, n, K::Morph, 0);
            let up = Action::Special(SpecialAction::TurnFaceUp { obj: f });
            t.hand(P0, "Hill Giant");
            t.g.turn.priority = Some(P0);
            assert!(t.g.perform_action(P0, up).is_err(), "no green card in hand");
            assert!(t.obj(f).face_down);
            let green = t.hand(P0, "Craw Wurm");
            aim(t, g);
            ruling!(
                "Temur Charger",
                "Because the permanent is on the battlefield both before and after it's turned face up, turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger."
            );
            turn_up(t, P0, f, &[], 1);
            assert!(revealed(t, green) && t.in_hand(P0, "Craw Wurm"));
            only_targets(t, &[g, bear, f]);
            t.resolve_all();
            assert_eq!(t.pt(f), (3, 1));
            assert_eq!(tramples(t, g, bear, 2), 1);
            wears_off(t, g, (3, 3), (3, 3), &[K::Trample]);
            next_main(t, P0);
            enters(t, P0, n, 0);
            let other = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, other, &["Island"], 0);
        }),
        // "When this creature is turned face up, target creature you control gains hexproof
        // until end of turn." (Morph {2}{U})
        ("Mistfire Weaver", |t, n| {
            cr!("702.37e", "702.11b", "608.2b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            let up = ["Wastes", "Wastes", "Island"];
            let c = turned_up(t, n, K::Morph, &up, b);
            only_targets(t, &[b, g, c]);
            t.resolve_all();
            is_hexproof(t, b, P1);
            assert!(can_aim(t, P1, g) && can_aim(t, P1, c));
            wears_off(t, b, (2, 2), (2, 2), &[K::Hexproof]);
            assert!(can_aim(t, P1, b));
            // A face-down permanent already targeted isn't affected by being turned up, but
            // hexproof makes it an illegal target.
            ruling!(
                "Mistfire Weaver",
                "Spells and abilities that were targeting that permanent, as well as Auras and Equipment that were attached to the permanent, aren't affected."
            );
            next_main(t, P0);
            let f = face_down(t, n, K::Morph, 0);
            cast_n(t, P1, "Murder", &[obj(f)], 0);
            aim(t, g);
            for l in up {
                t.battlefield(P0, l);
            }
            special_n(t, P0, SpecialAction::TurnFaceUp { obj: f }, 2);
            t.resolve_all();
            assert!(
                !t.on_battlefield(f),
                "still targeted: hexproof is the Giant's"
            );
            let f = face_down(t, n, K::Morph, 0);
            cast_n(t, P1, "Murder", &[obj(f)], 0);
            aim(t, f);
            for l in up {
                t.battlefield(P0, l);
            }
            special_n(t, P0, SpecialAction::TurnFaceUp { obj: f }, 2);
            t.resolve_all();
            assert!(t.on_battlefield(f) && t.in_graveyard(P1, "Murder"));
        }),
        // "When this creature is turned face up, target creature you control gains protection
        // from the color of your choice until end of turn." (Morph {3}{W})
        ("Aven Liberator", |t, n| {
            cr!("702.37e", "608.2d", "702.16b", "702.16e", "702.16f");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            let red = t.battlefield(P1, "Hill Giant");
            let green = t.battlefield(P1, "Runeclaw Bear");
            let up = ["Wastes", "Wastes", "Wastes", "Plains"];
            let c = turned_up(t, n, K::Morph, &up, b);
            only_targets(t, &[b, g, c]);
            pick_color(t, "red");
            t.resolve_all();
            five_colors(t);
            assert!(!can_aim(t, P1, b) && !can_aim(t, P0, b), "red spells");
            assert!(can_aim(t, P1, g) && can_aim(t, P1, c));
            t.g.deal_damage(red, obj(b), 5, false);
            t.settle();
            assert!(t.on_battlefield(b) && damage(t, b) == 0, "prevented");
            combat(t, &[(b, pl(P1))], &[(green, b)]);
            assert!(!block_offered(t, red, b) && block_offered(t, green, b));
            // Its end, with another color.
            let b = g;
            next_main(t, P0);
            let f = face_down(t, n, K::Morph, 0);
            aim(t, b);
            turn_up(t, P0, f, &up, 1);
            pick_color(t, "green");
            t.resolve_all();
            assert!(can_aim(t, P1, b), "not from red");
            let green = t.battlefield(P1, "Runeclaw Bear");
            t.g.deal_damage(green, obj(b), 2, false);
            assert_eq!(damage(t, b), 0);
            wears_off(t, b, (3, 3), (3, 3), &[K::Protection]);
            t.g.deal_damage(green, obj(b), 2, false);
            assert_eq!(damage(t, b), 2, "until end of turn");
        }),
    ]);
}
