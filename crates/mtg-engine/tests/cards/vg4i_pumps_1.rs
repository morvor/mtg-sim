//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when you attack,
//! cast a spell, cycle a card, expend mana or sacrifice a permanent, and change power and
//! toughness until end of turn (often with a keyword). Each case provokes its trigger, checks
//! exactly what changes and what doesn't, that it's over in the next turn, and gives every
//! qualifier a near miss and every target restriction decoys.

use super::vg3_common::*;
use super::vg4i_common::*;
use mtg_engine::*;

#[test]
fn pumps_whenever_you_attack() {
    cr!("508.1m", "508.3d", "115.1d", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Whenever you attack, target attacking creature gains deathtouch until end of turn.
        // If you've completed a dungeon, that creature also gets +5/+0 and gains first strike
        // and menace until end of turn."
        ("Rilsa Rael, Kingpin", |t, n| {
            cr!("608.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Craw Wurm");
            let other = t.battlefield(P0, "Pillarfield Ox");
            // An opponent's completed dungeon doesn't count.
            t.g.player_mut(P1).dungeons_completed = 1;
            aim(t, b.mine);
            attacks(t, &[b.mine, other], 1);
            offers(
                t,
                &[obj(b.mine), obj(other)],
                &[obj(c), obj(home), obj(b.theirs)],
            );
            is(t, b.mine, (2, 2), &[K::Deathtouch]);
            is(t, other, (2, 4), &[]);
            over(t, b.mine, (2, 2), &[]);
            p1_attacks_quietly(t, b.theirs);
            // The condition is checked as the ability resolves.
            my_next(t);
            aim(t, b.mine);
            attack_n(t, &[b.mine], 1);
            t.g.player_mut(P0).dungeons_completed = 1;
            t.resolve_all();
            is(
                t,
                b.mine,
                (7, 2),
                &[K::Deathtouch, K::FirstStrike, K::Menace],
            );
            is(t, c, (2, 5), &[K::Deathtouch]);
            over(t, b.mine, (2, 2), &[]);
        }),
        // "Whenever you attack, target attacking historic creature gets +1/+1 and gains
        // indestructible until end of turn. (Artifacts, legendaries, and Sagas are historic.)"
        ("Tegan Jovanka", |t, n| {
            cr!("700.6");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let art = t.battlefield(P0, "Bottle Gnomes");
            let home = t.battlefield(P0, "Bottle Gnomes");
            let legend = t.battlefield(P0, "Isamaru, Hound of Konda");
            let saga = t.battlefield(P0, "Summon: Shiva");
            aim(t, art);
            attacks(t, &[art, legend, saga, b.mine], 1);
            offers(
                t,
                &[obj(art), obj(legend), obj(saga)],
                &[obj(b.mine), obj(c), obj(home), obj(b.theirs), obj(b.ring)],
            );
            is(t, art, (2, 4), &[K::Indestructible]);
            are(t, &[(legend, (2, 2)), (saga, (4, 5)), (home, (1, 3))]);
            over(t, art, (1, 3), &[]);
            // Nothing historic attacks: no target.
            my_next(t);
            attacks(t, &[b.mine], 0);
            my_next(t);
            aim(t, legend);
            attacks(t, &[legend], 1);
            is(t, legend, (3, 3), &[K::Indestructible]);
            let theirs = t.battlefield(P1, "Bottle Gnomes");
            p1_attacks_quietly(t, theirs);
        }),
        // "Whenever you attack, target creature you control gets +1/+0 and gains deathtouch
        // until end of turn. Untap it."
        ("Haunted Hellride", |t, n| {
            cr!("701.26b", "301.7a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Craw Wurm");
            tap(t, home);
            aim(t, b.mine);
            attack_n(t, &[b.mine], 1);
            offers(
                t,
                &[obj(b.mine), obj(home)],
                &[obj(c), obj(b.theirs), obj(b.ring)],
            );
            assert!(tapped(t, b.mine), "it attacked");
            t.resolve_all();
            is(t, b.mine, (3, 2), &[K::Deathtouch]);
            assert!(!tapped(t, b.mine) && t.g.is_attacking(b.mine));
            assert!(tapped(t, home), "only the target is untapped");
            is(t, home, (6, 4), &[]);
            over(t, b.mine, (2, 2), &[]);
            p1_attacks_quietly(t, b.theirs);
            // Two attackers, one ability; a creature that stayed home may be the target.
            my_next(t);
            crew(t, c, &[b.mine]);
            let other = t.battlefield(P0, "Pillarfield Ox");
            aim(t, b.mine);
            attacks(t, &[c, other], 1);
            offers(t, &[obj(c), obj(b.mine), obj(other)], &[obj(b.theirs)]);
            is(t, b.mine, (3, 2), &[K::Deathtouch]);
            assert!(!tapped(t, b.mine) && tapped(t, c) && tapped(t, other));
        }),
        // "Whenever you attack, target creature you control gets +1/+0 until end of turn. If
        // that creature is a token, it also gains deathtouch until end of turn."
        ("Hazardroot Herbalist", |t, n| {
            cr!("608.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let tok = makes_tokens(t, P0, "Raise the Alarm");
            aim(t, b.mine);
            attacks(t, &[b.mine], 1);
            offers(
                t,
                &[obj(b.mine), obj(c), obj(tok[0])],
                &[obj(b.theirs), obj(b.ring)],
            );
            are(t, &[(b.mine, (3, 2)), (tok[0], (1, 1)), (c, (1, 4))]);
            over(t, b.mine, (2, 2), &[]);
            p1_attacks_quietly(t, b.theirs);
            my_next(t);
            aim(t, tok[0]);
            attacks(t, &[b.mine, c], 1);
            is(t, tok[0], (2, 1), &[K::Deathtouch]);
            are(t, &[(b.mine, (2, 2)), (tok[1], (1, 1))]);
            over(t, tok[0], (1, 1), &[]);
        }),
    ]);
}

#[test]
fn pumps_whenever_you_cast_a_spell_of_a_kind() {
    cr!("601.2i", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Whenever you cast a Treefolk spell, you may have target creature get +3/-3 until
        // end of turn."
        ("Thorntooth Witch", |t, n| {
            cr!("603.5", "115.1d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            aim(t, wurm);
            t.answer_yes(P0, true);
            cast_n(t, P0, "Bosk Banneret", &[], 1);
            offers(
                t,
                &[obj(wurm), obj(b.mine), obj(b.theirs), obj(c)],
                &[obj(b.ring)],
            );
            t.resolve();
            assert_eq!(t.stack_len(), 1, "it resolves before the spell");
            are(t, &[(wurm, (9, 1)), (b.mine, (2, 2)), (c, (3, 4))]);
            t.resolve_all();
            // Not a Treefolk spell; an opponent's Treefolk spell.
            casts(t, P0, "Grizzly Bears", &[], 0);
            p1_casts(t, "Bosk Banneret", &[], 0);
            assert_eq!(asked_yes(t, P0), 1);
            // Declined. A Treefolk spell needn't be a creature spell: this one is every type.
            aim(t, b.theirs);
            t.answer_yes(P0, false);
            let s = cast_n(t, P0, "Nameless Inversion", &[obj(wurm)], 1);
            t.resolve();
            assert_eq!(asked_yes(t, P0), 2);
            are(t, &[(wurm, (9, 1)), (b.theirs, (3, 3))]);
            counter_it(t, s);
            over(t, wurm, (6, 4), &[]);
        }),
        // "Whenever you cast a blue spell, if Hydro-Man is a creature, he gets +1/+1 until end
        // of turn. At the beginning of your end step, untap Hydro-Man. Until your next turn, he
        // becomes a land and gains "{T}: Add {U}." (He's not a creature during that time.)"
        ("Hydro-Man, Fluid Felon", |t, n| {
            cr!("603.4", "205.1b", "302.6");
            ruling!(
                "Hydro-Man, Fluid Felon",
                "you may tap him for {U}, even if he entered the battlefield this turn."
            );
            ruling!(
                "Hydro-Man, Fluid Felon",
                "The effect of Hydro-Man's last ability ends as your turn begins."
            );
            let c = etb(t, P0, n);
            is(t, c, (2, 2), &[]);
            casts(t, P0, "Merfolk of the Pearl Trident", &[], 1);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Grizzly Bears", &[], 0);
            p1_casts(t, "Merfolk of the Pearl Trident", &[], 0);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Opt", &[], 1);
            is(t, c, (4, 4), &[]);
            // "If Hydro-Man is a creature" is checked again as the ability resolves: in
            // response, he "becomes an enchantment and loses all abilities until a player casts
            // a creature spell".
            let s = t.battlefield(P1, "Soul Sculptor");
            t.lands(P1, "Plains", 2);
            cast_n(t, P0, "Opt", &[], 1);
            act(t, P1, s, "becomes an enchantment", &[obj(c)]).expect("in response");
            t.resolve();
            assert!(!t.obj_now(c).is_creature());
            t.resolve_all();
            casts(t, P0, "Grizzly Bears", &[], 0);
            is(t, c, (4, 4), &[]);
            tap(t, c);
            t.advance_to(P0, Step::End);
            stacked(t, 1, "the end step");
            t.resolve_all();
            assert!(!tapped(t, c), "untapped");
            assert!(!t.obj_now(c).is_creature() && t.obj_now(c).is(CardType::Land));
            // Not a creature: no ability triggers.
            act(t, P0, c, "add {u}", &[]).expect("he entered this turn");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::U), 1);
            t.g.player_mut(P0).mana_pool.empty();
            casts(t, P0, "Opt", &[], 0);
            t.advance_to(P1, Step::PrecombatMain);
            assert!(!t.obj_now(c).is_creature(), "until your next turn");
            casts(t, P0, "Opt", &[], 0);
            t.advance_to(P0, Step::Upkeep);
            is(t, c, (2, 2), &[]);
            assert!(!t.obj_now(c).is(CardType::Land));
            assert!(
                !t.obj_now(c)
                    .chars
                    .abilities
                    .iter()
                    .any(|a| a.text.contains("Add {U}")
                        && matches!(a.kind, AbilityKind::Activated(_)))
            );
            casts(t, P0, "Opt", &[], 1);
            is(t, c, (3, 3), &[]);
        }),
        // "Trample. Whenever you cast a historic spell, Jamie McCrimmon gets +X/+X until end of
        // turn, where X is that spell's mana value. (Artifacts, legendaries, and Sagas are
        // historic.)"
        ("Jamie McCrimmon", |t, n| {
            cr!("700.6", "202.3e", "608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            casts(t, P0, "Mind Stone", &[], 1);
            is(t, c, (4, 4), &[K::Trample]);
            // A {0} artifact: X is 0.
            casts(t, P0, "Memnite", &[], 1);
            is(t, c, (4, 4), &[K::Trample]);
            casts(t, P0, "Isamaru, Hound of Konda", &[], 1);
            is(t, c, (5, 5), &[K::Trample]);
            casts(t, P0, "History of Benalia", &[], 1);
            is(t, c, (8, 8), &[K::Trample]);
            casts(t, P0, "Grizzly Bears", &[], 0);
            p1_casts(t, "Mind Stone", &[], 0);
            is(t, c, (8, 8), &[K::Trample]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (2, 2), &[K::Trample]);
            my_next(t);
            // On the stack X is the number chosen: {X}{X} with X = 2 is 4. The spell is gone as
            // the ability resolves: its last known information.
            t.lands(P0, "Wastes", 4);
            let w = t.hand(P0, "Hangarback Walker");
            let s = t.cast(P0, w).x(2).go();
            stacked(t, 2, "the Walker and the ability");
            counter_it(t, s);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Hangarback Walker"));
            is(t, c, (6, 6), &[K::Trample]);
        }),
        // "Flying. Whenever you cast a noncreature spell or a Dragon spell, this creature gets
        // +2/+0 until end of turn."
        ("Runescale Stormbrood // Chilling Screech", |t, n| {
            let c = t.battlefield(P0, n);
            is(t, c, (2, 4), &[K::Flying]);
            casts(t, P0, "Mind Stone", &[], 1);
            is(t, c, (4, 4), &[K::Flying]);
            casts(t, P0, "Dragon Hatchling", &[], 1);
            is(t, c, (6, 4), &[K::Flying]);
            casts(t, P0, "Grizzly Bears", &[], 0);
            p1_casts(t, "Mind Stone", &[], 0);
            p1_casts(t, "Dragon Hatchling", &[], 0);
            is(t, c, (6, 4), &[K::Flying]);
            over(t, c, (2, 4), &[K::Flying]);
            // Cast as an Omen it's an instant spell; as a creature, a Dragon spell.
            my_next(t);
            t.lands(P0, "Island", 2);
            let o = t.hand(P0, n);
            let target = cast_n(t, P0, "Opt", &[], 1);
            t.resolve();
            let s = cast_card_as(t, P0, o, CastMethod::Half(1), &[obj(target)], 1);
            assert!(!t.obj_now(s).is_creature());
            t.resolve_all();
            is(t, c, (6, 4), &[K::Flying]);
            assert!(t.in_graveyard(P0, "Opt"), "countered");
            assert_eq!(
                t.hand_size(P0),
                1,
                "no card from Opt (one from the draw step)"
            );
            casts(t, P0, n, &[], 1);
            is(t, c, (8, 4), &[K::Flying]);
        }),
        // "Whenever you cast a noncreature spell, creatures you control get +1/+0 until end of
        // turn."
        ("Winter, Team Player", |t, n| {
            cr!("611.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let land = t.battlefield(P0, "Mishra's Factory");
            casts(t, P0, "Opt", &[], 1);
            are(t, &[(c, (4, 3)), (b.mine, (3, 2)), (b.theirs, (3, 3))]);
            // An artifact creature spell isn't a noncreature spell.
            let later = casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Opt", &[], 0);
            are(t, &[(later, (1, 1)), (b.mine, (3, 2))]);
            casts(t, P0, "Mind Stone", &[], 1);
            are(t, &[(later, (2, 1)), (b.mine, (4, 2)), (c, (5, 3))]);
            wakes_unchanged(t, land);
            over(t, b.mine, (2, 2), &[]);
            are(t, &[(c, (3, 3)), (later, (1, 1))]);
        }),
        // "Whenever you cast a noncreature spell, target creature gets +2/+0 and gains menace
        // until end of turn."
        ("The Immortal Weapons", |t, n| {
            cr!("115.1d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            aim(t, b.theirs);
            casts(t, P0, "Opt", &[], 1);
            offers(t, &[obj(c), obj(b.mine), obj(b.theirs)], &[obj(b.ring)]);
            is(t, b.theirs, (5, 3), &[K::Menace]);
            are(t, &[(c, (4, 4)), (b.mine, (2, 2))]);
            casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Opt", &[], 0);
            is(t, b.theirs, (5, 3), &[K::Menace]);
            over(t, b.theirs, (3, 3), &[]);
        }),
        // "Whenever you cast a noncreature spell, target creature gets +X/+0 until end of turn,
        // where X is that spell's mana value."
        ("Livaan, Cultist of Tiamat", |t, n| {
            cr!("115.1d", "202.3e", "608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            aim(t, b.theirs);
            casts(t, P0, "Divination", &[], 1);
            offers(t, &[obj(c), obj(b.mine), obj(b.theirs)], &[obj(b.ring)]);
            are(t, &[(b.theirs, (6, 3)), (b.mine, (2, 2)), (c, (1, 3))]);
            casts(t, P0, "Hill Giant", &[], 0);
            p1_casts(t, "Divination", &[], 0);
            are(t, &[(b.theirs, (6, 3))]);
            // A {0} artifact: X is 0.
            aim(t, b.mine);
            casts(t, P0, "Tormod's Crypt", &[], 1);
            is(t, b.mine, (2, 2), &[]);
            // {X}{R} with X = 4 has mana value 5 on the stack.
            t.lands(P0, "Wastes", 4);
            let blaze = pay(t, P0, "Blaze");
            t.answer_targets(P0, &[pl(P1)]);
            aim(t, b.mine);
            t.cast(P0, blaze).x(4).go();
            stacked(t, 2, "Blaze and the ability");
            t.resolve_all();
            assert_eq!(t.life(P1), 16);
            are(t, &[(b.mine, (7, 2)), (b.theirs, (6, 3))]);
            over(t, b.theirs, (3, 3), &[]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Whenever you cast a noncreature spell, you may pay {1}. If you do, Moku gets +2/+1
        // and creatures you control gain haste until end of turn."
        ("Moku, Meandering Drummer", |t, n| {
            cr!("118.12", "603.5", "611.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            tap(t, b.ring);
            // Declined with the mana available.
            let w = t.battlefield(P0, "Wastes");
            // P1 could pay {1} too.
            t.battlefield(P1, "Wastes");
            t.answer_yes(P0, false);
            casts(t, P0, "Opt", &[], 1);
            assert_eq!(asked_yes(t, P0), 1);
            assert!(!tapped(t, w));
            are(t, &[(c, (2, 2)), (b.mine, (2, 2))]);
            t.answer_yes(P0, true);
            casts(t, P0, "Opt", &[], 1);
            assert!(tapped(t, w), "{{1}} was paid");
            is(t, c, (4, 3), &[K::Haste]);
            is(t, b.mine, (2, 2), &[K::Haste]);
            is(t, b.theirs, (3, 3), &[]);
            assert!(!kw(t, b.ring, K::Haste), "it isn't a creature");
            assert_eq!(asked_yes(t, P1), 0);
            // Creatures entering later aren't affected; a creature spell; an opponent's spell.
            t.battlefield(P0, "Wastes");
            let later = casts(t, P0, "Memnite", &[], 0);
            is(t, later, (1, 1), &[]);
            p1_casts(t, "Opt", &[], 0);
            over(t, c, (2, 2), &[]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Flying. Whenever you cast a spell during an opponent's turn, up to one target
        // creature an opponent controls gets -1/-1 until end of turn."
        ("Dream Spoilers", |t, n| {
            cr!("102.1", "115.6");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P2, "Craw Wurm");
            let rock = t.battlefield(P1, "Sol Ring");
            // Your own turn; an opponent's spell in their turn.
            casts(t, P0, "Opt", &[], 0);
            t.advance_to(P1, Step::PrecombatMain);
            casts(t, P1, "Opt", &[], 0);
            aim(t, wurm);
            casts(t, P0, "Opt", &[], 1);
            offers_n(
                t,
                (0, 1),
                &[obj(wurm), obj(b.theirs)],
                &[obj(b.mine), obj(c), obj(b.ring), obj(rock)],
            );
            are(t, &[(wurm, (5, 3)), (b.theirs, (3, 3))]);
            t.answer_targets(P0, &[]);
            casts(t, P0, "Opt", &[], 1);
            are(t, &[(wurm, (5, 3)), (b.theirs, (3, 3))]);
            t.advance_to(P2, Step::PrecombatMain);
            is(t, wurm, (6, 4), &[]);
            aim(t, b.theirs);
            casts(t, P0, "Opt", &[], 1);
            are(t, &[(wurm, (6, 4)), (b.theirs, (2, 2))]);
            is(t, c, (2, 2), &[K::Flying]);
        }),
    ]);
}

#[test]
fn pumps_whenever_you_cast_an_instant_or_sorcery() {
    cr!("601.2i", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Ward {2}. Repartee — Whenever you cast an instant or sorcery spell that targets a
        // creature, this creature gets +1/+0 and gains lifelink until end of turn."
        ("Inkshape Demonstrator", |t, n| {
            cr!("109.2", "115.9b", "405.5");
            ruling!(
                "Inkshape Demonstrator",
                "A repartee ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack."
            );
            ruling!(
                "Inkshape Demonstrator",
                "As long as that spell targeted one or more creatures when it was cast, the repartee ability will trigger and later resolve."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            let theirs = obj(b.theirs);
            cast_n(t, P0, "Shock", &[theirs], 1);
            t.resolve();
            assert_eq!((t.stack_len(), damage(t, b.theirs)), (1, 0));
            is(t, c, (4, 4), &[K::Lifelink]);
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 2);
            // Targeting a player or a card in a graveyard; an Aura spell; an instant with no
            // target; an opponent's instant.
            casts(t, P0, "Shock", &[pl(P1)], 0);
            let dead = t.graveyard(P0, "Craw Wurm");
            casts(t, P0, "Raise Dead", &[obj(dead)], 0);
            casts(t, P0, "Pacifism", &[theirs], 0);
            casts(t, P0, "Opt", &[], 0);
            p1_casts(t, "Giant Growth", &[theirs], 0);
            is(t, c, (4, 4), &[K::Lifelink]);
            over(t, c, (3, 4), &[]);
            // A sorcery, countered; the creature is gone before the ability resolves.
            my_next(t);
            let s = cast_n(t, P0, "Act of Treason", &[theirs], 1);
            counter_it(t, s);
            moves(t, b.theirs, Zone::Exile);
            is(t, c, (4, 4), &[K::Lifelink]);
        }),
        // "Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until
        // end of turn. If five or more mana was spent to cast that spell, this creature also
        // gains double strike until end of turn."
        ("Expressive Firedancer", |t, n| {
            cr!("608.2c", "601.2h");
            ruling!(
                "Expressive Firedancer",
                "An opus ability resolves before the spell that caused it to trigger."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            casts(t, P0, "Concentrate", &[], 1);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Fire Elemental", &[], 0);
            p1_casts(t, "Lava Axe", &[pl(P0)], 0);
            is(t, c, (3, 3), &[]);
            // Five mana.
            cast_n(t, P0, "Lava Axe", &[pl(P1)], 1);
            t.resolve();
            assert_eq!((t.stack_len(), t.life(P1)), (1, 20));
            is(t, c, (4, 4), &[K::DoubleStrike]);
            is(t, b.mine, (2, 2), &[]);
            t.resolve_all();
            assert_eq!(t.life(P1), 15);
            over(t, c, (2, 2), &[]);
            // Mana value 5, but four mana was spent. The spell is countered first.
            my_next(t);
            t.battlefield(P0, "Goblin Electromancer");
            let s = cast_n(t, P0, "Lava Axe", &[pl(P1)], 1);
            counter_it(t, s);
            t.resolve_all();
            is(t, c, (3, 3), &[]);
            assert_eq!(t.life(P1), 15);
            // An instant.
            casts(t, P0, "Opt", &[], 1);
            is(t, c, (4, 4), &[]);
        }),
        // "Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until
        // end of turn. If five or more mana was spent to cast that spell, this creature gets
        // +2/+2 until end of turn instead."
        ("Deluge Virtuoso", |t, n| {
            cr!("608.2c", "601.2h");
            ruling!(
                "Deluge Virtuoso",
                "It resolves even if that spell is countered or otherwise leaves the stack."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            casts(t, P0, "Concentrate", &[], 1);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Fire Elemental", &[], 0);
            p1_casts(t, "Lava Axe", &[pl(P0)], 0);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Lava Axe", &[pl(P1)], 1);
            are(t, &[(c, (5, 5)), (b.mine, (2, 2))]);
            over(t, c, (2, 2), &[]);
            my_next(t);
            let s = cast_n(t, P0, "Lava Axe", &[pl(P1)], 1);
            counter_it(t, s);
            t.resolve_all();
            is(t, c, (4, 4), &[]);
            t.battlefield(P0, "Goblin Electromancer");
            casts(t, P0, "Lava Axe", &[pl(P1)], 1);
            is(t, c, (5, 5), &[]);
            // An instant.
            casts(t, P0, "Opt", &[], 1);
            is(t, c, (6, 6), &[]);
        }),
        // "Whenever you cast your first instant or sorcery spell each turn, this creature gets
        // +2/+0 until end of turn."
        ("Aquatic Alchemist // Bubble Up", |t, n| {
            cr!("603.2");
            ruling!(
                "Aquatic Alchemist // Bubble Up",
                "When casting a spell as an Adventure, use the alternative characteristics and ignore all of the card’s normal characteristics."
            );
            let c = t.battlefield(P0, n);
            casts(t, P0, "Grizzly Bears", &[], 0);
            p1_casts(t, "Opt", &[], 0);
            casts(t, P0, "Opt", &[], 1);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Divination", &[], 0);
            is(t, c, (3, 3), &[]);
            // The opponent's turn is another turn.
            t.advance_to(P1, Step::PrecombatMain);
            is(t, c, (1, 3), &[]);
            casts(t, P0, "Opt", &[], 1);
            is(t, c, (3, 3), &[]);
            casts(t, P0, "Opt", &[], 0);
            // Bubble Up is a sorcery spell; cast as a creature it isn't.
            my_next(t);
            casts(t, P0, n, &[], 0);
            let a = t.hand(P0, n);
            t.lands(P0, "Island", 3);
            let opt = t.graveyard(P0, "Shock");
            cast_card_as(t, P0, a, CastMethod::Half(1), &[obj(opt)], 2);
            t.resolve_all();
            is(t, c, (3, 3), &[]);
            assert_eq!(t.g.current(opt), top(t, P0));
            // The first one was cast before it entered.
            let mut t = TestGame::new(2);
            casts(&mut t, P0, "Opt", &[], 0);
            let c = t.battlefield(P0, n);
            casts(&mut t, P0, "Opt", &[], 0);
            is(&t, c, (1, 3), &[]);
        }),
    ]);
}

#[test]
fn pumps_whenever_you_cycle_expend_or_sacrifice() {
    cr!("603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "First strike. Whenever you cycle a card, this creature gets +2/+0 until end of turn."
        ("Prickly Marmoset", |t, n| {
            cr!("702.29f");
            ruling!(
                "Prickly Marmoset",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            ruling!(
                "Prickly Marmoset",
                "This also means that if either ability is countered (with Disallow, for example), the other ability will still resolve."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            cycle(t, "Drifting Meadow", &["Wastes", "Wastes"]);
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            is(t, c, (4, 3), &[K::FirstStrike]);
            assert_eq!((t.hand_size(P0), t.stack_len()), (0, 1), "before you draw");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            discards_plainly(t, "Drifting Meadow");
            t.lands(P1, "Wastes", 2);
            let theirs = t.hand(P1, "Drifting Meadow");
            act(t, P1, theirs, "cycling", &[]).expect("cycling");
            stacked(t, 1, "an opponent cycled a card");
            t.resolve_all();
            is(t, c, (4, 3), &[K::FirstStrike]);
            // Typecycling is cycling. The cycling ability is countered.
            t.library_top(P0, "Mountain");
            cycle(t, "Oliphaunt", &["Wastes"]);
            assert_eq!(t.stack_len(), 2);
            let cycling = t.g.stack[0];
            counter_it(t, cycling);
            t.resolve_all();
            is(t, c, (6, 3), &[K::FirstStrike]);
            is(t, b.mine, (2, 2), &[]);
            assert_eq!(t.hand_size(P0), 1, "no Mountain");
            over(t, c, (2, 3), &[K::FirstStrike]);
        }),
        // "Trample. Whenever you expend 4, target creature you control gets +1/+1 and gains
        // trample until end of turn. (You expend 4 as you spend your fourth total mana to cast
        // spells during a turn.)"
        ("Roughshod Duo", |t, n| {
            cr!("700.14", "115.1d");
            ruling!(
                "Roughshod Duo",
                "It won’t trigger again if you spend another four mana to cast spells later in the turn."
            );
            ruling!(
                "Roughshod Duo",
                "that ability will trigger the next time you spend at least one mana to cast a spell this turn."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            p1_casts(t, "Craw Wurm", &[], 0);
            // Three mana; mana spent on an ability doesn't count; then the fourth.
            casts(t, P0, "Centaur Courser", &[], 0);
            let stone = t.battlefield(P0, "Mind Stone");
            t.lands(P0, "Wastes", 1);
            act(t, P0, stone, "draw a card", &[]).expect("the Mind Stone's ability");
            stacked(t, 1, "mana spent to activate an ability");
            t.resolve_all();
            aim(t, b.mine);
            casts(t, P0, "Opt", &[], 1);
            offers(t, &[obj(b.mine), obj(c)], &[obj(b.theirs), obj(b.ring)]);
            is(t, b.mine, (3, 3), &[K::Trample]);
            is(t, c, (3, 2), &[K::Trample]);
            casts(t, P0, "Craw Wurm", &[], 0);
            over(t, b.mine, (2, 2), &[]);
            // Six mana at once, in another turn.
            my_next(t);
            aim(t, c);
            casts(t, P0, "Craw Wurm", &[], 1);
            is(t, c, (4, 3), &[K::Trample]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Whenever you sacrifice another permanent, creatures you control get +1/+0 until end
        // of turn."
        ("Zhao, Ruthless Admiral", |t, n| {
            cr!("701.21a", "611.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            // A permanent that isn't a creature.
            let land = t.battlefield(P0, "Forest");
            let factory = t.battlefield(P0, "Mishra's Factory");
            sacs(t, P0, land, 1);
            are(t, &[(c, (4, 4)), (b.mine, (3, 2)), (b.theirs, (3, 3))]);
            wakes_unchanged(t, factory);
            let later = t.battlefield(P0, "Hill Giant");
            is(t, later, (3, 3), &[]);
            let gnomes = t.battlefield(P0, "Bottle Gnomes");
            sacs(t, P0, gnomes, 1);
            are(t, &[(c, (5, 4)), (b.mine, (4, 2)), (later, (4, 3))]);
            // Destroyed; an opponent's sacrifice; Zhao himself.
            let g = t.battlefield(P0, "Bottle Gnomes");
            dying(t, g, 0);
            let g = t.battlefield(P1, "Bottle Gnomes");
            sacs(t, P1, g, 0);
            sacs(t, P0, c, 0);
            are(t, &[(b.mine, (4, 2)), (later, (4, 3))]);
            over(t, b.mine, (2, 2), &[]);
        }),
    ]);
}
