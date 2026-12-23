//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a player
//! casts (or copies) a spell, commits a crime or cycles a card, when a creature becomes the
//! target of a spell or ability, or when it becomes untapped, and grant keywords, set base
//! power and toughness, change control or animate their source. Each case gives every
//! quality of the spell a near miss, checks exactly which targets were offered, shows what
//! the keyword does in play, and that it's gone the next turn.

use super::vg4k_common::*;
use mtg_engine::*;

#[test]
fn you_cast_a_spirit_or_arcane_spell() {
    cr!("601.2i", "603.2", "205.3k", "205.3m", "611.2a", "514.2");
    cases(&[
        // "Flying. Whenever you cast a Spirit or Arcane spell, target creature gains fear until
        // end of turn. (It can't be blocked except by artifact creatures and/or black
        // creatures.)"
        ("Kami of the Waning Moon", |t, n| {
            cr!("603.3d", "702.36b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let black = t.battlefield(P1, "Walking Corpse");
            let art = t.battlefield(P1, "Bottle Gnomes");
            aim(t, b.mine);
            cast_n(t, P0, "Reach Through Mists", &[], 1);
            only_targets(t, &[c, b.mine, b.theirs, black, art]);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "before the spell resolves");
            assert!(kw(t, b.mine, K::Fear) && !kw(t, c, K::Fear));
            t.resolve_all();
            attack_n(t, &[b.mine], 0);
            let can =
                |t: &mut TestGame| [b.theirs, black, art].map(|x| legal_block(t, &[(x, b.mine)]));
            assert_eq!(can(t), [false, true, true]);
            wears_off(t, b.mine, (2, 2), (2, 2), &[K::Fear]);
            my_next(t);
            no_spiritcraft(t);
            attack_n(t, &[b.mine], 0);
            assert_eq!(can(t), [true; 3]);
            my_next(t);
            aim(t, b.theirs);
            casts(t, P0, "Wandering Ones", &[], 1);
            assert!(kw(t, b.theirs, K::Fear) && !kw(t, b.mine, K::Fear));
        }),
        // "Whenever you cast a Spirit or Arcane spell, target creature gains flying until end
        // of turn."
        ("Guardian of Solitude", |t, n| {
            cr!("603.3d", "702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            aim(t, b.mine);
            cast_n(t, P0, "Wandering Ones", &[], 1);
            only_targets(t, &[c, b.mine, b.theirs, hawk]);
            t.resolve_all();
            is(t, b.mine, (2, 2), &[K::Flying]);
            are(t, &[(c, (1, 2)), (b.theirs, (3, 3))]);
            attack_n(t, &[b.mine], 0);
            airborne(t, b.mine, b.theirs, hawk);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            no_spiritcraft(t);
            is(t, b.mine, (2, 2), &[]);
            aim(t, b.theirs);
            casts(t, P0, "Reach Through Mists", &[], 1);
            is(t, b.theirs, (3, 3), &[K::Flying]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Whenever you cast a Spirit or Arcane spell, this creature gains flying until end of
        // turn."
        ("Kami of Tattered Shoji", |t, n| {
            cr!("702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            no_spiritcraft(t);
            is(t, c, (2, 5), &[]);
            casts(t, P0, "Reach Through Mists", &[], 1);
            is(t, c, (2, 5), &[K::Flying]);
            is(t, b.mine, (2, 2), &[]);
            attack_n(t, &[c], 0);
            airborne(t, c, b.theirs, hawk);
            over(t, c, (2, 5), &[]);
            my_next(t);
            casts(t, P0, "Wandering Ones", &[], 1);
            is(t, c, (2, 5), &[K::Flying]);
        }),
        // "Reach. Whenever you cast a Spirit or Arcane spell, this creature gains forestwalk
        // until end of turn. (It can't be blocked as long as defending player controls a
        // Forest.)"
        ("Orbweaver Kumo", |t, n| {
            cr!("702.14c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Island");
            let forest = t.battlefield(P1, "Forest");
            no_spiritcraft(t);
            attack_n(t, &[c], 0);
            assert!(legal_block(t, &[(b.theirs, c)]), "no forestwalk yet");
            my_next(t);
            casts(t, P0, "Reach Through Mists", &[], 1);
            attack_n(t, &[c, b.mine], 0);
            assert!(!legal_block(t, &[(b.theirs, c)]), "forestwalk");
            assert!(legal_block(t, &[(b.theirs, b.mine)]), "only this creature");
            vanish(t, forest);
            assert!(legal_block(t, &[(b.theirs, c)]), "P1 controls no Forest");
            over(t, c, (3, 4), &[K::Reach]);
            let k = K::Landwalk;
            assert!(!kw(t, c, k));
            my_next(t);
            t.battlefield(P1, "Forest");
            casts(t, P0, "Wandering Ones", &[], 1);
            assert!(kw(t, c, k) && !kw(t, b.mine, k));
            my_next(t);
            attack_n(t, &[c], 0);
            assert!(legal_block(t, &[(b.theirs, c)]), "until end of turn");
        }),
        // "Whenever you cast a Spirit or Arcane spell, this creature gains protection from the
        // color of your choice until end of turn."
        ("Kami of the Painted Road", |t, n| {
            cr!("608.2d", "105.4", "702.16b", "702.16e", "702.16f");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let green = t.battlefield(P1, "Grizzly Bears");
            no_spiritcraft(t);
            assert_eq!(options_asked(t), 0);
            pick_color(t, "red");
            casts(t, P0, "Reach Through Mists", &[], 1);
            five_colors(t);
            assert!(!aimable(t, P1, "Shock", c, P0), "a red spell");
            assert!(aimable(t, P1, "Murder", c, b.mine), "a black spell");
            assert!(aimable(t, P1, "Shock", b.mine, P0));
            assert!(undamaged_by_red(t, c) && !undamaged_by_red(t, b.mine));
            attack_n(t, &[c], 0);
            assert!(!legal_block(t, &[(b.theirs, c)]), "a red creature");
            assert!(legal_block(t, &[(green, c)]));
            over(t, c, (3, 3), &[]);
            assert!(aimable(t, P1, "Shock", c, P0), "until end of turn");
            my_next(t);
            pick_color(t, "green");
            casts(t, P0, "Wandering Ones", &[], 1);
            attack_n(t, &[c], 0);
            assert!(!legal_block(t, &[(green, c)]) && legal_block(t, &[(b.theirs, c)]));
        }),
    ]);
}

#[test]
fn you_cast_a_noncreature_spell() {
    cr!("601.2i", "603.2", "611.2a", "514.2");
    cases(&[
        // "Flying. Whenever you cast a noncreature spell, creatures you control gain lifelink
        // until end of turn."
        ("Sage of the Inward Eye", |t, n| {
            cr!("702.15b", "611.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            no_noncreature(t);
            is(t, c, (3, 4), &[K::Flying]);
            casts(t, P0, "Sol Ring", &[], 1);
            let late = t.battlefield(P0, "Elite Vanguard");
            is(t, c, (3, 4), &[K::Flying, K::Lifelink]);
            is(t, b.mine, (2, 2), &[K::Lifelink]);
            are(t, &[(b.theirs, (3, 3)), (late, (2, 1))]);
            assert!(!kw(t, b.ring, K::Lifelink), "it isn't a creature");
            swing(t, P1, &[b.mine, late]);
            assert_eq!(lives(t), [22, 16]);
            over(t, c, (3, 4), &[K::Flying]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Prowess. Whenever you cast a noncreature spell, target creature gains flying until
        // end of turn."
        ("Mistfire Adept", |t, n| {
            cr!("603.3d", "702.9b", "702.108a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            ruling!("Mistfire Adept", "If a spell has multiple types, and one of those types is creature (such as an artifact creature), casting it won't cause prowess to trigger.");
            no_noncreature(t);
            is(t, c, (3, 3), &[]);
            aim(t, b.mine);
            let s = cast_n(t, P0, "Divination", &[], 2);
            only_targets(
                t,
                &[
                    c,
                    b.mine,
                    b.theirs,
                    hawk,
                    t.named_on_battlefield("Memnite")[0],
                    t.named_on_battlefield("Savannah Lions")[0],
                ],
            );
            ruling!(
                "Mistfire Adept",
                "If that spell is countered, prowess will still resolve."
            );
            t.g.counter(s, None);
            t.resolve_all();
            is(t, c, (4, 4), &[]);
            is(t, b.mine, (2, 2), &[K::Flying]);
            is(t, b.theirs, (3, 3), &[]);
            attack_n(t, &[b.mine], 0);
            airborne(t, b.mine, b.theirs, hawk);
            over(t, b.mine, (2, 2), &[]);
            is(t, c, (3, 3), &[]);
            my_next(t);
            ruling!(
                "Mistfire Adept",
                "Prowess triggers only once for any spell, even if that spell has multiple types."
            );
            aim(t, b.theirs);
            cast_n(t, P0, "Tarfire", &[pl(P1)], 2);
            ruling!("Mistfire Adept", "It will resolve before that spell.");
            down_to(t, 1);
            is(t, c, (4, 4), &[]);
            is(t, b.theirs, (3, 3), &[K::Flying]);
            assert_eq!(lives(t), [20, 18], "the Bears' attack; not Tarfire yet");
        }),
        // "Flying. Whenever you cast a noncreature spell, untap this creature. It gains
        // protection from the color of your choice until end of turn."
        ("Pristine Skywise", |t, n| {
            cr!("608.2d", "105.4", "701.26b", "702.16b", "702.16c", "702.16f");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            let drake = t.battlefield(P1, "Wind Drake");
            attack_n(t, &[c, b.mine], 0);
            end_combat(t);
            jump(t, P0);
            no_noncreature(t);
            assert!(tapped(t, c));
            let aura = t.battlefield(P0, "Holy Strength");
            attach(t, aura, c);
            pick_color(t, "white");
            casts(t, P0, "Divination", &[], 1);
            five_colors(t);
            assert_eq!((tapped(t, c), tapped(t, b.mine)), (false, true));
            assert_eq!(t.zone(aura), Zone::Graveyard(P0), "a white Aura");
            is(t, c, (6, 4), &[K::Flying]);
            assert!(!aimable(t, P0, "Swords to Plowshares", c, b.mine));
            assert!(aimable(t, P1, "Shock", c, P0));
            attack_n(t, &[c], 0);
            assert!(!legal_block(t, &[(hawk, c)]) && legal_block(t, &[(drake, c)]));
            over(t, c, (6, 4), &[K::Flying]);
            assert!(aimable(t, P0, "Swords to Plowshares", c, b.mine));
            my_next(t);
            pick_color(t, "blue");
            casts(t, P0, "Sol Ring", &[], 1);
            attack_n(t, &[c], 0);
            assert!(!legal_block(t, &[(drake, c)]) && legal_block(t, &[(hawk, c)]));
        }),
        // "Prowess. Whenever you cast a noncreature spell, you may pay {R/W}{R/W}. If you do,
        // target creature gains double strike until end of turn."
        ("Shu Yun, the Silent Tempest", |t, n| {
            cr!("603.3d", "118.12", "107.4e", "702.4b", "702.108a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ls = [t.battlefield(P0, "Mountain"), t.battlefield(P0, "Plains")];
            // P1 could pay too.
            t.lands(P1, "Plateau", 4);
            ruling!("Shu Yun, the Silent Tempest", "If a spell has multiple types, and one of those types is creature (such as an artifact creature), casting it won’t cause prowess to trigger.");
            t.g.objects[ls[0].0 as usize].tapped = true;
            t.g.objects[ls[1].0 as usize].tapped = true;
            no_noncreature(t);
            ls.iter().for_each(|l| untap(t, *l));
            assert_eq!(asked_yes(t, P0), 0);
            let others = [
                t.named_on_battlefield("Memnite")[0],
                t.named_on_battlefield("Savannah Lions")[0],
            ];
            // (Tormod's Crypt costs {0}.)
            aim(t, b.mine);
            may(t, false);
            cast_n(t, P0, "Tormod's Crypt", &[], 2);
            only_targets(t, &[c, b.mine, b.theirs, others[0], others[1]]);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 1);
            is(t, b.mine, (2, 2), &[]);
            is(t, c, (4, 3), &[]);
            assert!(ls.iter().all(|l| !tapped(t, *l)), "declined");
            aim(t, b.mine);
            may(t, true);
            let s = cast_n(t, P0, "Tormod's Crypt", &[], 2);
            ruling!(
                "Shu Yun, the Silent Tempest",
                "If that spell is countered, prowess will still resolve."
            );
            t.g.counter(s, None);
            t.resolve_all();
            assert!(ls.iter().all(|l| tapped(t, *l)), "{{R/W}}{{R/W}} was paid");
            is(t, b.mine, (2, 2), &[K::DoubleStrike]);
            is(t, c, (5, 4), &[]);
            swing(t, P1, &[b.mine]);
            assert_eq!(lives(t), [20, 16]);
            over(t, b.mine, (2, 2), &[]);
            // Without the mana.
            my_next(t);
            ls.iter().for_each(|l| tap(t, *l));
            let lands: Vec<ObjectId> = t.named_on_battlefield("Plains");
            lands.iter().for_each(|l| tap(t, *l));
            aim(t, b.theirs);
            ruling!(
                "Shu Yun, the Silent Tempest",
                "Prowess triggers only once for any spell, even if that spell has multiple types."
            );
            may(t, true);
            cast_n(t, P0, "Tarfire", &[pl(P1)], 2);
            t.resolve_all();
            t.clear_answers();
            is(t, b.theirs, (3, 3), &[]);
            is(t, c, (4, 3), &[]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
        // "Firebending 1. Whenever you cast a noncreature spell, Zuko gains first strike until
        // end of turn. Whenever Zuko deals combat damage to a player, put a +1/+1 counter on
        // him."
        ("Zuko, Seeking Honor", |t, n| {
            cr!("702.7b", "702.189a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let bear = t.battlefield(P1, "Grizzly Bears");
            no_noncreature(t);
            is(t, c, (2, 2), &[]);
            attack_n(t, &[c], 1);
            ruling!("Zuko, Seeking Honor", "Firebending abilities aren't mana abilities. They use the stack and can be responded to.");
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            t.resolve_all();
            block_n(t, &[(bear, c)], 0);
            ruling!(
                "Zuko, Seeking Honor",
                "Until end of combat, you don't lose this mana as steps end."
            );
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
            let s = t.hand(P0, "Shock");
            cast_card_as(t, P0, s, CastMethod::Normal, &[pl(P1)], 1);
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            t.resolve_all();
            is(t, c, (2, 2), &[K::FirstStrike]);
            is(t, b.mine, (2, 2), &[]);
            end_combat(t);
            assert!(
                !t.on_battlefield(bear),
                "the Bears died before dealing damage"
            );
            assert_eq!(damage(t, c), 0);
            over(t, c, (2, 2), &[]);
            my_next(t);
            attacks(t, &[c], 1);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 1, "combat damage to a player");
            t.resolve_all();
            is(t, c, (3, 3), &[]);
        }),
        // "Prowess. Whenever you cast a noncreature spell, this creature gains lifelink until
        // end of turn."
        ("Seeker of the Way", |t, n| {
            cr!("702.15b", "702.15f", "702.108a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            ruling!("Seeker of the Way", "If a spell has multiple types, and one of those types is creature (such as an artifact creature), casting it won't cause prowess to trigger.");
            no_noncreature(t);
            is(t, c, (2, 2), &[]);
            ruling!("Seeker of the Way", "Prowess goes on the stack on top of the spell that caused it to trigger. It will resolve before that spell.");
            let s = cast_n(t, P0, "Divination", &[], 2);
            down_to(t, 1);
            is(t, c, (3, 3), &[K::Lifelink]);
            t.g.counter(s, None);
            ruling!(
                "Seeker of the Way",
                "If that spell is countered, prowess will still resolve."
            );
            let s = cast_n(t, P0, "Divination", &[], 2);
            t.g.counter(s, None);
            t.resolve_all();
            is(t, c, (4, 4), &[K::Lifelink]);
            is(t, b.mine, (2, 2), &[]);
            swing(t, P1, &[c, b.mine]);
            ruling!(
                "Seeker of the Way",
                "Multiple instances of lifelink on the same creature are redundant."
            );
            assert_eq!(lives(t), [24, 14], "4 life for the Seeker's 4 damage");
            over(t, c, (2, 2), &[]);
        }),
        // "Reach. Whenever you cast a noncreature spell, Stature has base power and toughness
        // 4/4 until end of turn."
        ("Stature, Young Avenger", |t, n| {
            cr!("613.4b", "613.4c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            no_noncreature(t);
            is(t, c, (2, 2), &[K::Reach]);
            with_p1p1_on(t, c, 1);
            casts(t, P0, "Divination", &[], 1);
            is(t, c, (5, 5), &[K::Reach]);
            are(t, &[(b.mine, (2, 2)), (b.theirs, (3, 3))]);
            // Not one more each time.
            casts(t, P0, "Sol Ring", &[], 1);
            is(t, c, (5, 5), &[K::Reach]);
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 15]);
            over(t, c, (3, 3), &[K::Reach]);
        }),
    ]);
}

/// More of "Whenever you cast or copy an instant or sorcery spell": it triggers for a copied
/// instant, but neither for P1's copy of it nor for a copied creature spell.
#[track_caller]
fn copies(t: &mut TestGame) {
    let s = cast_n(t, P0, "Reach Through Mists", &[], 1);
    t.resolve();
    cast_n(t, P0, "Twincast", &[obj(s)], 1);
    t.resolve();
    t.resolve();
    stacked(t, 3, "the instant, its copy and an ability");
    t.resolve_all();
    let s = cast_n(t, P0, "Reach Through Mists", &[], 1);
    t.resolve();
    cast_n(t, P1, "Twincast", &[obj(s)], 0);
    t.resolve();
    stacked(t, 2, "the instant and P1's copy");
    t.resolve_all();
    let s = cast_n(t, P0, "Memnite", &[], 0);
    cast_n(t, P0, "Double Major", &[obj(s)], 1);
    t.resolve();
    t.resolve();
    stacked(t, 2, "the creature spell and its copy");
    t.resolve_all();
}

#[test]
fn you_cast_or_copy_a_certain_spell_or_commit_a_crime() {
    cr!("601.2i", "603.2", "207.2c", "611.2a", "514.2");
    cases(&[
        // "Each instant and sorcery spell you cast costs {1} less to cast for each creature it
        // targets. Heroic — Whenever you cast a spell that targets this creature, this creature
        // gains hexproof until end of turn."
        ("Battlefield Thaumaturge", |t, n| {
            cr!("115.1a", "702.11b", "707.10");
            let c = t.battlefield(P0, n);
            let b = board(t);
            casts(t, P0, "Giant Growth", &[obj(b.mine)], 0);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Giant Growth", &[obj(c)], 0);
            // An ability that targets it.
            let g = t.battlefield(P0, "Ghost Warden");
            t.activate(P0, g, 0, &[obj(c)]).expect("its ability");
            stacked(t, 1, "an ability isn't a spell");
            t.resolve_all();
            is(t, c, (6, 5), &[]);
            next_main(t, P1);
            my_next(t);
            is(t, c, (2, 1), &[]);
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
            ruling!(
                "Battlefield Thaumaturge",
                "Heroic abilities will resolve before the spell that caused them to trigger."
            );
            t.resolve();
            is(t, c, (2, 1), &[K::Hexproof]);
            t.resolve_all();
            is(t, c, (5, 4), &[K::Hexproof]);
            is(t, b.mine, (2, 2), &[]);
            is_hexproof_now(t, c);
            over(t, c, (2, 1), &[]);
            assert!(can_aim(t, P1, c));
            my_next(t);
            // "Target creature gets +1/+1 until end of turn", three times.
            let two = [obj(c), obj(c), obj(b.mine)];
            ruling!("Battlefield Thaumaturge", "Heroic abilities will trigger only once per spell, even if that spell targets the creature with the heroic ability multiple times.");
            let s = cast_n(t, P0, "Seeds of Strength", &two, 1);
            t.resolve();
            ruling!(
                "Battlefield Thaumaturge",
                "Heroic abilities won't trigger when a copy of a spell is created on the stack"
            );
            cast_n(t, P0, "Twincast", &[obj(s)], 0);
            t.resolve();
            stacked(t, 2, "the spell and its copy");
            t.resolve_all();
            is(t, c, (6, 5), &[K::Hexproof]);
            is(t, b.mine, (4, 4), &[]);
        }),
        // "Defender. Magecraft — Whenever you cast or copy an instant or sorcery spell, this
        // creature can attack this turn as though it didn't have defender."
        ("Prismari Pledgemage", |t, n| {
            cr!("702.3b", "609.4", "707.10", "702.40a");
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Wall of Stone");
            let to = [(c, pl(P1))];
            no_magecraft(t);
            assert!(!legal_attack(t, &to), "defender");
            casts(t, P0, "Reach Through Mists", &[], 1);
            assert!(legal_attack(t, &to) && !legal_attack(t, &[(w, pl(P1))]));
            is(t, c, (3, 3), &[K::Defender]);
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 17]);
            my_next(t);
            assert!(!legal_attack(t, &to), "only that turn");
            // A copy.
            let s = cast_n(t, P0, "Divination", &[], 1);
            t.resolve();
            cast_n(t, P0, "Twincast", &[obj(s)], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            ruling!("Prismari Pledgemage", "If an effect creates a copy of an instant or sorcery spell, this will also cause the magecraft ability to trigger.");
            stacked(t, 3, "the spell, its copy and the ability");
            t.resolve_all();
            assert!(legal_attack(t, &to));
            // Storm: three spells were cast before it this turn, one of them by P1.
            p1_casts(t, "Divination", &[], 0);
            cast_n(t, P0, "Grapeshot", &[pl(P1)], 2);
            // (The two abilities triggered together, in either order.)
            t.resolve();
            let above = t.stack_len() == 2;
            if above {
                t.resolve();
            }
            ruling!("Prismari Pledgemage", "If an effect creates multiple copies of an instant or sorcery spell, magecraft abilities trigger once for each copy created by the effect.");
            let left = if above { 0 } else { 1 };
            assert_eq!(
                t.stack_len(),
                1 + 3 + 3 + left,
                "the spell, copies, abilities"
            );
            t.resolve_all();
            assert_eq!(lives(t), [20, 13]);
            my_next(t);
            copies(t);
        }),
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature
        // gains your choice of flying or lifelink until end of turn."
        ("Silverquill Pledgemage", |t, n| {
            cr!("608.2d", "702.9b", "702.15b", "707.10");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            no_magecraft(t);
            is(t, c, (3, 1), &[]);
            pick(t, 0);
            casts(t, P0, "Divination", &[], 1);
            assert_eq!(options(t), ["flying", "lifelink"]);
            is(t, c, (3, 1), &[K::Flying]);
            is(t, b.mine, (2, 2), &[]);
            attack_n(t, &[c], 0);
            airborne(t, c, b.theirs, hawk);
            over(t, c, (3, 1), &[]);
            t.advance_to(P1, Step::PrecombatMain);
            my_next(t);
            pick(t, 1);
            casts(t, P0, "Reach Through Mists", &[], 1);
            is(t, c, (3, 1), &[K::Lifelink]);
            let before = lives(t);
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [before[0] + 3, before[1] - 3]);
            over(t, c, (3, 1), &[]);
            my_next(t);
            pick(t, 0);
            let s = cast_n(t, P0, "Divination", &[], 1);
            t.resolve();
            pick(t, 0);
            cast_n(t, P0, "Twincast", &[obj(s)], 1);
            t.resolve();
            pick(t, 1);
            t.resolve();
            ruling!("Silverquill Pledgemage", "If an effect creates a copy of an instant or sorcery spell, this will also cause the magecraft ability to trigger.");
            stacked(t, 3, "the spell, its copy and the ability");
            t.resolve_all();
            is(t, c, (3, 1), &[K::Flying, K::Lifelink]);
            copies(t);
        }),
        // "When this creature enters, exile the top card of your library. Until the end of your
        // next turn, you may play that card. Flurry — Whenever you cast your second spell each
        // turn, this creature gains double strike until end of turn."
        ("Equilibrium Adept", |t, n| {
            cr!("702.4b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            p1_casts(t, "Memnite", &[], 0);
            p1_casts(t, "Memnite", &[], 0);
            casts(t, P0, "Memnite", &[], 0);
            is(t, c, (2, 4), &[]);
            casts(t, P0, "Divination", &[], 1);
            is(t, c, (2, 4), &[K::DoubleStrike]);
            is(t, b.mine, (2, 2), &[]);
            casts(t, P0, "Memnite", &[], 0);
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 16]);
            over(t, c, (2, 4), &[]);
            my_next(t);
            casts(t, P0, "Memnite", &[], 0);
            is(t, c, (2, 4), &[]);
            casts(t, P0, "Memnite", &[], 1);
            is(t, c, (2, 4), &[K::DoubleStrike]);
            // It's the first spell itself, and the card it exiles the second.
            vanish(t, c);
            my_next(t);
            let top = t.library_top(P0, "Memnite");
            let c = cast_n(t, P0, n, &[], 0);
            t.resolve();
            stacked(t, 1, "it entered");
            t.resolve_all();
            let top = t.g.current(top);
            assert_eq!(t.zone(top), Zone::Exile);
            ruling!("Equilibrium Adept", "If that permanent was the first spell you cast that turn, the next spell you cast that turn is your second spell.");
            cast_card_as(t, P0, top, CastMethod::Normal, &[], 1);
            t.resolve_all();
            assert!(t.on_battlefield(top));
            is(t, c, (2, 4), &[K::DoubleStrike]);
        }),
        // "Whenever you commit a crime during your turn, this creature gains indestructible
        // until end of turn. (Targeting opponents, anything they control, and/or cards in their
        // graveyards is a crime.)"
        ("Overzealous Muscle", |t, n| {
            cr!("700.13", "702.12b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let mine = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Forest");
            // No crimes: your own things, an opponent's crime.
            casts(t, P0, "Giant Growth", &[obj(b.mine)], 0);
            casts(t, P0, "Coffin Purge", &[obj(mine)], 0);
            casts(t, P0, "Healing Salve", &[pl(P0)], 0);
            casts(t, P1, "Giant Growth", &[obj(b.mine)], 0);
            is(t, c, (5, 4), &[]);
            // A crime, not during your turn.
            jump(t, P1);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            jump(t, P0);
            ruling!("Overzealous Muscle", "The spell or ability that constituted a crime doesn’t have to have resolved yet or at all.");
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1);
            is(t, c, (5, 4), &[K::Indestructible]);
            t.resolve_all();
            is(t, b.mine, (8, 8), &[]);
            cant_be_destroyed(t, c);
            over(t, c, (5, 4), &[]);
            my_next(t);
            ruling!(
                "Overzealous Muscle",
                "A player can commit only one crime per spell or ability they control."
            );
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let all = [obj(b.theirs), obj(ox), obj(b.mine)];
            casts(t, P0, "Seeds of Strength", &all, 1);
            is(t, c, (5, 4), &[K::Indestructible]);
            my_next(t);
            is(t, c, (5, 4), &[]);
            casts(t, P0, "Coffin Purge", &[obj(theirs)], 1);
            // An activated ability.
            let g = t.battlefield(P0, "Ghost Warden");
            t.activate(P0, g, 0, &[obj(ox)]).expect("its ability");
            stacked(t, 2, "an ability is a crime too");
            t.resolve_all();
            is(t, c, (5, 4), &[K::Indestructible]);
            over(t, c, (5, 4), &[]);
            t.g.destroy(c, None);
            assert!(!t.on_battlefield(c), "until end of turn");
        }),
    ]);
}

/// `is_hexproof` for a creature of P0's that the game's players are asked about with new
/// Shocks: casting them at other targets triggers nothing.
fn is_hexproof_now(t: &mut TestGame, id: ObjectId) {
    is_hexproof(t, id, P1);
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn a_card_is_cycled_a_creature_is_targeted_or_untapped() {
    cr!("603.2", "611.2a");
    cases(&[
        // "Whenever you cycle a card, you may have this enchantment become a 5/4 Dinosaur
        // creature with trample and haste in addition to its other types until end of turn."
        ("Reptilian Reflection", |t, n| {
            cr!("702.29a", "205.1b", "613.1d", "613.4b", "702.19b", "702.10b", "302.6", "514.2");
            let c = t.battlefield_sick(P0, n);
            t.battlefield(P0, "Sol Ring");
            discards_plainly(t, "Desert Cerodon");
            jump(t, P1);
            t.battlefield(P1, "Mountain");
            let x = t.hand(P1, "Desert Cerodon");
            act(t, P1, x, "cycling", &[]).expect("cycling");
            stacked(t, 1, "P1 cycled a card");
            t.resolve_all();
            jump(t, P0);
            let plain = |t: &TestGame| {
                has_types(t, c, &[CardType::Enchantment], &[]) && !t.obj(c).is_creature()
            };
            may(t, false);
            cycle(t, "Desert Cerodon", &["Mountain"]);
            stacked(t, 2, "P0 cycled a card");
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 1);
            assert!(plain(t), "declined");
            let hand = t.hand_size(P0);
            may(t, true);
            cycle(t, "Desert Cerodon", &["Mountain"]);
            ruling!(
                "Reptilian Reflection",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            t.resolve();
            assert_eq!((t.stack_len(), t.hand_size(P0)), (1, hand));
            is(t, c, (5, 4), &[K::Trample, K::Haste]);
            let both = [CardType::Enchantment, CardType::Creature];
            assert!(has_types(t, c, &both, &["Dinosaur"]));
            assert!(t.obj(c).chars.colors.iter().eq([Color::Red]));
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1);
            // It came this turn, but has haste; it tramples.
            let b = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(tramples(t, c, b, 2), 3);
            next_turn(t);
            assert!(plain(t), "until end of turn");
        }),
        // "Enchant creature. Whenever enchanted creature becomes the target of a spell or
        // ability, that spell or ability's controller gains control of that creature. (This
        // effect lasts indefinitely.)"
        ("Fractured Loyalty", |t, n| {
            cr!("603.2e", "115.1", "613.1b", "110.2");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let a = casts(t, P0, n, &[obj(c)], 0);
            assert!(attached(t, a, c));
            casts(t, P1, "Giant Growth", &[obj(other)], 0);
            // P2's spell: the ability of P0's Aura resolves first.
            cast_n(t, P2, "Giant Growth", &[obj(c)], 1);
            t.resolve();
            assert_eq!((t.stack_len(), whose(t, c)), (1, P2));
            t.resolve_all();
            is(t, c, (5, 5), &[]);
            assert_eq!([whose(t, other), whose(t, a)], [P0; 2]);
            // The spell of the Aura's controller.
            casts(t, P0, "Giant Growth", &[obj(c)], 1);
            assert_eq!(whose(t, c), P0);
            // P1's activated ability.
            let g = t.battlefield(P1, "Ghost Warden");
            t.activate(P1, g, 0, &[obj(c)]).expect("its ability");
            stacked(t, 2, "an ability");
            t.resolve();
            assert_eq!(whose(t, c), P1);
            t.resolve_all();
            // It lasts, even without the Aura.
            vanish(t, a);
            next_main(t, P1);
            assert_eq!(whose(t, c), P1);
            swing(t, P0, &[c]);
            assert_eq!(lives(t), [18, 20, 20]);
            casts(t, P0, "Giant Growth", &[obj(c)], 0);
            assert_eq!(whose(t, c), P1);
        }),
        // "Inspired — Whenever this creature becomes untapped, target creature you control gains
        // intimidate until end of turn."
        ("Warchanter of Mogis", |t, n| {
            cr!("207.2c", "603.3d", "701.26b", "603.2e", "702.13b", "514.2");
            let b = board(t);
            let green = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P1, "Memnite");
            ruling!(
                "Warchanter of Mogis",
                "Inspired abilities don’t trigger when the creature enters the battlefield."
            );
            let c = enters(t, P0, n, 0);
            next_main(t, P1);
            // Untapped already.
            trigger_at(t, P0, Step::Upkeep, 0);
            at(t, P0, Step::PrecombatMain);
            // Another creature untaps.
            tap(t, b.mine);
            casts(t, P0, "Vitalize", &[], 0);
            attack_n(t, &[c], 0);
            end_combat(t);
            next_main(t, P1);
            assert!(tapped(t, c));
            aim(t, b.mine);
            trigger_at(t, P0, Step::Upkeep, 1);
            ruling!("Warchanter of Mogis", "If an inspired ability triggers during your untap step, the ability will be put on the stack at the beginning of your upkeep.");
            only_targets(t, &[c, b.mine]);
            t.resolve_all();
            assert!(kw(t, b.mine, K::Intimidate) && !kw(t, c, K::Intimidate));
            at(t, P0, Step::PrecombatMain);
            attack_n(t, &[b.mine], 0);
            let can = [b.theirs, green, art].map(|x| legal_block(t, &[(x, b.mine)]));
            assert_eq!(can, [false, true, true], "red, green, an artifact");
            wears_off(t, b.mine, (2, 2), (2, 2), &[K::Intimidate]);
            my_next(t);
            tap(t, c);
            aim(t, c);
            ruling!("Warchanter of Mogis", "Inspired abilities trigger no matter how the creature becomes untapped: by the turn-based action at the beginning of the untap step or by a spell or ability.");
            cast_n(t, P0, "Vitalize", &[], 0);
            t.resolve();
            stacked(t, 1, "a spell untapped it");
            t.resolve_all();
            assert!(kw(t, c, K::Intimidate) && !kw(t, b.mine, K::Intimidate));
        }),
    ]);
}
