//! An Aura or Equipment an effect would attach to more than one object: its own controller
//! chooses one of those it can be attached to, whoever controls the effect (CR 301.5c, 303.4d).
//! "That creature" is each card of a melded or merged permanent that left the battlefield (CR
//! 713.8c, 731.3c), and "that token" each of the tokens an effect created twice.

use crate::r_s03_common::respond;
use crate::r_s06_common::{attach_new, attached_to, give_control};
use crate::rulesguru_common::{add_mana, mutate_onto};
use crate::rulesguru_rg07_common::{activate_containing_at, asked_of, game};
use crate::rulesguru_rg12a_common::choices;
use mtg_engine::ability::{Destination, Effect, Sel, ZoneKind};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const HALVES: [&str; 2] = ["Graf Rats", "Midnight Scavengers"];

/// Chittering Host, melded from the two creature cards [`HALVES`] of `p`.
fn chittering_host(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let [rats, scavengers] = HALVES.map(|c| t.exile(p, c));
    let id = merge::meld(&mut t.g, rats, scavengers, card("Chittering Host"), p).expect("meld");
    t.g.recompute();
    id
}

/// The one permanent with each of these names.
fn on_battlefield(t: &TestGame, names: [&str; 2]) -> [ObjectId; 2] {
    names.map(|n| {
        let found = t.named_on_battlefield(n);
        assert_eq!(found.len(), 1, "{n}: {}", t.dump_log());
        found[0]
    })
}

/// Whether `p` chose once since decision `from`, between these two.
fn chose_between(t: &TestGame, p: PlayerId, from: usize, two: [ObjectId; 2]) -> bool {
    let offered = choices(t, p, from);
    let both = |c: &Vec<Entity>| c.len() == 2 && two.iter().all(|x| c.contains(&(*x).into()));
    offered.len() == 1 && both(&offered[0])
}

fn what_to_attach_it_to(d: &Decision) -> Option<Vec<Entity>> {
    match d {
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if prompt == "Choose what to attach it to" => Some(candidates.clone()),
        _ => None,
    }
}

/// The first, or the last, of the objects to attach something to.
const PICKS: [fn(&Game, &Decision) -> Option<Answer>; 2] = [
    |_, d| Some(Answer::Entities(vec![*what_to_attach_it_to(d)?.first()?])),
    |_, d| Some(Answer::Entities(vec![*what_to_attach_it_to(d)?.last()?])),
];

fn asked_what_to_attach_it_to(t: &TestGame, p: PlayerId, from: usize) -> usize {
    asked_of(t, p, from, |d| what_to_attach_it_to(d).is_some())
}

#[test]
fn a_flickerform_that_returns_to_its_owner_enchants_what_that_player_chooses() {
    cr!("303.4d", "713.8c");
    ruling!(
        "Flickerform",
        "Then any Auras exiled that can legally enchant that card come back."
    );
    // "Return the other cards exiled this way to the battlefield under their owners' control
    // attached to that creature."
    for which in [0, 1] {
        let mut t = game(&["Flickerform"]);
        let host = chittering_host(&mut t, P0);
        let aura = attach_new(&mut t, P1, "Flickerform", host);
        give_control(&mut t, aura, P0);
        add_mana(&mut t, P0, "WWCC");
        t.activate(P0, aura, 0, &[]).expect("flicker");
        t.resolve_all();
        let cards = HALVES.map(|n| t.g.find_in_zone(Zone::Exile, n)[0]);
        t.advance_to(P0, Step::End);
        let from = t.asked().len();
        t.answer_choose_moved(P1, &[cards[which].into()]);
        t.resolve();
        let two = on_battlefield(&t, HALVES);
        assert!(chose_between(&t, P1, from, two));
        assert!(choices(&t, P0, from).is_empty());
        assert_eq!(t.obj_now(aura).controller, P1);
        assert_eq!(attached_to(&t, aura), Some(two[which].into()));
    }
}

#[test]
fn flickerform_enchants_one_of_a_merged_permanents_cards() {
    cr!("303.4d", "731.3c");
    for which in [0, 1] {
        let mut t = game(&["Flickerform", "Gemrazer"]);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_onto(&mut t, P0, "Gemrazer", "GGC", bears, true);
        let aura = attach_new(&mut t, P0, "Flickerform", bears);
        add_mana(&mut t, P0, "WWCC");
        t.activate(P0, aura, 0, &[]).expect("flicker");
        t.resolve_all();
        let names = ["Gemrazer", "Grizzly Bears"];
        let cards = names.map(|n| t.g.find_in_zone(Zone::Exile, n)[0]);
        t.advance_to(P0, Step::End);
        let from = t.asked().len();
        t.answer_choose_moved(P0, &[cards[which].into()]);
        t.resolve();
        let two = on_battlefield(&t, names);
        assert!(chose_between(&t, P0, from, two));
        assert_eq!(attached_to(&t, aura), Some(two[which].into()));
    }
}

#[test]
fn gift_of_immortality_returns_attached_to_one_of_a_melded_permanents_cards() {
    cr!("303.4d", "713.8c");
    ruling!(
        "Gift of Immortality",
        "If the creature is no longer on the battlefield at the beginning of the next end step after it's returned to the battlefield, Gift of Immortality will remain in its owner's graveyard."
    );
    // "When enchanted creature dies, return that card to the battlefield under its owner's
    // control. Return this card to the battlefield attached to that creature at the beginning of
    // the next end step." (The last times, one or both of the two cards are no longer there.)
    for (which, gone) in [(0, 0), (1, 0), (1, 1), (1, 2)] {
        let mut t = game(&["Gift of Immortality"]);
        let host = chittering_host(&mut t, P0);
        let gift = attach_new(&mut t, P1, "Gift of Immortality", host);
        // (After combat: Graf Rats would meld them again at its beginning.)
        t.set_step(P0, Step::PostcombatMain);
        t.g.destroy(host, None);
        t.resolve_all();
        let two = on_battlefield(&t, HALVES);
        assert!(two.iter().all(|c| t.g.obj(*c).controller == P0));
        assert!(t.in_graveyard(P1, "Gift of Immortality"));
        for card in &two[..gone] {
            t.g.destroy(*card, None);
            t.resolve_all();
        }
        t.advance_to(P0, Step::End);
        let from = t.asked().len();
        if gone == 0 {
            t.answer_choose(P1, &[two[which].into()]);
        }
        t.resolve();
        assert_eq!(chose_between(&t, P1, from, two), gone == 0);
        if gone < 2 {
            assert_eq!(attached_to(&t, gift), Some(two[which].into()));
        } else {
            assert!(t.in_graveyard(P1, "Gift of Immortality"));
        }
    }
}

#[test]
fn each_players_aura_returned_by_tawnoss_coffin_enchants_what_that_player_chooses() {
    cr!("303.4d", "713.8c");
    // "Return that exiled card to the battlefield under its owner's control tapped ... If you do,
    // return the other exiled cards to the battlefield under their owner's control attached to
    // that permanent."
    for which in [0, 1] {
        let mut t = game(&["Tawnos's Coffin"]);
        let coffin = t.battlefield(P0, "Tawnos's Coffin");
        let host = chittering_host(&mut t, P1);
        let strength = attach_new(&mut t, P1, "Holy Strength", host);
        let pacifism = attach_new(&mut t, P0, "Pacifism", host);
        add_mana(&mut t, P0, "CCC");
        t.activate(P0, coffin, 0, &[host.into()]).expect("activate");
        t.resolve_all();
        let cards = HALVES.map(|n| t.g.find_in_zone(Zone::Exile, n)[0]);
        t.g.untap(coffin);
        t.settle();
        let from = t.asked().len();
        t.answer_choose_moved(P0, &[cards[which].into()]);
        t.answer_choose_moved(P1, &[cards[1 - which].into()]);
        t.resolve();
        let two = on_battlefield(&t, HALVES);
        for p in [P0, P1] {
            assert!(chose_between(&t, p, from, two), "{p:?}");
        }
        assert_eq!(attached_to(&t, pacifism), Some(two[which].into()));
        assert_eq!(attached_to(&t, strength), Some(two[1 - which].into()));
    }
}

#[test]
fn scythe_of_the_wretched_moves_to_one_of_a_melded_permanents_cards() {
    cr!("301.5c", "713.8c");
    // "Whenever a creature dealt damage by equipped creature this turn dies, return that card to
    // the battlefield under your control. Attach this Equipment to that creature."
    for which in [0, 1] {
        let mut t = game(&["Scythe of the Wretched"]);
        // The 8/6 Craw Wurm and the 5/6 Chittering Host fight.
        let wurm = t.battlefield(P0, "Craw Wurm");
        let scythe = attach_new(&mut t, P0, "Scythe of the Wretched", wurm);
        let host = chittering_host(&mut t, P1);
        let from = t.asked().len();
        respond(&mut t, P0, PICKS[which]);
        t.attack(&[(wurm, P1.into())], &[(host, wurm)]);
        let two = on_battlefield(&t, HALVES);
        assert!(two.iter().all(|c| t.g.obj(*c).controller == P0));
        assert_eq!(asked_what_to_attach_it_to(&t, P0, from), 1);
        let to = attached_to(&t, scythe);
        assert!(two.iter().any(|c| to == Some((*c).into())));
        let first = two[0].min(two[1]).into();
        assert_eq!(to == Some(first), which == 0);
    }
}

/// The other card of Hanweir, the Writhing Township is a land, which an Equipment can't be
/// attached to: there's nothing to choose.
#[test]
fn scythe_of_the_wretched_moves_to_the_only_creature_of_the_two_cards() {
    cr!("301.5b", "701.3b", "713.8c");
    let mut t = game(&["Scythe of the Wretched"]);
    let dreadmaw = t.battlefield(P0, "Colossal Dreadmaw");
    let scythe = attach_new(&mut t, P0, "Scythe of the Wretched", dreadmaw);
    let halves = ["Hanweir Battlements", "Hanweir Garrison"];
    let [battlements, garrison] = halves.map(|c| t.exile(P1, c));
    let whole = card("Hanweir, the Writhing Township");
    let township = merge::meld(&mut t.g, battlements, garrison, whole, P1).expect("meld");
    t.g.recompute();
    let from = t.asked().len();
    t.attack(&[(dreadmaw, P1.into())], &[(township, dreadmaw)]);
    let [battlements, garrison] = on_battlefield(&t, halves);
    assert!([battlements, garrison].map(|c| t.g.obj(c).controller) == [P0, P0]);
    assert_eq!(asked_what_to_attach_it_to(&t, P0, from), 0);
    assert_eq!(attached_to(&t, scythe), Some(garrison.into()));
}

/// "At the beginning of your upkeep, create a 2/1 white and black Inkling creature token with
/// flying. When you do, return up to one target Aura or Equipment card from your graveyard to the
/// battlefield attached to that token.": with Chatterfang, that's the Inkling or the Squirrel
/// created with it.
fn filibuster_with_a_squirrel(t: &mut TestGame, returned: &str) -> ObjectId {
    t.battlefield(P0, "Chatterfang, Squirrel General");
    t.battlefield(P0, "Forum Filibuster");
    let returned = t.graveyard(P0, returned);
    t.answer_targets(P0, &[returned.into()]);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.resolve();
    t.settle();
    returned
}

#[test]
fn forum_filibuster_returns_a_card_attached_to_one_of_the_tokens() {
    cr!("301.5c", "303.4d");
    ruling!(
        "Chatterfang, Squirrel General",
        "Anything else specified in the effect creating the token (such as tapped, attacking, \"That token gains haste,\" or \"Exile that token at end of combat\") applies to both the original tokens and the Squirrels."
    );
    let tokens = ["Inkling Token", "Squirrel Token"];
    for (name, pts) in [
        ("Holy Strength", [(3, 3), (2, 3)]),
        ("Bonesplitter", [(4, 1), (3, 1)]),
    ] {
        for which in [0, 1] {
            let mut t = game(&["Forum Filibuster", "Chatterfang, Squirrel General", name]);
            let returned = filibuster_with_a_squirrel(&mut t, name);
            let two = on_battlefield(&t, tokens);
            let from = t.asked().len();
            t.answer_choose(P0, &[two[which].into()]);
            t.resolve();
            assert!(chose_between(&t, P0, from, two), "{name}");
            assert_eq!(attached_to(&t, returned), Some(two[which].into()));
            assert_eq!(t.pt(two[which]), pts[which], "{name}");
        }
    }
}

/// "As this Equipment enters, choose a creature you control it could be attached to. If you do,
/// it enters attached to that creature." (Grifter's Blade): what it enters attached to is that
/// creature, whichever tokens the effect putting it onto the battlefield named.
#[test]
fn grifters_blade_enters_attached_to_the_creature_chosen_for_its_own_ability() {
    cr!("301.5c", "614.12");
    ruling!(
        "Grifter's Blade",
        "Grifter's Blade must enter attached to a creature you control, if possible."
    );
    let mut t = game(&[
        "Forum Filibuster",
        "Chatterfang, Squirrel General",
        "Grifter's Blade",
    ]);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let blade = filibuster_with_a_squirrel(&mut t, "Grifter's Blade");
    let from = t.asked().len();
    t.answer_choose(P0, &[bears.into()]);
    t.resolve();
    assert_eq!(choices(&t, P0, from).len(), 1);
    assert_eq!(attached_to(&t, blade), Some(bears.into()));
}

/// Living weapon: "When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
/// then attach this Equipment to it." With two Germs, whoever controls the Equipment by then
/// chooses which one it's attached to, not the controller of the ability that attaches it.
#[test]
fn an_equipment_taken_in_response_is_attached_to_the_germ_its_new_controller_chooses() {
    cr!("301.5c", "702.92a");
    ruling!(
        "Flayer Husk",
        "If the living weapon trigger causes two Germs to be created (due to an effect such as that of Doubling Season), the Equipment becomes attached to one of them."
    );
    for taken in [false, true] {
        for pick in PICKS {
            let mut t = game(&["Flayer Husk", "Doubling Season"]);
            t.battlefield(P0, "Doubling Season");
            let husk = t.enter(P0, "Flayer Husk");
            t.settle();
            let (chooser, other) = if taken { (P1, P0) } else { (P0, P1) };
            if taken {
                give_control(&mut t, husk, P1);
            }
            let from = t.asked().len();
            respond(&mut t, chooser, pick);
            t.resolve();
            assert_eq!(asked_what_to_attach_it_to(&t, chooser, from), 1);
            assert_eq!(asked_what_to_attach_it_to(&t, other, from), 0);
            let asked = t.asked();
            let d = asked[from..].iter().map(|(_, d)| d);
            let chosen = d.filter_map(|d| pick(&t.g, d)).next();
            let Some(Answer::Entities(chosen)) = chosen else {
                panic!("nothing chosen");
            };
            // The other Germ is a 0/0.
            assert_eq!(t.named_on_battlefield("Phyrexian Germ Token").len(), 1);
            assert_eq!(attached_to(&t, husk), Some(chosen[0]));
            assert_eq!(t.obj_now(husk).controller, chooser);
        }
    }
}

/// An Equipment that has left the battlefield isn't attached to anything (CR 701.3b), so nobody
/// chooses what it would be attached to.
#[test]
fn nothing_is_chosen_for_an_equipment_that_has_left_the_battlefield() {
    cr!("301.5c", "702.92a", "400.7");
    let mut t = game(&["Batterskull", "Doubling Season"]);
    t.battlefield(P0, "Doubling Season");
    let skull = t.enter(P0, "Batterskull");
    t.settle();
    add_mana(&mut t, P0, "CCC");
    activate_containing_at(&mut t, P0, skull, "Return", &[]).expect("activate");
    t.resolve();
    assert!(t.in_hand(P0, "Batterskull"));
    let from = t.asked().len();
    t.resolve();
    assert_eq!(t.g.history.tokens_created.get(&P0), Some(&2));
    assert!(choices(&t, P0, from).is_empty());
    assert!(t.in_hand(P0, "Batterskull"));
}

/// "Create Kaldra, a legendary 4/4 colorless Avatar creature token. Attach those Equipment to
/// it.": with two of them, what each Equipment is attached to is chosen for that Equipment.
#[test]
fn each_of_several_equipment_is_attached_to_the_one_chosen_for_it() {
    cr!("301.5c", "704.5j");
    let names = ["Helm of Kaldra", "Sword of Kaldra", "Shield of Kaldra"];
    let mut t = game(&["Helm of Kaldra", "Doubling Season"]);
    t.battlefield(P0, "Doubling Season");
    let equipment = names.map(|n| t.battlefield(P0, n));
    add_mana(&mut t, P0, "C");
    t.activate(P0, equipment[0], 0, &[]).expect("activate");
    // The Sword goes to the last of the two, the others to the first, which is then kept.
    respond(&mut t, P0, |g, d| match d {
        Decision::ChooseEntities {
            source: Some(s),
            candidates,
            ..
        } if what_to_attach_it_to(d).is_some() => {
            let sword = g.obj(*s).chars.name == "Sword of Kaldra";
            let to = if sword {
                candidates.last()
            } else {
                candidates.first()
            };
            Some(Answer::Entities(vec![*to?]))
        }
        Decision::ChooseEntities { candidates, .. } => {
            Some(Answer::Entities(vec![*candidates.iter().min()?]))
        }
        _ => None,
    });
    let from = t.asked().len();
    t.resolve();
    assert_eq!(asked_what_to_attach_it_to(&t, P0, from), 3);
    let kaldra = t.named_on_battlefield("Kaldra");
    assert_eq!(kaldra.len(), 1);
    let kaldra = Some(kaldra[0].into());
    let to = equipment.map(|e| attached_to(&t, e));
    assert_eq!(to, [kaldra, None, kaldra]);
}

/// "Attach those Equipment to those creatures" (no card says this of two players' Equipment): each
/// one's controller chooses, the active player first.
#[test]
fn the_equipment_of_two_players_are_attached_as_they_choose_in_turn_order() {
    cr!("101.4", "301.5c");
    for order in [[P0, P1], [P1, P0]] {
        let mut t = TestGame::new(2);
        t.set_step(order[0], Step::PrecombatMain);
        let swords = [P0, P1].map(|p| t.battlefield(p, "Bonesplitter"));
        let creatures = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
        let [bears, giant] = creatures.map(Entity::from);
        t.answer_choose(P0, &[giant]);
        t.answer_choose(P1, &[bears]);
        let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
        ctx.targets = vec![swords.map(Entity::from).to_vec(), vec![bears, giant]];
        let attach = Effect::Attach {
            what: Sel::Target(0),
            to: Sel::Target(1),
        };
        let from = t.asked().len();
        t.g.exec(&attach, &mut ctx);
        t.settle();
        let asked = t.asked()[from..].to_vec();
        let who = asked
            .iter()
            .filter(|(_, d)| what_to_attach_it_to(d).is_some());
        assert_eq!(who.map(|(p, _)| *p).collect::<Vec<_>>(), order);
        assert_eq!(
            swords.map(|s| attached_to(&t, s)),
            [Some(giant), Some(bears)]
        );
    }
}

/// "Put that Aura onto the battlefield attached to those permanents and that card into your
/// graveyard" (no card says this): one verb moves both cards, and whether the Aura can go is known
/// before they move. It can if it can enchant one of them.
#[test]
fn an_aura_moved_with_another_card_can_enter_if_it_can_enchant_one_of_several() {
    cr!("303.4i", "608.2c");
    for (others, enters) in [
        (["Forest", "Hill Giant"], true),
        (["Forest", "Sol Ring"], false),
    ] {
        let mut t = TestGame::new(2);
        let hosts = others.map(|n| t.battlefield(P0, n));
        let aura = t.hand(P0, "Pacifism");
        let bolt = t.hand(P0, "Lightning Bolt");
        let onto = Destination {
            attached_to: Some(Sel::Target(1)),
            ..Destination::battlefield()
        };
        let both = Effect::Seq(vec![
            Effect::Move {
                what: Sel::Target(0),
                to: onto,
            },
            Effect::Move {
                what: Sel::Target(2),
                to: Destination::zone(ZoneKind::Graveyard),
            },
        ]);
        let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
        ctx.targets = vec![
            vec![aura.into()],
            hosts.map(Entity::from).to_vec(),
            vec![bolt.into()],
        ];
        t.g.exec(&Effect::OneMove(Box::new(both)), &mut ctx);
        t.settle();
        assert!(t.in_graveyard(P0, "Lightning Bolt"));
        let auras = t.named_on_battlefield("Pacifism");
        assert_eq!(auras.len(), usize::from(enters));
        assert_eq!(t.in_hand(P0, "Pacifism"), !enters);
        if enters {
            assert_eq!(attached_to(&t, auras[0]), Some(hosts[1].into()));
        }
    }
}
