//! Structure-coverage tests (item `verified-gap-5`): static abilities about +1/+1 or -1/-1
//! counters — permanents that enter with a counted number of them or if a condition holds
//! (kicked, adamant), keywords of creatures with them, abilities that put them on the
//! creatures they're granted to, and costs they reduce — each alone keeping a round-trip
//! card from being verified. Each case checks what's counted or affected with a decoy for
//! every qualifier, both sides of every condition, and that a granted ability ends with its
//! source.

use super::vg5_p1p1_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::soulbond::partner;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

use KeywordKind as K;

/// The number of activated abilities of `id`.
fn acts(t: &mut TestGame, id: ObjectId) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .count()
}

/// Asserts that `id` has exactly `n` +1/+1 counters and this power and toughness, and that
/// another creature entering with it on the battlefield has none.
fn has_n(t: &mut TestGame, id: ObjectId, n: u32, want: (i32, i32)) {
    assert_eq!((plus(t, id), pt(t, id)), (n, want));
    trial(t, |t| {
        let c = t.enter(P0, "Grizzly Bears");
        assert_eq!((plus(t, c), pt(t, c)), (0, (2, 2)), "only this creature");
    });
}

#[test]
fn creatures_that_enter_with_counted_counters() {
    cr!("107.3g", "109.5", "122.1a", "122.6", "202.3e", "601.2h", "614.1c", "700.4");
    cases(&[
        // "This creature enters with a +1/+1 counter on it for each Gate you control."
        ("Gatekeeper Gargoyle", |t, n| {
            t.lands(P0, "Azorius Guildgate", 2);
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Azorius Guildgate");
            t.graveyard(P0, "Azorius Guildgate");
            let c = t.enter(P0, n);
            has_n(t, c, 2, (5, 5));
            *t = TestGame::new(2);
            let c = t.enter(P0, n);
            has_n(t, c, 0, (3, 3));
        }),
        // "This creature enters with a number of +1/+1 counters on it equal to the number of
        // creatures that died this turn."
        ("Bone Devourer", |t, n| {
            let b = board(t);
            let exiled = t.battlefield(P0, "Craw Wurm");
            let discarded = t.hand(P0, "Craw Wurm");
            for c in [b.mine, b.other, b.theirs, b.rock] {
                kill(t, c);
            }
            t.g.move_object(exiled, Zone::Exile, MoveCause::Effect, None);
            t.g.move_object(discarded, Zone::Graveyard(P0), MoveCause::Effect, None);
            let c = t.enter(P0, n);
            has_n(t, c, 3, (5, 5));
            // Next turn, only those that died that turn.
            after_turn(t);
            let c = t.enter(P0, n);
            has_n(t, c, 0, (2, 2));
            let one = t.battlefield(P1, "Grizzly Bears");
            kill(t, one);
            let c = t.enter(P0, n);
            has_n(t, c, 1, (3, 3));
            // "When this creature dies, you draw X cards and you lose X life, where X is the
            // number of +1/+1 counters on it."
            let before = (t.hand_size(P0), t.life(P0));
            let another = t.battlefield(P0, "Grizzly Bears");
            kill(t, another);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.life(P0)), before, "another creature");
            kill(t, c);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.life(P0)), (before.0 + 1, before.1 - 1));
        }),
        // "This creature enters with a number of +1/+1 counters on it equal to the number of
        // land cards in all graveyards."
        ("Centaur Vinecrasher", |t, n| {
            board(t); // a creature card in each graveyard
            t.battlefield(P0, "Forest");
            t.hand(P0, "Forest");
            t.exile(P0, "Forest");
            let c = t.enter(P0, n);
            has_n(t, c, 0, (1, 1));
            t.graveyard(P0, "Forest");
            t.graveyard(P0, "Dryad Arbor");
            t.graveyard(P1, "Azorius Guildgate");
            let c = t.enter(P0, n);
            has_n(t, c, 3, (4, 4));
        }),
        // "This creature enters with two +1/+1 counters on it for each other nontoken Human
        // you control."
        ("Hamlet Vanguard", |t, n| {
            human_tokens(t, P0);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Glory Seeker");
            let c = t.enter(P0, n);
            has_n(t, c, 0, (1, 1));
            // The first Vanguard and a Glory Seeker are other nontoken Humans.
            t.battlefield(P0, "Glory Seeker");
            let c = t.enter(P0, n);
            has_n(t, c, 4, (5, 5));
        }),
        // "This creature enters with X +1/+1 counters on it, where X is the number of tapped
        // lands on the battlefield."
        ("Ignition Team", |t, n| {
            let b = board(t);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Island");
            for p in [P0, P1] {
                let l = t.battlefield(p, "Wastes");
                t.g.tap(l);
            }
            t.g.tap(b.mine);
            t.g.tap(b.rock);
            let c = t.enter(P0, n);
            has_n(t, c, 2, (2, 2));
            // The lands tapped to cast it count.
            let c = cast_resolve(t, P0, n, &[]);
            let tapped_lands =
                t.g.permanents()
                    .filter(|o| o.chars.is_land() && o.tapped)
                    .count();
            assert_eq!(tapped_lands, 9, "the two and its {{5}}{{R}}{{R}}");
            has_n(t, c, 9, (9, 9));
        }),
        // "This creature enters with X +1/+1 counters on it, where X is the total mana value
        // of instant and sorcery cards in your graveyard."
        ("Inferno Project", |t, n| {
            t.graveyard(P0, "Lightning Bolt"); // 1
            t.graveyard(P0, "Divination"); // 3
            t.graveyard(P0, "Blaze"); // {X}{R}: 1
            t.graveyard(P0, "Craw Wurm");
            t.graveyard(P0, "Propaganda");
            t.graveyard(P0, "Voltaic Key");
            t.graveyard(P1, "Divination");
            t.hand(P0, "Divination");
            let c = t.enter(P0, n);
            has_n(t, c, 5, (5, 5));
        }),
    ]);
}

/// A creature "if at least three [color] mana was spent to cast this spell, this creature
/// enters with a +1/+1 counter on it" (adamant): `main` makes its color, `off` another.
fn adamant(t: &mut TestGame, n: &str, main: &str, off: &str, want: (i32, i32)) {
    let cost = lands_for(n).len();
    let up = (want.0 + 1, want.1 + 1);
    for (mains, offs, counters) in [
        (3, 0, 1),
        (cost, 0, 1),
        (2, 0, 0),
        // Three mana of one color, but not that one.
        (1, 3, 0),
    ] {
        *t = TestGame::new(2);
        t.lands(P0, main, mains);
        t.lands(P0, off, offs);
        t.lands(P0, "Wastes", cost - mains - offs);
        let c = t.hand(P0, n);
        t.cast(P0, c).go();
        assert_eq!(untapped_lands(t, P0), 0, "all of it is spent");
        t.resolve_all();
        assert!(t.on_battlefield(c));
        let want = if counters == 1 { up } else { want };
        assert_eq!(
            (plus(t, c), pt(t, c)),
            (counters, want),
            "{mains} {main}, {offs} {off}"
        );
    }
    // Not cast at all.
    let c = t.enter(P0, n);
    has_n(t, c, 0, want);
}

#[test]
fn creatures_that_enter_with_counters_if_cast_so() {
    cr!("122.1a", "122.6", "601.2h", "614.1c", "702.33a", "702.33d", "702.36b");
    cases(&[
        // "Kicker {3}{B} / If this creature was kicked, it enters with two +1/+1 counters on
        // it and with fear."
        ("Duskwalker", |t, n| {
            for kicked in [true, false] {
                *t = TestGame::new(2);
                let green = t.battlefield(P1, "Grizzly Bears");
                let black = t.battlefield(P1, "Walking Corpse");
                let artifact = t.battlefield(P1, "Memnite");
                t.lands(P0, "Swamp", 2);
                t.lands(P0, "Wastes", 3);
                let c = t.hand(P0, n);
                t.cast(P0, c).kicked(kicked).go();
                assert_eq!(untapped_lands(t, P0), if kicked { 0 } else { 4 });
                t.resolve_all();
                let want = if kicked { (2, (3, 3)) } else { (0, (1, 1)) };
                has_n(t, c, want.0, want.1);
                assert_eq!(kw(t, c, K::Fear), kicked);
                next_main(t, P0);
                assert_eq!(kw(t, c, K::Fear), kicked, "not only that turn");
                let c = t.g.current(c);
                declared(t, &[c]);
                assert_eq!(t.g.can_block(green, c), !kicked);
                assert!(t.g.can_block(black, c) && t.g.can_block(artifact, c));
            }
            *t = TestGame::new(2);
            ruling!(
                "Duskwalker",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            let c = t.enter(P0, n);
            has_n(t, c, 0, (1, 1));
            assert!(!kw(t, c, K::Fear));
        }),
        // "Menace / Adamant — If at least three black mana was spent to cast this spell, this
        // creature enters with a +1/+1 counter on it."
        ("Locthwain Paladin", |t, n| {
            adamant(t, n, "Swamp", "Island", (3, 2))
        }),
        // "Flying / Adamant — If at least three blue mana was spent to cast this spell, ..."
        ("Vantress Paladin", |t, n| {
            adamant(t, n, "Island", "Mountain", (2, 2))
        }),
        // "Adamant — If at least three green mana was spent to cast this spell, ... / This
        // creature can't be blocked by creatures with power 2 or less."
        ("Garenbrig Paladin", |t, n| {
            adamant(t, n, "Forest", "Swamp", (4, 4));
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let [two, three] = ["Grizzly Bears", "Hill Giant"].map(|m| t.battlefield(P1, m));
            declared(t, &[c]);
            assert!(!t.g.can_block(two, c) && t.g.can_block(three, c));
        }),
        // "Haste / Adamant — If at least three red mana was spent to cast this spell, ..."
        ("Embereth Paladin", |t, n| {
            adamant(t, n, "Mountain", "Plains", (4, 1))
        }),
    ]);
}

/// "Each [other] creature you control with a +1/+1 counter on it has [keyword]": `name`'s
/// ability, checked on one with a counter and decoys, as counters come and go, on `name`
/// itself, and after `name` leaves.
fn countered_have(t: &mut TestGame, name: &str, k: KeywordKind, other: bool) {
    let src = t.battlefield(P0, name);
    let printed = t.obj_now(src).chars.keyword_count(k);
    let c = t.battlefield(P0, "Grizzly Bears");
    let plain = t.battlefield(P0, "Grizzly Bears");
    let wrong = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let rock = t.battlefield(P0, "Voltaic Key");
    assert!(!kw(t, c, k), "no counter yet");
    put(t, c, "+1/+1", 1);
    put(t, wrong, "-1/-1", 1);
    put(t, theirs, "+1/+1", 1);
    put(t, rock, "+1/+1", 1);
    works(t, c, &[k]);
    assert!(!kw(t, plain, k), "no counter");
    assert!(!kw(t, wrong, k), "another kind of counter");
    assert!(!kw(t, theirs, k), "an opponent's creature");
    assert!(!kw(t, rock, k), "not a creature");
    // `name` itself: another instance of the keyword, unless it says "other".
    t.g.recompute();
    assert_eq!(t.obj_now(src).chars.keyword_count(k), printed);
    put(t, src, "+1/+1", 2);
    assert_eq!(
        t.obj_now(src).chars.keyword_count(k),
        printed + usize::from(!other)
    );
    t.g.remove_counters(obj(c), "+1/+1", 1);
    assert!(!kw(t, c, k), "the counter is gone");
    put(t, c, "+1/+1", 1);
    assert!(kw(t, c, k));
    kill(t, src);
    assert!(!t.on_battlefield(src) && !kw(t, c, k), "{name} is gone");
}

#[test]
fn creatures_with_counters_have_keywords() {
    cr!(
        "109.5", "122.1a", "604.1", "611.3a", "613.1f", "702.2b", "702.10b", "702.12b", "702.15b",
        "702.20b"
    );
    cases(&[
        // "Each creature you control with a +1/+1 counter on it has deathtouch."
        ("Mer-Ek Nightblade", |t, n| {
            ruling!(
                "Mer-Ek Nightblade",
                "any +1/+1 counter on the creature will count"
            );
            countered_have(t, n, K::Deathtouch, false);
            // It kills what it damages.
            t.battlefield(P0, n);
            let c = t.battlefield(P0, "Grizzly Bears");
            put(t, c, "+1/+1", 1);
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            hit(t, c, obj(big), 1);
            assert!(!t.on_battlefield(big));
        }),
        // "Each creature you control with a +1/+1 counter on it has lifelink."
        ("Abzan Battle Priest", |t, n| {
            ruling!(
                "Abzan Battle Priest",
                "any +1/+1 counter on the creature will count"
            );
            countered_have(t, n, K::Lifelink, false);
            t.battlefield(P0, n);
            let c = t.battlefield(P0, "Grizzly Bears");
            put(t, c, "+1/+1", 1);
            hit(t, c, pl(P1), 3);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
        }),
        // "This creature enters prepared. / Each creature you control with a +1/+1 counter on
        // it has vigilance."
        ("Vigorbloom Vanguard // Seed Suture", |t, n| {
            countered_have(t, n, K::Vigilance, false);
            t.battlefield(P0, n);
            let c = t.battlefield(P0, "Grizzly Bears");
            let plain = t.battlefield(P0, "Grizzly Bears");
            put(t, c, "+1/+1", 1);
            declared(t, &[c, plain]);
            assert!(t.g.is_attacking(c) && t.g.is_attacking(plain));
            assert!(!tapped(t, c) && tapped(t, plain));
        }),
        // "Deathtouch / Each other creature you control with a +1/+1 counter on it has
        // deathtouch."
        ("Bushmaster, Coiled Henchman", |t, n| {
            countered_have(t, n, K::Deathtouch, true)
        }),
        // "First strike, haste / Unleash / Each other creature you control with a +1/+1
        // counter on it has haste."
        ("Exava, Rakdos Blood Witch", |t, n| {
            countered_have(t, n, K::Haste, true);
            t.battlefield(P0, n);
            let c = t.battlefield_sick(P0, "Grizzly Bears");
            t.g.recompute();
            assert!(!t.g.can_attack(c));
            put(t, c, "+1/+1", 1);
            assert!(t.g.can_attack(c));
        }),
        // "As long as Vadmir has four or more +1/+1 counters on it, it has menace and
        // lifelink."
        ("Vadmir, New Blood", |t, n| {
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            put(t, b, "+1/+1", 4);
            put(t, v, "+1/+1", 3);
            put(t, v, "charge", 4);
            assert!(!kw(t, v, K::Menace) && !kw(t, v, K::Lifelink), "three");
            put(t, v, "+1/+1", 1);
            works(t, v, &[K::Menace, K::Lifelink]);
            put(t, v, "+1/+1", 1);
            assert!(kw(t, v, K::Menace) && kw(t, v, K::Lifelink), "or more");
            assert!(!kw(t, b, K::Menace) && !kw(t, b, K::Lifelink));
            t.g.remove_counters(obj(v), "+1/+1", 2);
            assert!(!kw(t, v, K::Menace) && !kw(t, v, K::Lifelink));
        }),
        // "As long as this creature has ten or more +1/+1 counters on it, it has
        // indestructible."
        ("Voice of the Blessed", |t, n| {
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            put(t, b, "+1/+1", 10);
            // Flying and vigilance at four.
            put(t, v, "+1/+1", 3);
            assert!(!kw(t, v, K::Flying) && !kw(t, v, K::Vigilance));
            put(t, v, "+1/+1", 1);
            works(t, v, &[K::Flying, K::Vigilance]);
            assert!(!kw(t, b, K::Flying) && !kw(t, b, K::Vigilance));
            put(t, v, "+1/+1", 5);
            put(t, v, "charge", 10);
            assert!(!kw(t, v, K::Indestructible), "nine");
            put(t, v, "+1/+1", 1);
            assert!(kw(t, v, K::Indestructible) && !kw(t, b, K::Indestructible));
            kill(t, v);
            assert!(t.on_battlefield(v));
            put(t, v, "+1/+1", 1);
            assert!(kw(t, v, K::Indestructible), "or more");
            t.g.remove_counters(obj(v), "+1/+1", 2);
            assert!(!kw(t, v, K::Indestructible));
            kill(t, v);
            assert!(!t.on_battlefield(v));
        }),
        // "As long as you've put one or more +1/+1 counters on Beast this turn, he has
        // flying."
        ("Beast, Erudite Aerialist", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(!kw(t, c, K::Flying));
            // On another creature, another kind of counter, and an opponent's counter.
            cast_resolve(t, P0, "Battlegrowth", &[obj(b)]);
            cast_resolve(t, P0, "Scar", &[obj(c)]);
            cast_resolve(t, P1, "Battlegrowth", &[obj(c)]);
            assert_eq!(plus(t, b), 1);
            assert!(!kw(t, c, K::Flying) && !kw(t, b, K::Flying));
            cast_resolve(t, P0, "Battlegrowth", &[obj(c)]);
            works(t, c, &[K::Flying]);
            assert!(!kw(t, b, K::Flying));
            // Even after the counters are gone, but only this turn.
            let left = plus(t, c);
            t.g.remove_counters(obj(c), "+1/+1", left);
            assert!(kw(t, c, K::Flying));
            put(t, c, "charge", 1);
            after_turn(t);
            assert!(!kw(t, c, K::Flying), "this turn");
            cast_resolve(t, P0, "Battlegrowth", &[obj(c)]);
            assert!(kw(t, c, K::Flying), "in another turn");
            next_main(t, P0);
            assert_eq!(plus(t, c), 1);
            assert!(!kw(t, c, K::Flying));
        }),
    ]);
}

#[test]
fn granted_abilities_that_put_counters() {
    cr!(
        "109.5", "113.10", "122.1a", "303.4e", "602.1a", "602.5a", "603.2", "603.2e", "611.3a",
        "613.1f", "702.19b", "702.95a", "702.95e", "717.2a", "903.3"
    );
    cases(&[
        // "Soulbond / As long as Thundering Mightmare is paired with another creature, each
        // of those creatures has "Whenever an opponent casts a spell, put a +1/+1 counter on
        // this creature.""
        ("Thundering Mightmare", |t, n| {
            for pair in [true, false] {
                *t = TestGame::new(2);
                let b = board(t);
                let m = t.enter(P0, n);
                t.settle();
                let with = [obj(b.mine)];
                t.answer_choose(P0, if pair { &with } else { &[] });
                t.resolve_all();
                assert_eq!(partner(&t.g, m).is_some(), pair);
                cast_resolve(t, P0, "Shock", &[pl(P1)]);
                assert_eq!((plus(t, m), plus(t, b.mine)), (0, 0), "an opponent");
                cast_resolve(t, P1, "Shock", &[pl(P1)]);
                let want = u32::from(pair);
                assert_eq!((plus(t, m), plus(t, b.mine)), (want, want));
                assert_eq!((plus(t, b.other), plus(t, b.theirs)), (0, 0));
                if pair {
                    kill(t, b.mine);
                    cast_resolve(t, P1, "Shock", &[pl(P1)]);
                    assert_eq!(plus(t, m), 1, "no longer paired");
                }
            }
        }),
        // "Commander creatures you own have "{2}, Sacrifice an artifact: Put a +1/+1 counter
        // on this creature and draw a card.""
        ("Clan Crafter", |t, n| {
            let b = board(t);
            let cc = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Isamaru, Hound of Konda");
            let second = t.battlefield(P0, "Barktooth Warbeard");
            let lent = t.battlefield(P0, "Yargle, Glutton of Urborg");
            let theirs = t.battlefield(P1, "Gerrard Capashen");
            for c in [cc, mine, second, lent, theirs] {
                t.g.objects[c.0 as usize].is_commander = true;
            }
            let mc = t.battlefield(P1, "Mind Control");
            t.g.attach(mc, obj(lent));
            ruling!("Clan Crafter", "each of them will have that ability");
            ruling!(
                "Clan Crafter",
                "a Background won't usually be counted or included for that effect"
            );
            let printed = 1; // Gerrard's own
            assert_eq!(acts(t, mine), 1);
            assert_eq!(acts(t, second), 1);
            assert_eq!(acts(t, lent), 1, "you own it");
            assert_eq!(acts(t, theirs), printed, "an opponent's commander");
            assert_eq!(acts(t, b.mine), 0, "not a commander");
            assert_eq!(acts(t, cc), 0, "not a creature");
            // {2} and an artifact.
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, mine, "sacrifice", &[]).is_err(), "{{2}}");
            t.battlefield(P0, "Wastes");
            let rock2 = t.battlefield(P0, "Bonesplitter");
            t.clear_answers();
            t.answer_choose(P0, &[obj(b.rock)]);
            act(t, P0, mine, "sacrifice", &[]).expect("activating");
            // An artifact of P0's.
            assert_eq!(p0_chose_among(t), vec![obj(b.rock), obj(rock2)]);
            assert!(!t.on_battlefield(b.rock) && untapped_lands(t, P0) == 0);
            assert_eq!(plus(t, mine), 0);
            t.resolve_all();
            assert_eq!((plus(t, mine), plus(t, second), t.hand_size(P0)), (1, 0, 1));
            kill(t, rock2);
            t.lands(P0, "Wastes", 2);
            t.clear_answers();
            assert!(
                act(t, P0, mine, "sacrifice", &[]).is_err(),
                "no artifact to sacrifice"
            );
            // Its controller activates the one P1 controls.
            t.lands(P1, "Wastes", 2);
            assert!(act(t, P0, lent, "sacrifice", &[]).is_err());
            act(t, P1, lent, "sacrifice", &[]).expect("its controller's");
            t.resolve_all();
            assert!(!t.on_battlefield(b.their_rock));
            assert_eq!((plus(t, lent), t.hand_size(P1)), (1, 1));
            kill(t, cc);
            assert_eq!((acts(t, mine), acts(t, lent)), (0, 0));
        }),
        // "Creatures you control have "Whenever this creature becomes tapped for the first
        // time during each of your turns, put a +1/+1 counter on it.""
        ("Tale of Katara and Toph", |t, n| {
            fn tap(t: &mut TestGame, c: ObjectId) {
                t.g.untap(c);
                t.g.tap(c);
                t.resolve_all();
            }
            let b = board(t);
            let tale = t.battlefield(P0, n);
            t.g.recompute();
            tap(t, b.mine);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            tap(t, b.mine);
            assert_eq!(plus(t, b.mine), 1, "only the first time");
            tap(t, b.other);
            assert_eq!(plus(t, b.other), 1, "each creature");
            tap(t, b.theirs);
            tap(t, b.rock);
            assert_eq!((plus(t, b.theirs), plus(t, b.rock)), (0, 0));
            next_main(t, P1);
            tap(t, b.mine);
            assert_eq!(plus(t, b.mine), 1, "your turns");
            tap(t, b.theirs);
            assert_eq!(plus(t, b.theirs), 0, "P1's creature on P1's turn");
            next_main(t, P0);
            tap(t, b.mine);
            assert_eq!(plus(t, b.mine), 2, "each of your turns");
            next_main(t, P0);
            kill(t, tale);
            tap(t, b.mine);
            assert_eq!(plus(t, b.mine), 2, "it's gone");
            // Tapped for the first time before it had the ability: "for the first time each
            // turn" is about the event, not the ability (as the rulings on Gourmand's Talent
            // and Botanical Brawler say of the same words).
            t.battlefield(P0, n);
            t.g.recompute();
            tap(t, b.mine);
            assert_eq!(plus(t, b.mine), 2, "the second time this turn");
        }),
        // "Enchanted creature has "{B}, {T}: Put a -1/-1 counter on target creature.""
        ("Sadistic Obsession", |t, n| {
            let b = board(t);
            let a = on(t, n, b.mine);
            assert_eq!((acts(t, b.mine), acts(t, b.other)), (1, 0));
            assert!(
                act(t, P0, b.mine, "-1/-1", &[obj(b.theirs)]).is_err(),
                "{{B}}"
            );
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, b.mine, "-1/-1", &[obj(b.theirs)]).is_err());
            t.clear_answers();
            let s = t.battlefield(P0, "Swamp");
            act(t, P0, b.mine, "-1/-1", &[obj(b.theirs)]).expect("activating");
            assert!(tapped(t, b.mine) && tapped(t, s));
            t.resolve_all();
            b.offered_creatures(t);
            assert_eq!((minus(t, b.theirs), minus(t, b.mine)), (1, 0));
            assert_eq!(pt(t, b.theirs), (2, 2));
            t.battlefield(P0, "Swamp");
            assert!(
                act(t, P0, b.mine, "-1/-1", &[obj(b.theirs)]).is_err(),
                "already tapped"
            );
            t.clear_answers();
            kill(t, a);
            assert_eq!(acts(t, b.mine), 0);
            // Summoning sick.
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            on(t, n, sick);
            assert!(act(t, P0, sick, "-1/-1", &[obj(b.theirs)]).is_err());
            t.clear_answers();
            // On an opponent's creature: only that player can activate it.
            on(t, n, b.theirs);
            assert!(act(t, P0, b.theirs, "-1/-1", &[obj(b.other)]).is_err());
            t.clear_answers();
            t.battlefield(P1, "Swamp");
            act(t, P1, b.theirs, "-1/-1", &[obj(b.other)]).expect("its controller's");
            t.resolve_all();
            assert_eq!(minus(t, b.other), 1);
        }),
        // "Equipped creature has trample and "Whenever this creature deals combat damage to a
        // player, put that many +1/+1 counters on it." / Equip {2}"
        ("Power Fist", |t, n| {
            let b = board(t);
            let f = on(t, n, b.mine);
            assert!(kw(t, b.mine, K::Trample) && !kw(t, b.other, K::Trample));
            hit(t, b.mine, pl(P1), 1);
            assert_eq!(plus(t, b.mine), 0, "combat damage");
            t.attack(&[(b.mine, pl(P1)), (b.other, pl(P1))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P1), 20 - 1 - 2 - 3);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (2, 0), "that many");
            // A 4/4 blocked by a 3/3: 1 tramples over, and only that counts.
            next_main(t, P0);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![3, 1]));
            t.attack(&[(b.mine, pl(P1))], &[(b.theirs, b.mine)]);
            t.resolve_all();
            assert!(!t.on_battlefield(b.theirs), "blocked");
            assert_eq!(t.life(P1), 13);
            assert_eq!(plus(t, b.mine), 3);
            next_main(t, P0);
            kill(t, f);
            assert!(!kw(t, b.mine, K::Trample));
            t.attack(&[(b.mine, pl(P1))], &[]);
            t.resolve_all();
            assert_eq!((t.life(P1), plus(t, b.mine)), (8, 3), "no Equipment");
        }),
        // "{2}{G}: Level 2 / Whenever you gain life for the first time each turn, create a
        // 3/3 green Raccoon creature token. / {3}{G}: Level 3 / Whenever you gain life for
        // the first time each turn, put a +1/+1 counter on each creature you control."
        ("Gourmand's Talent", |t, n| {
            let b = board(t);
            let g = t.battlefield(P0, n);
            // Artifacts you control are Foods during your turn.
            let food = |t: &TestGame, id| t.obj_now(id).chars.has_subtype("Food");
            t.g.recompute();
            assert!(food(t, b.rock) && !food(t, b.their_rock) && !food(t, b.mine));
            t.lands(P0, "Forest", 2);
            assert!(act(t, P0, g, "level 2", &[]).is_err(), "{{2}}{{G}}");
            t.battlefield(P0, "Forest");
            act(t, P0, g, "level 2", &[]).expect("level 2");
            t.resolve_all();
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert_tokens(
                t,
                P0,
                1,
                "Raccoon",
                Some((3, 3)),
                &[types::Color::Green],
                types::CardType::Creature,
            );
            assert_eq!(plus(t, b.mine), 0, "level 2");
            t.lands(P0, "Forest", 3);
            assert!(act(t, P0, g, "level 3", &[]).is_err(), "{{3}}{{G}}");
            t.battlefield(P0, "Forest");
            act(t, P0, g, "level 3", &[]).expect("level 3");
            t.resolve_all();
            t.g.gain_life(P0, 1);
            t.resolve_all();
            ruling!(
                "Gourmand's Talent",
                "won't trigger if you already gained life earlier in the turn on which it gained those levels"
            );
            assert_eq!(plus(t, b.mine), 0);
            // Each turn: an opponent's too.
            after_turn(t);
            t.g.recompute();
            assert!(!food(t, b.rock), "your turn");
            let r = tokens(t, P0, "Raccoon")[0];
            t.g.gain_life(P1, 1);
            t.resolve_all();
            assert_eq!(plus(t, b.mine), 0, "you gain life");
            t.g.gain_life(P0, 2);
            t.resolve_all();
            for c in [b.mine, b.other, r] {
                assert_eq!(plus(t, c), 1, "one, for 2 life");
            }
            assert_eq!((plus(t, b.theirs), plus(t, b.rock)), (0, 0));
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert_eq!(plus(t, b.mine), 1, "the first time each turn");
            next_main(t, P0);
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (2, 2));
            // "{2}, {T}, Sacrifice this artifact: You gain 3 life."
            let life = t.life(P0);
            for id in t.g.battlefield.clone() {
                if t.obj_now(id).chars.is_land() {
                    t.g.tap(id);
                }
            }
            t.battlefield(P0, "Forest");
            assert!(act(t, P0, b.rock, "gain 3 life", &[]).is_err(), "{{2}}");
            t.battlefield(P0, "Forest");
            t.g.tap(b.rock);
            assert!(act(t, P0, b.rock, "gain 3 life", &[]).is_err(), "{{T}}");
            t.g.untap(b.rock);
            act(t, P0, b.rock, "gain 3 life", &[]).expect("a Food");
            assert!(!t.on_battlefield(b.rock) && untapped_lands(t, P0) == 0);
            t.resolve_all();
            assert_eq!(t.life(P0), life + 3);
        }),
        // "Sliver creatures you control have "Whenever this creature deals combat damage to
        // a player, put a +1/+1 counter on it.""
        ("Tempered Sliver", |t, n| {
            let src = t.battlefield(P0, n);
            let s = t.battlefield(P0, "Metallic Sliver");
            let blocked = t.battlefield(P0, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let wall = t.battlefield(P1, "Wall of Stone");
            hit(t, s, pl(P1), 1);
            assert_eq!(plus(t, s), 0, "combat damage");
            let a: Vec<_> = [src, s, blocked, bears]
                .iter()
                .map(|c| (*c, pl(P1)))
                .collect();
            t.attack(&a, &[(wall, blocked)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 20 - 1 - 2 - 1 - 2);
            assert_eq!((plus(t, src), plus(t, s)), (1, 1), "one, for 2 damage or 1");
            assert_eq!(
                (plus(t, blocked), plus(t, bears)),
                (0, 0),
                "no damage to a player; not a Sliver"
            );
            next_main(t, P1);
            t.attack(&[(theirs, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!((t.life(P0), plus(t, theirs)), (19, 0), "you control");
            next_main(t, P0);
            kill(t, src);
            t.attack(&[(s, pl(P1))], &[]);
            t.resolve_all();
            assert_eq!((t.life(P1), plus(t, s)), (12, 1), "its source is gone");
        }),
    ]);
}

#[test]
fn costs_reduced_by_counters() {
    cr!(
        "115.1a", "118.7", "118.7a", "601.2c", "601.2f", "601.2h", "602.2b", "608.2b", "701.14a",
        "702.6a"
    );
    cases(&[
        // "This spell costs {1} less to cast if it targets a creature you control with a
        // +1/+1 counter on it. / Target creature you control fights target creature you don't
        // control."
        ("Titanic Brawl", |t, n| {
            // The counters on the creature targeted, on another of P0's, and on P1's.
            for (kind, mine, other, theirs, reduced) in [
                ("+1/+1", 1, 0, 0, true),
                ("+1/+1", 0, 1, 0, false),
                ("+1/+1", 0, 0, 1, false),
                ("-1/-1", 1, 0, 0, false),
            ] {
                *t = TestGame::new(2);
                let m = t.battlefield(P0, "Hill Giant");
                let o = t.battlefield(P0, "Hill Giant");
                let w = t.battlefield(P1, "Wall of Stone");
                let [rock, their_rock] = [P0, P1].map(|p| obj(t.battlefield(p, "Voltaic Key")));
                for (c, k) in [(m, mine), (o, other), (w, theirs)] {
                    if k > 0 {
                        put(t, c, kind, k);
                    }
                }
                t.battlefield(P0, "Forest");
                let c = t.hand(P0, n);
                let r = t.cast(P0, c).target(m).target(w).try_go();
                assert_eq!(r.is_ok(), reduced, "{{G}} is enough: {kind} on it");
                if !reduced {
                    t.clear_answers();
                    t.battlefield(P0, "Wastes");
                    t.cast(P0, c).target(m).target(w).go();
                    assert_eq!(untapped_lands(t, P0), 0);
                }
                let s = slots(t, 2);
                slot_offers(&s[0], &[obj(m)], &[obj(w), rock]);
                // (With just {G}, only a creature that makes it cheaper can be paid for.)
                assert_eq!(s[0].0.contains(&obj(o)), !reduced);
                slot_offers(&s[1], &[obj(w)], &[obj(m), obj(o), their_rock]);
                t.resolve_all();
                let power = pt(t, m).0;
                assert_eq!(damage(t, w), power);
                assert_eq!(damage(t, m), pt(t, w).0);
            }
            // Only {1}: not the {G}.
            *t = TestGame::new(2);
            let m = t.battlefield(P0, "Hill Giant");
            put(t, m, "+1/+1", 2);
            let w = t.battlefield(P1, "Wall of Stone");
            t.battlefield(P0, "Wastes");
            let c = t.hand(P0, n);
            assert!(t.cast(P0, c).target(m).target(w).try_go().is_err());
            // Either target gone: no damage.
            t.clear_answers();
            t.battlefield(P0, "Forest");
            t.cast(P0, c).target(m).target(w).go();
            assert_eq!(untapped_lands(t, P0), 1, "{{G}}, whatever is available");
            t.g.move_object(m, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            ruling!(
                "Titanic Brawl",
                "neither creature will deal or be dealt damage"
            );
            assert_eq!(damage(t, w), 0);
        }),
        // "Equipped creature gets +2/+1. / Equip {3}. This ability costs {1} less to activate
        // for each +1/+1 counter on the creature it targets."
        ("Warrior's Blades", |t, n| {
            for (kind, counters, cost) in [
                ("+1/+1", 0, 3),
                ("+1/+1", 1, 2),
                ("+1/+1", 2, 1),
                ("+1/+1", 4, 0),
                ("-1/-1", 2, 3),
            ] {
                *t = TestGame::new(2);
                let b = board(t);
                // Counters on another creature don't count.
                put(t, b.mine, "+1/+1", 3);
                put(t, b.theirs, "+1/+1", 3);
                if counters > 0 {
                    put(t, b.other, kind, counters);
                }
                let before = pt(t, b.other);
                let e = t.battlefield(P0, n);
                if cost > 0 {
                    t.lands(P0, "Wastes", cost - 1);
                    let r = act(t, P0, e, "equip", &[obj(b.other)]);
                    assert!(r.is_err(), "{counters} {kind}: {} mana", cost - 1);
                    t.clear_answers();
                    t.battlefield(P0, "Wastes");
                }
                act(t, P0, e, "equip", &[obj(b.other)]).expect("equip");
                assert_eq!(untapped_lands(t, P0), 0);
                b.offered_mine(t);
                t.resolve_all();
                assert_eq!(t.obj_now(e).attached_to, Some(obj(b.other)));
                assert_eq!(pt(t, b.other), (before.0 + 2, before.1 + 1));
                assert_eq!(pt(t, b.mine), (5, 5), "only the equipped creature");
            }
        }),
    ]);
}
