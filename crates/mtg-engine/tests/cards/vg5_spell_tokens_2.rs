//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that create a
//! counted number of creature tokens (for each land, creature, creature card, color; X;
//! half, rounded up; your life total) or tokens with riders (counters, scry, life, Roles,
//! earthbend, empower Jace, damage prevention), each alone keeping a round-trip card from
//! being verified. Every count has decoys for each of its qualities.

use super::vg5_common::*;
use super::vg5_spell_tokens::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};
use KeywordKind as K;

/// Casts `c` for P0 with `m` and X = `x`, paid with new lands `cost` (all of them), and
/// resolves the stack.
fn cast_x_for(t: &mut TestGame, c: ObjectId, m: CastMethod, x: i64, cost: &str) {
    mana(t, P0, cost);
    t.cast(P0, c).method(m).x(x).go();
    assert_eq!(untapped_lands(t, P0), 0, "it costs {cost}");
    t.resolve_all();
}

/// Asserts that P0 controls exactly one Role token on `host`, named `name` (CR 111.10,
/// 303.7), a colorless Aura Role enchantment; returns it.
pub fn role(t: &mut TestGame, name: &str, host: ObjectId) -> ObjectId {
    t.g.recompute();
    let rs: Vec<ObjectId> = tokens(t, P0, "Role")
        .into_iter()
        .filter(|r| t.obj_now(*r).attached_to == Some(obj(host)))
        .collect();
    assert_eq!(rs.len(), 1, "one Role on it");
    let o = t.obj_now(rs[0]);
    assert_eq!(o.chars.name, name);
    assert!(o.chars.is(CardType::Enchantment) && o.chars.has_subtype("Aura"));
    assert_eq!(o.chars.colors.iter().count(), 0, "colorless");
    rs[0]
}

/// The attackers `p` could last block, and with what: the creatures offered as blockers.
pub fn could_block(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::DeclareBlockers { options } if q == p => Some(
                options
                    .into_iter()
                    .filter(|(_, a)| !a.is_empty())
                    .map(|(b, _)| b)
                    .collect(),
            ),
            _ => None,
        })
        .expect("blocks were asked")
}

/// Checks the decayed token `z` of P0's (a 2/2), from P0's main phase: it can't block on
/// P1's turn, and it's sacrificed at end of combat when it attacks (CR 702.147a).
pub fn check_decayed(t: &mut TestGame, z: ObjectId) {
    let wall = t.battlefield(P0, "Wall of Ice");
    let g = t.battlefield(P1, "Hill Giant");
    t.advance_to(P1, Step::PrecombatMain);
    declare(t, &[(g, pl(P0))]);
    t.advance_to(P1, Step::EndOfCombat);
    let b = could_block(t, P0);
    assert!(b.contains(&wall) && !b.contains(&z), "it can't block");
    t.advance_to(P0, Step::PrecombatMain);
    assert!(t.on_battlefield(z));
    let l = t.life(P1);
    declare(t, &[(z, pl(P1))]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), l - 2, "it attacked");
    assert!(t.on_battlefield(z), "until end of combat");
    t.resolve_all();
    assert!(was_sacrificed(t, P0, z), "sacrificed at end of combat");
}

#[test]
fn a_token_for_each() {
    cr!("111.3", "608.2c", "608.2h", "701.22a");
    cases(&[
        // "Create a 1/1 white Ally creature token for each Plains you control. Scry 2."
        ("Gather the White Lotus", |t, n| {
            t.battlefield(P0, "Plains");
            // Temple Garden is a Forest Plains.
            t.battlefield(P0, "Temple Garden");
            t.battlefield(P0, "Forest");
            t.lands(P1, "Plains", 2);
            // {4}{W}: one more Plains.
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 3, "Plains you control");
            toks(t, P0, 3, tok(&["Ally"], (1, 1), &[White], &[]));
            assert_eq!(scries(t), vec![2]);
        }),
        // "Create a 1/1 white Kor Soldier creature token for each creature you control.
        // Rebound"
        ("Nomads' Assembly", |t, n| {
            cr!("702.88a");
            let kor = || tok(&["Kor", "Soldier"], (1, 1), &[White], &[]);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 2);
            toks(t, P0, 2, kor());
            assert!(t.in_exile(n), "rebound");
            // Cast again next upkeep, not P1's: four creatures now.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(ntok(t, P0) == 2 && t.in_exile(n), "your next upkeep");
            t.advance_to(P0, Step::Upkeep);
            t.answer_yes(P0, true);
            t.resolve_all();
            toks(t, P0, 6, kor());
            ruling!(
                "Nomads' Assembly",
                "If you cast a card from exile this way, it will go to your graveyard when it resolves"
            );
            assert!(t.in_graveyard(P0, n));
        }),
        // "Create a number of 5/5 red and green Elemental creature tokens equal to the
        // number of colors among permanents you control. Then you gain life equal to the
        // number of creatures you control."
        ("Elemental Spectacle", |t, n| {
            // White and blue; black; colorless.
            t.battlefield(P0, "Azorius Guildmage");
            t.battlefield(P0, "Phyrexian Arena");
            t.battlefield(P0, "Memnite");
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 3, "white, blue and black");
            toks(t, P0, 3, tok(&["Elemental"], (5, 5), &[Red, Green], &[]));
            assert_eq!(t.life(P0), 25, "the Guildmage, Memnite and the tokens");
            // Colorless permanents only: no tokens.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Memnite");
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!((ntok(&t, P0), t.life(P0)), (0, 21));
        }),
        // "Create a tapped 1/1 black Rat creature token for each creature card in your
        // graveyard. Flashback {2}{B}{B}"
        ("Revenge of the Rats", |t, n| {
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Memnite");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Hill Giant");
            t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 2, "creature cards in your graveyard");
            let ts = toks(t, P0, 2, tok(&["Rat"], (1, 1), &[Black], &[]));
            assert!(ts.iter().all(|x| tapped(t, *x)), "tapped");
            // "Flashback {2}{B}{B}"
            cr!("702.34a");
            *t = TestGame::new(2);
            t.graveyard(P0, "Memnite");
            flash_back(t, n, "2BB", &[]);
            assert_eq!(ntok(t, P0), 1);
        }),
        // "Create X 1/1 white Pegasus creature tokens with flying, where X is your life
        // total."
        ("Storm Herd", |t, n| {
            t.g.lose_life(P0, 13);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 7);
            toks(t, P0, 7, tok(&["Pegasus"], (1, 1), &[White], &[K::Flying]));
            assert_eq!((ntok(t, P1), t.life(P0)), (0, 7));
        }),
        // "Create X 2/2 black Zombie creature tokens with decayed, where X is half the
        // number of creature cards in your graveyard, rounded up."
        ("Ghoulcaller's Harvest", |t, n| {
            let zombie = || tok(&["Zombie"], (2, 2), &[Black], &[K::Decayed]);
            for (cards, x) in [(0, 0), (3, 2), (4, 2)] {
                let mut t = TestGame::new(2);
                for _ in 0..cards {
                    t.graveyard(P0, "Grizzly Bears");
                }
                t.graveyard(P0, "Forest");
                t.graveyard(P0, "Lightning Bolt");
                t.graveyard(P1, "Hill Giant");
                t.graveyard(P1, "Hill Giant");
                cast_resolve(&mut t, P0, n, &[]);
                assert_eq!(ntok(&t, P0), x, "half of {cards}, rounded up");
                toks(&mut t, P0, x, zombie());
            }
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            let ts = toks(t, P0, 2, zombie());
            ruling!(
                "Ghoulcaller's Harvest",
                "\"This creature can't block\" and \"When this creature attacks, sacrifice it at end of combat.\""
            );
            check_decayed(t, ts[0]);
            assert!(t.on_battlefield(ts[1]), "it didn't attack");
        }),
    ]);
}

#[test]
fn x_tokens() {
    cr!("107.3a", "107.3i", "111.3", "603.7a");
    cases(&[
        // "Create X 1/1 red Elemental Cat creature tokens with haste. Exile them at the
        // beginning of the next end step. Flashback—{R}{R}, Sacrifice X Mountains."
        ("Firecat Blitz", |t, n| {
            let cat = || tok(&["Elemental", "Cat"], (1, 1), &[Red], &[K::Haste]);
            let other = t.battlefield(P0, "Air Elemental");
            let c = t.hand(P0, n);
            cast_x_for(t, c, CastMethod::Normal, 3, "3RR");
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(t, P0, 3, cat());
            swing(t, &ts.iter().map(|x| (*x, pl(P1))).collect::<Vec<_>>(), &[]);
            assert_eq!(t.life(P1), 17, "haste");
            t.advance_to(P0, Step::End);
            assert_eq!(ntok(t, P0), 3);
            t.resolve_all();
            assert!(ts.iter().all(|x| was_exiled(t, *x)));
            assert!(t.on_battlefield(other), "only them");
            // Flashback: X is the Mountains sacrificed.
            let mut t = TestGame::new(2);
            let c = t.graveyard(P0, n);
            let ms = mana(&mut t, P0, "RR");
            let keep = t.battlefield(P0, "Mountain");
            let isl = t.battlefield(P0, "Island");
            t.g.tap(keep);
            t.answer_choose(P0, &[obj(ms[0]), obj(ms[1])]);
            t.cast(P0, c).method(FLASHBACK).x(2).go();
            let o = last_offered(&t);
            assert!(
                o.contains(&obj(keep)) && !o.contains(&obj(isl)),
                "Mountains"
            );
            t.resolve_all();
            assert!(!t.on_battlefield(ms[0]) && !t.on_battlefield(ms[1]));
            assert!(t.on_battlefield(keep));
            assert_eq!(t.zone(c), Zone::Exile, "exiled after flashback");
            assert_eq!(ntok(&t, P0), 2);
            toks(&mut t, P0, 2, cat());
        }),
        // "Convoke. Create X 1/1 white Soldier creature tokens with lifelink."
        ("March of the Multitudes", |t, n| {
            let c = t.hand(P0, n);
            cast_x_for(t, c, CastMethod::Normal, 3, "3GWW");
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(
                t,
                P0,
                3,
                tok(&["Soldier"], (1, 1), &[White], &[K::Lifelink]),
            );
            my_next_main(t);
            swing(t, &[(ts[0], pl(P1)), (ts[1], pl(P1))], &[]);
            assert_eq!((t.life(P0), t.life(P1)), (22, 18), "lifelink");
        }),
        // "Delve. Create X tapped 2/2 black Zombie creature tokens." ({X}{X}{B}{B}{B}{B})
        ("Empty the Pits", |t, n| {
            let c = t.hand(P0, n);
            cast_x_for(t, c, CastMethod::Normal, 2, "4BBBB");
            assert_eq!(ntok(t, P0), 2, "X, not the {{X}}{{X}} paid");
            let ts = toks(t, P0, 2, tok(&["Zombie"], (2, 2), &[Black], &[]));
            assert!(ts.iter().all(|x| tapped(t, *x)), "tapped");
        }),
        // "Create X 0/0 green and blue Fractal creature tokens, then put X +1/+1 counters on
        // each Fractal you control." (Oracle's Gift, {X}{X}{U}, Jadzi's prepare spell.)
        ("Jadzi, Steward of Fate // Oracle's Gift", |t, n| {
            cr!("723.3a", "723.3c");
            let j = t.enter(P0, n);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (0, 2));
            let copy = t.obj_now(j).prepared.expect("it enters prepared");
            // Every creature type, Fractal included.
            let mine = t.battlefield(P0, "Woodland Changeling");
            let theirs = t.battlefield(P1, "Woodland Changeling");
            cast_x_for(t, copy, CastMethod::Normal, 2, "4U");
            assert!(t.obj_now(j).prepared.is_none());
            assert_eq!(ntok(t, P0), 2);
            assert_eq!(
                t.graveyard_size(P0),
                2,
                "\"When Jadzi enters\", not the tokens"
            );
            let ts = toks(t, P0, 2, tok(&["Fractal"], (2, 2), &[Blue, Green], &[]));
            assert!(ts.iter().all(|x| t.counters(*x, "+1/+1") == 2));
            assert_eq!(t.counters(mine, "+1/+1"), 2, "each Fractal");
            assert_eq!(t.counters(theirs, "+1/+1"), 0, "you control");
            assert_eq!(t.counters(j, "+1/+1"), 0, "not a Fractal");
        }),
    ]);
}

#[test]
fn arachnogenesis_counts_the_attackers_and_prevents_non_spider_combat_damage() {
    cr!("508.1b", "615.1a", "608.2h", "510.2", "514.2");
    cases(&[
        // "Create X 1/2 green Spider creature tokens with reach, where X is the number of
        // creatures attacking you. Prevent all combat damage that would be dealt this turn
        // by non-Spider creatures."
        ("Arachnogenesis", |t, n| {
            *t = TestGame::new(3);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let spider = t.battlefield(P1, "Giant Spider");
            let c = t.battlefield(P1, "Craw Wurm");
            let d = t.battlefield(P1, "Raging Goblin");
            let ping = t.battlefield(P1, "Prodigal Sorcerer");
            let jace = t.battlefield(P0, "Jace Beleren");
            declare(
                t,
                &[
                    (a, pl(P0)),
                    (b, pl(P0)),
                    (spider, pl(P0)),
                    (c, pl(P2)),
                    (d, obj(jace)),
                ],
            );
            t.advance_to(P1, Step::DeclareAttackers);
            cast_resolve(t, P0, n, &[]);
            // Not the one attacking P2 nor the one attacking your planeswalker.
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(t, P0, 3, tok(&["Spider"], (1, 2), &[Green], &[K::Reach]));
            block(t, P0, &[(ts[0], a)]);
            t.advance_to(P1, Step::EndOfCombat);
            assert_eq!(damage(t, a), 1, "a Spider's damage isn't prevented");
            assert!(t.on_battlefield(ts[0]), "the Bears' is");
            assert_eq!(damage(t, ts[0]), 0);
            assert_eq!(t.life(P0), 18, "only the attacking Spider's");
            assert_eq!(t.life(P2), 20, "all combat damage by non-Spiders");
            assert_eq!(t.counters(jace, "loyalty"), 3);
            // Noncombat damage isn't prevented.
            t.activate(P1, ping, 0, &[pl(P0)]).unwrap();
            t.resolve_all();
            assert_eq!(t.life(P0), 17);
            // Only this turn.
            t.advance_to(P2, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            t.advance_to(P1, Step::PrecombatMain);
            declare(t, &[(b, pl(P0))]);
            t.advance_to(P1, Step::EndOfCombat);
            assert_eq!(t.life(P0), 14);
        }),
    ]);
}

#[test]
fn tokens_with_counters() {
    cr!("122.1", "608.2c", "111.3");
    cases(&[
        // "Create a 1/1 colorless Hero creature token. Put a +1/+1 counter on it for each
        // land you control." (Lasting Fayth, the Adventure of Zanarkand.)
        ("Zanarkand, Ancient Metropolis // Lasting Fayth", |t, n| {
            cr!("716.3d");
            t.lands(P1, "Forest", 3);
            t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let extra = t.battlefield(P0, "Forest");
            t.g.tap(extra);
            let ring = t.named_on_battlefield("Sol Ring")[0];
            t.g.tap(ring);
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Half(1), "4GG", &[]);
            assert_eq!(t.zone(c), Zone::Exile, "on an adventure");
            assert_eq!(ntok(t, P0), 1);
            let h = toks(t, P0, 1, tok(&["Hero"], (8, 8), &[], &[]))[0];
            assert_eq!(t.counters(h, "+1/+1"), 7, "the lands you control");
            assert_eq!(t.counters(bears, "+1/+1"), 0, "on it");
        }),
        // "Create four 1/1 colorless Hero creature tokens. Then put a +1/+1 counter on each
        // creature you control."
        ("The Crystal's Chosen", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.g.tap(ring);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 4);
            let ts = toks(t, P0, 4, tok(&["Hero"], (2, 2), &[], &[]));
            assert!(ts.iter().all(|x| t.counters(*x, "+1/+1") == 1));
            assert_eq!(t.counters(b, "+1/+1"), 1);
            assert_eq!(t.counters(theirs, "+1/+1"), 0, "you control");
            assert_eq!(t.counters(ring, "+1/+1"), 0, "creatures");
        }),
        // "Converge — Create two 0/0 green and blue Fractal creature tokens. Put X +1/+1
        // counters on each of them and you gain X life, where X is the number of colors of
        // mana spent to cast this spell."
        ("Snarl Song", |t, n| {
            let fractal = |x| tok(&["Fractal"], (x, x), &[Blue, Green], &[]);
            // Green, white and blue; one green and colorless; green twice and red.
            for (cost, x) in [("3GWU", 3), ("5G", 1), ("3GGR", 2)] {
                let mut t = TestGame::new(2);
                let mine = t.battlefield(P0, "Woodland Changeling");
                let c = t.hand(P0, n);
                cast_for(&mut t, c, CastMethod::Normal, cost, &[]);
                assert_eq!(ntok(&t, P0), 2);
                let ts = toks(&mut t, P0, 2, fractal(x));
                assert!(ts.iter().all(|f| t.counters(*f, "+1/+1") == x as u32));
                assert_eq!(t.life(P0), 20 + x, "X life");
                assert_eq!(t.counters(mine, "+1/+1"), 0, "on each of them");
            }
            ruling!(
                "Snarl Song",
                "then the number of colors spent to cast it will be zero"
            );
            cast_free_from_exile(t, n);
            assert_eq!((ntok(t, P0), t.life(P0)), (0, 20), "0/0s die");
        }),
        // "Create a Food token. Then earthbend X, where X is twice the number of Foods you
        // control."
        ("Bumi's Feast Lecture", |t, n| {
            cr!("701.66a", "111.10b");
            // Gingerbrute is a Food that isn't a token.
            t.battlefield(P0, "Gingerbrute");
            t.battlefield(P1, "Gingerbrute");
            let land = t.battlefield_sick(P0, "Snow-Covered Forest");
            t.g.tap(land);
            let theirs = t.battlefield(P1, "Forest");
            let bears = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(land)]);
            offers(t, &[obj(land)], &[obj(theirs), obj(bears)]);
            assert_eq!(ntok(t, P0), 1);
            let f = predefined(t, P0, 1, "Food")[0];
            ruling!(
                "Bumi's Feast Lecture",
                "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token."
            );
            assert_eq!(t.counters(land, "+1/+1"), 4, "two Foods, twice");
            assert_eq!(pt(t, land), (4, 4), "a 0/0 with four counters");
            assert!(is_a(t, land, CardType::Creature) && is_a(t, land, CardType::Land));
            works(t, land, &[K::Haste]);
            assert!(t.obj_now(land).chars.has_subtype("Forest"));
            ruling!(
                "Bumi's Feast Lecture",
                "Earthbend doesn't give the land you control a color."
            );
            assert_eq!(t.obj_now(land).chars.colors.iter().count(), 0);
            eat(t, f);
            assert_eq!(t.counters(land, "+1/+1"), 4, "X was fixed as it resolved");
            // It lasts; when it dies, it returns tapped.
            after_turn(t);
            assert_eq!(pt(t, land), (4, 4));
            kill(t, land);
            let back = t.named_on_battlefield("Snow-Covered Forest");
            assert_eq!(back.len(), 1);
            assert!(tapped(t, back[0]) && !is_a(t, back[0], CardType::Creature));
            assert_eq!(t.obj_now(back[0]).controller, P0);
            // The target gone: no Food.
            ruling!(
                "Bumi's Feast Lecture",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't create any Food tokens."
            );
            let mut t = TestGame::new(2);
            let land = t.battlefield(P0, "Snow-Covered Forest");
            cast_losing_target(&mut t, n, land);
            assert_eq!(ntok(&t, P0), 0);
        }),
    ]);
}

#[test]
fn a_role_token_on_target_creature_you_control() {
    cr!("111.10k", "111.10q", "303.7a", "704.5z", "716.3d");
    cases(&[
        // "Create a Monster Role token attached to target creature you control." (Guard
        // Change, the Adventure of Ferocious Werefox.)
        ("Ferocious Werefox // Guard Change", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Mox Ruby");
            t.g.tap(ring);
            let mut roles = vec![];
            for _ in 0..2 {
                let c = t.hand(P0, n);
                cast_for(t, c, CastMethod::Half(1), "1G", &[obj(b)]);
                assert_eq!(t.zone(c), Zone::Exile, "on an adventure");
                offers(t, &[obj(b), obj(other)], &[obj(theirs), obj(ring)]);
                // The second time the older Role is put into the graveyard.
                assert_eq!(ntok(t, P0), 1);
                roles.push(role(t, "Monster", b));
                assert_eq!(pt(t, b), (3, 3));
                works(t, b, &[K::Trample]);
            }
            ruling!(
                "Ferocious Werefox // Guard Change",
                "each of those Roles except the one with the most recent timestamp is put into its owner"
            );
            assert!(!t.on_battlefield(roles[0]) && t.on_battlefield(roles[1]));
            assert_eq!(pt(t, other), (2, 2));
            assert!(!kw(t, other, K::Trample));
            // The Role stays; without it the bonus ends.
            after_turn(t);
            assert_eq!(pt(t, b), (3, 3));
            let r = role(t, "Monster", b);
            kill(t, r);
            assert_eq!(pt(t, b), (2, 2));
        }),
        // "Create a Wicked Role token attached to target creature you control." (Price of
        // Beauty, the Adventure of Conceited Witch.)
        ("Conceited Witch // Price of Beauty", |t, n| {
            *t = TestGame::new(3);
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Mox Ruby");
            t.g.tap(ring);
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Half(1), "B", &[obj(b)]);
            assert_eq!(t.zone(c), Zone::Exile, "on an adventure");
            offers(t, &[obj(b), obj(other)], &[obj(theirs), obj(ring)]);
            assert_eq!(ntok(t, P0), 1);
            let r = role(t, "Wicked", b);
            assert_eq!((pt(t, b), pt(t, other)), ((3, 3), (2, 2)));
            // "When this token is put into a graveyard from the battlefield, each opponent
            // loses 1 life."
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 20, 20));
            kill(t, b);
            assert!(!t.on_battlefield(r));
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 19, 19));
        }),
    ]);
}

#[test]
fn tokens_with_abilities_and_riders() {
    cr!("111.3", "111.4", "608.2c", "605.1a");
    cases(&[
        // "Create five 0/1 colorless Eldrazi Spawn creature tokens. They have 'Sacrifice
        // this token: Add {C}.'"
        ("Skittering Invasion", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 5);
            let ts = toks(t, P0, 5, tok(&["Eldrazi", "Spawn"], (0, 1), &[], &[]));
            for x in ts {
                sac_for_c(t, x);
            }
        }),
        // "Create two 1/1 colorless Eldrazi Scion creature tokens. They have 'Sacrifice this
        // token: Add {C}.'"
        ("Call the Scions", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 2);
            let ts = toks(t, P0, 2, tok(&["Eldrazi", "Scion"], (1, 1), &[], &[]));
            ruling!(
                "Call the Scions",
                "Sacrificing an Eldrazi Scion creature token to add {C} is a mana ability. It doesn't use the stack"
            );
            for x in ts {
                sac_for_c(t, x);
            }
        }),
        // "Create three 1/1 green Boar creature tokens with 'When this token dies, create a
        // Food token.'"
        ("Wolf's Quarry", |t, n| {
            cr!("111.10b", "700.4");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(t, P0, 3, tok(&["Boar"], (1, 1), &[Green], &[]));
            // Exiled, it doesn't die.
            t.g.move_object(ts[0], Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2);
            kill(t, ts[1]);
            let f = predefined(t, P0, 1, "Food")[0];
            assert!(t.on_battlefield(ts[2]));
            assert_eq!((ntok(t, P0), ntok(t, P1)), (2, 0));
            eat(t, f);
        }),
        // "Create two 2/2 red Soldier creature tokens with firebending 1."
        ("Fire Nation Attacks", |t, n| {
            cr!("702.189a");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 2);
            let ts = toks(
                t,
                P0,
                2,
                tok(&["Soldier"], (2, 2), &[Red], &[K::Firebending]),
            );
            my_next_main(t);
            let red = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::R);
            declared(t, &[ts[0], ts[1]]);
            assert_eq!(red(t), 2, "{{R}} for each attacking Soldier");
            t.advance_to(P0, Step::CombatDamage);
            ruling!(
                "Fire Nation Attacks",
                "Mana from firebending abilities isn't lost until you leave combat and go to your second main phase."
            );
            assert_eq!((red(t), t.life(P1)), (2, 16), "until end of combat");
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(red(t), 0);
            // "Flashback {8}{R}"
            cr!("702.34a");
            *t = TestGame::new(2);
            flash_back(t, n, "8R", &[]);
            assert_eq!(ntok(t, P0), 2);
        }),
        // "Create three 2/2 colorless Wizard Soldier creature tokens named Cadet. Empower
        // Jace 2."
        ("Hexhaven Battalion", |t, n| {
            cr!("701.71a", "606.4");
            let jace = t.battlefield(P0, "Jace Beleren");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Protege's Awakening", &[]);
            t.set_step(P0, Step::PrecombatMain);
            let theirs = tokens(t, P1, "Jace")[0];
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 4);
            let cadet = || tok(&["Wizard", "Soldier"], (2, 2), &[], &[]).named("Cadet");
            toks(t, P0, 3, cadet());
            // Jace Beleren isn't a token: a new Jace token gets the counters.
            let j = tokens(t, P0, "Jace")[0];
            let o = t.obj_now(j);
            assert!(o.chars.is(CardType::Planeswalker) && !o.chars.is(CardType::Creature));
            assert_eq!(o.chars.colors.iter().collect::<Vec<_>>(), vec![Blue]);
            assert_eq!(t.counters(j, "loyalty"), 2);
            assert_eq!(t.counters(jace, "loyalty"), 3);
            assert_eq!(t.counters(theirs, "loyalty"), 6);
            // Now you control one: it gets two more.
            cast_resolve(t, P0, n, &[]);
            toks(t, P0, 6, cadet());
            assert_eq!(tokens(t, P0, "Jace").len(), 1);
            assert_eq!(t.counters(j, "loyalty"), 4);
            // "[−3]: Draw a card."
            let h = t.hand_size(P0);
            t.activate(P0, j, 1, &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.counters(j, "loyalty"), t.hand_size(P0)), (1, h + 1));
        }),
        // "Create a 2/2 white and blue Detective creature token. If a creature died this
        // turn, you gain 2 life, surveil 2, then investigate."
        ("Drag the Canal", |t, n| {
            cr!("701.25a", "701.16a", "111.10f", "700.4");
            let detective = || tok(&["Detective"], (2, 2), &[White, Blue], &[]);
            // None died: one put into a graveyard from a hand and a noncreature permanent
            // destroyed don't count.
            let h = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, h, None);
            let ring = t.battlefield(P1, "Sol Ring");
            kill(t, ring);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1, "no Clue");
            toks(t, P0, 1, detective());
            assert_eq!((t.life(P0), surveils(t).len()), (20, 0));
            // Any player's creature.
            let c = t.battlefield(P1, "Grizzly Bears");
            kill(t, c);
            cast_resolve(t, P0, n, &[]);
            toks(t, P0, 2, detective());
            assert_eq!(t.life(P0), 22);
            assert_eq!(surveils(t), vec![2]);
            assert_eq!(ntok(t, P0), 3);
            let clue = predefined(t, P0, 1, "Clue")[0];
            let k = t.hand_size(P0);
            mana(t, P0, "2");
            t.activate(P0, clue, 0, &[]).expect("the Clue's ability");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), k + 1);
            assert!(!t.on_battlefield(clue));
            // Next turn: it didn't die this turn.
            next_turn(t);
            cast_resolve(t, P0, n, &[]);
            toks(t, P0, 3, detective());
            assert_eq!((t.life(P0), ntok(t, P0)), (22, 3));
        }),
    ]);
}
