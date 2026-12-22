//! Actions taken with cards from opening hands (CR 103.6): beginning the game with a card
//! on the battlefield, and revealing a card to create a delayed triggered ability whose
//! source is that card (CR 603.7g).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::{DelayedTrigger, Game};
use crate::object::Zone;
use crate::types::{ObjectId, PlayerId};

/// "Before you shuffle your deck to start the game, you may reveal this card from your
/// deck and exile [a card] you drafted that isn't in your deck" (CR 607.2n): the exiled
/// card is linked to the abilities of cards with that card's name.
pub fn before_shuffle_actions(g: &mut Game) {
    pregame_choices(g);
    // In APNAP order from the starting player (CR 101.4, 101.4e).
    for p in g.apnap() {
        for card in g.player(p).library.clone() {
            let filters: Vec<(Filter, u32)> = g
                .obj(card)
                .base
                .abilities
                .iter()
                .filter_map(|a| match &a.kind {
                    AbilityKind::Static(s) => match &s.effect {
                        StaticEffect::BeforeShuffleExile { what, at_least } => {
                            Some((what.clone(), *at_least))
                        }
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            for (f, at_least) in filters {
                let name = g.obj(card).base.name.clone();
                let ctx = Ctx::new(Some(card), p);
                let cands: Vec<ObjectId> = g
                    .player(p)
                    .sideboard
                    .clone()
                    .into_iter()
                    .filter(|c| g.matches(*c, &f, &ctx))
                    .collect();
                // "Three or more": only if that many can be exiled.
                if cands.is_empty()
                    || cands.len() < at_least as usize
                    || !g.ask_yes_no(
                        p,
                        Some(card),
                        &format!("Reveal {name} from your deck?"),
                        true,
                    )
                {
                    continue;
                }
                let (min, max) = if at_least == 0 {
                    (1, 1)
                } else {
                    (at_least, cands.len() as u32)
                };
                let pick = g.ask_objects(p, Some(card), "Choose cards to exile", cands, min, max);
                for c in pick {
                    if let Some(e) = g.move_object(c, Zone::Exile, MoveCause::Effect, Some(p)) {
                        g.named_exiles.push((p, name.clone(), e));
                    }
                }
            }
        }
    }
    g.events.clear();
}

/// Choices made before the game begins for characteristic-defining abilities (CR 607.2p),
/// e.g. "If this card is your commander, choose a color before the game begins."
///
/// The players choose in APNAP order from the starting player (CR 101.4, 101.4e), each
/// player for their cards in the order the cards were created.
pub fn pregame_choices(g: &mut Game) {
    let mut ids: Vec<ObjectId> = (0..g.objects.len() as u32)
        .map(ObjectId)
        .filter(|id| g.is_live(*id))
        .collect();
    g.sort_objects_apnap(&mut ids);
    for id in ids {
        let o = g.obj(id);
        let owner = o.owner;
        let is_commander = o.is_commander;
        let kinds: Vec<ChoiceKind> = o
            .base
            .abilities
            .iter()
            .filter_map(|a| match &a.kind {
                AbilityKind::Static(s) => match &s.effect {
                    StaticEffect::PregameChoice {
                        kind,
                        only_if_commander,
                    } if is_commander || !*only_if_commander => Some(kind.clone()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for kind in kinds {
            let mut ctx = Ctx::new(Some(id), owner);
            ctx.link = PREGAME_LINK;
            crate::choices::make_choice(g, owner, &kind, &mut ctx);
        }
    }
}

/// Once mulligans are complete, the starting player may take any such actions, then each
/// other player in turn order (CR 103.6); with shared team turns, each player on the
/// starting team, then each player on each other team in turn order (CR 103.6c).
pub fn opening_hand_actions(g: &mut Game) {
    for p in g.pregame_order() {
        opening_hand_actions_for(g, p);
    }
    g.flush_events();
}

/// `StaticEffect::Custom` name of "If ~ is in your opening hand and you're not the
/// starting player, you may reveal it. If you do, you become the starting player."
/// (Impatient Iguana): like Power Play's effect (CR 103.1c), it supersedes how the
/// starting player was determined; that player takes the first turn (CR 103.8).
pub const BECOME_STARTING_PLAYER: &str = "opening hand: reveal it to become the starting player";

/// Whether `card` has the ability named by [`BECOME_STARTING_PLAYER`].
fn may_become_starting_player(g: &Game, card: ObjectId) -> bool {
    g.obj(card).chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s)
            if matches!(&s.effect, StaticEffect::Custom(n) if n.as_str() == BECOME_STARTING_PLAYER))
    })
}

/// The opening-hand actions available to one player.
pub fn opening_hand_actions_for(g: &mut Game, p: PlayerId) {
    for card in g.zone_objects(Zone::Hand(p)) {
        if g.obj(card).zone != Zone::Hand(p) {
            continue;
        }
        if may_become_starting_player(g, card) && g.turn.starting_player != p {
            let name = g.obj(card).chars.name.clone();
            let prompt =
                format!("Reveal {name} from your opening hand to become the starting player?");
            if g.ask_yes_no(p, Some(card), &prompt, false) {
                crate::reveal::reveal(g, p, &[card], Some(card));
                g.log(|_| format!("{p} becomes the starting player"));
                g.turn.starting_player = p;
                // While starting the game, the starting player is the active player
                // (CR 101.4e).
                g.turn.active = p;
            }
        }
        let actions: Vec<OpeningHandAction> = g
            .obj(card)
            .chars
            .abilities
            .iter()
            .filter_map(|a| match &a.kind {
                AbilityKind::Static(s) => match &s.effect {
                    StaticEffect::OpeningHand {
                        delayed,
                        not_starting_player,
                        counters,
                        then,
                    } => Some((
                        delayed.clone(),
                        *not_starting_player,
                        counters.clone(),
                        then.clone(),
                    )),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for (delayed, not_starting_player, counters, then) in actions {
            let name = g.obj(card).chars.name.clone();
            match delayed {
                None => {
                    // "If ~ is in your opening hand and you're not the starting player, ..."
                    // (Gemstone Caverns, CR 103.1).
                    if not_starting_player && g.turn.starting_player == p {
                        continue;
                    }
                    let prompt = format!("Begin the game with {name} on the battlefield?");
                    if g.ask_yes_no(p, Some(card), &prompt, true) {
                        begin_on_battlefield(g, p, card, &counters, then.as_deref());
                        break;
                    }
                }
                Some(d) => {
                    // CR 103.6b: each card may be revealed this way only once.
                    let prompt = format!("Reveal {name} from your opening hand?");
                    if !g.ask_yes_no(p, Some(card), &prompt, true) {
                        continue;
                    }
                    g.emit(Event::Custom {
                        name: "revealed".into(),
                        player: Some(p),
                        obj: Some(card),
                        amount: 0,
                    });
                    let (trigger, body) = *d;
                    // "When each opponent casts their first spell of the game, ...": it
                    // triggers once for each opponent, whenever that happens.
                    let whole_game = matches!(&trigger, TriggerCond::Custom(n)
                        if n == crate::kw::first_spell_of_game::OPPONENT_FIRST_SPELL_OF_GAME);
                    // CR 603.7g: the source is the card with the static ability; its
                    // controller is the player who took the action.
                    let id = g.new_effect_id();
                    g.delayed_triggers.push(DelayedTrigger {
                        id,
                        source: Some(card),
                        controller: p,
                        trigger,
                        body,
                        once: !whole_game,
                        ctx: Ctx::new(Some(card), p),
                        created_turn: g.turn.number,
                        created_step: None,
                        created_steps: 0,
                        for_rest_of_game: whole_game,
                        performer: None,
                    });
                }
            }
        }
    }
}

/// An opening-hand action of a card: its delayed triggered ability, or beginning the game
/// with it on the battlefield (only if its owner isn't the starting player, with counters,
/// then an instruction).
type OpeningHandAction = (
    Option<Box<(TriggerCond, Body)>>,
    bool,
    Vec<(crate::types::CounterKind, u32)>,
    Option<Box<Effect>>,
);

/// CR 103.6a: `p` puts `card` onto the battlefield from their opening hand, with the
/// counters the ability names (CR 122.6), then performs the ability's further instruction
/// ("If you do, exile a card from your hand.").
fn begin_on_battlefield(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    counters: &[(crate::types::CounterKind, u32)],
    then: Option<&Effect>,
) {
    let mut ctx = Ctx::new(Some(card), p);
    let mut to = Destination::battlefield();
    to.with_counters = counters
        .iter()
        .map(|(k, n)| (k.clone(), Value::c(*n as i32)))
        .collect();
    g.exec(
        &Effect::Move {
            what: Sel::This,
            to,
        },
        &mut ctx,
    );
    let Some(e) = then else {
        return;
    };
    if !ctx.prev_happened {
        return;
    }
    let cur = g.current(card);
    let source = (g.obj(cur).zone == Zone::Battlefield).then_some(cur);
    let mut c = Ctx::new(source, p);
    g.exec(e, &mut c);
}
