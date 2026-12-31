//! Subgames (CR 730): Shahrazad's "Players play a Magic subgame, using their libraries as
//! their decks."
//!
//! A subgame is a completely separate [`Game`] (CR 730.1a): the main game is discontinued
//! while it's played and nothing of either game has any meaning in the other (CR 730.1b).
//!
//! * As it starts, each player's main-game library becomes their subgame deck, with their
//!   supplementary decks (planar, scheme, attraction decks), vanguard, and a commander in
//!   the main-game command zone (CR 730.2, 730.2a–c); a randomly selected player chooses
//!   who takes the first turn (CR 730.2, 103.1). The main-game objects and cards outside
//!   the main game are outside the subgame (CR 730.4): each player's cards there can be
//!   brought in (e.g. by a wish).
//! * As it ends, each player's traditional cards in the subgame (other than in its command
//!   zone) are shuffled into their main-game library (CR 730.5), supplementary decks,
//!   vanguards and commanders return to the main-game command zone (CR 730.5a–c), and
//!   everything else ceases to exist. Cards brought in from the main game left their
//!   main-game zones: main-game abilities that trigger on that wait for the main game to
//!   resume (CR 730.4a).
//! * A subgame can be created within a subgame (CR 730.6), and restarted (CR 728.6).

use crate::ability::*;
use crate::card::CardDef;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::{Game, GameConfig, GameResult};
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::object::{GameObject, ObjKind, Zone};
use crate::types::*;
use rand::Rng;
use smol_str::SmolStr;
use std::sync::Arc;

/// `Effect::Custom` name: "Players play a Magic subgame, using their libraries as their
/// decks." The winners are stored in [`WINNERS`].
pub const PLAY_SUBGAME: &str = "play a subgame";
/// `Effect::Custom` name: "Each player who doesn't win the subgame loses half their
/// life, rounded up."
pub const NON_WINNERS_LOSE_HALF: &str = "subgame: non-winners lose half their life";
/// The variable holding the players who won the subgame (none if it was a draw).
pub const WINNERS: Var = vars::USER + 729;

/// Subgame bookkeeping, in `Game::subgames`.
#[derive(Clone, Debug, Default)]
pub struct SubgameState {
    /// How deeply nested this game is: 0 for the main game (CR 730.6).
    pub depth: u32,
    /// Subgames played from this game.
    pub played: u32,
    /// The last subgame played from this game, as it ended.
    pub last: Option<Box<Game>>,
    /// In a subgame: the main-game cards outside it, as (object in this game's
    /// outside-the-game zone, main-game object) (CR 730.4). Each card of a melded or merged
    /// permanent is one (the main-game object is that component). Kept up to date when the
    /// subgame restarts (CR 728.6).
    pub main_links: Vec<(ObjectId, ObjectId)>,
    /// In a restarted subgame: the main-game objects whose cards had been brought into
    /// the subgame before it restarted; those cards are now cards of the restarted
    /// subgame (CR 728.2, 730.4a).
    pub brought_before_restart: Vec<ObjectId>,
    /// While a subgame played from this game is in progress: this game's commanders whose
    /// cards moved into it (from the command zone, CR 730.2c, or with the library, CR
    /// 730.2). As their cards return (CR 730.5, 730.5c), each returning card's new object
    /// follows the object it was (`GameObject::prev`, CR 400.7), so that it's the same
    /// commander (CR 903.3: the designation is the card's): its commander damage is counted
    /// under the same key (CR 903.10a, `commander_damage_keys`).
    pub commanders_away: Vec<ObjectId>,
}

/// A subgame in progress.
pub struct Subgame {
    pub game: Game,
    /// Cards outside the subgame that are main-game cards, as the subgame began:
    /// (object in the subgame's outside-the-game zone, main-game object) (CR 730.4).
    /// [`finish`] uses the subgame's own `subgames.main_links`, which follow a restart.
    pub outside: Vec<(ObjectId, ObjectId)>,
}

/// Whether a card is a supplementary-deck card: a nontraditional card that's part of a
/// deck (face down in the command zone), not a vanguard or dungeon.
fn is_supplementary(card: &CardDef) -> bool {
    let c = &card.front().chars;
    crate::variants::is_nontraditional(card)
        && !c.card_types.contains(CardType::Vanguard)
        && !c.card_types.contains(CardType::Dungeon)
}

/// Starts a subgame (CR 730.2): each player's main-game library, face-down supplementary
/// decks, vanguard, and a commander in the main-game command zone move into it. The
/// subgame's pregame procedure hasn't begun yet (see [`Game::start`]).
pub fn begin(g: &mut Game) -> Subgame {
    let n = g.players.len();
    let in_game: Vec<bool> = g.players.iter().map(|p| p.in_game()).collect();
    let mut decks: Vec<Vec<Arc<CardDef>>> = vec![Vec::new(); n];
    let mut commanders: Vec<(PlayerId, SmolStr)> = Vec::new();
    let mut moved: Vec<ObjectId> = Vec::new();
    for i in 0..n {
        if !in_game[i] {
            continue;
        }
        let p = PlayerId(i as u8);
        // CR 730.2: the whole library.
        for id in std::mem::take(&mut g.players[i].library) {
            if let Some(card) = g.obj(id).card.clone() {
                decks[i].push(card);
            }
            moved.push(id);
        }
        for id in g.command.clone() {
            let o = g.obj(id);
            if o.owner != p || o.kind != ObjKind::Card || !g.is_live(id) {
                continue;
            }
            let Some(card) = o.card.clone() else {
                continue;
            };
            let c = &card.front().chars;
            let take = if o.is_commander {
                // CR 730.2c: a commander in the main-game command zone.
                commanders.push((p, card.name.clone()));
                true
            } else if c.card_types.contains(CardType::Vanguard) {
                // CR 730.2b.
                true
            } else {
                // CR 730.2a: supplementary decks; face-up nontraditional cards stay.
                o.face_down && is_supplementary(&card)
            };
            if take {
                decks[i].push(card);
                g.command.retain(|x| *x != id);
                moved.push(id);
            }
        }
    }
    for id in &moved {
        if g.obj(*id).is_commander {
            g.subgames.commanders_away.push(*id);
        }
    }
    for id in moved {
        g.objects[id.0 as usize].zone = Zone::Nowhere;
    }
    // CR 730.2: randomly determine which player goes first: a randomly selected player
    // chooses who does (the Shahrazad ruling, CR 103.1; register
    // `subgame-random-player-chooses-first`). The players are taken in APNAP order
    // (CR 101.4), so the chance doesn't depend on seats.
    let players: Vec<PlayerId> = g.apnap();
    let chooser = players[g.random_range(0, players.len() as u32 - 1) as usize];
    let seed: u64 = g.rng.gen();
    let config = GameConfig {
        starting_player: None,
        first_turn_chooser: None,
        seed,
        top_of_library: vec![],
        // (The main game's cards outside the subgame include the basic lands outside a
        // limited game, `limited_basics`.)
        limited: false,
        ..g.config.clone()
    };
    let mut sub = Game::new(config, decks, vec![]);
    sub.config.limited = g.config.limited;
    sub.agents = g.agents.clone();
    sub.observer = g.observer.clone();
    sub.logging = g.logging;
    sub.subgames.depth = g.subgames.depth + 1;
    for (i, p) in g.players.iter().enumerate() {
        sub.players[i].name = p.name.clone();
        sub.players[i].team = p.team;
        if !in_game[i] {
            sub.players[i].left_game = true;
            sub.players[i].has_lost = p.has_lost;
            sub.end.never_played.insert(p.id);
        }
    }
    for (p, name) in commanders {
        sub.designate_commander(p, &name);
    }
    // The chooser chooses as the subgame starts. The choice replaces the rest of
    // CR 103.1's methods: in a subgame of an Archenemy, Team vs. Team or Emperor game,
    // the archenemy or the variant's pick doesn't go first instead (CR 103.1b, 808.4,
    // 809.4; register entry `subgame-variants-dont-decide-who-goes-first`).
    let first = choose_first(&mut sub, chooser);
    sub.config.starting_player = Some(first);
    // CR 730.4: every main-game card a player owns, and their cards outside the main
    // game, are outside the subgame.
    let mut outside = Vec::new();
    let main_cards: Vec<ObjectId> = cards_in(g)
        .into_iter()
        .map(|(_, card)| card)
        .filter(|c| in_game[g.obj(*c).owner.idx()])
        .collect();
    for id in main_cards {
        let o = g.obj(id);
        let Some(card) = o.card.clone() else {
            continue;
        };
        let owner = o.owner;
        let s = sub.create_card_object(card, owner, Zone::Outside(owner));
        sub.players[owner.idx()].sideboard.push(s);
        outside.push((s, id));
    }
    sub.subgames.main_links = outside.clone();
    g.subgames.played += 1;
    g.log(|_| "--- A subgame begins ---".to_string());
    Subgame { game: sub, outside }
}

/// The subgame's randomly selected player `chooser` chooses who takes its first turn
/// (CR 730.2, 103.1), as in the main game ([`crate::start::ask_who_takes_the_first_turn`]).
/// The options are the players in the subgame (with shared team turns, a representative of
/// each team, CR 103.1a) in turn order from the chooser, so that the question doesn't
/// depend on the seats.
fn choose_first(sub: &mut Game, chooser: PlayerId) -> PlayerId {
    let shared = sub.uses_shared_team_turns();
    let mut options: Vec<PlayerId> = Vec::new();
    for k in 0..sub.players.len() {
        let p = sub.seat_in_turn_order(chooser, k);
        if !sub.player(p).in_game() {
            continue;
        }
        let p = if shared { sub.primary_player(p) } else { p };
        if !options.contains(&p) {
            options.push(p);
        }
    }
    crate::start::ask_who_takes_the_first_turn(sub, chooser, options)
}

/// A game restarted (hook in `restart::restart_game`): a restarted subgame is still the
/// subgame (CR 728.6). `outside` maps each card outside the old game to its object in the
/// new game. Main-game cards still outside the subgame stay linked to their main-game
/// objects; those that had been brought into it are now cards of the new game
/// (CR 728.2).
pub fn restarted(old: &Game, new: &mut Game, outside: &[(ObjectId, ObjectId)]) {
    new.subgames.depth = old.subgames.depth;
    let mut brought = old.subgames.brought_before_restart.clone();
    for (s, m) in &old.subgames.main_links {
        let now = old.current(*s);
        match outside.iter().find(|(o, _)| *o == now) {
            Some((_, n)) => new.subgames.main_links.push((*n, *m)),
            None => brought.push(*m),
        }
    }
    new.subgames.brought_before_restart = brought;
}

/// The cards in the game `g` and outside it: for each, the object it represents, alone or with
/// others (a melded or merged permanent), and the object for the card itself (that object or its
/// component).
fn cards_in(g: &Game) -> Vec<(ObjectId, ObjectId)> {
    let there = |o: &&GameObject| o.next.is_none() && o.zone != Zone::Nowhere;
    let objects = g.objects.iter().filter(there).map(|o| o.id);
    objects
        .flat_map(|o| {
            let parts = crate::merge::represented_by(g, o);
            parts.into_iter().map(move |c| (o, c))
        })
        .filter(|(_, c)| g.obj(*c).kind == ObjKind::Card && g.obj(*c).card.is_some())
        .collect()
}

/// Whether the objects `a` of the game `g` and `b` of the game `h` are the same card, as far as
/// anyone can tell: cards with one name and one owner.
fn same_card(g: &Game, a: ObjectId, h: &Game, b: ObjectId) -> bool {
    let card = |g: &Game, o: ObjectId| {
        let o = g.obj(o);
        (o.owner, o.card.as_ref().map(|c| c.name.clone()))
    };
    card(g, a) == card(h, b)
}

/// What the card `s` of the subgame is by now (CR 400.7): also a component of the permanent it
/// merged or melded into, or what that became. Not one of `others`, other cards accounted for.
fn card_now(sub: &Game, s: ObjectId, others: &[ObjectId]) -> ObjectId {
    let objects = crate::merge::current_objects(sub, s).into_iter();
    let mut cards = objects.flat_map(|o| crate::merge::represented_by(sub, o));
    let it = |c: &ObjectId| !others.contains(c) && same_card(sub, *c, sub, s);
    cards.find(it).unwrap_or_else(|| sub.current(s))
}

/// The main-game object `m` stands for a card that was brought into the subgame (CR 730.4a):
/// it left its zone (the whole permanent, if the card is part of a melded or merged one, CR
/// 713.8, 731.3) and is now put into its owner's library with the cards of the subgame.
fn leaves_the_main_game(g: &mut Game, m: ObjectId) {
    let m = crate::merge::permanent_of(g, m);
    if g.is_live(m) {
        let owner = g.obj(m).owner;
        g.move_object(m, Zone::Library(owner), MoveCause::Other, None);
    }
}

/// Ends a subgame (CR 730.5): the cards return to the main game and the main game
/// continues. Returns the subgame's result.
pub fn finish(g: &mut Game, sub: Subgame) -> Option<GameResult> {
    let sub = sub.game;
    let result = sub.result.clone();
    let n = g.players.len();
    let in_game: Vec<bool> = g.players.iter().map(|p| p.in_game()).collect();
    // Cards brought into the subgame from the main game (CR 730.4a): their main-game
    // objects left their zones; they go to their owners' libraries with the rest (the
    // main-game object moves there, standing for the card in the subgame).
    let mut brought: Vec<ObjectId> = Vec::new();
    for (s, m) in &sub.subgames.main_links {
        if sub.is_live(*s) && matches!(sub.obj(*s).zone, Zone::Outside(_)) {
            continue;
        }
        // A card outside the subgame that left it with its owner (CR 800.4a) was never
        // brought into it: the main-game card stays where it is.
        if sub.current(*s) == *s && sub.obj(*s).zone == Zone::Nowhere {
            continue;
        }
        brought.push(card_now(&sub, *s, &brought));
        leaves_the_main_game(g, *m);
    }
    // Cards brought in before the subgame restarted are cards of the restarted subgame
    // (CR 728.2): one of their owner's cards with that name there stands for each.
    let in_subgame: Vec<(Zone, ObjectId)> = cards_in(&sub)
        .into_iter()
        .map(|(o, c)| (sub.obj(o).zone, c))
        .filter(|(zone, _)| !matches!(zone, Zone::Outside(_)))
        .collect();
    for m in &sub.subgames.brought_before_restart {
        let mut there = in_subgame.iter().map(|(_, c)| *c);
        let stand_in = there.find(|c| !brought.contains(c) && same_card(&sub, *c, g, *m));
        brought.extend(stand_in);
        leaves_the_main_game(g, *m);
    }
    let mut to_library: Vec<(PlayerId, Arc<CardDef>)> = Vec::new();
    let mut to_decks: Vec<(PlayerId, Arc<CardDef>)> = Vec::new();
    let mut to_command: Vec<(PlayerId, Arc<CardDef>, bool)> = Vec::new();
    let mut commanders_elsewhere: Vec<(PlayerId, Arc<CardDef>)> = Vec::new();
    for (zone, id) in in_subgame {
        let o = sub.obj(id);
        let Some(card) = o.card.clone().filter(|_| !brought.contains(&id)) else {
            continue;
        };
        let owner = o.owner;
        if !in_game.get(owner.idx()).copied().unwrap_or(false) {
            continue;
        }
        let c = &card.front().chars;
        let vanguard = c.card_types.contains(CardType::Vanguard);
        if crate::variants::is_nontraditional(&card) && !vanguard {
            // CR 730.5a: back into its supplementary deck (dungeons aren't part of
            // one and cease to exist).
            if is_supplementary(&card) {
                to_decks.push((owner, card));
            }
        } else if zone == Zone::Command {
            // CR 730.5b, 730.5c: a vanguard or commander in the subgame command zone.
            if vanguard || o.is_commander {
                to_command.push((owner, card, o.is_commander));
            }
        } else if o.is_commander {
            commanders_elsewhere.push((owner, card));
        } else {
            // CR 730.5: traditional cards anywhere else, exile and phased-out
            // permanents included.
            to_library.push((owner, card));
        }
    }
    // The cards return simultaneously: their new objects are made in APNAP order
    // (CR 101.4, 613.7m), not in the order of the seats.
    let order = g.apnap();
    let rank = |p: &PlayerId| order.iter().position(|q| q == p).unwrap_or(order.len());
    to_command.sort_by_key(|(p, _, _)| rank(p));
    commanders_elsewhere.sort_by_key(|(p, _)| rank(p));
    to_library.sort_by_key(|(p, _)| rank(p));
    to_decks.sort_by_key(|(p, _)| rank(p));
    // The main-game commanders whose cards are coming back.
    let mut away = std::mem::take(&mut g.subgames.commanders_away);
    for (owner, card, is_commander) in to_command {
        let id = g.create_card_object(card.clone(), owner, Zone::Command);
        let was = commander_returning(g, &mut away, owner, &card, id);
        g.objects[id.0 as usize].is_commander = is_commander || was;
        g.command.push(id);
    }
    // A commander elsewhere in the subgame may be put into the main-game command zone
    // instead of the library (CR 903.9).
    for (owner, card) in commanders_elsewhere {
        let prompt = format!("Put {} into the command zone?", card.name);
        if g.ask_yes_no(owner, None, &prompt, true) {
            let id = g.create_card_object(card.clone(), owner, Zone::Command);
            commander_returning(g, &mut away, owner, &card, id);
            g.objects[id.0 as usize].is_commander = true;
            g.command.push(id);
        } else {
            to_library.push((owner, card));
        }
    }
    for (owner, card) in to_library {
        let id = g.create_card_object(card.clone(), owner, Zone::Library(owner));
        // A main-game commander's card is still its commander (CR 903.3).
        if commander_returning(g, &mut away, owner, &card, id) {
            g.objects[id.0 as usize].is_commander = true;
        }
        g.players[owner.idx()].library.push(id);
    }
    for (owner, card) in to_decks {
        let id = g.create_card_object(card, owner, Zone::Command);
        g.objects[id.0 as usize].face_down = true;
        g.command.push(id);
    }
    for i in 0..n {
        if in_game[i] {
            g.shuffle_library(PlayerId(i as u8));
        }
    }
    shuffle_supplementary_decks(g);
    g.log(|_| "--- The subgame ends ---".to_string());
    // The subgame's objects cease to exist; it's kept for inspection.
    g.subgames.last = Some(Box::new(sub));
    g.dirty = true;
    result
}

/// If `card`, returning to the main game as `id` (owned by `owner`), is the card of one of
/// the main-game commanders that moved into the subgame (`away`), `id` follows that
/// commander's object (CR 400.7, 903.3; see `SubgameState::commanders_away`) and it's
/// taken off the list. Whether it was.
fn commander_returning(
    g: &mut Game,
    away: &mut Vec<ObjectId>,
    owner: PlayerId,
    card: &Arc<CardDef>,
    id: ObjectId,
) -> bool {
    let of = |g: &Game, o: &ObjectId, same: &dyn Fn(&Arc<CardDef>) -> bool| {
        let o = g.obj(*o);
        o.owner == owner && o.next.is_none() && o.card.as_ref().is_some_and(same)
    };
    let Some(i) = away
        .iter()
        .position(|o| of(g, o, &|c| Arc::ptr_eq(c, card)))
        .or_else(|| away.iter().position(|o| of(g, o, &|c| c.name == card.name)))
    else {
        return false;
    };
    let old = away.remove(i);
    g.objects[id.0 as usize].prev = Some(old);
    g.objects[old.0 as usize].next = Some(id);
    true
}

/// Shuffles each player's face-down supplementary-deck cards in the command zone
/// (CR 730.5a).
fn shuffle_supplementary_decks(g: &mut Game) {
    use rand::seq::SliceRandom;
    for p in g.player_ids() {
        let slots: Vec<usize> = g
            .command
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                let o = g.obj(**id);
                o.owner == p && o.face_down && o.card.as_deref().is_some_and(is_supplementary)
            })
            .map(|(i, _)| i)
            .collect();
        let mut cards: Vec<ObjectId> = slots.iter().map(|i| g.command[*i]).collect();
        cards.shuffle(&mut g.rng);
        for (k, i) in slots.into_iter().enumerate() {
            g.command[i] = cards[k];
        }
    }
}

/// Plays a subgame to its end (CR 730). Returns its result.
pub fn play(g: &mut Game) -> Option<GameResult> {
    let mut sub = begin(g);
    sub.game.run();
    finish(g, sub)
}

/// The players who won a subgame with this result.
pub fn winners(result: &Option<GameResult>) -> Vec<PlayerId> {
    match result {
        Some(GameResult::Win(v)) => v.clone(),
        _ => vec![],
    }
}

struct SubgameRules;

impl KeywordRules for SubgameRules {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        match name {
            PLAY_SUBGAME => {
                let result = play(g);
                let w = winners(&result).into_iter().map(Entity::Player).collect();
                ctx.set_var(WINNERS, w);
                true
            }
            NON_WINNERS_LOSE_HALF => {
                let won: Vec<PlayerId> = ctx
                    .vars
                    .get(&WINNERS)
                    .map(|v| v.iter().filter_map(|e| e.player()).collect())
                    .unwrap_or_default();
                let losses: Vec<(PlayerId, i64)> = (g.apnap().into_iter())
                    .filter(|p| !won.contains(p))
                    .map(|p| (p, -(i64::from(g.player(p).life.max(0)) + 1) / 2))
                    .collect();
                g.change_life_together(&losses);
                true
            }
            _ => false,
        }
    }
}

inventory::submit! { KeywordRegistration(&SubgameRules) }
