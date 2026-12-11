//! Structure-coverage tests (item `verified-gap-3`, round 2): instants and sorceries that
//! destroy — targeted with restrictions, "destroy all" with filters, modal charms, and
//! destroy spells with riders ("can't be regenerated", life, cards, damage) — each alone
//! keeping a round-trip card from being verified. Each case casts its card and checks what
//! it destroyed, a decoy for every target restriction and filter, every rider (with a
//! regeneration shield where regeneration is forbidden), and the false case of every
//! condition.

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn on(t: &TestGame, id: ObjectId) -> bool {
    t.on_battlefield(id)
}

/// Casts `name` from P0's hand choosing `modes`, one target per slot, and resolves it.
fn cast_modes(t: &mut TestGame, name: &str, modes: &[usize], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).modes(modes).go();
    t.resolve_all();
}

/// P1 gives `id` a regeneration shield (casting Regenerate).
fn shield(t: &mut TestGame, id: ObjectId) {
    cast_resolve(t, P1, "Regenerate", &[obj(id)]);
}

#[test]
fn destroy_targeted() {
    cr!("608.2", "701.8a", "115.1");
    cases(&[
        // "Destroy target land. If that land was legendary, its controller sacrifices
        // another land of their choice."
        ("Feast of Worms", |t, n| {
            let s = t.battlefield(P1, "Shizo, Death's Storehouse");
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P1, &[obj(f)]);
            cast_resolve(t, P0, n, &[obj(s)]);
            assert!(!offered(t).contains(&obj(b)), "a land");
            assert_eq!(last_offered(t), vec![obj(f)], "another land of theirs");
            assert!(!on(t, s) && !on(t, f), "legendary: another land sacrificed");
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Forest");
            let f = t2.battlefield(P1, "Forest");
            cast_resolve(&mut t2, P0, n, &[obj(a)]);
            assert!(!on(&t2, a) && on(&t2, f), "not legendary");
        }),
        // "Destroy target non-Swamp land. If that land was nonbasic, Choking Sands deals 2
        // damage to the land's controller."
        ("Choking Sands", |t, n| {
            let g = t.battlefield(P1, "Azorius Guildgate");
            let s = t.battlefield(P1, "Swamp");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!offered(t).contains(&obj(s)), "non-Swamp");
            assert!(!on(t, g));
            assert_eq!(t.life(P1), 18, "nonbasic");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!on(t, f));
            assert_eq!(t.life(P1), 18, "basic");
        }),
        // "Destroy target creature. If that creature was green or white, its controller
        // discards a card."
        ("Gloomlance", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!on(t, b));
            assert_eq!(t.hand_size(P1), 2, "green: discards");
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(t.hand_size(P1), 2, "red: no discard");
            let w = t.battlefield(P1, "Savannah Lions");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert_eq!(t.hand_size(P1), 1, "white: discards");
        }),
        // "Destroy all creatures target opponent controls. Draw a card for each creature
        // destroyed this way."
        ("Overwhelming Forces", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(!offered(t).contains(&pl(P0)), "an opponent");
            assert!(!on(t, a) && !on(t, b) && on(t, mine));
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "Destroy target artifact or enchantment with mana value X. It can't be
        // regenerated. You gain X life."
        ("Molder", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let m = t.battlefield(P1, "Mind Stone");
            let jar = t.battlefield(P1, "Welding Jar");
            super::structure_activated_2::act(t, P1, jar, "regenerate", &[obj(r)]).unwrap();
            t.resolve_all();
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).x(1).target(obj(r)).go();
            t.resolve_all();
            assert!(!offered(t).contains(&obj(m)), "mana value X");
            assert!(!on(t, r), "can't be regenerated");
            assert_eq!(t.life(P0), 21);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let p = t2.battlefield(P0, "Pacifism");
            assert!(t2.g.attach(p, obj(b)));
            let m = t2.battlefield(P1, "Mind Stone");
            let r = t2.battlefield(P1, "Sol Ring");
            let c = pay(&mut t2, P0, n);
            t2.lands(P0, "Wastes", 2);
            t2.cast(P0, c).x(2).target(obj(p)).go();
            t2.resolve_all();
            let o = offered(&t2);
            assert!(o.contains(&obj(m)) && !o.contains(&obj(r)) && !o.contains(&obj(b)));
            assert!(!on(&t2, p), "an enchantment with mana value 2");
            assert_eq!(t2.life(P0), 22);
        }),
        // "Destroy target creature with power 4 or greater. You gain 3 life."
        ("Triumphant Surge", |t, n| {
            let w = t.battlefield(P1, "Serra Angel");
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(g)), "power 4 or greater");
            assert!(!on(t, w), "power 4");
            assert_eq!(t.life(P0), 23);
        }),
        // "Destroy target artifact creature or black creature. It can't be regenerated."
        ("Purge", |t, n| {
            let k = t.battlefield(P1, "Dross Crocodile");
            let o = t.battlefield(P1, "Ornithopter");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            shield(t, k);
            cast_resolve(t, P0, n, &[obj(k)]);
            assert!(offered(t).contains(&obj(o)), "an artifact creature");
            assert!(!offered(t).contains(&obj(b)) && !offered(t).contains(&obj(r)));
            assert!(!on(t, k), "can't be regenerated");
        }),
        // "Destroy target artifact. Add {G}{G}{G}."
        ("Deconstruct", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!on(t, r));
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 3);
        }),
        // "Destroy target creature. Return up to one target creature card from your
        // graveyard to your hand."
        ("Lethal Protection", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.graveyard(P0, "Hill Giant");
            let f = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(b), obj(g)]);
            let ch = target_choices(t, P0);
            assert!(!ch[1].contains(&obj(f)) && !ch[1].contains(&obj(theirs)));
            assert!(!on(t, b));
            assert!(t.in_hand(P0, "Hill Giant"));
        }),
        // "Destroy target land. If {B} was spent to cast this spell, all creatures get
        // -1/-1 until end of turn."
        ("Rolling Spoil", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Llanowar Elves");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(e)), "a land");
            assert!(!on(t, f));
            assert!(on(t, e), "no {{B}} spent");
            let mut t2 = TestGame::new(2);
            let f = t2.battlefield(P1, "Forest");
            let e = t2.battlefield(P1, "Llanowar Elves");
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.lands(P0, "Forest", 2);
            t2.battlefield(P0, "Swamp");
            t2.battlefield(P0, "Wastes");
            let c = t2.hand(P0, n);
            t2.cast(P0, c).target(obj(f)).go();
            t2.resolve_all();
            assert!(!on(&t2, e));
            assert_eq!(t2.pt(b), (1, 1));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2), "until end of turn");
        }),
        // "Destroy target creature. It can't be regenerated. You lose life equal to that
        // creature's toughness."
        ("Devour in Shadow", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            shield(t, w);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!on(t, w), "can't be regenerated");
            assert_eq!(t.life(P0), 16);
        }),
        // "Destroy target land. Devastate deals 1 damage to each creature and each
        // player."
        ("Devastate", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Llanowar Elves");
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(e)), "a land");
            assert!(!on(t, f) && !on(t, e));
            assert_eq!(damage(t, mine), 1);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
        // "Destroy target artifact or enchantment. You gain life equal to its mana value."
        ("Terashi's Grasp", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Mind Stone");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(offered(t).contains(&obj(r)), "an artifact");
            assert!(!on(t, a));
            assert_eq!(t.life(P0), 23);
        }),
        // "Destroy target artifact with mana value 3 or less. You gain 3 life."
        ("Lucky Offering", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let big = t.battlefield(P1, "Moonsilver Spear");
            let three = t.battlefield(P1, "Manalith");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(big)), "mana value 3 or less");
            assert!(offered(t).contains(&obj(three)), "mana value 3");
            assert!(!offered(t).contains(&obj(b)), "an artifact");
            assert!(!on(t, r));
            assert_eq!(t.life(P0), 23);
        }),
        // "Destroy target land. Up to two target creatures can't block this turn."
        ("Seismic Shift", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            let s = pay(t, P0, n);
            t.answer_targets(P0, &[obj(f)]);
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.cast(P0, s).go();
            t.resolve_all();
            let ch = target_choices(t, P0);
            assert!(
                !ch[0].contains(&obj(a)) && !ch[0].contains(&obj(r)),
                "a land"
            );
            assert!(!ch[1].contains(&obj(r)), "creatures");
            assert!(!on(t, f));
            assert!(!t.g.can_block_at_all(a) && !t.g.can_block_at_all(b));
            assert!(t.g.can_block_at_all(c));
            next_turn(t);
            assert!(t.g.can_block_at_all(a), "this turn");
        }),
        // "Destroy target creature or planeswalker with mana value 3 or greater. Surveil
        // 1."
        ("Your Fate Ends Here", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let k = t.battlefield(P1, "Keepers of the Faith");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let r = t.battlefield(P1, "Manalith");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!offered(t).contains(&obj(b)), "mana value 3 or greater");
            assert!(offered(t).contains(&obj(k)), "mana value 3");
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert!(!offered(t).contains(&obj(r)), "a creature or planeswalker");
            assert!(!on(t, g));
            assert_eq!(surveils(t), vec![1]);
        }),
        // "Choose target creature you control. Destroy all creatures with power less than
        // that creature's power."
        ("Mandate of Abaddon", |t, n| {
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let h = t.battlefield(P1, "Hill Giant");
            let theirs_big = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!offered(t).contains(&obj(theirs_big)), "you control");
            assert!(!on(t, b) && !on(t, mine));
            assert!(on(t, g) && on(t, h) && on(t, theirs_big), "power 3 or more");
        }),
        // "Destroy target artifact, creature, or land. Aftershock deals 3 damage to you."
        ("Aftershock", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(e)), "artifact, creature or land");
            assert!(offered(t).contains(&obj(r)) && offered(t).contains(&obj(b)));
            assert!(!on(t, f));
            assert_eq!(t.life(P0), 17);
        }),
        // "Target creature gets -3/-0 until end of turn. Then if that creature's power is 0
        // or less, destroy it."
        ("Depressurize", |t, n| {
            let b = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!on(t, b), "power 0");
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(on(t, w), "power 3");
            assert_eq!(t.pt(w), (3, 4));
            next_turn(t);
            assert_eq!(t.pt(w), (6, 4));
        }),
        // "Destroy target creature with power 4 or greater. It can't be regenerated."
        ("Reprisal", |t, n| {
            let w = t.battlefield(P1, "Serra Angel");
            let g = t.battlefield(P1, "Hill Giant");
            shield(t, w);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(g)));
            assert!(!on(t, w), "power 4; can't be regenerated");
        }),
        // "Destroy target enchantment and all other enchantments with the same name as
        // that enchantment."
        ("Echoing Calm", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P0, "Glorious Anthem");
            let o = t.battlefield(P1, "Intangible Virtue");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(r)), "an enchantment");
            assert!(!on(t, a) && !on(t, b));
            assert!(on(t, o), "another name");
        }),
        // "Destroy target land. Threshold — If there are seven or more cards in your
        // graveyard, instead destroy that land and Rancid Earth deals 1 damage to each
        // creature and each player."
        ("Rancid Earth", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Llanowar Elves");
            for _ in 0..7 {
                t.graveyard(P1, "Grizzly Bears");
            }
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(e)), "a land");
            assert!(!on(t, f) && on(t, e));
            assert_eq!(
                t.life(P1),
                20,
                "no threshold: seven cards in an opponent's graveyard"
            );
            let mut t2 = TestGame::new(2);
            for _ in 0..7 {
                t2.graveyard(P0, "Grizzly Bears");
            }
            let f = t2.battlefield(P1, "Forest");
            let e = t2.battlefield(P1, "Llanowar Elves");
            cast_resolve(&mut t2, P0, n, &[obj(f)]);
            assert!(!on(&t2, f) && !on(&t2, e));
            assert_eq!((t2.life(P0), t2.life(P1)), (19, 19));
        }),
        // "Destroy target attacking or blocking creature. Bolster 1."
        ("Enduring Victory", |t, n| {
            let mine = t.battlefield(P0, "Llanowar Elves");
            let big = t.battlefield(P0, "Craw Wurm");
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(a, pl(P0)), (x, pl(P0))]);
            block(t, P0, &[(big, x)]);
            t.advance_to(P1, Step::DeclareBlockers);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(home)), "attacking or blocking");
            assert!(offered(t).contains(&obj(big)), "a blocking creature");
            assert!(!on(t, a));
            assert_eq!(
                (t.counters(mine, "+1/+1"), t.counters(big, "+1/+1")),
                (1, 0)
            );
        }),
        // "Destroy target enchantment. You gain life equal to its mana value."
        ("Serene Offering", |t, n| {
            let a = t.battlefield(P1, "Goliath Hatchery");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(r)), "an enchantment");
            assert!(!on(t, a));
            assert_eq!(t.life(P0), 26);
        }),
        // "Destroy target land. Star of Extinction deals 20 damage to each creature and
        // each planeswalker."
        ("Star of Extinction", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let w = t.battlefield(P0, "Craw Wurm");
            let a = t.battlefield(P1, "Ajani Goldmane");
            let dm = t.battlefield(P1, "Darksteel Myr");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(
                !offered(t).contains(&obj(w)) && !offered(t).contains(&obj(a)),
                "a land"
            );
            assert!(!on(t, f) && !on(t, w) && !on(t, a));
            assert_eq!(damage(t, dm), 20, "20 damage (indestructible: it survives)");
            assert_eq!((t.life(P0), t.life(P1)), (20, 20), "not players");
        }),
        // "Destroy target non-Zombie creature. It can't be regenerated. Return up to one
        // target Zombie card from your graveyard to your hand."
        ("Cruel Revival", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let z = t.battlefield(P1, "Walking Corpse");
            let gz = t.graveyard(P0, "Walking Corpse");
            let gb = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Walking Corpse");
            shield(t, b);
            cast_resolve(t, P0, n, &[obj(b), obj(gz)]);
            let ch = target_choices(t, P0);
            assert!(!ch[0].contains(&obj(z)), "non-Zombie");
            assert!(!ch[1].contains(&obj(gb)), "a Zombie card");
            assert!(!ch[1].contains(&obj(theirs)), "your graveyard");
            assert!(!on(t, b), "can't be regenerated");
            assert_eq!(t.zone(gz), Zone::Hand(P0));
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Destroy target
        // nonblack creature. It can't be regenerated. Its controller loses 2 life."
        ("Death Bomb", |t, n| {
            let mine = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let k = t.battlefield(P1, "Dross Crocodile");
            t.battlefield(P0, "Sol Ring");
            shield(t, b);
            t.answer_choose(P0, &[obj(mine)]);
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(
                last_offered(t),
                vec![obj(mine)],
                "sacrifice a creature (yours)"
            );
            assert!(!offered(t).contains(&obj(k)), "nonblack");
            assert!(!on(t, mine), "sacrificed");
            assert!(!on(t, b), "can't be regenerated");
            assert_eq!(t.life(P1), 18);
        }),
        // "Twinstrike deals 2 damage to each of two target creatures. Hellbent — Destroy
        // those creatures instead if you have no cards in hand."
        ("Twinstrike", |t, n| {
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            t.hand(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a), obj(b)]);
            assert!(
                target_choices(t, P0).iter().all(|c| !c.contains(&obj(r))),
                "creatures"
            );
            assert_eq!((damage(t, a), damage(t, b)), (2, 2));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Craw Wurm");
            let b = t2.battlefield(P1, "Hill Giant");
            cast_resolve(&mut t2, P0, n, &[obj(a), obj(b)]);
            assert!(!on(&t2, a) && !on(&t2, b), "hellbent");
        }),
    ]);
}

#[test]
fn destroy_all() {
    cr!("608.2", "701.8a", "701.19c");
    cases(&[
        // "Radiance — Destroy target enchantment and each other enchantment that shares a
        // color with it."
        ("Leave No Trace", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P0, "Intangible Virtue");
            let g = t.battlefield(P1, "Seed the Land");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(r)), "an enchantment");
            assert!(!on(t, a) && !on(t, b), "white");
            assert!(on(t, g), "green");
        }),
        // "Destroy all creatures with power 4 or greater. They can't be regenerated."
        ("Retribution of the Meek", |t, n| {
            let w = t.battlefield(P1, "Serra Angel");
            let g = t.battlefield(P1, "Hill Giant");
            let k = t.battlefield(P0, "Dross Crocodile");
            shield(t, w);
            cast_resolve(t, P0, n, &[]);
            assert!(!on(t, w), "power 4; can't be regenerated");
            assert!(!on(t, k));
            assert!(on(t, g), "power 3");
        }),
        // "As an additional cost to cast this spell, pay X life. Destroy all artifacts and
        // creatures with mana value X or less."
        ("Vicious Rivalry", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let f = t.battlefield(P1, "Forest");
            let c = pay(t, P0, n);
            t.cast(P0, c).x(2).go();
            t.resolve_all();
            assert_eq!(t.life(P0), 18, "paid 2 life");
            assert!(!on(t, r) && !on(t, b));
            assert!(on(t, g) && on(t, f));
        }),
        // "Destroy all creatures, then search target opponent's library for up to three
        // creature cards and put them into their graveyard. Then that player shuffles."
        ("Life's Finale", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let x = t.library_top(P1, "Hill Giant");
            let y = t.library_top(P1, "Craw Wurm");
            let f = t.library_top(P1, "Forest");
            t.answer_choose(P1, &[]);
            t.answer_choose(P0, &[obj(x), obj(y)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(!offered(t).contains(&pl(P0)), "an opponent");
            assert!(!on(t, a) && !on(t, b));
            assert!(!last_offered(t).contains(&obj(f)), "creature cards");
            assert!(t.in_graveyard(P1, "Hill Giant") && t.in_graveyard(P1, "Craw Wurm"));
            assert!(shuffled(t, P1));
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Destroy all
        // creatures that share a creature type with the sacrificed creature. They can't be
        // regenerated."
        ("Endemic Plague", |t, n| {
            let s = t.battlefield(P0, "Walking Corpse");
            let z = t.battlefield(P1, "Dross Crocodile");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            shield(t, z);
            t.answer_choose(P0, &[obj(s)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                last_offered(t),
                vec![obj(s)],
                "sacrifice a creature (yours)"
            );
            assert!(!on(t, s));
            assert!(!on(t, z), "a Zombie; can't be regenerated");
            assert!(on(t, b));
        }),
        // "Any player may have Breaking Point deal 6 damage to them. If no one does,
        // destroy all creatures. Creatures destroyed this way can't be regenerated."
        ("Breaking Point", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            shield(t, b);
            t.answer_yes(P0, false);
            t.answer_yes(P1, false);
            cast_resolve(t, P0, n, &[]);
            assert!(!on(t, b), "can't be regenerated");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            t2.answer_yes(P1, true);
            cast_resolve(&mut t2, P0, n, &[]);
            assert!(on(&t2, b));
            assert_eq!(t2.life(P1), 14);
        }),
    ]);
}

#[test]
fn destroy_modal() {
    cr!("608.2", "700.2a", "701.8a");
    cases(&[
        // "Choose one or both — • 5 damage to target creature or planeswalker. • Destroy
        // target Equipment."
        ("Molten Rebuke", |t, n| {
            let w = t.battlefield(P1, "Gigantosaurus");
            let e = t.battlefield(P1, "Bonesplitter");
            let r = t.battlefield(P1, "Sol Ring");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            cast_modes(t, n, &[0, 1], &[obj(w), obj(e)]);
            let ch = target_choices(t, P0);
            assert!(ch[0].contains(&obj(pw)) && !ch[0].contains(&obj(r)));
            assert!(!ch[1].contains(&obj(r)), "an Equipment");
            assert_eq!(damage(t, w), 5);
            assert!(!on(t, e));
        }),
        // "Choose one — • Damage equal to the number of lands you control to target
        // creature. • Destroy target land creature or nonbasic land."
        ("Bumi Bash", |t, n| {
            let g = t.battlefield(P1, "Azorius Guildgate");
            let f = t.battlefield(P1, "Forest");
            cast_modes(t, n, &[1], &[obj(g)]);
            assert!(!offered(t).contains(&obj(f)), "nonbasic");
            assert!(!on(t, g));
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, "Living Plane");
            let f = t3.battlefield(P1, "Forest");
            cast_modes(&mut t3, n, &[1], &[obj(f)]);
            assert!(!on(&t3, f), "a land creature (a basic land)");
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Pheres-Band Centaurs");
            t2.battlefield(P1, "Forest");
            cast_modes(&mut t2, n, &[0], &[obj(w)]);
            assert_eq!(damage(&t2, w), 4, "the four lands that paid");
        }),
        // "Choose one — • Destroy target artifact. • Destroy target creature with
        // defender."
        ("Deface", |t, n| {
            let w = t.battlefield(P1, "Wall of Wood");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[1], &[obj(w)]);
            assert!(!offered(t).contains(&obj(b)), "defender");
            assert!(!on(t, w));
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            cast_modes(&mut t2, n, &[0], &[obj(r)]);
            assert!(!on(&t2, r));
        }),
        // "Choose one — • Destroy all creatures. • Destroy all artifacts and
        // enchantments."
        ("Cleansing Nova", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[]);
            assert!(!on(t, b) && on(t, r));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            let a = t2.battlefield(P0, "Glorious Anthem");
            cast_modes(&mut t2, n, &[1], &[]);
            assert!(on(&t2, b) && !on(&t2, r) && !on(&t2, a));
        }),
        // "Choose one — • Creatures you control get +2/+1 until end of turn. • Destroy
        // target artifact or enchantment. You gain 2 life."
        ("Thorin's Last Stand", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[]);
            assert_eq!((t.pt(b), t.pt(theirs)), ((4, 3), (2, 2)));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2));
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            let a = t2.battlefield(P1, "Glorious Anthem");
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[obj(r)]);
            assert!(offered(&t2).contains(&obj(a)) && !offered(&t2).contains(&obj(b)));
            assert!(!on(&t2, r));
            assert_eq!(t2.life(P0), 22);
        }),
        // "Choose one — • Destroy target Plains and target white creature. • Destroy
        // target Island and target blue creature."
        ("Reign of Chaos", |t, n| {
            let p = t.battlefield(P1, "Plains");
            let w = t.battlefield(P1, "Savannah Lions");
            let i = t.battlefield(P1, "Island");
            let u = t.battlefield(P1, "Tolarian Scholar");
            cast_modes(t, n, &[0], &[obj(p), obj(w)]);
            let ch = target_choices(t, P0);
            assert!(!ch[0].contains(&obj(i)) && !ch[1].contains(&obj(u)));
            assert!(!on(t, p) && !on(t, w) && on(t, i) && on(t, u));
            let mut t2 = TestGame::new(2);
            let i = t2.battlefield(P1, "Island");
            let u = t2.battlefield(P1, "Tolarian Scholar");
            cast_modes(&mut t2, n, &[1], &[obj(i), obj(u)]);
            assert!(!on(&t2, i) && !on(&t2, u));
        }),
        // "Choose one — • Target creature gains first strike until end of turn. • Target
        // player gains 2 life. • Destroy target Aura."
        ("Hope Charm", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Pacifism");
            assert!(t.g.attach(a, obj(b)));
            let e = t.battlefield(P1, "Glorious Anthem");
            cast_modes(t, n, &[2], &[obj(a)]);
            assert!(!offered(t).contains(&obj(e)), "an Aura");
            assert!(!on(t, a));
            let mut t2 = TestGame::new(2);
            cast_modes(&mut t2, n, &[1], &[pl(P0)]);
            assert_eq!(t2.life(P0), 22);
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P0, "Grizzly Bears");
            cast_modes(&mut t3, n, &[0], &[obj(b)]);
            assert!(kw(&t3, b, K::FirstStrike));
            next_turn(&mut t3);
            assert!(!kw(&t3, b, K::FirstStrike), "until end of turn");
        }),
        // "Choose one — • Destroy target artifact. • Target attacking creature gets +2/+2
        // until end of turn."
        ("Raze the Effigy", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(r)]);
            assert!(!on(t, r));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Grizzly Bears");
            let home = t2.battlefield(P0, "Grizzly Bears");
            declare(&mut t2, &[(a, pl(P1))]);
            t2.advance_to(P0, Step::DeclareAttackers);
            cast_modes(&mut t2, n, &[1], &[obj(a)]);
            assert!(!offered(&t2).contains(&obj(home)), "attacking");
            assert_eq!(t2.pt(a), (4, 4));
            next_turn(&mut t2);
            assert_eq!(t2.pt(a), (2, 2));
        }),
        // "Choose one — • Creatures you control get +1/+1 until end of turn. • Destroy
        // target creature with power 4 or greater."
        ("Defend the Campus", |t, n| {
            let w = t.battlefield(P1, "Serra Angel");
            let g = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[1], &[obj(w)]);
            assert!(!offered(t).contains(&obj(g)));
            assert!(!on(t, w), "power 4");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let theirs = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[0], &[]);
            assert_eq!((t2.pt(b), t2.pt(theirs)), ((3, 3), (2, 2)));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
        }),
        // "Choose one — • Destroy target creature with toughness 4 or greater. • Destroy
        // target enchantment."
        ("Destroy Evil", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[0], &[obj(w)]);
            assert!(!offered(t).contains(&obj(g)), "toughness 4 or greater");
            assert!(!on(t, w));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Glorious Anthem");
            cast_modes(&mut t2, n, &[1], &[obj(a)]);
            assert!(!on(&t2, a));
        }),
        // "Choose one — • All creatures get -1/-1 until end of turn. • Destroy target
        // enchantment. • Regenerate each creature you control."
        ("Golgari Charm", |t, n| {
            let e = t.battlefield(P1, "Llanowar Elves");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_modes(t, n, &[0], &[]);
            assert!(!on(t, e));
            assert_eq!(t.pt(b), (1, 1));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let theirs = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[2], &[]);
            cast_resolve(&mut t2, P0, "Cleansing Nova", &[]);
            assert!(on(&t2, b), "regenerated");
            assert!(!on(&t2, theirs), "each creature you control");
            let mut t3 = TestGame::new(2);
            let a = t3.battlefield(P1, "Glorious Anthem");
            let r = t3.battlefield(P1, "Sol Ring");
            cast_modes(&mut t3, n, &[1], &[obj(a)]);
            assert!(!offered(&t3).contains(&obj(r)), "an enchantment");
            assert!(!on(&t3, a));
        }),
        // "Choose one — • Destroy all Dragon creatures. • Destroy all non-Dragon
        // creatures."
        ("Crux of Fate", |t, n| {
            let d = t.battlefield(P1, "Shivan Dragon");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[]);
            assert!(!on(t, d) && on(t, b));
            let mut t2 = TestGame::new(2);
            let d = t2.battlefield(P1, "Shivan Dragon");
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[]);
            assert!(on(&t2, d) && !on(&t2, b));
        }),
        // "Choose one — • Destroy target Aura attached to a creature. • Target Soldier
        // creature gets +2/+2 until end of turn. • Creatures you control gain vigilance
        // until end of turn."
        ("Piety Charm", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Pacifism");
            assert!(t.g.attach(a, obj(b)));
            let f = t.battlefield(P1, "Forest");
            let wg = t.battlefield(P1, "Wild Growth");
            assert!(t.g.attach(wg, obj(f)));
            let ga = t.battlefield(P1, "Glorious Anthem");
            cast_modes(t, n, &[0], &[obj(a)]);
            assert!(!offered(t).contains(&obj(wg)), "attached to a creature");
            assert!(!offered(t).contains(&obj(ga)), "an Aura");
            assert!(!on(t, a));
            let mut t2 = TestGame::new(2);
            let s = t2.battlefield(P0, "Elite Vanguard");
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[obj(s)]);
            assert!(!offered(&t2).contains(&obj(b)), "a Soldier");
            assert_eq!(t2.pt(s), (4, 3));
            next_turn(&mut t2);
            assert_eq!(t2.pt(s), (2, 1), "until end of turn");
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P0, "Grizzly Bears");
            let theirs = t3.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t3, n, &[2], &[]);
            assert!(kw(&t3, b, K::Vigilance) && !kw(&t3, theirs, K::Vigilance));
            next_turn(&mut t3);
            assert!(!kw(&t3, b, K::Vigilance));
        }),
        // "Choose one or both — • 3 damage to target creature. • Destroy target
        // noncreature artifact."
        ("Overwhelming Surge", |t, n| {
            let g = t.battlefield(P1, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            let o = t.battlefield(P1, "Ornithopter");
            cast_modes(t, n, &[0, 1], &[obj(g), obj(r)]);
            let ch = target_choices(t, P0);
            assert!(!ch[0].contains(&obj(r)), "a creature");
            assert!(!ch[1].contains(&obj(o)), "noncreature");
            assert_eq!(damage(t, g), 3);
            assert!(!on(t, r));
        }),
        // "Choose one — • Destroy target creature with toughness 4 or greater. You gain 1
        // life. • You draw a card and gain 2 life."
        ("Surgical Precision", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[0], &[obj(w)]);
            assert!(!offered(t).contains(&obj(g)));
            assert!(!on(t, w));
            assert_eq!(t.life(P0), 21);
            let mut t2 = TestGame::new(2);
            cast_modes(&mut t2, n, &[1], &[]);
            assert_eq!((t2.life(P0), t2.hand_size(P0)), (22, 1));
        }),
        // "Choose one — • Destroy target artifact. • Destroy target creature with
        // defender. • 1 damage to each creature your opponents control."
        ("Smash to Dust", |t, n| {
            let e = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Llanowar Elves");
            cast_modes(t, n, &[2], &[]);
            assert_eq!(damage(t, e), 1);
            assert!(on(t, mine) && damage(t, mine) == 0);
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Wall of Wood");
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[obj(w)]);
            assert!(!offered(&t2).contains(&obj(b)), "with defender");
            assert!(!on(&t2, w));
            let mut t3 = TestGame::new(2);
            let r = t3.battlefield(P1, "Sol Ring");
            let b = t3.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t3, n, &[0], &[obj(r)]);
            assert!(!offered(&t3).contains(&obj(b)), "an artifact");
            assert!(!on(&t3, r));
        }),
        // "Choose one — • Target creature gets +3/+3 until end of turn. • Destroy target
        // creature with flying."
        ("Sarkhan's Resolve", |t, n| {
            let f = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[1], &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)), "with flying");
            assert!(!on(t, f));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_modes(&mut t2, n, &[0], &[obj(b)]);
            assert_eq!(t2.pt(b), (5, 5));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
        }),
        // "Choose one — • Destroy target Vehicle. • 6 damage to target creature or
        // planeswalker."
        ("Crash and Burn", |t, n| {
            let v = t.battlefield(P1, "Cryptcaller Chariot");
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(v)]);
            assert!(!offered(t).contains(&obj(r)), "a Vehicle");
            assert!(!on(t, v));
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Gigantosaurus");
            let pw = t2.battlefield(P1, "Ajani Goldmane");
            cast_modes(&mut t2, n, &[1], &[obj(w)]);
            assert!(offered(&t2).contains(&obj(pw)), "a planeswalker");
            assert_eq!(damage(&t2, w), 6);
        }),
        // "Choose one — • Damage equal to the number of creatures you control to target
        // creature or planeswalker. • Destroy target enchantment."
        ("Coordinated Maneuver", |t, n| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let f = t.battlefield(P1, "Forest");
            cast_modes(t, n, &[0], &[obj(w)]);
            assert!(offered(t).contains(&obj(pw)) && !offered(t).contains(&obj(f)));
            assert_eq!(damage(t, w), 2);
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Glorious Anthem");
            let r = t2.battlefield(P1, "Sol Ring");
            cast_modes(&mut t2, n, &[1], &[obj(a)]);
            assert!(!offered(&t2).contains(&obj(r)), "an enchantment");
            assert!(!on(&t2, a));
        }),
        // "Choose one — • Destroy target monocolored creature. • Destroy target artifact
        // or enchantment. • Draw two cards, then discard a card."
        ("Sultai Charm", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let m = t.battlefield(P1, "General Ferrous Rokiric");
            let o = t.battlefield(P1, "Ornithopter");
            cast_modes(t, n, &[0], &[obj(b)]);
            assert!(!offered(t).contains(&obj(m)), "monocolored");
            ruling!("Sultai Charm", "Colorless creatures aren't monocolored.");
            assert!(!offered(t).contains(&obj(o)), "colorless isn't monocolored");
            assert!(!on(t, b));
            let mut t2 = TestGame::new(2);
            let top = t2.library_top(P0, "Hill Giant");
            t2.answer_choose(P0, &[obj(top)]);
            cast_modes(&mut t2, n, &[2], &[]);
            assert_eq!(t2.hand_size(P0), 1);
            assert!(t2.in_graveyard(P0, "Hill Giant"));
            let mut t3 = TestGame::new(2);
            let a = t3.battlefield(P1, "Glorious Anthem");
            let r = t3.battlefield(P1, "Sol Ring");
            let b = t3.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t3, n, &[1], &[obj(a)]);
            assert!(offered(&t3).contains(&obj(r)) && !offered(&t3).contains(&obj(b)));
            assert!(!on(&t3, a));
        }),
        // "Choose one — • Destroy target artifact. • 4 damage to target creature with
        // flying."
        ("Shredded Sails", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(r)]);
            assert!(!on(t, r));
            let mut t2 = TestGame::new(2);
            let f = t2.battlefield(P1, "Serra Angel");
            t2.g.add_counters(obj(f), "+1/+1", 1, None);
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[obj(f)]);
            assert!(!offered(&t2).contains(&obj(b)), "with flying");
            assert_eq!(damage(&t2, f), 4);
        }),
        // "Choose one — • Return target creature card from your graveyard to the
        // battlefield. • Destroy target creature."
        ("Live or Die", |t, n| {
            let g = t.graveyard(P0, "Craw Wurm");
            let f = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Hill Giant");
            cast_modes(t, n, &[0], &[obj(g)]);
            assert!(!offered(t).contains(&obj(f)), "a creature card");
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            cast_modes(&mut t2, n, &[1], &[obj(b)]);
            assert!(!offered(&t2).contains(&obj(r)), "a creature");
            assert!(!on(&t2, b));
        }),
        // "Choose one — • Destroy target creature with flying. • Destroy target
        // artifact."
        ("Crushing Vines", |t, n| {
            let f = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!on(t, f));
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            cast_modes(&mut t2, n, &[1], &[obj(r)]);
            assert!(!on(&t2, r));
        }),
        // "Choose one — • Destroy target Cleric. • Return target Cleric card from your
        // graveyard to your hand. • Target player loses 2 life."
        ("Misery Charm", |t, n| {
            let c = t.battlefield(P1, "Keepers of the Faith");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[obj(c)]);
            assert!(!offered(t).contains(&obj(b)), "a Cleric");
            assert!(!on(t, c));
            let mut t2 = TestGame::new(2);
            cast_modes(&mut t2, n, &[2], &[pl(P1)]);
            assert_eq!(t2.life(P1), 18);
            let mut t3 = TestGame::new(2);
            let k = t3.graveyard(P0, "Keepers of the Faith");
            let b = t3.graveyard(P0, "Grizzly Bears");
            let theirs = t3.graveyard(P1, "Keepers of the Faith");
            cast_modes(&mut t3, n, &[1], &[obj(k)]);
            assert!(!offered(&t3).contains(&obj(b)), "a Cleric card");
            assert!(!offered(&t3).contains(&obj(theirs)), "your graveyard");
            assert!(t3.in_hand(P0, "Keepers of the Faith"));
        }),
        // "Choose one — • Destroy target enchantment. • Exile target attacking creature. •
        // Draw a card, then discard a card."
        ("Treva's Charm", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            cast_modes(t, n, &[0], &[obj(a)]);
            assert!(!on(t, a));
            let mut t2 = TestGame::new(2);
            t2.set_step(P1, Step::PrecombatMain);
            let x = t2.battlefield(P1, "Grizzly Bears");
            let home = t2.battlefield(P1, "Grizzly Bears");
            declare(&mut t2, &[(x, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            cast_modes(&mut t2, n, &[1], &[obj(x)]);
            assert!(!offered(&t2).contains(&obj(home)), "attacking");
            assert_eq!(t2.zone(x), Zone::Exile);
            let mut t3 = TestGame::new(2);
            let top = t3.library_top(P0, "Hill Giant");
            t3.answer_choose(P0, &[obj(top)]);
            cast_modes(&mut t3, n, &[2], &[]);
            assert_eq!(t3.hand_size(P0), 0, "drew a card, then discarded it");
            assert!(t3.in_graveyard(P0, "Hill Giant"));
        }),
        // "Choose one — • Destroy all tapped creatures. • Destroy all untapped creatures."
        ("Split Up", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(a);
            cast_modes(t, n, &[0], &[]);
            assert!(!on(t, a) && on(t, b));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Grizzly Bears");
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.g.tap(a);
            cast_modes(&mut t2, n, &[1], &[]);
            assert!(on(&t2, a) && !on(&t2, b));
        }),
        // "Choose one — • Destroy target creature with flying. • Destroy target
        // enchantment."
        ("Crushing Canopy", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(a)]);
            assert!(!offered(t).contains(&obj(r)), "an enchantment");
            assert!(!on(t, a));
            let mut t2 = TestGame::new(2);
            let f = t2.battlefield(P1, "Sunspire Griffin");
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[0], &[obj(f)]);
            assert!(!offered(&t2).contains(&obj(b)), "with flying");
            assert!(!on(&t2, f));
        }),
        // "Choose one — • Keep Out deals 4 damage to target tapped creature. • Destroy
        // target enchantment."
        ("Keep Out", |t, n| {
            let w = t.battlefield(P1, "Ancient Brontodon");
            let u = t.battlefield(P1, "Craw Wurm");
            t.g.tap(w);
            cast_modes(t, n, &[0], &[obj(w)]);
            assert!(!offered(t).contains(&obj(u)), "tapped");
            assert_eq!(damage(t, w), 4);
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Glorious Anthem");
            cast_modes(&mut t2, n, &[1], &[obj(a)]);
            assert!(!on(&t2, a));
        }),
        // "Choose one — • Destroy target Vampire. • Destroy target enchantment."
        ("Cleansing Ray", |t, n| {
            let v = t.battlefield(P1, "Voldaren Epicure");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[obj(v)]);
            assert!(!offered(t).contains(&obj(b)), "a Vampire");
            assert!(!on(t, v));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Glorious Anthem");
            cast_modes(&mut t2, n, &[1], &[obj(a)]);
            assert!(!on(&t2, a));
        }),
    ]);
}

#[test]
fn destroy_rulings() {
    cr!("608.2b", "601.2h");
    cases(&[
        ("Triumphant Surge", |t, n| {
            ruling!("Triumphant Surge", "You won’t gain 3 life.");
            let w = t.battlefield(P1, "Craw Wurm");
            cast_losing_target(t, n, w);
            assert_eq!(t.life(P0), 20);
        }),
        ("Mandate of Abaddon", |t, n| {
            ruling!("Mandate of Abaddon", "no creatures will be destroyed");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_losing_target(t, n, g);
            assert!(on(t, b));
        }),
        ("Death Bomb", |t, n| {
            ruling!(
                "Death Bomb",
                "you cannot cast it without sacrificing a creature"
            );
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).target(obj(b)).try_go().is_err(),
                "no creature to sacrifice"
            );
        }),
    ]);
}
