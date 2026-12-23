//! Structure-coverage tests (item `verified-gap-5`, chunk 2): static abilities that grant
//! keywords or quoted abilities to a group ("other Soldiers you control", "Zombie tokens
//! you control", "planeswalkers you control"), max speed abilities, attack and block
//! restrictions, and keywords of spells and cards in hand — each alone keeping a
//! round-trip card from being verified. Each case checks an affected object, a decoy for
//! every qualifier, and the grant in play.

use super::vg5_common::*;
use super::vg5_static_keywords_c::{
    abilities, at_instant_speed, cast_at, count_kw, free, offers_to, pool, use_last,
};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

use KeywordKind as K;

/// Whether `id` has every keyword of `ks`; asserts that it has all of them or none.
fn all_kw(t: &mut TestGame, id: ObjectId, ks: &[KeywordKind]) -> bool {
    let n = ks.iter().filter(|k| kw(t, id, **k)).count();
    assert!(n == 0 || n == ks.len(), "all of {ks:?} or none");
    n > 0
}

/// The blockers and attackers of the last block declaration asked of `p`: whether
/// `blocker` was offered `attacker`.
fn could_block(t: &TestGame, p: PlayerId, blocker: ObjectId, attacker: ObjectId) -> bool {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::DeclareBlockers { options } if q == p => Some(options),
            _ => None,
        })
        .expect("a block declaration")
        .iter()
        .any(|(b, v)| *b == blocker && v.contains(&attacker))
}

/// Whether the last attack declaration asked of `p` offered `id`.
fn could_attack(t: &TestGame, p: PlayerId, id: ObjectId) -> bool {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::DeclareAttackers { options } if q == p => Some(options),
            _ => None,
        })
        .expect("an attack declaration")
        .iter()
        .any(|(c, v)| *c == id && !v.is_empty())
}

/// The active player attacks the other player with `attackers`; stops in the declare
/// blockers step with the blocks `blocks` made.
#[track_caller]
fn to_blocks(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let (ap, turn) = (t.g.turn.active, t.g.turn.number);
    let dp = if ap == P0 { P1 } else { P0 };
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(dp))).collect();
    declare(t, &a);
    if !blocks.is_empty() {
        block(t, dp, blocks);
    }
    t.advance_to(ap, Step::DeclareBlockers);
    assert_eq!(t.g.turn.number, turn, "they attack this turn");
}

fn blocked(t: &TestGame, id: ObjectId) -> bool {
    t.g.combat.as_ref().expect("combat").is_blocked(id)
}

/// Sets `p`'s speed.
fn speed(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.players[p.idx()].speed = Some(n);
    t.g.recompute();
}

/// Puts the double-faced card `name` onto `p`'s battlefield with its back face up.
fn back_face_up(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.graveyard(p, name);
    let mut to = ability::Destination::battlefield().under_your_control();
    to.transformed = true;
    let mut ctx = eval::Ctx::new(None, p);
    ctx.targets = vec![vec![obj(id)]];
    t.g.exec(
        &ability::Effect::Move {
            what: ability::Sel::Target(0),
            to,
        },
        &mut ctx,
    );
    t.resolve_all();
    let now = t.g.current(id);
    assert_eq!(t.zone(now), Zone::Battlefield);
    assert_eq!(t.obj_now(now).face, object::FaceState::Back);
    now
}

/// P0's Imagecrafter makes `id` an Elf until end of turn.
fn make_elf(t: &mut TestGame, id: ObjectId) {
    let ic = t.battlefield(P0, "Imagecrafter");
    let i = types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == "Elf")
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    t.activate(P0, ic, 0, &[obj(id)]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(id).chars.has_subtype("Elf"));
}

#[test]
fn static_max_speed_keywords() {
    cr!("702.178a", "702.179e", "702.2b", "702.10b", "702.15b");
    cases(&[
        // "Max speed — This creature has deathtouch and haste."
        ("Gastal Thrillseeker", |t, n| {
            ruling!(
                "Gastal Thrillseeker",
                "A player “has max speed” if their speed is 4."
            );
            let c = t.battlefield_sick(P0, n);
            speed(t, P0, 3);
            speed(t, P1, 4);
            assert!(!all_kw(t, c, &[K::Deathtouch, K::Haste]), "speed 3");
            assert!(!t.g.can_attack(c), "summoning sick");
            speed(t, P0, 4);
            works(t, c, &[K::Deathtouch, K::Haste]);
            t.battlefield(P0, "Hill Giant");
            alone(t, c);
            // It attacks at once; its 2 damage kills the 6/4.
            let wurm = t.battlefield(P1, "Craw Wurm");
            to_blocks(t, &[c], &[(wurm, c)]);
            assert!(blocked(t, c));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(!t.on_battlefield(wurm));
        }),
        // "Max speed — This creature has lifelink."
        ("Streaking Oilgorger", |t, n| {
            let c = t.battlefield(P0, n);
            speed(t, P0, 3);
            speed(t, P1, 4);
            assert!(!kw(t, c, K::Lifelink), "speed 3");
            // Its damage raises P0's speed to 4, too late for that damage.
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 17));
            assert_eq!(t.g.player(P0).speed, Some(4));
            assert!(kw(t, c, K::Lifelink));
            t.battlefield(P0, "Hill Giant");
            alone(t, c);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 14));
        }),
    ]);
}

#[test]
fn static_attack_and_block_restrictions() {
    cr!("508.1c", "509.1b", "702.3b", "700.9", "109.2", "611.3a");
    cases(&[
        // "Modified creatures you control can attack as though they didn't have
        // defender."
        ("Guardians of Oboro", |t, n| {
            ruling!(
                "Guardians of Oboro",
                "A creature that is equipped is considered modified no matter who controls the Equipment"
            );
            ruling!(
                "Guardians of Oboro",
                "no matter what kind of counter it is or which player put it on that creature"
            );
            ruling!(
                "Guardians of Oboro",
                "An Aura controlled by an opponent does not cause a creature you control to be modified."
            );
            let g = t.battlefield(P0, n);
            let equipped = t.battlefield(P0, "Wall of Ice");
            let enchanted = t.battlefield(P0, "Wall of Ice");
            let countered = t.battlefield(P0, "Wall of Ice");
            let plain = t.battlefield(P0, "Wall of Ice");
            let hexed = t.battlefield(P0, "Wall of Ice");
            // An opponent's Equipment and counter; P0's Aura; an opponent's Aura.
            let e = t.battlefield(P1, "Bonesplitter");
            assert!(t.g.attach(e, obj(equipped)));
            on(t, "Holy Strength", enchanted);
            t.g.add_counters(obj(countered), "stun", 1, None);
            let a = t.battlefield(P1, "Holy Strength");
            assert!(t.g.attach(a, obj(hexed)));
            t.g.recompute();
            to_blocks(t, &[equipped, enchanted], &[]);
            for c in [equipped, enchanted, countered] {
                assert!(could_attack(t, P0, c), "modified");
            }
            for c in [g, plain, hexed] {
                assert!(!could_attack(t, P0, c), "not modified");
            }
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 17, "2 from Bonesplitter, 1 from Holy Strength");
            // An opponent's modified Wall; Guardians itself, modified; without Guardians.
            *t = TestGame::new(2);
            let g = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Wall of Ice");
            let theirs = t.battlefield(P1, "Wall of Ice");
            for c in [g, mine, theirs] {
                t.g.add_counters(obj(c), "+1/+1", 1, None);
            }
            t.g.recompute();
            assert!(t.g.can_attack(g) && t.g.can_attack(mine));
            assert!(!t.g.can_attack(theirs), "an opponent's");
            kill(t, g);
            assert!(!t.g.can_attack(mine), "without the Guardians");
        }),
        // "Non-Eye creatures you control can't attack."
        ("Evil Eye of Orms-by-Gore", |t, n| evil_eye(t, n)),
        // "Non-Eye creatures you control can't attack."
        ("Evil Eye of Urborg", |t, n| evil_eye(t, n)),
        // "Slivers can't be blocked except by Slivers."
        ("Shifting Sliver", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let sliver = t.battlefield(P1, "Metallic Sliver");
            to_blocks(t, &[c, other, bears], &[(giant, bears), (sliver, c)]);
            for s in [c, other] {
                assert!(!could_block(t, P1, giant, s), "not a Sliver");
                assert!(could_block(t, P1, sliver, s), "a Sliver");
            }
            assert!(could_block(t, P1, giant, bears), "not a Sliver attacker");
            assert!(blocked(t, c) && blocked(t, bears) && !blocked(t, other));
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 19, "the unblocked Metallic Sliver");
            // An opponent's Slivers, too.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            t.set_step(P1, Step::PrecombatMain);
            to_blocks(t, &[theirs], &[]);
            assert!(could_block(t, P0, c, theirs) && !could_block(t, P0, bears, theirs));
        }),
        ("Shifting Sliver", |t, n| {
            ruling!(
                "Shifting Sliver",
                "If the creature type of a Sliver changes so it’s no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Metallic Sliver");
            let giant = t.battlefield(P1, "Hill Giant");
            make_elf(t, c);
            to_blocks(t, &[c, other], &[]);
            assert!(could_block(t, P1, giant, c), "an Elf now");
            assert!(!could_block(t, P1, giant, other));
        }),
    ]);
}

/// "Non-Eye creatures you control can't attack." on P0's `n`.
fn evil_eye(t: &mut TestGame, n: &str) {
    let e = t.battlefield(P0, n);
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Changeling: every creature type, Eye too.
    let eye = t.battlefield(P0, "Woodland Changeling");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let power = pt(t, e).0;
    to_blocks(t, &[e, eye], &[]);
    assert!(could_attack(t, P0, e) && could_attack(t, P0, eye), "Eyes");
    assert!(!could_attack(t, P0, bears), "not an Eye");
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.life(P1), 20 - power - 2);
    // An opponent's creatures attack as usual.
    t.advance_to(P1, Step::PrecombatMain);
    to_blocks(t, &[theirs], &[]);
    assert!(could_attack(t, P1, theirs));
    t.advance_to(P1, Step::PostcombatMain);
    assert_eq!(t.life(P0), 18);
    // The Bears can attack once the Evil Eye is gone.
    kill(t, e);
    t.advance_to(P0, Step::PrecombatMain);
    to_blocks(t, &[bears], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.life(P1), 18 - power - 2);
}

#[test]
fn static_keywords_of_groups() {
    cr!(
        "604.2", "611.3a", "702.10b", "702.12b", "702.19b", "702.20b", "702.9b", "702.11b",
        "702.111b", "702.21a", "702.16b", "702.16e", "702.16f", "717.2a", "701.27h"
    );
    cases(&[
        // "Other artifact creatures you control have flying, trample, indestructible, and
        // haste."
        ("Krang, Utrom Warlord", |t, n| {
            const KS: [K; 4] = [K::Flying, K::Trample, K::Indestructible, K::Haste];
            let krang = t.battlefield(P0, n);
            let j = t.battlefield_sick(P0, "Juggernaut");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Juggernaut");
            assert!(all_kw(t, j, &KS));
            for d in [bears, ring, theirs] {
                assert!(!all_kw(t, d, &KS), "nonartifact, noncreature, opponent's");
            }
            for k in KS {
                assert_eq!(count_kw(t, krang, k), 1, "\"other\": just its own {k:?}");
            }
            // The sick 5/3 attacks, only a flier can block it, and it tramples over.
            let giant = t.battlefield(P1, "Hill Giant");
            let drake = t.battlefield(P1, "Wind Drake");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 3]));
            to_blocks(t, &[j], &[(drake, j)]);
            assert!(!could_block(t, P1, giant, j) && could_block(t, P1, drake, j));
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 17);
            kill(t, j);
            assert!(t.on_battlefield(j), "indestructible");
            t.g.move_object(krang, Zone::Exile, events::MoveCause::Effect, None);
            assert!(!all_kw(t, j, &KS), "without Krang");
        }),
        // "Other legendary permanents you control have indestructible."
        ("Avacyn's Memorial", |t, n| {
            let m = t.battlefield(P0, n);
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let land = t.battlefield(P0, "Academy Ruins");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            assert_eq!(count_kw(t, m, K::Indestructible), 1, "just its own");
            for (c, stays) in [(dog, true), (land, true), (bears, false), (theirs, false)] {
                kill(t, c);
                assert_eq!(t.on_battlefield(c), stays);
            }
            // Lethal damage doesn't destroy it either.
            cast_at(t, P1, "Lightning Bolt", obj(dog));
            t.resolve_all();
            assert!(t.on_battlefield(dog));
            t.advance_to(P1, Step::Upkeep);
            t.g.move_object(m, Zone::Exile, events::MoveCause::Effect, None);
            kill(t, dog);
            assert!(!t.on_battlefield(dog), "without the Memorial");
        }),
        // "Other Soldiers you control have vigilance, trample, and haste."
        ("Commander Mustard", |t, n| {
            const KS: [K; 3] = [K::Vigilance, K::Trample, K::Haste];
            let m = t.battlefield(P0, n);
            let s = t.battlefield_sick(P0, "Glory Seeker");
            let armament = t.battlefield(P0, "Veteran's Armaments");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Glory Seeker");
            assert!(all_kw(t, s, &KS));
            assert!(all_kw(t, armament, &KS), "a noncreature Soldier permanent");
            assert!(!all_kw(t, bears, &KS) && !all_kw(t, theirs, &KS));
            assert_eq!(count_kw(t, m, K::Vigilance), 1, "just its own");
            assert!(!kw(t, m, K::Trample) && !kw(t, m, K::Haste), "\"other\"");
            // The sick 2/2 attacks untapped and tramples over a 1/1.
            let b = t.battlefield(P1, "Merfolk of the Pearl Trident");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1]));
            to_blocks(t, &[s, bears], &[(b, s)]);
            assert!(!tapped(t, s) && tapped(t, bears));
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 17, "1 trampled over and the Bears' 2");
            kill(t, m);
            assert!(!all_kw(t, s, &KS), "without Mustard");
        }),
        // Back face: "Other transformed permanents you control have trample and ward {2}."
        ("Invasion of Pyrulea // Gargantuan Slabhorn", |t, n| {
            const KS: [K; 2] = [K::Trample, K::Ward];
            let slab = back_face_up(t, P0, n);
            assert_eq!(pt(t, slab), (4, 4));
            let delver = back_face_up(t, P0, "Delver of Secrets // Insectile Aberration");
            let land = back_face_up(t, P0, "Search for Azcanta // Azcanta, the Sunken Ruin");
            let front = t.battlefield(P0, "Delver of Secrets // Insectile Aberration");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = back_face_up(t, P1, "Delver of Secrets // Insectile Aberration");
            assert!(all_kw(t, delver, &KS));
            assert!(all_kw(t, land, &KS), "any transformed permanent");
            for d in [front, bears, theirs] {
                assert!(!all_kw(t, d, &KS), "front face up, one face, opponent's");
            }
            for k in KS {
                assert_eq!(count_kw(t, slab, k), 1, "\"other\": just its own {k:?}");
            }
            // Ward {2}: with {1} the Shock is countered, with {2} it kills the 3/2.
            cast_at(t, P1, "Shock", obj(delver));
            let l = t.battlefield(P1, "Wastes");
            t.answer_yes(P1, true);
            t.resolve_all();
            t.clear_answers();
            assert!(t.on_battlefield(delver), "countered");
            assert_eq!(free(t, P1), 1, "nothing paid");
            t.g.tap(l);
            cast_at(t, P1, "Shock", obj(delver));
            t.lands(P1, "Wastes", 2);
            t.answer_yes(P1, true);
            t.resolve_all();
            assert_eq!(free(t, P1), 0, "{{2}} paid");
            assert!(!t.on_battlefield(delver));
            // Trample: 3 damage, 2 to the Drake and 1 to P1.
            let d2 = back_face_up(t, P0, "Delver of Secrets // Insectile Aberration");
            t.set_step(P1, Step::PostcombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            let drake = t.battlefield(P1, "Wind Drake");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 1]));
            to_blocks(t, &[d2], &[(drake, d2)]);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 19);
            t.g.move_object(slab, Zone::Exile, events::MoveCause::Effect, None);
            assert!(!all_kw(t, land, &KS), "without the Slabhorn");
        }),
        // "{2}{R}: Level 3 / Creatures you control have haste."
        ("Barbarian Class", |t, n| {
            let class = t.battlefield(P0, n);
            let c = t.battlefield_sick(P0, "Hill Giant");
            let theirs = t.battlefield_sick(P1, "Hill Giant");
            t.lands(P0, "Mountain", 2);
            t.activate(P0, class, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(classes::level(&t.g, class), 2);
            assert!(!kw(t, c, K::Haste), "level 2");
            t.lands(P0, "Mountain", 2);
            assert!(t.activate(P0, class, 1, &[]).is_err(), "one mana short");
            t.lands(P0, "Mountain", 1);
            ruling!(
                "Barbarian Class",
                "As the second level ability resolves, the Class becomes level 3 and gains the third class ability."
            );
            t.activate(P0, class, 1, &[]).unwrap();
            assert_eq!(free(t, P0), 0, "{{2}}{{R}} paid");
            assert!(!kw(t, c, K::Haste), "gaining a level uses the stack");
            t.resolve_all();
            assert_eq!(classes::level(&t.g, class), 3);
            assert!(kw(t, c, K::Haste) && !kw(t, theirs, K::Haste));
            assert!(!kw(t, class, K::Haste), "not a creature");
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 17);
            kill(t, class);
            assert!(!kw(t, c, K::Haste), "without the Class");
        }),
        // "White creatures you control have protection from black. Black creatures you
        // control have protection from white."
        ("Righteous War", |t, n| {
            let e = t.battlefield(P0, n);
            let lion = t.battlefield(P0, "Savannah Lions");
            let giant = t.battlefield(P0, "Hill Giant");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Savannah Lions");
            assert!(kw(t, lion, K::Protection));
            for d in [giant, anthem, theirs] {
                assert!(!kw(t, d, K::Protection), "red, noncreature, opponent's");
            }
            // Not a target of a black spell; one of a red spell.
            cast_at(t, P1, "Doom Blade", obj(giant));
            offers_to(t, P1, &[giant, theirs], &[lion]);
            t.resolve_all();
            assert!(!t.on_battlefield(giant));
            let wurm = t.battlefield(P0, "Craw Wurm");
            cast_at(t, P1, "Shock", obj(wurm));
            offers_to(t, P1, &[lion, wurm, theirs], &[]);
            t.resolve_all();
            // A black creature can't block it, a red one can.
            let black = t.battlefield(P1, "Walking Corpse");
            let red = t.battlefield(P1, "Raging Goblin");
            to_blocks(t, &[lion], &[]);
            assert!(!could_block(t, P1, black, lion) && could_block(t, P1, red, lion));
            // A black creature's damage to it is prevented.
            t.advance_to(P1, Step::PrecombatMain);
            t.g.untap(lion);
            t.attack(&[(black, pl(P0))], &[(lion, black)]);
            t.resolve_all();
            assert!(!t.on_battlefield(black), "the 2/1's 2 damage to the 2/2");
            assert!(t.on_battlefield(lion));
            assert_eq!((damage(t, lion), t.life(P0)), (0, 20));
            // P0's black creature has protection from white, and from nothing else.
            let corpse = t.battlefield(P0, "Walking Corpse");
            let bad_moon = t.battlefield(P0, "Bad Moon");
            assert!(!kw(t, bad_moon, K::Protection), "black, but no creature");
            // From P0's own white and black spells too.
            cast_at(t, P0, "Mighty Leap", obj(wurm));
            offers_to(t, P0, &[lion, wurm], &[corpse]);
            t.resolve_all();
            cast_at(t, P0, "Tragic Slip", obj(theirs));
            offers_to(t, P0, &[corpse, wurm], &[lion]);
            t.resolve_all();
            let theirs = t.battlefield(P1, "Savannah Lions");
            let black = t.battlefield(P1, "Walking Corpse");
            t.advance_to(P1, Step::PostcombatMain);
            cast_at(t, P1, "Pacifism", obj(wurm));
            offers_to(t, P1, &[lion, wurm, black], &[corpse]);
            t.resolve_all();
            cast_at(t, P1, "Shock", obj(theirs));
            offers_to(t, P1, &[lion, corpse], &[]);
            t.resolve_all();
            kill(t, e);
            assert!(!kw(t, lion, K::Protection), "without the enchantment");
            assert!(!kw(t, corpse, K::Protection), "without the enchantment");
        }),
        // Back face: "Wolves and Werewolves you control have haste."
        ("Village Watch // Village Reavers", |t, n| {
            let v = t.battlefield(P0, n);
            t.g.set_day(true);
            let wolf = t.battlefield_sick(P0, "Watchwolf");
            let were = t.battlefield_sick(P0, "Tavern Ruffian // Tavern Smasher");
            let bears = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield_sick(P1, "Watchwolf");
            assert!(!kw(t, wolf, K::Haste) && !kw(t, were, K::Haste), "day");
            t.g.set_day(false);
            t.settle();
            assert_eq!(pt(t, v), (5, 4), "Village Reavers");
            assert_eq!(pt(t, were), (6, 5), "Tavern Smasher");
            for c in [v, wolf, were] {
                assert!(kw(t, c, K::Haste), "a Wolf or Werewolf");
            }
            assert!(!kw(t, bears, K::Haste) && !kw(t, theirs, K::Haste));
            to_blocks(t, &[wolf, were], &[]);
            assert!(!could_attack(t, P0, bears));
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 11, "3 and 6 damage at once");
            kill(t, v);
            assert!(!kw(t, wolf, K::Haste), "without the Reavers");
        }),
        // "Zombie tokens you control have hexproof and menace."
        ("Gleaming Overseer", |t, n| {
            const KS: [K; 2] = [K::Hexproof, K::Menace];
            // Zombie Armies: 1/1 for P0; 2/2 for P1 (Dreadhorde Twins).
            let o = etb(t, P0, n);
            etb(t, P1, "Dreadhorde Twins");
            etb(t, P0, "Attended Knight");
            let army = subtype_ids(t, P0, "Army")[0];
            let theirs = subtype_ids(t, P1, "Army")[0];
            let soldier = subtype_ids(t, P0, "Soldier")[0];
            let corpse = t.battlefield(P0, "Walking Corpse");
            assert!(all_kw(t, army, &KS));
            // Maalfeld Twins dies into two 2/2 Zombie tokens that aren't Armies.
            ruling!(
                "Gleaming Overseer",
                "These affect any token that happens to be a Zombie, not just a Zombie Army you've amassed."
            );
            dies(t, "Maalfeld Twins");
            let ts = all_tokens(t, P0);
            let plain: Vec<_> = ts
                .into_iter()
                .filter(|z| *z != army && *z != soldier)
                .collect();
            assert_eq!(plain.len(), 2);
            for z in plain {
                assert!(all_kw(t, z, &KS));
            }
            for d in [o, corpse, soldier, theirs] {
                assert!(!all_kw(t, d, &KS), "nontoken, not a Zombie, opponent's");
            }
            // An opponent can't target the token; its controller can.
            cast_at(t, P1, "Shock", obj(corpse));
            offers_to(t, P1, &[corpse, soldier, theirs], &[army]);
            cast_at(t, P0, "Giant Growth", obj(army));
            offers_to(t, P0, &[army, corpse], &[]);
            t.resolve_all();
            assert_eq!(pt(t, army), (4, 4));
            // One creature can't block it, two can.
            for two in [false, true] {
                t.advance_to(P1, Step::Upkeep);
                t.advance_to(P0, Step::PrecombatMain);
                let a = t.battlefield(P1, "Wall of Ice");
                let b = t.battlefield(P1, "Wall of Ice");
                let before = t.life(P1);
                let bl = [(a, army), (b, army)];
                to_blocks(t, &[army], if two { &bl } else { &bl[..1] });
                assert_eq!(blocked(t, army), two, "menace");
                t.advance_to(P0, Step::PostcombatMain);
                assert_eq!(t.life(P1), before - if two { 0 } else { 1 });
            }
            kill(t, o);
            assert!(!all_kw(t, army, &KS), "without the Overseer");
        }),
        // "Zombie tokens you control have trample."
        ("Dreadhorde Twins", |t, n| {
            let twins = etb(t, P0, n);
            etb(t, P1, "Gleaming Overseer");
            etb(t, P0, "Attended Knight");
            let army = subtype_ids(t, P0, "Army")[0];
            let theirs = subtype_ids(t, P1, "Army")[0];
            let soldier = subtype_ids(t, P0, "Soldier")[0];
            assert_eq!(pt(t, army), (2, 2));
            assert!(kw(t, army, K::Trample));
            for d in [twins, soldier, theirs] {
                assert!(!kw(t, d, K::Trample), "nontoken, not a Zombie, opponent's");
            }
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            let b = t.battlefield(P1, "Merfolk of the Pearl Trident");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1]));
            to_blocks(t, &[army], &[(b, army)]);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 19, "1 trampled over the 1/1");
            kill(t, twins);
            assert!(!kw(t, army, K::Trample), "without the Twins");
        }),
    ]);
}

#[test]
fn static_quoted_abilities_of_groups() {
    cr!("604.2", "602.2b", "602.5a", "605.1a", "605.3b", "109.2", "702.107a");
    cases(&[
        // "Other Elves you control have "{T}: Add {G} or {U}.""
        ("Thranduil the Strategist", |t, n| {
            let th = t.battlefield(P0, n);
            let elf = t.battlefield(P0, "Elvish Visionary");
            let ench = t.battlefield(P0, "Prowess of the Fair");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elvish Visionary");
            let sick = t.battlefield_sick(P0, "Elvish Visionary");
            for d in [th, bears, theirs] {
                assert_eq!(abilities(t, d), 0, "itself, not an Elf, an opponent's");
            }
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            assert!(use_last(t, P0, elf, &[]));
            assert_eq!(t.stack_len(), 0, "a mana ability");
            assert_eq!(last_options(t), ["G", "U"]);
            assert!(tapped(t, elf));
            // A noncreature Elf permanent, too.
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            assert!(use_last(t, P0, ench, &[]));
            assert_eq!((pool(t, ManaType::G), pool(t, ManaType::U)), (1, 1));
            assert!(!use_last(t, P0, sick, &[]), "summoning sick");
            at_instant_speed(t, elf, &[]);
            kill(t, th);
            assert_eq!(abilities(t, elf), 0, "without Thranduil");
        }),
        // "Other permanents you control have "{T}: Add one mana of any color.""
        ("A Realm Reborn", |t, n| {
            let e = t.battlefield(P0, n);
            let ench = t.battlefield(P0, "Exploration");
            let land = t.battlefield(P0, "Wastes");
            let creature = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Exploration");
            assert_eq!(abilities(t, e), 0, "\"other\"");
            assert_eq!(abilities(t, theirs), 0, "an opponent's");
            // Each of the five colors from the enchantment.
            let all = [
                ManaType::W,
                ManaType::U,
                ManaType::B,
                ManaType::R,
                ManaType::G,
            ];
            for (i, m) in all.into_iter().enumerate() {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                assert!(use_last(t, P0, ench, &[]));
                assert_eq!(pool(t, m), 1, "{m:?}");
                assert!(tapped(t, ench));
                t.g.untap(ench);
            }
            assert_eq!(t.stack_len(), 0, "a mana ability");
            assert_eq!(last_options(t).len(), 5);
            for (c, i) in [(land, 1), (creature, 1)] {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                assert!(use_last(t, P0, c, &[]));
                assert!(tapped(t, c));
            }
            assert_eq!(pool(t, ManaType::U), 3);
            at_instant_speed(t, ench, &[]);
            kill(t, e);
            assert_eq!(abilities(t, ench), 0, "without it");
            assert_eq!(abilities(t, land), 1, "the land's own");
        }),
        // "Other Sliver creatures you control have outlast {2}."
        ("Enduring Sliver", |t, n| {
            let s = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            assert_eq!(count_kw(t, s, K::Outlast), 1, "just its own");
            assert_eq!(count_kw(t, m, K::Outlast), 1);
            let winged = t.battlefield(P0, "Winged Sliver");
            assert_eq!(count_kw(t, winged, K::Outlast), 1);
            assert!(!kw(t, bears, K::Outlast) && !kw(t, theirs, K::Outlast));
            t.lands(P0, "Wastes", 1);
            assert!(!use_last(t, P0, m, &[]), "one mana short");
            t.lands(P0, "Wastes", 1);
            assert!(!use_last(t, P0, sick, &[]), "summoning sick");
            // Only as a sorcery.
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(!use_last(t, P0, m, &[]), "not in combat");
            t.set_step(P0, Step::PostcombatMain);
            assert!(use_last(t, P0, m, &[]));
            assert!(tapped(t, m));
            assert_eq!(free(t, P0), 0);
            t.resolve_all();
            assert_eq!(t.counters(m, "+1/+1"), 1);
            assert_eq!(pt(t, m), (2, 2));
            assert_eq!(pt(t, s), (2, 2), "the counter goes on the Sliver activated");
            kill(t, s);
            assert!(!kw(t, m, K::Outlast), "without it");
        }),
        // "Sliver creatures you control have "{2}: Untap this creature.""
        ("Scuttling Sliver", |t, n| {
            let s = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            assert_eq!((abilities(t, s), abilities(t, m)), (1, 1));
            assert_eq!((abilities(t, bears), abilities(t, theirs)), (0, 0));
            for c in [s, m, bears] {
                t.g.tap(c);
            }
            for (c, other) in [(m, s), (s, bears)] {
                t.lands(P0, "Wastes", 1);
                assert!(!use_last(t, P0, c, &[]), "one mana short");
                t.lands(P0, "Wastes", 1);
                assert!(use_last(t, P0, c, &[]));
                assert_eq!(free(t, P0), 0);
                assert!(tapped(t, c), "it uses the stack");
                t.resolve_all();
                assert!(!tapped(t, c));
                assert!(tapped(t, other), "only that creature");
            }
            // In P1's turn, too, and only for its controller.
            t.lands(P1, "Wastes", 2);
            t.lands(P0, "Wastes", 2);
            t.g.tap(m);
            t.set_step(P1, Step::Upkeep);
            assert!(use_last(t, P0, m, &[]));
            t.resolve_all();
            assert!(!tapped(t, m));
            kill(t, s);
            assert_eq!(abilities(t, m), 0, "without it");
        }),
        // "Sliver creatures you control have "{T}: Add one mana of any color.""
        ("Manaweft Sliver", |t, n| {
            let s = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            assert_eq!((abilities(t, bears), abilities(t, theirs)), (0, 0));
            // White from itself, red from the other Sliver.
            for (c, i) in [(s, 0), (m, 3)] {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                assert!(use_last(t, P0, c, &[]));
                assert!(tapped(t, c));
                assert_eq!(last_options(t).len(), 5);
            }
            assert_eq!(t.stack_len(), 0, "mana abilities");
            assert_eq!((pool(t, ManaType::W), pool(t, ManaType::R)), (1, 1));
            at_instant_speed(t, m, &[]);
            ruling!(
                "Manaweft Sliver",
                "If you change the creature type of a Sliver you control so it’s no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures you control."
            );
            make_elf(t, s);
            assert_eq!((abilities(t, s), abilities(t, m)), (0, 1));
            kill(t, s);
            assert_eq!(abilities(t, m), 0, "without it");
        }),
    ]);
}

#[test]
fn static_loyalty_abilities_of_planeswalkers() {
    cr!("606.1", "606.3", "606.4", "605.1a", "701.71a", "603.7", "707.10", "707.10c");
    cases(&[
        // "Planeswalkers you control have "[+1]: Add {R}.""
        ("Way of the Pyromancer", |t, n| {
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            let jace = subtype_ids(t, P0, "Jace")[0];
            assert_eq!(t.counters(jace, "loyalty"), 2, "empower Jace 2");
            let kiora = t.battlefield(P0, "Kiora, Behemoth Beckoner");
            let theirs = t.battlefield(P1, "Kiora, Behemoth Beckoner");
            let bears = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(abilities(t, jace), 3, "its two and the granted one");
            assert_eq!((abilities(t, kiora), abilities(t, theirs)), (2, 1));
            assert_eq!(abilities(t, bears), 0);
            assert!(use_last(t, P0, jace, &[]));
            assert_eq!(t.counters(jace, "loyalty"), 3, "[+1]");
            assert_eq!(t.stack_len(), 1, "a loyalty ability isn't a mana ability");
            assert_eq!(pool(t, ManaType::R), 0);
            t.resolve_all();
            assert_eq!(pool(t, ManaType::R), 1);
            assert!(!use_last(t, P0, jace, &[]), "once each turn");
            assert!(use_last(t, P0, kiora, &[]));
            t.resolve_all();
            assert_eq!(t.counters(kiora, "loyalty"), 8);
            assert_eq!(pool(t, ManaType::R), 2);
            let e = t.named_on_battlefield(n)[0];
            kill(t, e);
            assert_eq!((abilities(t, jace), abilities(t, kiora)), (2, 1));
        }),
        // "Planeswalkers you control have "[−3]: When you next cast an instant or sorcery
        // spell this turn, copy that spell. You may choose new targets for the copy.""
        ("Way of the Cryomancer", |t, n| {
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            let jace = subtype_ids(t, P0, "Jace")[0];
            assert_eq!(t.counters(jace, "loyalty"), 5, "empower Jace 5");
            let theirs = t.battlefield(P1, "Kiora, Behemoth Beckoner");
            assert_eq!((abilities(t, jace), abilities(t, theirs)), (3, 1));
            let bears = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(abilities(t, bears), 0, "planeswalkers");
            assert!(use_last(t, P0, jace, &[]));
            assert_eq!(t.counters(jace, "loyalty"), 2, "[−3]");
            t.resolve_all();
            // Neither a creature spell nor an opponent's instant.
            let c = pay(t, P0, "Hill Giant");
            t.cast(P0, c).go();
            t.settle();
            assert_eq!(t.stack_len(), 1, "a creature spell");
            t.resolve_all();
            cast_at(t, P1, "Shock", pl(P0));
            t.settle();
            assert_eq!(t.stack_len(), 1, "an opponent's");
            t.resolve_all();
            // The next instant is copied, with a new target.
            let wurm = t.battlefield(P1, "Craw Wurm");
            cast_at(t, P0, "Lightning Bolt", pl(P1));
            t.settle();
            assert_eq!(t.stack_len(), 2, "the spell and the trigger");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(wurm)]);
            t.resolve_all();
            assert_eq!((t.life(P1), damage(t, wurm)), (17, 3));
            // Only the next one.
            cast_at(t, P0, "Lightning Bolt", pl(P1));
            t.resolve_all();
            assert_eq!(t.life(P1), 14);
            // The ability needs three loyalty counters.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            assert!(!use_last(t, P0, jace, &[]), "2 loyalty");
            // A sorcery, copied with its targets kept.
            for this_turn in [true, false] {
                *t = TestGame::new(2);
                t.battlefield(P0, n);
                let kiora = t.battlefield(P0, "Kiora, Behemoth Beckoner");
                assert!(use_last(t, P0, kiora, &[]));
                assert_eq!(t.counters(kiora, "loyalty"), 4);
                t.resolve_all();
                if !this_turn {
                    t.advance_to(P1, Step::Upkeep);
                    t.advance_to(P0, Step::PrecombatMain);
                }
                cast_at(t, P0, "Lava Spike", pl(P1));
                t.answer_yes(P0, false);
                t.resolve_all();
                assert_eq!(t.life(P1), if this_turn { 14 } else { 17 });
            }
        }),
    ]);
}

/// Casts `card` tapping `with` for convoke or improvise; whether that was legal.
fn try_tapping(t: &mut TestGame, p: PlayerId, card: ObjectId, with: &[ObjectId]) -> bool {
    let v: Vec<_> = with.iter().map(|c| obj(*c)).collect();
    t.answer_choose(p, &v);
    let card = t.g.current(card);
    let ok = t.cast(p, card).try_go().is_ok();
    t.clear_answers();
    ok
}

#[test]
fn static_keywords_of_spells_and_cards_in_hand() {
    cr!("604.2", "611.3a", "702.126a", "702.94a", "702.51a", "700.6", "118.9");
    cases(&[
        // "Noncreature spells you cast have improvise."
        ("Ironheart, Clever Champion", |t, n| {
            let ih = t.battlefield(P0, n);
            let art = t.battlefield(P0, "Ornithopter");
            t.lands(P0, "Island", 1);
            // {2}{U}: Ironheart and the Ornithopter pay {2}.
            let d = t.hand(P0, "Divination");
            assert!(!try_tapping(t, P0, d, &[art]), "one artifact isn't enough");
            assert!(try_tapping(t, P0, d, &[ih, art]));
            assert!(tapped(t, ih) && tapped(t, art));
            assert_eq!(free(t, P0), 0);
            t.resolve_all();
            // Not a creature spell ({2}{U}).
            t.lands(P0, "Island", 1);
            t.g.untap(ih);
            t.g.untap(art);
            let c = t.hand(P0, "Wind Drake");
            assert!(!try_tapping(t, P0, c, &[ih, art]), "a creature spell");
            // Not an opponent's spell.
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Ornithopter");
            let b = t.battlefield(P1, "Ornithopter");
            t.lands(P1, "Island", 1);
            let d = t.hand(P1, "Divination");
            assert!(!try_tapping(t, P1, d, &[a, b]), "an opponent's");
            // Not without Ironheart.
            t.set_step(P0, Step::PrecombatMain);
            kill(t, ih);
            let b = t.battlefield(P0, "Ornithopter");
            let d = t.hand(P0, "Divination");
            assert!(!try_tapping(t, P0, d, &[art, b]), "without Ironheart");
        }),
        // "Nonland cards in your hand have miracle {0}."
        ("Molecule Man", |t, n| {
            let m = t.battlefield(P0, n);
            let land = t.hand(P0, "Forest");
            let card = t.hand(P0, "Sol Ring");
            let theirs = t.hand(P1, "Sol Ring");
            let gy = t.graveyard(P0, "Sol Ring");
            assert!(kw(t, card, K::Miracle));
            for d in [land, theirs, gy] {
                assert!(!kw(t, d, K::Miracle), "a land, an opponent's, not in hand");
            }
            // The first card drawn this turn is cast for {0} (P0 has no mana), even though
            // it's a creature card and it's the draw step.
            t.library_top(P0, "Hill Giant");
            t.set_step(P1, Step::PostcombatMain);
            t.answer_yes(P0, true).answer_yes(P0, true);
            t.advance_to(P0, Step::Draw);
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Hill Giant"), 1);
            // Not the second one.
            t.library_top(P0, "Craw Wurm");
            t.g.draw_cards(P0, 1);
            t.settle();
            assert_eq!(t.stack_len(), 0, "the second card drawn this turn");
            assert!(t.in_hand(P0, "Craw Wurm"));
            // Not revealed: it stays in hand. Not without Molecule Man.
            for gone in [false, true] {
                t.set_step(P1, Step::PostcombatMain);
                if gone {
                    kill(t, m);
                }
                t.library_top(P0, "Raging Goblin");
                t.answer_yes(P0, gone).answer_yes(P0, true);
                t.advance_to(P0, Step::Draw);
                t.resolve_all();
                t.clear_answers();
                assert_eq!(count_named(t, P0, "Raging Goblin"), 0);
                assert!(t.in_hand(P0, "Raging Goblin"));
            }
        }),
        // "The first historic spell you cast each turn has convoke."
        ("Peri Brown", |t, n| {
            ruling!(
                "Peri Brown",
                "You can tap any untapped creature you control to convoke a spell, even one you haven't controlled continuously since the beginning of your most recent turn."
            );
            let peri = t.battlefield(P0, n);
            let mut cs = vec![peri, t.battlefield_sick(P0, "Grizzly Bears")];
            for _ in 0..2 {
                cs.push(t.battlefield(P0, "Hill Giant"));
            }
            // A nonhistoric spell ({1}{G}) doesn't have convoke, and doesn't count.
            let b = t.hand(P0, "Grizzly Bears");
            assert!(!try_tapping(t, P0, b, &cs[1..3]), "not historic");
            t.lands(P0, "Forest", 2);
            t.cast(P0, b).go();
            t.resolve_all();
            // An artifact spell for {4}: four creatures.
            let j = t.hand(P0, "Juggernaut");
            assert!(try_tapping(t, P0, j, &cs));
            assert!(cs.iter().all(|c| tapped(t, *c)));
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Juggernaut"), 1);
            // The second historic spell of the turn doesn't have it.
            for c in &cs {
                t.g.untap(*c);
            }
            let j = t.hand(P0, "Juggernaut");
            assert!(!try_tapping(t, P0, j, &cs), "the second one");
            // The next turn's first does: a legendary spell, its {W} from Peri.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            let dog = t.hand(P0, "Isamaru, Hound of Konda");
            assert!(
                !try_tapping(t, P0, dog, &cs[1..2]),
                "a green creature for {{W}}"
            );
            assert!(try_tapping(t, P0, dog, &[peri]));
            t.resolve_all();
            // An opponent's spell; a Saga ({5}{W}); without Peri.
            t.advance_to(P1, Step::PrecombatMain);
            let theirs: Vec<_> = (0..4).map(|_| t.battlefield(P1, "Hill Giant")).collect();
            let j = t.hand(P1, "Juggernaut");
            assert!(!try_tapping(t, P1, j, &theirs), "an opponent's");
            t.advance_to(P0, Step::PrecombatMain);
            let saga = t.hand(P0, "Fall of the Thran");
            assert_eq!(free(t, P0), 2);
            assert!(try_tapping(t, P0, saga, &cs), "{{5}}{{W}}: four creatures");
            assert!(cs.iter().all(|c| tapped(t, *c)));
            assert_eq!(free(t, P0), 0);
            t.resolve_all();
            *t = TestGame::new(2);
            let cs: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Hill Giant")).collect();
            let peri = t.battlefield(P0, n);
            kill(t, peri);
            let j = t.hand(P0, "Juggernaut");
            assert!(!try_tapping(t, P0, j, &cs), "without Peri");
            // A historic spell cast before Peri arrived was the turn's first.
            *t = TestGame::new(2);
            t.lands(P0, "Wastes", 1);
            let r = t.hand(P0, "Sol Ring");
            t.cast(P0, r).go();
            t.resolve_all();
            let ring = t.named_on_battlefield("Sol Ring")[0];
            t.g.tap(ring);
            let mut cs = vec![t.battlefield(P0, n)];
            for _ in 0..3 {
                cs.push(t.battlefield(P0, "Hill Giant"));
            }
            let j = t.hand(P0, "Juggernaut");
            assert!(!try_tapping(t, P0, j, &cs), "the second historic spell");
        }),
    ]);
}
