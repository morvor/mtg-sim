//! Structure-coverage tests (item `verified-gap-5`): spells and activated abilities that
//! exile — damage spells whose target is exiled if it would die this turn, modal spells with
//! an exile mode, and abilities that exile a card from a graveyard as an effect or a cost —
//! each alone keeping a round-trip card from being verified. Each case checks the exact set
//! of legal targets, the damage, what is exiled rather than put into a graveyard and until
//! when, and every other mode and rider.

use super::vg5_discard_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Casts the spell `name` at the creature given, paying for it, and resolves it.
type Hit = fn(&mut TestGame, &str, ObjectId);

fn hit(t: &mut TestGame, name: &str, c: ObjectId) {
    plays(t, name, &[], &[obj(c)]);
}

/// `name`, cast by `hit` at a creature, deals it `n` damage, and that creature is exiled if
/// it would die this turn: at once from lethal damage or later in the turn, but not a turn
/// later, and no other creature is.
fn exiled_if_it_dies(name: &str, n: i32, hit: Hit) {
    let mut t = TestGame::new(2);
    let big = t.battlefield(P1, "Colossal Dreadmaw");
    let other = t.battlefield(P1, "Colossal Dreadmaw");
    hit(&mut t, name, big);
    assert_eq!((damage(&t, big), damage(&t, other)), (n, 0));
    kill(&mut t, other);
    assert_eq!(t.zone(other), Zone::Graveyard(P1), "another creature");
    kill(&mut t, big);
    assert_eq!(t.zone(big), Zone::Exile, "it would die later this turn");

    let mut t = TestGame::new(2);
    let big = t.battlefield(P1, "Colossal Dreadmaw");
    hit(&mut t, name, big);
    after_turn(&mut t);
    kill(&mut t, big);
    assert_eq!(t.zone(big), Zone::Graveyard(P1), "a turn later");

    let mut t = TestGame::new(2);
    let small = t.battlefield(P1, "Doomed Traveler");
    hit(&mut t, name, small);
    assert_eq!(t.zone(small), Zone::Exile, "lethal damage");
    assert_eq!(all_tokens(&t, P1), vec![], "it didn't die (CR 700.4)");
}

/// Casts Scorching Lava at `target`, kicked or not (it could be).
fn lava(t: &mut TestGame, name: &str, target: Entity, kicked: bool) {
    let c = pay(t, P0, name);
    t.lands(P0, "Mountain", 1);
    let ready = |t: &TestGame| untapped(t, P0, "Mountain") + untapped(t, P0, "Wastes");
    let before = ready(t);
    t.cast(P0, c).kicked(kicked).target(target).go();
    let paid = if kicked { 3 } else { 2 };
    assert_eq!(before - ready(t), paid, "{{R}} more when kicked");
    t.resolve_all();
    assert_eq!(t.zone(c), Zone::Graveyard(P0));
}

/// P1 activates `skeletons`' regeneration ability.
fn shield(t: &mut TestGame, skeletons: ObjectId) {
    t.lands(P1, "Swamp", 1);
    uses(t, P1, skeletons, "regenerate", &[]);
    t.resolve_all();
}

#[test]
fn damage_that_exiles_what_would_die() {
    cr!("614.1a", "700.4", "701.13a", "115.1", "120.3e", "514.2");
    cases(&[
        // "Kicker {R} / Scorching Lava deals 2 damage to any target. If this spell was
        // kicked, that creature can't be regenerated this turn and if it would die this
        // turn, exile it instead."
        ("Scorching Lava", |t, n| {
            cr!("702.33d", "701.19c", "115.4");
            ruling!("Scorching Lava", "the spell is \"kicked.\"");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            t.battlefield(P1, "Mind Stone");
            lava(t, n, pl(P1), true);
            legal(t, &[obj(bear), obj(giant), obj(jace), pl(P0), pl(P1)]);
            assert_eq!(t.life(P1), 18);
            exiled_if_it_dies(n, 2, |t, n, c| lava(t, n, obj(c), true));
            // Not kicked: only the damage.
            lava(t, n, obj(giant), false);
            assert_eq!(damage(t, giant), 2);
            kill(t, giant);
            assert_eq!(t.zone(giant), Zone::Graveyard(P1), "not kicked");
            // Regeneration.
            for kicked in [false, true] {
                let mut t = TestGame::new(2);
                let skel = t.battlefield(P1, "Drudge Skeletons");
                let other = t.battlefield(P1, "Drudge Skeletons");
                shield(&mut t, skel);
                shield(&mut t, other);
                lava(&mut t, n, obj(skel), kicked);
                if kicked {
                    assert_eq!(t.zone(skel), Zone::Exile, "can't be regenerated");
                } else {
                    assert!(t.on_battlefield(skel) && tapped(&t, skel), "regenerated");
                }
                kill(&mut t, other);
                assert!(t.on_battlefield(other), "another creature is regenerated");
            }
        }),
        // "Spikefield Hazard deals 1 damage to any target. If a permanent dealt damage this
        // way would die this turn, exile it instead."
        ("Spikefield Hazard // Spikefield Cave", |t, _| {
            cr!("115.4", "120.3c", "120.3a");
            let n = "Spikefield Hazard";
            exiled_if_it_dies(n, 1, hit);
            let healer = t.battlefield(P1, "Samite Healer");
            let giant = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            t.battlefield(P1, "Mind Stone");
            plays(t, n, &[], &[pl(P1)]);
            legal(t, &[obj(healer), obj(giant), obj(jace), pl(P0), pl(P1)]);
            assert_eq!(t.life(P1), 19);
            // A planeswalker is a permanent dealt damage this way.
            t.g.objects[jace.0 as usize]
                .counters
                .insert("loyalty".into(), 1);
            plays(t, n, &[], &[obj(jace)]);
            assert_eq!(t.zone(jace), Zone::Exile);
            // A creature whose damage was prevented isn't.
            uses(t, P1, healer, "prevent the next 1 damage", &[obj(giant)]);
            t.resolve_all();
            plays(t, n, &[], &[obj(giant)]);
            assert_eq!(damage(t, giant), 0);
            kill(t, giant);
            assert_eq!(t.zone(giant), Zone::Graveyard(P1), "dealt no damage");
        }),
        // "Narset's Rebuke deals 5 damage to target creature. Add {U}{R}{W}. If that
        // creature would die this turn, exile it instead."
        ("Narset's Rebuke", |t, n| {
            cr!("608.2b", "106.4");
            exiled_if_it_dies(n, 5, hit);
            let a = t.battlefield(P0, "Colossal Dreadmaw");
            let b = t.battlefield(P1, "Colossal Dreadmaw");
            t.battlefield(P1, "Jace Beleren");
            plays(t, n, &[], &[obj(b)]);
            legal(t, &ents(&[a, b]));
            let pool = |t: &TestGame, p: PlayerId| {
                use ManaType::*;
                [W, U, B, R, G, C].map(|m| t.g.player(p).mana_pool.count(m))
            };
            assert_eq!(pool(t, P0), [1, 1, 0, 1, 0, 0]);
            assert_eq!(pool(t, P1), [0; 6]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            let mut t = TestGame::new(2);
            let b = t.battlefield(P1, "Colossal Dreadmaw");
            cast_losing_target(&mut t, n, b);
            assert_eq!(pool(&t, P0), [0; 6], "it doesn't resolve");
        }),
        // "Burn the Accursed deals 5 damage to target creature and 2 damage to that
        // creature's controller. If that creature would die this turn, exile it instead."
        ("Burn the Accursed", |t, n| {
            cr!("120.3a");
            exiled_if_it_dies(n, 5, hit);
            let own = t.battlefield(P0, "Colossal Dreadmaw");
            let b = t.battlefield(P1, "Colossal Dreadmaw");
            let lent_ = lent(t, P0, "Colossal Dreadmaw", P1);
            t.battlefield(P1, "Jace Beleren");
            plays(t, n, &[], &[obj(b)]);
            legal(t, &ents(&[own, b, lent_]));
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
            plays(t, n, &[], &[obj(lent_)]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 16), "not its owner");
            plays(t, n, &[], &[obj(own)]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 16));
            assert_eq!((damage(t, own), damage(t, b)), (5, 5));
            // It dies: its controller is dealt damage all the same.
            let bear = t.battlefield(P1, "Grizzly Bears");
            plays(t, n, &[], &[obj(bear)]);
            assert_eq!((t.zone(bear), t.life(P1)), (Zone::Exile, 14));
        }),
        // "This spell costs {2} less to cast if it targets a black permanent. / Bouncer's
        // Beatdown deals X damage to target creature or planeswalker, where X is the
        // greatest power among creatures you control. If that creature or planeswalker would
        // die this turn, exile it instead."
        ("Bouncer's Beatdown", |t, n| {
            cr!("120.3c", "601.2f", "608.2h");
            exiled_if_it_dies(n, 3, |t, n, c| {
                t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P0, "Hill Giant");
                hit(t, n, c);
            });
            let giant = t.battlefield(P0, "Hill Giant");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            let jace = t.battlefield(P1, "Jace Beleren");
            let chandra = t.battlefield(P1, "Chandra, Pyromaster");
            t.battlefield(P1, "Mind Stone");
            // An 8/6 Vehicle isn't a creature.
            t.battlefield(P0, "Aradara Express");
            plays(t, n, &[], &[obj(jace)]);
            legal(t, &ents(&[giant, bear, big, jace, chandra]));
            assert_eq!(t.zone(jace), Zone::Exile, "a planeswalker is exiled too");
            plays(t, n, &[], &[obj(chandra)]);
            assert_eq!(t.counters(chandra, "loyalty"), 1);
            kill(t, chandra);
            assert_eq!(t.zone(chandra), Zone::Exile, "later this turn");
            // X is determined on resolution: with the Giant gone, 2.
            let c = pay(t, P0, n);
            t.cast(P0, c).target(obj(big)).go();
            gone(t, giant);
            assert_eq!(damage(t, big), 2);
            // {2} less for a black permanent: one Forest pays for it.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Fangren Hunter");
            let bear = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Forest", 1);
            let c = t.hand(P0, n);
            assert!(t.cast(P0, c).target(obj(bear)).try_go().is_err(), "green");
            t.clear_answers();
            let skel = t.battlefield(P1, "Drudge Skeletons");
            t.cast(P0, c).target(obj(skel)).go();
            t.resolve_all();
            assert_eq!(t.zone(skel), Zone::Exile);
            // No creature: no damage, but it's exiled if it dies.
            let mut t = TestGame::new(2);
            let bear = t.battlefield(P1, "Grizzly Bears");
            hit(&mut t, n, bear);
            assert_eq!((t.on_battlefield(bear), damage(&t, bear)), (true, 0));
            kill(&mut t, bear);
            assert_eq!(t.zone(bear), Zone::Exile);
        }),
    ]);
}

/// With mana for the reduced cost only, Bouncer's Beatdown isn't offered while there is no
/// black permanent that it could target.
#[test]
fn a_reduction_for_a_target_needs_such_a_target() {
    cr!("601.2f", "601.2h", "118.3a", "702.16b");
    interp!("castability-is-optimistic");
    // "This spell costs {2} less to cast if it targets a black permanent."
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let c = t.hand(P0, "Bouncer's Beatdown");
    assert!(t.cast(P0, c).target(obj(bear)).try_go().is_err());
    assert_eq!((t.zone(c), untapped(&t, P0, "Forest")), (Zone::Hand(P0), 1));
    assert!(!castable(&mut t, P0, c), "{{2}}{{G}} with one Forest");
    // Black permanents that it can't target: an enchantment, and a creature with protection
    // from green.
    t.battlefield(P1, "Bitterblossom");
    t.battlefield(P1, "Blightbeetle");
    t.graveyard(P1, "Drudge Skeletons");
    assert!(!castable(&mut t, P0, c), "no such target");
    let skel = t.battlefield(P1, "Drudge Skeletons");
    assert!(castable(&mut t, P0, c));
    t.cast(P0, c).target(obj(skel)).go();
    assert_eq!(untapped(&t, P0, "Forest"), 0);
    // With mana for the whole cost, it can target the others.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 3);
    let c = t.hand(P0, "Bouncer's Beatdown");
    assert!(castable(&mut t, P0, c));
}

/// "That creature" of a spell dealing damage to any target is that target only if it's a
/// creature: a planeswalker dealt the damage isn't exiled.
#[test]
fn a_planeswalker_isnt_that_creature() {
    cr!("700.4", "115.4", "120.3c", "614.1a");
    ruling!("Carbonize", "no matter why it would die this turn");
    // "Scorching Lava deals 2 damage to any target. If this spell was kicked, that creature
    // can't be regenerated this turn and if it would die this turn, exile it instead."
    // "Carbonize deals 3 damage to any target. If it's a creature, it can't be regenerated
    // this turn, and if it would die this turn, exile it instead."
    // "Disintegrate deals X damage to any target. If it's a creature, it can't be regenerated
    // this turn, and if it would die this turn, exile it instead."
    type Cast = fn(&mut TestGame, ObjectId);
    let casts: [(Cast, u32); 3] = [
        (|t, c| lava(t, "Scorching Lava", obj(c), true), 2),
        (|t, c| hit(t, "Carbonize", c), 3),
        (
            |t, c| {
                t.lands(P0, "Mountain", 3);
                let s = t.hand(P0, "Disintegrate");
                t.cast(P0, s).x(2).target(obj(c)).go();
                t.resolve_all();
            },
            2,
        ),
    ];
    for (cast, n) in casts {
        let mut t = TestGame::new(2);
        let jace = t.battlefield(P1, "Garruk Wildspeaker");
        t.g.add_counters(obj(jace), "loyalty", 3, None);
        cast(&mut t, jace);
        assert_eq!(t.counters(jace, "loyalty"), 6 - n);
        kill(&mut t, jace);
        assert_eq!(t.zone(jace), Zone::Graveyard(P1), "not a creature");
        // A creature is.
        let big = t.battlefield(P1, "Colossal Dreadmaw");
        cast(&mut t, big);
        kill(&mut t, big);
        assert_eq!(t.zone(big), Zone::Exile);
    }
}

/// Asserts that the last mode choice was of exactly one mode among `of`.
fn one_of(t: &TestGame, of: &[usize]) {
    assert_eq!(modes_offered(t), (of.to_vec(), 1, 1), "choose one");
}

#[test]
fn modal_exile() {
    cr!("700.2a", "601.2c", "701.13a", "115.1");
    cases(&[
        // "Choose one — / • Cast into the Fire deals 1 damage to each of up to two target
        // creatures. / • Exile target artifact."
        ("Cast into the Fire", |t, n| {
            cr!("120.3e");
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            for (hits, dealt) in [
                (vec![b, c], [0, 1, 1]),
                (vec![a], [1, 1, 1]),
                (vec![], [1, 1, 1]),
            ] {
                let s = pay(t, P0, n);
                t.answer_targets(P0, &ents(&hits));
                t.cast(P0, s).modes(&[0]).go();
                one_of(t, &[0]); // No artifact for the other mode.
                legal_n(t, &ents(&[a, b, c]), (0, 2));
                t.resolve_all();
                assert_eq!([a, b, c].map(|x| damage(t, x)), dealt);
            }
            let stone = t.battlefield(P1, "Mind Stone");
            let thopter = t.battlefield(P0, "Ornithopter");
            plays(t, n, &[1], &[obj(stone)]);
            one_of(t, &[0, 1]);
            legal(t, &ents(&[stone, thopter]));
            assert_eq!(t.zone(stone), Zone::Exile);
            assert!(t.on_battlefield(thopter) && t.on_battlefield(jace));
            assert_eq!([a, b, c].map(|x| damage(t, x)), [1, 1, 1]);
        }),
        // "Choose one — / • Exile target artifact. / • Exile target enchantment. / •
        // Manifest dread."
        ("Break Down the Door", |t, n| {
            cr!("701.62a", "701.40a");
            let stone = t.battlefield(P1, "Mind Stone");
            let own = t.battlefield(P0, "Seat of the Synod");
            let ench = t.battlefield(P1, "Bitterblossom");
            let own2 = t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Grizzly Bears");
            plays(t, n, &[0], &[obj(stone)]);
            one_of(t, &[0, 1, 2]);
            legal(t, &ents(&[stone, own]));
            assert_eq!(t.zone(stone), Zone::Exile);
            plays(t, n, &[1], &[obj(ench)]);
            legal(t, &ents(&[ench, own2]));
            assert_eq!(t.zone(ench), Zone::Exile);
            // Manifest dread, the second card or the first one.
            for second in [true, false] {
                let mut t = TestGame::new(2);
                let deep = t.library_top(P0, "Shivan Dragon");
                let next = t.library_top(P0, "Shock");
                let (put, bin) = if second { (deep, next) } else { (next, deep) };
                let lib = t.library_size(P0);
                t.answer_choose_moved(P0, &[obj(put)]);
                plays(&mut t, n, &[2], &[]);
                one_of(&t, &[2]);
                chose_from(&t, P0, &[deep, next], (1, 1));
                assert_eq!(t.zone(bin), Zone::Graveyard(P0));
                assert!(t.on_battlefield(put));
                let o = t.obj_now(put);
                assert!(o.face_down, "face down");
                assert_eq!(o.controller, P0);
                assert_eq!(o.chars.name, "");
                assert_eq!(pt(&mut t, put), (2, 2));
                assert_eq!(t.library_size(P0), lib - 2);
                showed(&t, P0, &[]);
            }
            ruling!(
                "Break Down the Door",
                "If your library contains only one card when you manifest dread"
            );
            let mut t = TestGame::new(2);
            for c in t.g.player(P0).library.clone() {
                t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            }
            let only = t.library_top(P0, "Shock");
            plays(&mut t, n, &[2], &[]);
            assert!(t.on_battlefield(only));
            assert_eq!(pt(&mut t, only), (2, 2));
            assert_eq!(t.graveyard_size(P0), 1, "only the spell");
        }),
        // "Choose one — / • Exile target creature. / • Target opponent exiles an enchantment
        // they control."
        ("Early Winter", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Colossal Dreadmaw");
            let b = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            let e1 = t.battlefield(P1, "Bitterblossom");
            let e2 = t.battlefield(P1, "Glorious Anthem");
            let mine = t.battlefield(P0, "Bitterblossom");
            let other = t.battlefield(P2, "Bitterblossom");
            plays(t, n, &[0], &[obj(a)]);
            one_of(t, &[0, 1]);
            legal(t, &ents(&[a, b]));
            assert_eq!(t.zone(a), Zone::Exile);
            t.answer_choose(P1, &[obj(e2)]);
            plays(t, n, &[1], &[pl(P1)]);
            legal(t, &[pl(P1), pl(P2)]);
            chose_from(t, P1, &[e1, e2], (1, 1));
            not_asked(t, P0);
            assert_eq!(t.zone(e2), Zone::Exile);
            assert!([e1, stone, b, mine, other]
                .iter()
                .all(|c| t.on_battlefield(*c)));
            plays(t, n, &[1], &[pl(P1)]);
            assert_eq!(t.zone(e1), Zone::Exile, "the last one");
            plays(t, n, &[1], &[pl(P1)]);
            assert!([stone, b, mine, other].iter().all(|c| t.on_battlefield(*c)));
        }),
        // "Choose one — / • Exile target creature with power 4 or greater. / • Exile target
        // enchantment."
        ("Repel the Vile", |t, n| {
            let small = t.battlefield(P1, "Hill Giant");
            let four = t.battlefield(P1, "Fangren Hunter");
            let big = t.battlefield(P0, "Colossal Dreadmaw");
            let wall = t.battlefield(P1, "Wall of Stone");
            plays(t, n, &[0], &[obj(four)]);
            one_of(t, &[0]); // No enchantment for the other mode.
            legal(t, &ents(&[four, big]));
            assert_eq!(t.zone(four), Zone::Exile);
            let ench = t.battlefield(P1, "Bitterblossom");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            plays(t, n, &[1], &[obj(anthem)]);
            one_of(t, &[0, 1]);
            legal(t, &ents(&[ench, anthem]));
            assert_eq!(t.zone(anthem), Zone::Exile);
            // The Giant with the Anthem has 4 power now.
            t.battlefield(P1, "Glorious Anthem");
            plays(t, n, &[0], &[obj(small)]);
            legal(t, &ents(&[small, big]));
            assert_eq!(t.zone(small), Zone::Exile);
            assert!(t.on_battlefield(wall) && t.on_battlefield(big) && t.on_battlefield(ench));
        }),
    ]);
}

#[test]
fn exiling_cards_from_graveyards() {
    cr!("602.2b", "118.3", "701.13a");
    cases(&[
        // "{1}{B}, Discard a card: Exile target card from a graveyard. / {1}{B}, Sacrifice
        // this enchantment: Exile target card from a graveyard."
        ("Mortiphobia", |t, n| {
            cr!("115.1", "701.9a", "601.2c");
            const TEXT: &str = "discard a card: exile target card from a graveyard";
            let src = t.battlefield(P0, n);
            let theirs = t.graveyard(P1, "Grizzly Bears");
            let land = t.graveyard(P1, "Forest");
            let mine = t.graveyard(P0, "Shock");
            t.battlefield(P1, "Hill Giant");
            t.exile(P1, "Hill Giant");
            t.lands(P0, "Swamp", 2);
            refused(t, P0, src, TEXT, &[obj(theirs)]); // An empty hand.
            let hand = in_hand(t, P0, &["Opt", "Forest"]);
            t.answer_choose(P0, &[obj(hand[1])]);
            uses(t, P0, src, TEXT, &[obj(theirs)]);
            // The card discarded to pay the cost wasn't in a graveyard yet.
            legal(t, &ents(&[theirs, land, mine]));
            chose_from(t, P0, &hand, (1, 1));
            discarded(t, P0, &hand[1..], None);
            assert_eq!(untapped(t, P0, "Swamp"), 0, "{{1}}{{B}} was paid");
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1), "not yet");
            t.resolve_all();
            assert_eq!(t.zone(theirs), Zone::Exile);
            assert_eq!(t.zone(land), Zone::Graveyard(P1));
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
            assert!(t.on_battlefield(src), "it isn't sacrificed");
            refused(t, P0, src, TEXT, &[obj(land)]); // No mana left.
            t.lands(P0, "Wastes", 2);
            refused(t, P0, src, TEXT, &[obj(land)]); // No {B}.
            t.lands(P0, "Swamp", 1);
            uses(t, P0, src, TEXT, &[obj(mine)]);
            t.resolve_all();
            assert_eq!(t.zone(mine), Zone::Exile, "a card in your own graveyard");
        }),
        // "{1}{B}, Exile an instant or sorcery card from your graveyard: Return this card
        // from your graveyard to the battlefield."
        ("Postmortem Professor", |t, n| {
            cr!("113.6m", "400.7", "302.6");
            const TEXT: &str = "exile an instant or sorcery card from your graveyard";
            let prof = t.graveyard(P0, n);
            let bear = t.graveyard(P0, "Grizzly Bears");
            let ench = t.graveyard(P0, "Bitterblossom");
            t.graveyard(P1, "Shock");
            t.lands(P0, "Swamp", 1);
            t.lands(P0, "Wastes", 1);
            refused(t, P0, prof, TEXT, &[]); // No instant or sorcery card of P0's.
            let shock = t.graveyard(P0, "Shock");
            let reach = t.graveyard(P0, "Kodama's Reach");
            t.lands(P1, "Swamp", 2);
            refused(t, P1, prof, TEXT, &[]); // It's in P0's graveyard.
            t.answer_choose(P0, &[obj(reach)]);
            uses(t, P0, prof, TEXT, &[]);
            chose_from(t, P0, &[shock, reach], (1, 1));
            assert_eq!(t.zone(reach), Zone::Exile);
            assert_eq!(untapped(t, P0, "Swamp") + untapped(t, P0, "Wastes"), 0);
            assert_eq!(t.zone(prof), Zone::Graveyard(P0), "not yet");
            t.resolve_all();
            let now = t.g.current(prof);
            assert!(t.on_battlefield(now) && now != prof, "a new object");
            assert!(!tapped(t, now) && t.obj_now(now).summoning_sick);
            assert_eq!(t.obj_now(now).controller, P0);
            for c in [bear, ench, shock] {
                assert_eq!(t.zone(c), Zone::Graveyard(P0));
            }
            // From the battlefield it can't be used.
            t.lands(P0, "Swamp", 2);
            refused(t, P0, now, TEXT, &[]);
            // Without {B} it can't be paid for.
            kill(t, now);
            t.advance_to(P1, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            for l in t.named_on_battlefield("Swamp") {
                gone(t, l);
            }
            t.lands(P0, "Wastes", 2);
            refused(t, P0, prof, TEXT, &[]);
            t.lands(P0, "Swamp", 1);
            uses(t, P0, prof, TEXT, &[]);
            t.resolve_all();
            assert!(t.on_battlefield(prof));
            assert_eq!(t.zone(shock), Zone::Exile);
        }),
    ]);
}
