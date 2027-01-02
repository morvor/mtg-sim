//! CR 707.10: a copy of a spell copies the alternative and additional costs chosen for it, so
//! whatever asks what was paid for a spell, or for the permanent it became, counts the copy, or the
//! token it became, as paid for in the same way: also an ability of another object (Full Bore,
//! Chorus of the Conclave), whoever made the copy. What a token copy of the permanent is, which no
//! spell became, is another matter. More of this: `r707_010_what_a_copy_of_a_spell_is.rs`; what a
//! copy doesn't have, as it isn't cast: `copy::not_cast`.

use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        let unsupported = c.unsupported_text();
        assert!(c.is_fully_supported(), "{name}: {unsupported:?}");
    }
}

/// Casts `name` from `p`'s hand on `target`, with plenty of mana, and resolves it. The mana left
/// over is lost.
fn cast_on(t: &mut TestGame, p: PlayerId, name: &str, target: ObjectId) {
    rich(t, p);
    let c = t.hand(p, name);
    t.cast(p, c).target(target).go();
    t.resolve();
    t.g.players[p.idx()].mana_pool.empty();
}

fn rich(t: &mut TestGame, p: PlayerId) {
    for ty in ManaType::ALL {
        t.g.players[p.idx()].mana_pool.add_type(ty, 3);
    }
}

/// How many optional costs players were asked about.
fn offers(t: &TestGame) -> usize {
    let asked = t.asked();
    let costs = asked
        .iter()
        .filter(|(_, d)| matches!(d, Decision::OptionalCost { .. }));
    costs.count()
}

/// The token and the card of that name, once both have entered.
fn token_and_card(t: &TestGame, name: &str) -> (ObjectId, ObjectId) {
    let there = t.named_on_battlefield(name);
    assert_eq!(there.len(), 2);
    let token = *there.iter().find(|x| t.obj(**x).is_token()).unwrap();
    let card = *there.iter().find(|x| !t.obj(**x).is_token()).unwrap();
    (token, card)
}

/// "If [it] was cast using web-slinging, ..." of a permanent's own ability. The effect of the
/// token's refers to the creature returned for the original (CR 707.10).
#[test]
fn a_copy_of_a_spell_cast_using_web_slinging_was_too() {
    cr!("707.10", "702.188a", "608.3f");
    interp!("copied-spell-counts-as-cast-for-the-originals-costs");
    let (ben, horde) = ("Scarlet Spider, Ben Reilly", "Spiders-Man, Heroic Horde");
    supported(&[ben, horde, "Double Major"]);
    for (name, web) in [(ben, true), (ben, false), (horde, true), (horde, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mirror Gallery");
        let giant = t.battlefield(P0, "Hill Giant");
        t.g.tap(giant);
        rich(&mut t, P0);
        let c = t.hand(P0, name);
        let method = match web {
            true => CastMethod::Keyword(KeywordKind::WebSlinging),
            false => CastMethod::Normal,
        };
        let spell = t.cast(P0, c).method(method).go();
        assert_eq!(t.in_hand(P0, "Hill Giant"), web);
        cast_on(&mut t, P0, "Double Major", spell);
        t.resolve_all();
        let (token, original) = token_and_card(&t, name);
        // Ben Reilly enters with a counter for each point of the returned Hill Giant's mana
        // value, 4. The Horde gains 3 life and makes two Spiders for each of the two.
        for x in [token, original] {
            let n = if web && name == ben { 4 } else { 0 };
            assert_eq!(t.counters(x, "+1/+1"), n);
        }
        let life = if web && name == horde { 26 } else { 20 };
        assert_eq!(t.life(P0), life);
        let spiders = t.named_on_battlefield("Spider Token").len();
        assert_eq!(spiders, if web && name == horde { 4 } else { 0 });
    }
}

/// "If that creature was cast for its warp cost, ..." of another card, about the token a copy of
/// the warped spell became. The token is exiled as the card is (CR 702.185a), and a token copy of
/// the creature, which no spell became, is neither.
#[test]
fn full_bore_finds_a_token_cast_for_its_warp_cost() {
    cr!("707.10", "702.185a", "608.3f");
    interp!("copied-spell-counts-as-cast-for-the-originals-costs");
    let colossus = "Bygone Colossus";
    supported(&["Full Bore", colossus, "Double Major", "Quasiduplicate"]);
    for warp in [true, false] {
        for spell_copied in [true, false] {
            let mut t = TestGame::new(2);
            rich(&mut t, P0);
            let c = t.hand(P0, colossus);
            let method = match warp {
                true => CastMethod::Keyword(KeywordKind::Warp),
                false => CastMethod::Normal,
            };
            let spell = t.cast(P0, c).method(method).go();
            if spell_copied {
                cast_on(&mut t, P0, "Double Major", spell);
                t.resolve_all();
            } else {
                t.resolve_all();
                let there = t.g.current(c);
                cast_on(&mut t, P0, "Quasiduplicate", there);
            }
            let (token, card) = token_and_card(&t, colossus);
            for (x, was) in [(token, warp && spell_copied), (card, warp)] {
                cast_on(&mut t, P0, "Full Bore", x);
                assert_eq!(t.pt(x), (12, 11));
                for k in [KeywordKind::Haste, KeywordKind::Trample] {
                    assert_eq!(t.obj_now(x).chars.has_keyword(k), was, "{warp} {k:?}");
                }
            }
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert_eq!(t.on_battlefield(token), !(warp && spell_copied));
            assert_eq!(t.on_battlefield(card), !warp);
        }
    }
}

/// An additional cost another permanent offers: "As an additional cost to cast creature spells,
/// you may pay any amount of mana. If you do, that creature enters with that many additional
/// +1/+1 counters on it." The copy's token has as many, whoever copied the spell, and nobody is
/// offered the cost for it.
#[test]
fn a_copy_of_a_creature_spell_has_the_counters_chorus_was_paid_for() {
    cr!("707.10", "118.8", "608.3f", "614.1c");
    interp!("copied-spell-counts-as-cast-for-the-originals-costs");
    supported(&["Chorus of the Conclave", "Double Major", "See Double"]);
    for (copier, by) in [("Double Major", P0), ("See Double", P1)] {
        for paid in [3, 0] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Chorus of the Conclave");
            rich(&mut t, P0);
            let bears = t.hand(P0, "Grizzly Bears");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(paid));
            let spell = t.cast(P0, bears).go();
            cast_on(&mut t, by, copier, spell);
            t.resolve_all();
            let (token, card) = token_and_card(&t, "Grizzly Bears");
            assert_eq!(t.obj(token).controller, by);
            for x in [token, card] {
                assert_eq!(t.counters(x, "+1/+1"), paid as u32, "{copier}");
            }
            assert_eq!(offers(&t), 1);
        }
    }
}
