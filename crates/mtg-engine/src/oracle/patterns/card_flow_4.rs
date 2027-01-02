//! Card flow (cards3-cast-zones): "You may exile ~ and four cards named ~ from your
//! graveyard. If you do, ..." (Dragon's Approach, Sphinx's Approach): the resolving spell
//! (CR 608.2: it's still on the stack) and that many cards with its name. The choice can
//! be made only if all of them can be exiled (a copy of the spell, which isn't a card, can
//! be exiled too and ceases to exist, CR 707.10a, 704.5e).
//!
//! "Exile target nonland permanent and the top card of your library." (Suspend
//! Aggression): both at once; "those cards" are both.
//!
//! "Look at target opponent's hand and exile those cards face down." (Apple of Eden, Isu
//! Relic): all the cards in that hand, which the player who exiled them has seen.

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_number};

fn exile_self_and_named(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l.trim());
    // ("You may" is usually read first: then the choice is offered around this.)
    let (may, l) = match l.strip_prefix("you may ") {
        Some(r) => (true, r),
        None => (false, l),
    };
    let r = l.strip_prefix("exile ~ and ")?;
    let (n, r) = parse_number(r)?;
    let n = n.as_const()?;
    if n < 1 || !b.ctx.is_spell() {
        return None;
    }
    if r.trim() != "cards named ~ from your graveyard" {
        return None;
    }
    let named = Filter::and(vec![
        Filter::Card,
        Filter::Named(b.ctx.card_name.into()),
        Filter::InZone(ZoneKind::Graveyard),
        Filter::OwnedBy(PlayerRel::You),
    ]);
    let exile = Effect::Exile {
        what: Sel::Union(vec![
            Sel::This,
            Sel::Choose {
                chooser: PlayerRef::You,
                filter: named.clone(),
                count: Value::c(n),
                up_to: false,
                store: None,
            },
        ]),
        face_down: false,
        link: false,
    };
    // Only if there are that many such cards (and the spell is still on the stack): an
    // instruction that can't be done wasn't (CR 608.2c, "If you do").
    let possible = Condition::And(vec![
        Condition::Compare(
            Value::CountSel(Box::new(Sel::All(named))),
            Cmp::Ge,
            Value::c(n),
        ),
        Condition::SelMatches(Sel::This, Filter::InZone(ZoneKind::Stack)),
    ]);
    Some(Effect::If {
        cond: possible,
        then: Box::new(if may {
            Effect::May {
                who: PlayerRef::You,
                effect: Box::new(exile),
            }
        } else {
            exile
        }),
        otherwise: Box::new(Effect::Noop),
    })
}

inventory::submit! { EffectPattern { name: "card flow 4: you may exile ~ and N cards named ~ from your graveyard", priority: 90, parse: exile_self_and_named } }

fn exile_target_and_top_card(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l.trim()).strip_prefix("exile ")?;
    let target = r.strip_suffix(" and the top card of your library")?;
    if !target.starts_with("target ") {
        return None;
    }
    let n0 = b.targets.len();
    let (sel, rest) = crate::oracle::effects::object_ref(target, b)?;
    if !rest.trim().is_empty() || b.targets.len() != n0 + 1 || !matches!(sel, Sel::Target(_)) {
        b.targets.truncate(n0);
        return None;
    }
    b.it = Sel::Var(vars::IT);
    Some(Effect::Exile {
        what: Sel::Union(vec![sel, Sel::TopOfLibrary(PlayerRef::You, Value::c(1))]),
        face_down: false,
        link: false,
    })
}

inventory::submit! { EffectPattern { name: "card flow 4: exile target [permanent] and the top card of your library", priority: 90, parse: exile_target_and_top_card } }

/// CR 406.3: the player told to look at the cards may go on looking at them in exile.
fn look_at_hand_and_exile_face_down(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l.trim()).strip_prefix("look at ")?;
    let who = r.strip_suffix("'s hand and exile those cards face down")?;
    if !matches!(who, "target opponent" | "target player") {
        return None;
    }
    let exile = crate::oracle::effects::parse_sentence(
        &format!("exile all cards from {who}'s hand face down"),
        b,
    )?;
    let look = Effect::Custom(crate::zones::MAY_LOOK_AT_EXILED.into());
    Some(Effect::seq(vec![exile, look]))
}

inventory::submit! { EffectPattern { name: "card flow 4: look at target opponent's hand and exile those cards face down", priority: 90, parse: look_at_hand_and_exile_face_down } }

/// Adds `extra` to what the move moves (`Move { what: All(...) }`).
fn narrow_move(e: &mut Effect, extra: Filter) -> bool {
    match e {
        Effect::Move {
            what: Sel::All(f), ..
        } => {
            *f = Filter::and(vec![f.clone(), extra]);
            true
        }
        _ => false,
    }
}

/// "When that token leaves the battlefield, return all cards exiled with ~ except ~ to the
/// battlefield tapped under their owners' control." (Mechtitan Core): the cards its
/// abilities exiled (CR 607.2a) other than the card that was ~ (it exiled itself to pay
/// the cost). "Exile it, then return all other permanent cards exiled with ~ to the
/// battlefield ..." (Mirror of Life Trapping): other than the card just exiled.
fn return_exiled_with_except(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l.trim());
    let (text, extra) = if let Some((head, tail)) = l.split_once(" exiled with ~ except ~ ") {
        if !head.starts_with("return all ") {
            return None;
        }
        (
            format!("{head} exiled with ~ {tail}"),
            Filter::not(Filter::Custom(
                crate::kw::hand_graveyard_actions::SOURCE_OR_NEXT.into(),
            )),
        )
    } else if let Some(r) = l.strip_prefix("return all other ") {
        if !r.contains(" exiled with ~ ") || matches!(b.it, Sel::This) {
            return None;
        }
        (
            format!("return all {r}"),
            Filter::not(Filter::In(Box::new(Sel::Var(vars::IT)))),
        )
    } else {
        return None;
    };
    let mut e = crate::oracle::effects::parse_clause(&text, b)?;
    narrow_move(&mut e, extra).then_some(e)
}

inventory::submit! { EffectPattern { name: "card flow 4: return all cards exiled with ~ except ~ / all other cards exiled with ~", priority: 90, parse: return_exiled_with_except } }

/// "You may have target player reveal their hand. If you do, choose a nonland card from it
/// and exile that card." (Thought Prison): the choice, from the hand revealed, if it was
/// (see `card_flow_reveal_hand`).
fn f_if_you_do_choose_from_revealed_hand(
    l: &str,
    prev: &mut Effect,
    b: &mut crate::oracle::effects::Builder,
) -> bool {
    let Some(r) = end(l.trim()).strip_prefix("if you do, choose ") else {
        return false;
    };
    let Effect::May { effect, .. } = prev else {
        return false;
    };
    let mut inner = (**effect).clone();
    if !super::card_flow_reveal_hand::choose_from_it(&format!("you choose {r}"), &mut inner, b) {
        return false;
    }
    **effect = inner;
    true
}

inventory::submit! { super::FollowupPattern { name: "card flow 4: if you do, choose a card from the revealed hand", priority: 90, apply: f_if_you_do_choose_from_revealed_hand } }

/// "Return two cards exiled with ~ to the battlefield under their owners' control and put
/// the rest on the bottom of their owners' libraries." (Vault 13: Dweller's Journey): the
/// cards exiled with ~ (CR 607.2a) still in exile after the first part are the rest.
fn return_some_exiled_with_and_the_rest(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l.trim());
    let head = l.strip_suffix(" and put the rest on the bottom of their owners' libraries")?;
    if !head.starts_with("return ") || !head.contains(" cards exiled with ~ ") {
        return None;
    }
    let first = crate::oracle::effects::parse_clause(head, b)?;
    if !matches!(first, Effect::Move { .. }) {
        return None;
    }
    let mut to = Destination::zone(ZoneKind::Library);
    to.position = LibraryPosition::Bottom;
    Some(Effect::seq(vec![
        first,
        Effect::Move {
            what: Sel::All(Filter::and(vec![
                Filter::In(Box::new(Sel::Linked)),
                Filter::InZone(ZoneKind::Exile),
            ])),
            to,
        },
    ]))
}

inventory::submit! { EffectPattern { name: "card flow 4: return N cards exiled with ~ ... and put the rest on the bottom", priority: 90, parse: return_some_exiled_with_and_the_rest } }

/// The cards an earlier instruction exiled, for "the rest" after "Target opponent may
/// choose one of the exiled cards and put it onto the battlefield under their control."
const EXILED_SET: Var = vars::USER + 9480;

/// "Target opponent may choose one of the exiled cards and put it onto the battlefield
/// under their control." (Dubious Challenge): that player chooses (CR 608.2c), and the
/// chosen card is put onto the battlefield under their control.
fn f_opponent_chooses_one_of_the_exiled(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l.trim());
    let Some(r) = l.strip_prefix("target opponent may choose one of the exiled cards and put it ")
    else {
        return false;
    };
    if r != "onto the battlefield under their control" {
        return false;
    }
    // After exiling cards (perhaps chosen from among cards looked at, then shuffling).
    fn exiled_last(e: &Effect) -> bool {
        match e {
            Effect::Exile { .. } => true,
            Effect::DigStep(s) => {
                matches!(&**s, DigStep::Take { to, .. } if to.zone == ZoneKind::Exile)
            }
            Effect::Seq(v) => v
                .iter()
                .rev()
                .find(|x| !matches!(x, Effect::Shuffle { .. }))
                .is_some_and(exiled_last),
            _ => false,
        }
    }
    if !exiled_last(prev) {
        return false;
    }
    let Some((spec, rest)) = crate::oracle::phrases::parse_target("target opponent") else {
        return false;
    };
    if !rest.trim().is_empty() {
        return false;
    }
    let slot = b.add_target(spec, "target opponent");
    let chooser = PlayerRef::Target(slot);
    let exiled = Sel::All(Filter::and(vec![
        Filter::In(Box::new(Sel::Var(EXILED_SET))),
        Filter::InZone(ZoneKind::Exile),
    ]));
    let mut to = Destination::zone(ZoneKind::Battlefield);
    to.controller = Some(chooser.clone());
    let choose = Effect::Move {
        what: Sel::Choose {
            chooser,
            filter: Filter::and(vec![
                Filter::In(Box::new(Sel::Var(EXILED_SET))),
                Filter::InZone(ZoneKind::Exile),
            ]),
            count: Value::c(1),
            up_to: true,
            store: None,
        },
        to,
    };
    b.named
        .push((super::r406_exile_until::THE_REST.into(), exiled));
    *prev = Effect::seq(vec![
        std::mem::take(prev),
        Effect::Store {
            var: EXILED_SET,
            sel: Sel::Var(vars::IT),
        },
        choose,
    ]);
    true
}

/// "Put the rest onto the battlefield under your control." after the above.
fn put_the_rest_onto_the_battlefield(l: &str, b: &mut Builder) -> Option<Effect> {
    if end(l.trim()) != "put the rest onto the battlefield under your control" {
        return None;
    }
    let (_, rest) = b
        .named
        .iter()
        .rev()
        .find(|(n, _)| n == super::r406_exile_until::THE_REST)?;
    let rest = rest.clone();
    if !format!("{rest:?}").contains(&format!("Var({EXILED_SET})")) {
        return None;
    }
    Some(Effect::Move {
        what: rest,
        to: Destination::battlefield().under_your_control(),
    })
}

inventory::submit! { super::FollowupPattern { name: "card flow 4: target opponent may choose one of the exiled cards and put it onto the battlefield", priority: 90, apply: f_opponent_chooses_one_of_the_exiled } }
inventory::submit! { EffectPattern { name: "card flow 4: put the rest onto the battlefield under your control", priority: 90, parse: put_the_rest_onto_the_battlefield } }

/// "Then put the rest of the exiled cards into your hand." (Portent of Calamity) after a
/// spell cast from among the exiled cards: those still in exile (see `permission_grammar`,
/// which names them).
fn put_the_rest_of_the_exiled_cards(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l.trim());
    let l = l.strip_prefix("then ").unwrap_or(l);
    let to = match l {
        "put the rest of the exiled cards into your hand" => Destination::zone(ZoneKind::Hand),
        // "Then they put the exiled cards on the bottom of their library in a random order."
        // (Tibalt's Trickery): those still in exile, after the one found may have been cast.
        "they put the exiled cards on the bottom of their library in a random order"
        | "put the exiled cards on the bottom of your library in a random order" => {
            let mut d = Destination::zone(ZoneKind::Library);
            d.position = LibraryPosition::BottomRandom;
            d
        }
        _ => return false,
    };
    // After exiling cards until one is exiled (perhaps by another player, "its controller
    // exiles cards ..."): the cards revealed that are still in exile.
    fn exiles_until(e: &Effect) -> bool {
        match e {
            Effect::RevealUntil {
                found_to, rest_to, ..
            } => found_to.zone == ZoneKind::Exile && rest_to.zone == ZoneKind::Exile,
            Effect::Seq(v) => v.iter().any(exiles_until),
            Effect::AsPlayer { effect, .. } | Effect::May { effect, .. } => exiles_until(effect),
            Effect::If {
                then, otherwise, ..
            } => exiles_until(then) || exiles_until(otherwise),
            _ => false,
        }
    }
    let rest = match b
        .named
        .iter()
        .rev()
        .find(|(n, _)| n == super::r406_exile_until::THE_REST)
    {
        Some((_, rest)) => rest.clone(),
        None if exiles_until(prev) => Sel::All(Filter::and(vec![
            Filter::In(Box::new(Sel::Var(vars::REVEALED))),
            Filter::InZone(ZoneKind::Exile),
        ])),
        None => return false,
    };
    // Only the cards still in exile.
    if !format!("{rest:?}").contains("InZone(Exile)") {
        return false;
    }
    let e = Effect::Move { what: rest, to };
    *prev = Effect::seq(vec![std::mem::take(prev), e]);
    true
}

inventory::submit! { super::FollowupPattern { name: "card flow 4: put the rest of the exiled cards into your hand", priority: 5, apply: put_the_rest_of_the_exiled_cards } }

/// The instruction a clause said of "each player" would be in the second person ("reveals
/// ... their library" → "reveal ... your library"), if it's one of these verbs.
fn as_your_instruction(clause: &str) -> Option<String> {
    let (verb, rest) = clause.split_once(' ')?;
    let verb = match verb {
        "reveals" => "reveal",
        "puts" => "put",
        "looks" => "look",
        "exiles" => "exile",
        "shuffles" => "shuffle",
        _ => return None,
    };
    let mut rest = format!(" {rest} ");
    for (from, to) in [
        (" they revealed this way ", " revealed this way "),
        (" their library ", " your library "),
        (" their graveyard ", " your graveyard "),
        (" their hand ", " your hand "),
        (" they control ", " you control "),
        (" they control,", " you control,"),
    ] {
        rest = rest.replace(from, to);
    }
    let rest = rest.trim();
    // Nothing else about "they".
    if rest.contains("they ") || rest.contains("their ") || rest.contains("them") {
        return None;
    }
    Some(format!("{verb} {rest}"))
}

/// "Each player reveals a number of cards from the top of their library equal to the
/// number of nonland permanents they control, puts all permanent cards they revealed this
/// way onto the battlefield, and puts the rest into their graveyard." (Over the Top): each
/// player performs the instructions, each instruction by all of them before the next
/// (CR 101.4, 608.2e; see `simultaneous.rs`).
fn each_player_does_a_list(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l.trim()).strip_prefix("each player ")?;
    // "X, Y, and Z": three or more clauses (two are other patterns' business).
    let (head, last) = r.rsplit_once(", and ")?;
    let mut clauses: Vec<&str> = head.split(", ").collect();
    clauses.push(last);
    if clauses.len() < 3 {
        return None;
    }
    let sentences: Vec<String> = clauses
        .iter()
        .map(|c| as_your_instruction(c))
        .collect::<Option<_>>()?;
    let text = sentences
        .iter()
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                Some(f) => f.to_uppercase().chain(c).collect::<String>() + ".",
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut sub = Builder::new(b.ctx);
    sub.in_trigger = b.in_trigger;
    let e = crate::oracle::effects::parse_effect_text(&text, &mut sub)?;
    if !sub.targets.is_empty() {
        return None;
    }
    Some(Effect::ForEachPlayer {
        who: PlayerRef::EachPlayer,
        effect: Box::new(Effect::AsPlayer {
            who: PlayerRef::Iterated,
            effect: Box::new(e),
        }),
    })
}

inventory::submit! { EffectPattern { name: "card flow 4: each player [does X], [does Y], and [does Z]", priority: 90, parse: each_player_does_a_list } }

/// "Each player exiles all but the bottom six cards of their library face down." (Doomsday
/// Excruciator): the cards above those.
fn each_exiles_all_but_the_bottom(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l.trim()).strip_prefix("each player exiles all but the bottom ")?;
    let (n, r) = parse_number(r)?;
    let face_down = match r.trim() {
        "cards of their library face down" => true,
        "cards of their library" => false,
        _ => return None,
    };
    let n = n.as_const()?;
    let above = Value::Max(
        Box::new(Value::c(0)),
        Box::new(Value::Diff(
            Box::new(Value::LibrarySize(PlayerRef::You)),
            Box::new(Value::c(n)),
        )),
    );
    Some(Effect::ForEachPlayer {
        who: PlayerRef::EachPlayer,
        effect: Box::new(Effect::AsPlayer {
            who: PlayerRef::Iterated,
            effect: Box::new(Effect::Exile {
                what: Sel::TopOfLibrary(PlayerRef::You, above),
                face_down,
                link: false,
            }),
        }),
    })
}

inventory::submit! { EffectPattern { name: "card flow 4: each player exiles all but the bottom N cards of their library", priority: 90, parse: each_exiles_all_but_the_bottom } }

/// The number of cards a shuffle instruction shuffled into a library ("then draw that many
/// cards").
const SHUFFLED_COUNT: Var = vars::USER + 9481;

/// "Shuffle all cards from your hand and all permanents you own into your library, then
/// draw that many cards." / "Each player shuffles ... into their library, then draws that
/// many cards." (The Great Aurora): the number of cards shuffled in, counted as they are.
fn shuffle_in_then_draw_that_many(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l.trim());
    let (each, you_form) = if let Some(r) = l.strip_prefix("each player shuffles ") {
        let r = r.strip_suffix(" into their library, then draws that many cards")?;
        let r = r
            .replace("from their hand", "from your hand")
            .replace("they own", "you own");
        if r.contains("their ") || r.contains("they ") {
            return None;
        }
        (true, format!("shuffle {r} into your library"))
    } else if let Some(r) = l
        .strip_prefix("shuffle ")
        .and_then(|r| r.strip_suffix(" into your library, then draw that many cards"))
    {
        (false, format!("shuffle {r} into your library"))
    } else {
        return shuffle_in_then_reveal_that_many(l, b);
    };
    let mut sub = Builder::new(b.ctx);
    sub.in_trigger = b.in_trigger;
    let shuffle = crate::oracle::effects::parse_clause(&you_form, &mut sub)?;
    let Effect::ShuffleIntoLibrary { what, .. } = &shuffle else {
        return None;
    };
    if !sub.targets.is_empty() {
        return None;
    }
    let e = Effect::seq(vec![
        Effect::StoreValue {
            var: SHUFFLED_COUNT,
            value: Value::CountSel(Box::new(what.clone())),
        },
        shuffle.clone(),
        Effect::Draw {
            who: PlayerRef::You,
            n: Value::Var(SHUFFLED_COUNT),
        },
    ]);
    Some(if each {
        Effect::ForEachPlayer {
            who: PlayerRef::EachPlayer,
            effect: Box::new(Effect::AsPlayer {
                who: PlayerRef::Iterated,
                effect: Box::new(e),
            }),
        }
    } else {
        e
    })
}

inventory::submit! { EffectPattern { name: "card flow 4: shuffle [cards] into your library, then draw that many cards", priority: 90, parse: shuffle_in_then_draw_that_many } }

/// "Shuffle all permanents you own into your library, then reveal that many cards from the
/// top of your library." (Glimpse of Tomorrow): the later sentences choose among the cards
/// revealed (see `dig_grammar`).
fn shuffle_in_then_reveal_that_many(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = l.strip_prefix("shuffle ")?.strip_suffix(
        " into your library, then reveal that many cards from the top of your library",
    )?;
    let shuffle =
        crate::oracle::effects::parse_clause(&format!("shuffle {r} into your library"), b)?;
    let Effect::ShuffleIntoLibrary { what, .. } = &shuffle else {
        return None;
    };
    let what = what.clone();
    let reveal =
        crate::oracle::effects::parse_clause("reveal the top two cards of your library", b)?;
    let Effect::Dig {
        who,
        reveal: true,
        filter,
        take,
        take_up_to,
        take_to,
        rest_to,
        ..
    } = reveal
    else {
        return None;
    };
    Some(Effect::seq(vec![
        Effect::StoreValue {
            var: SHUFFLED_COUNT,
            value: Value::CountSel(Box::new(what)),
        },
        shuffle,
        Effect::Dig {
            who,
            n: Value::Var(SHUFFLED_COUNT),
            reveal: true,
            filter,
            take,
            take_up_to,
            take_to,
            rest_to,
        },
    ]))
}

/// "Put all non-Aura permanent cards revealed this way onto the battlefield, then do the
/// same for Aura cards, then put the rest ..." (Glimpse of Tomorrow): the same instruction
/// for the other cards, after the first.
fn f_do_the_same_for(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l.trim());
    let Some((first, rest)) = l.split_once(", then do the same for ") else {
        return false;
    };
    let Some(after) = first.strip_prefix("put all ") else {
        return false;
    };
    let Some((_, dest)) = after.split_once(" cards revealed this way ") else {
        return false;
    };
    let (kind, tail) = match rest.split_once(" cards") {
        Some((k, t)) => (k, t),
        None => return false,
    };
    let reworded = format!("{first}, then put all {kind} cards revealed this way {dest}{tail}");
    if crate::oracle_ext::apply_followup_ext(&reworded, prev, b) {
        return true;
    }
    let n0 = b.targets.len();
    let Some(e) = crate::oracle::effects::parse_sentence(&reworded, b) else {
        return false;
    };
    if b.targets.len() != n0 {
        return false;
    }
    *prev = Effect::seq(vec![std::mem::take(prev), e]);
    true
}

inventory::submit! { super::FollowupPattern { name: "card flow 4: then do the same for [other] cards", priority: 5, apply: f_do_the_same_for } }

/// Where "put ... [destination]" puts cards, for the destinations
/// [`put_chosen_by_kind`] reads.
fn simple_destination(s: &str) -> Option<Destination> {
    Some(match s.trim() {
        "onto the battlefield" => Destination::battlefield().under_your_control(),
        "onto the battlefield tapped" => {
            let mut d = Destination::battlefield().under_your_control();
            d.tapped = true;
            d
        }
        "into your hand" => Destination::zone(ZoneKind::Hand),
        "into your graveyard" => Destination::zone(ZoneKind::Graveyard),
        "on the bottom of your library in a random order" => {
            let mut d = Destination::zone(ZoneKind::Library);
            d.position = LibraryPosition::BottomRandom;
            d
        }
        _ => return None,
    })
}

/// "Put all nonland cards chosen this way onto the battlefield, then put all land cards
/// chosen this way onto the battlefield tapped, then put the rest on the bottom of your
/// library in a random order." (Hew the Entwood): after choosing among the cards revealed
/// (which stay where they are), each kind of the chosen cards goes where it says, then the
/// cards revealed and not chosen.
fn put_chosen_by_kind(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l.trim());
    // (Only after "choose ... revealed this way": see `dig_grammar`.)
    if !b.named.iter().any(|(n, _)| n == "\u{1}dig-chosen") {
        return None;
    }
    let mut out = Vec::new();
    let parts: Vec<&str> = l.split(", then ").collect();
    if parts.len() < 2 {
        return None;
    }
    for (i, part) in parts.iter().enumerate() {
        let r = part.strip_prefix("put ")?;
        if let Some(dest) = r.strip_prefix("the rest ") {
            if i + 1 != parts.len() {
                return None;
            }
            out.push(Effect::Move {
                what: Sel::All(Filter::and(vec![
                    Filter::In(Box::new(Sel::Var(vars::DUG))),
                    Filter::not(Filter::In(Box::new(Sel::Var(vars::DUG_CHOSEN)))),
                    Filter::InZone(ZoneKind::Library),
                ])),
                to: simple_destination(dest)?,
            });
            continue;
        }
        let (q, dest) = r
            .strip_prefix("all ")?
            .split_once(" cards chosen this way ")?;
        let phrase = format!("{q} cards");
        let (f, _, rest) = crate::oracle::phrases::parse_object_phrase(&phrase)?;
        if !end(rest).trim().is_empty() {
            return None;
        }
        out.push(Effect::Move {
            what: Sel::All(Filter::and(vec![
                Filter::In(Box::new(Sel::Var(vars::DUG_CHOSEN))),
                Filter::InZone(ZoneKind::Library),
                f,
            ])),
            to: simple_destination(dest)?,
        });
    }
    Some(Effect::seq(out))
}

inventory::submit! { EffectPattern { name: "card flow 4: put all [kind] cards chosen this way [there], then ...", priority: 90, parse: put_chosen_by_kind } }
