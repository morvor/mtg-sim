//! CR 601.2g-h: what is tapped for convoke, improvise or a waterbend cost, or exiled to delve, by
//! default (register `default-cost-helpers`): of all the choices there are, one that leaves the
//! rest of the cost to be paid at the lowest price (`automatic-mana-payment`). By hand, and on
//! random small boards against every choice.

use crate::r105_util::card_from_text;
use mtg_engine::card::{card, CardDb};
use mtg_engine::decision::{Action, Agent, Answer, Decision, PassiveAgent};
use mtg_engine::events::Event;
use mtg_engine::game::EventObserver;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Entity;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// P0's main phase with `board` and a sorcery of the cost and with the text given in hand. Those
/// named Treasure and Saproling are the predefined tokens.
fn with(board: &[&str], cost: &str, text: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for name in board {
        let token = ["Treasure", "Saproling"].contains(name);
        let def = match token {
            true => CardDb::global().token(name).expect("a token"),
            false => card(name),
        };
        let id = t.place_def(P0, def, Zone::Battlefield);
        if token {
            t.g.objects[id.0 as usize].kind = ObjKind::Token;
        }
        if *name == "Gemstone Mine" {
            t.g.objects[id.0 as usize]
                .counters
                .insert("mining".into(), 3);
        }
    }
    let def = card_from_text("Test Rite", cost, "Sorcery", None, text);
    let spell = t.custom(P0, def, Zone::Hand(P0));
    t.g.dirty = true;
    t.g.recompute();
    (t, spell)
}

/// What casting a spell cost: whether its caster is dead, what they sacrificed that isn't made for
/// its mana, the life they lost, what they sacrificed that is, and the other prices (creatures
/// tapped for Springleaf Drum, counters removed from Gemstone Mine): in the order in which the
/// register compares them.
type Cost = (bool, u32, u32, u32, u32);

/// The first choice asked of P0 of what to tap or exile: from what, and how many at most.
type Asked = Option<(Vec<Entity>, u32)>;

/// Answers the questions about what to tap or exile with `choice` (or not), and notes the first.
struct Taps {
    choice: Option<Vec<Entity>>,
    asked: Arc<Mutex<Asked>>,
}

impl Agent for Taps {
    fn decide(&mut self, _: &Game, _: PlayerId, d: &Decision) -> Answer {
        let Decision::ChooseEntities {
            prompt,
            candidates,
            max,
            ..
        } = d
        else {
            return Answer::Default;
        };
        // (Which creature Springleaf Drum taps is asked too.)
        if !["Tap ", "Waterbend"].iter().any(|s| prompt.starts_with(s)) && !prompt.contains("elve")
        {
            return Answer::Default;
        }
        let mut asked = self.asked.lock().unwrap();
        asked.get_or_insert_with(|| (candidates.clone(), *max));
        self.choice
            .clone()
            .map_or(Answer::Default, Answer::Entities)
    }
}

/// Casts `spell` on a copy of `board` with that chosen, or what's tapped or exiled by default.
fn cast(board: &Game, spell: ObjectId, choice: Option<Vec<Entity>>) -> (Option<Cost>, Asked) {
    let mut g = board.clone();
    let asked = Arc::new(Mutex::new(None));
    let taps = Taps {
        choice,
        asked: asked.clone(),
    };
    g.set_agents(vec![Box::new(taps), Box::new(PassiveAgent)]);
    let all = Arc::new(Mutex::new(Vec::<(usize, u32)>::new()));
    let (seen, undone) = (all.clone(), all.clone());
    let observer = EventObserver::new(move |g, ev| {
        let name = |o: &ObjectId| g.obj(*o).chars.name.to_string();
        let one = match ev {
            Event::Sacrificed { obj, player } if *player == P0 => {
                let made = ["Treasure", "Lotus Petal", "Chromatic Star"];
                (if made.contains(&&*name(obj)) { 3 } else { 1 }, 1)
            }
            Event::LifeLost { player, amount } if *player == P0 => (2, *amount),
            Event::CountersRemoved { n, .. } => (4, *n),
            Event::AbilityActivated {
                source,
                is_mana: true,
                ..
            } if name(source) == "Springleaf Drum" => (4, 1),
            _ => return,
        };
        seen.lock().unwrap().push(one);
    });
    g.observer = Some(observer.with_rollback(move |_| undone.lock().unwrap().clear()));
    let action = Action::Cast {
        card: spell,
        method: CastMethod::Normal,
    };
    let is_cast = g.perform_action(P0, action).is_ok();
    // (City of Brass's damage and the like comes with a trigger.)
    g.flush_events();
    g.settle();
    while g.stack.len() > 1 && !g.is_over() {
        g.resolve_top();
        g.settle();
    }
    let all = all.lock().unwrap();
    let sum = |k: usize| all.iter().filter(|x| x.0 == k).map(|x| x.1).sum();
    let dead = g.player(P0).life <= 0 || g.player(P0).has_lost;
    let cost = (dead, sum(1), sum(2), sum(3), sum(4));
    let asked = asked.lock().unwrap().clone();
    (is_cast.then_some(cost), asked)
}

/// What a spell of the cost and with the text given costs by default.
fn by_default(board: &[&str], cost: &str, text: &str) -> Cost {
    let (t, spell) = with(board, cost, text);
    let (cost, asked) = cast(&t.g, spell, None);
    assert!(asked.is_some(), "nothing asked");
    cost.expect("cast")
}

/// {U} and waterbend {4} with two Islands, Mind Stone ("{T}: Add {C}."), Blood Pet ("Sacrifice this
/// creature: Add {B}.") and Grizzly Bears: every one of them pays one, tapped. If the artifact and
/// a creature are tapped and the lands pay the rest, Blood Pet has to be the other creature or the
/// Bears: neither needs to be sacrificed.
#[test]
fn no_creature_is_sacrificed_that_can_be_tapped_to_waterbend() {
    cr!("601.2g", "601.2h", "701.67a");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    let waterbend = "As an additional cost to cast this spell, waterbend {4}.\nDraw a card.";
    let board = [
        "Island",
        "Island",
        "Mind Stone",
        "Blood Pet",
        "Grizzly Bears",
    ];
    for turned in 0..board.len() {
        let mut board = board;
        board.rotate_left(turned);
        assert_eq!(
            by_default(&board, "{U}", waterbend),
            (false, 0, 0, 0, 0),
            "{board:?}"
        );
    }
}

/// What makes mana for no more than being tapped does, rather than being tapped for {1}, where
/// what has to be sacrificed for its mana can be tapped for the {1} instead.
#[test]
fn what_costs_most_for_its_mana_is_tapped_for_a_spell_first() {
    cr!("601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    // Birds of Paradise make the {W}, and Blood Pet is tapped for the {1}: Birds tapped for it
    // would leave the {W} to the Treasure.
    let convoke = "Convoke\nDraw a card.";
    for board in [
        ["Birds of Paradise", "Blood Pet", "Treasure"],
        ["Treasure", "Blood Pet", "Birds of Paradise"],
    ] {
        let cost = by_default(&board, "{1}{W}", convoke);
        assert_eq!(cost, (false, 0, 0, 0, 0), "{board:?}");
    }
    // Springleaf Drum ("{T}, Tap an untapped creature you control: Add one mana of any color.")
    // makes the {G}, and the Swamp the {B}. Of what's left two pay the rest with the Island: the
    // Treasure, the Petal and Ornithopter are all artifacts.
    let improvise = "Improvise\nDraw a card.";
    let board = [
        "Swamp",
        "Island",
        "Springleaf Drum",
        "Treasure",
        "Lotus Petal",
        "Ornithopter",
        "Saproling",
    ];
    for turned in 0..board.len() {
        let mut board = board;
        board.rotate_left(turned);
        let cost = by_default(&board, "{3}{B}{G}", improvise);
        assert_eq!(cost, (false, 0, 0, 0, 1), "{board:?}");
    }
}

/// Memnite has to be left for Springleaf Drum, which makes the {U}: the Treasure is tapped for the
/// {1}. Where it isn't the first that's tapped, the choice falls on the cheapest of the others, not
/// on the first with which the cost can be paid.
#[test]
fn an_artifact_that_another_mana_ability_taps_is_left_for_it() {
    cr!("601.2g", "601.2h", "702.126a");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    let improvise = "Improvise\nDraw a card.";
    for board in [
        ["Memnite", "Springleaf Drum", "Treasure"],
        ["Treasure", "Springleaf Drum", "Memnite"],
    ] {
        let cost = by_default(&board, "{1}{U}", improvise);
        assert_eq!(cost, (false, 0, 0, 0, 1), "{board:?}");
    }
    // Seven mana of seven permanents, each making one or tapped for one: two Treasures make the
    // {B} and the {W}, and Underground River its {C}, not {B} for 1 damage.
    let board = [
        "Wastes",
        "Underground River",
        "Treasure",
        "Treasure",
        "Treasure",
        "Springleaf Drum",
        "Ornithopter",
    ];
    for turned in 0..board.len() {
        let mut board = board;
        board.rotate_left(turned);
        let cost = by_default(&board, "{5}{B}{W}", improvise);
        assert_eq!(cost, (false, 0, 0, 2, 0), "{board:?}");
    }
}

/// What doesn't untap ("This creature doesn't untap during your untap step.", Phyrexian Colossus) is
/// tapped for a spell only if nothing else can be; and Mana Vault, which doesn't either, isn't
/// tapped for its {C}{C}{C} where others can be for the spell.
#[test]
fn what_doesnt_untap_is_tapped_last() {
    cr!("502.3", "601.2g", "601.2h", "701.67a", "702.51a", "702.126a");
    interp!(
        "default-cost-helpers",
        "helpers-pay-before-a-treasure",
        "what-stays-pays-before-a-treasure"
    );
    let tapped = |board: &[&str], cost: &str, text: &str| {
        let (mut t, spell) = with(board, cost, text);
        t.cast(P0, spell).go();
        let tapped = t.g.permanents().filter(|o| o.tapped);
        let mut names: Vec<String> = tapped.map(|o| o.chars.name.to_string()).collect();
        names.sort();
        names
    };
    let improvise = "Improvise\nDraw a card.";
    let waterbend = "As an additional cost to cast this spell, waterbend {1}.\nDraw a card.";
    for (cost, text) in [
        ("{1}{U}", "Convoke\nDraw a card."),
        ("{1}{U}", improvise),
        ("{U}", waterbend),
    ] {
        for board in [
            ["Phyrexian Colossus", "Ornithopter", "Island"],
            ["Island", "Ornithopter", "Phyrexian Colossus"],
        ] {
            let tapped = tapped(&board, cost, text);
            assert_eq!(tapped, ["Island", "Ornithopter"], "{board:?} {text}");
        }
    }
    let lands = ["Island", "Mountain", "Mountain", "Mountain"];
    let others = ["Ornithopter", "Ornithopter"];
    let board = [&["Mana Vault"], &lands[..], &others[..]].concat();
    for turned in 0..board.len() {
        let mut board = board.clone();
        board.rotate_left(turned);
        let without = [&lands[..], &others[..]].concat();
        assert_eq!(tapped(&board, "{5}{U}", improvise), without, "{board:?}");
    }
    // Where it's tapped one way or the other, it is for its mana, and nothing else.
    let board = ["Mana Vault", "Ornithopter", "Ornithopter", "Island"];
    let tapped = tapped(&board, "{3}{U}", improvise);
    assert_eq!(tapped, ["Island", "Mana Vault"]);
}

/// With many artifacts, neither as few of them as can be (none: ten Treasures are sacrificed for
/// their mana), nor as many (Springleaf Drum too, so that Underground River makes the {U} for 1
/// damage): the Treasures, with {C} of the Wastes and {U} of the Drum, which taps the Bears.
#[test]
fn neither_as_few_nor_as_many_as_can_be_are_tapped_where_that_costs_more() {
    cr!("601.2g", "601.2h", "702.126a");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    let mut board = vec!["Treasure"; 10];
    board.extend(["Springleaf Drum", "Grizzly Bears"]);
    board.extend(["Wastes", "Underground River"]);
    for turned in [0, 10, 11] {
        let mut board = board.clone();
        board.rotate_left(turned);
        let cost = by_default(&board, "{11}{U}", "Improvise\nDraw a card.");
        assert_eq!(cost, (false, 0, 0, 0, 1), "{board:?}");
    }
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
}

/// Of every choice of what to tap or exile, none leaves a cheaper payment than the default's.
/// MTG_HELPERS_SEED and MTG_HELPERS_BOARDS try other boards: about one of two thousand where the
/// default has a price is known to have one (`docs/agents/engine-gaps.md`, "Left by
/// mana-payment-question").
#[test]
fn no_other_choice_leaves_a_cheaper_payment() {
    cr!("601.2g", "601.2h", "701.67a", "702.51a", "702.66a", "702.126a");
    interp!(
        "default-cost-helpers",
        "helpers-pay-before-a-treasure",
        "automatic-mana-payment"
    );
    const LANDS: [&str; 10] = [
        "Swamp",
        "Swamp",
        "Island",
        "Plains",
        "Wastes",
        "Caves of Koilos",
        "Underground River",
        "Ancient Tomb",
        "Mana Confluence",
        "Gemstone Mine",
    ];
    const ARTIFACTS: [&str; 9] = [
        "Treasure",
        "Treasure",
        "Lotus Petal",
        "Springleaf Drum",
        "Darksteel Relic",
        "Darksteel Relic",
        "Chromatic Star",
        "Mind Stone",
        "Memnite",
    ];
    const CREATURES: [&str; 9] = [
        "Grizzly Bears",
        "Memnite",
        "Birds of Paradise",
        "Blood Pet",
        "Isamaru, Hound of Konda",
        "Ornithopter",
        "Saproling",
        "Wild Cantor",
        "Coral Merfolk",
    ];
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_HELPERS_SEED").unwrap_or(1);
    let boards = from_env("MTG_HELPERS_BOARDS").unwrap_or(150);
    // (More take long.)
    let most_from = if boards > 150 { 7 } else { 5 };
    let (mut free, mut compared) = (0, [0; 4]);
    let mut dearer: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let kind = r.below(4);
        let (artifacts, creatures) = [(3, 7), (7, 3), (4, 4), (4, 5)][kind];
        let mut board: Vec<&str> = (0..1 + r.below(5)).map(|_| r.one(&LANDS)).collect();
        board.extend((0..r.below(artifacts)).map(|_| r.one(&ARTIFACTS)));
        board.extend((0..r.below(creatures)).map(|_| r.one(&CREATURES)));
        let colored: String = (0..r.below(4))
            .map(|_| r.one(&["{B}", "{W}", "{U}", "{G}"]))
            .collect();
        let generic = 1 + r.below(7);
        let (cost, text) = match ["Convoke", "Improvise", "Delve", "Waterbend"][kind] {
            "Waterbend" => (
                "{U}".to_string(),
                format!("As an additional cost to cast this spell, waterbend {{{generic}}}."),
            ),
            word => (format!("{{{generic}}}{colored}"), word.to_string()),
        };
        let (mut t, spell) = with(&board, &cost, &format!("{text}\nDraw a card."));
        let yard: Vec<&str> = (0..if kind == 2 { r.below(7) } else { 0 })
            .map(|_| r.one(&["Hill Giant", "Shock", "Plains", "Ornithopter"]))
            .collect();
        for name in &yard {
            t.graveyard(P0, name);
        }
        t.g.players[P0.idx()].life = [20, 20, 4, 2][r.below(4)];
        t.g.dirty = true;
        t.g.recompute();
        let (by_default, asked) = cast(&t.g, spell, None);
        let (Some(by_default), Some((from, most))) = (by_default, asked) else {
            continue;
        };
        if by_default == Cost::default() {
            free += 1;
            continue;
        }
        if from.len() > most_from {
            continue;
        }
        compared[kind] += 1;
        let choices = (0..1u32 << from.len()).filter(|set| set.count_ones() <= most);
        let others = choices.filter_map(|set| {
            let chosen = (0..from.len()).filter(|i| set >> i & 1 == 1);
            let chosen: Vec<Entity> = chosen.map(|i| from[i]).collect();
            // (One of the cards delved may be what was sacrificed for mana before.)
            let named = |e: &Entity| match e.object().and_then(|o| t.g.try_obj(o)) {
                Some(o) => o.chars.name.to_string(),
                None => "a new card".to_string(),
            };
            let names: Vec<String> = chosen.iter().map(named).collect();
            Some((cast(&t.g, spell, Some(chosen)).0?, names))
        });
        let (least, of) = others.min().expect("the default itself is one");
        if least < by_default {
            dearer.push(format!(
                "seed {seed}: {cost} {text} with {board:?} and {yard:?} at {} life: {by_default:?} \
                 by default, but {least:?} with {of:?}",
                t.life(P0)
            ));
        }
    }
    eprintln!(
        "{free} with nothing but permanents tapped; compared, by kind: {compared:?}; {} dearer",
        dearer.len()
    );
    assert!(dearer.is_empty(), "{}", dearer.join("\n"));
    if first == 1 && boards >= 150 {
        assert!(compared.iter().all(|n| *n >= 3), "{compared:?}");
    }
}
