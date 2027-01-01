//! Replacement and prevention effects, "can't" restrictions, and the small filter
//! language describing which events they apply to.

use crate::event::{Cause, Target, TokenSpec};
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A player relative to an effect's controller ("you", "an opponent").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerRel {
    You,
    Opponent,
    #[default]
    Any,
    Is(PlayerId),
}

/// Which objects an effect looks at. Every set field must match; list fields match when
/// the object has any of the listed values (empty: no constraint).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObjFilter {
    pub types: Vec<CardType>,
    pub not_types: Vec<CardType>,
    pub colors: Vec<Color>,
    pub subtypes: Vec<String>,
    /// None of these subtypes ("non-Human").
    pub not_subtypes: Vec<String>,
    pub name: Option<String>,
    pub token: Option<bool>,
    pub controller: Option<PlayerRel>,
    pub owner: Option<PlayerRel>,
    pub is: Option<ObjectId>,
    /// Not any of these objects.
    pub not_is: Vec<ObjectId>,
    /// "this permanent": the object whose ability creates the effect (for a copy, the
    /// object that has the copied ability).
    pub this: bool,
    /// "another": not this object.
    pub other: bool,
    /// It was cast (an entering permanent that is a resolving spell).
    pub cast: Option<bool>,
    pub tapped: Option<bool>,
    pub zone: Option<Zone>,
    /// It has at least one counter of this kind.
    pub has_counter: Option<String>,
}

/// A damage recipient or counter holder: a player matching `player`, or an object
/// matching `object` (a side left out matches nothing: `{"player": "you"}` is only
/// you; a pattern that leaves the whole filter out matches anything).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecipientFilter {
    pub player: Option<PlayerRel>,
    pub object: Option<ObjFilter>,
}

/// The events an effect applies to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Pattern {
    /// A zone change. Empty lists match anything. "Enters" is `to: [battlefield]`,
    /// "dies" is `from: [battlefield], to: [graveyard]`, "would be destroyed" is
    /// `causes: [destroy]`. When the object is entering the battlefield, `object` is
    /// checked against the characteristics it would have there (CR 614.12); otherwise
    /// against its characteristics in the zone it is leaving.
    ZoneChange {
        #[serde(default)]
        object: ObjFilter,
        #[serde(default)]
        from: Vec<Zone>,
        #[serde(default)]
        to: Vec<Zone>,
        #[serde(default)]
        causes: Vec<Cause>,
        /// The player putting it there.
        #[serde(default)]
        by: Option<PlayerRel>,
        /// Check `object` against the object as it is in the zone it's leaving, even when
        /// it's entering the battlefield ("Creature cards in graveyards and libraries
        /// can't enter the battlefield": Grafdigger's Cage's ruling, "Look at the card as
        /// it exists in your graveyard"). Default: as it would exist on the battlefield
        /// (CR 614.12, 614.17d).
        #[serde(default)]
        object_in_from_zone: bool,
    },
    Damage {
        #[serde(default)]
        source: ObjFilter,
        /// Left out: any player or object.
        #[serde(default = "RecipientFilter::any")]
        recipient: RecipientFilter,
        #[serde(default)]
        combat: Option<bool>,
    },
    GainLife {
        #[serde(default)]
        player: PlayerRel,
    },
    /// Losing life, also by paying it (CR 119.4), unless `from_damage` is true. A payment of
    /// 0 life loses none. README reading 33.
    LoseLife {
        #[serde(default)]
        player: PlayerRel,
        #[serde(default)]
        from_damage: Option<bool>,
    },
    /// Paying life, not losing it otherwise.
    PayLife {
        #[serde(default)]
        player: PlayerRel,
    },
    /// "If your life total would be reduced to `to` or less" (Enduring Angel): the step as a
    /// whole takes the player's life total down to that or less, life lost any way (also by
    /// paying it) and life gained counted. The effect replaces everything the player would lose
    /// in the step, once; to its action the event is one loss of all that life. A restriction's
    /// matches nothing. README reading 25.
    LifeReduced {
        #[serde(default)]
        player: PlayerRel,
        #[serde(default)]
        to: i64,
    },
    /// Counters being put on a player or object, including counters a permanent would
    /// enter with (CR 122.6).
    PutCounters {
        /// Left out: any player or object.
        #[serde(default = "RecipientFilter::any")]
        on: RecipientFilter,
        #[serde(default)]
        counter: Option<String>,
        /// "If an effect would put ..." (CR 614.16): not counters put as a cost.
        #[serde(default)]
        effect_only: bool,
        /// The player putting them ("If you would put one or more counters ...",
        /// Vorinclex, Monstrous Raider; CR 122.6a).
        #[serde(default)]
        by: Option<PlayerRel>,
    },
    /// One card draw (multiple draws are offered one at a time, CR 121.2).
    Draw {
        #[serde(default)]
        player: PlayerRel,
        /// "... except the first one they draw in each of their draw steps".
        #[serde(default)]
        except_first_in_own_draw_step: bool,
    },
    CreateTokens {
        #[serde(default)]
        controller: PlayerRel,
        /// "If an effect would create ..." (CR 614.16): not tokens created as a cost (Varchild's
        /// War-Riders' cumulative upkeep), unless another effect has changed how many.
        #[serde(default)]
        effect_only: bool,
    },
    /// A player milling one or more cards (The Water Crystal, Bruvac the Grandiloquent), as many
    /// as the instruction says, however many there are. Not an `exile_top`, nor cards put into a
    /// graveyard otherwise.
    Mill {
        #[serde(default)]
        player: PlayerRel,
    },
    Tap {
        #[serde(default)]
        object: ObjFilter,
    },
    Untap {
        #[serde(default)]
        object: ObjFilter,
    },
    BeginStep {
        #[serde(default)]
        player: PlayerRel,
        step: Step,
    },
    BeginTurn {
        #[serde(default)]
        player: PlayerRel,
    },
    WinGame {
        #[serde(default)]
        player: PlayerRel,
    },
    LoseGame {
        #[serde(default)]
        player: PlayerRel,
    },
    AnyOf {
        patterns: Vec<Pattern>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Condition {
    /// The effect's controller controls at least `at_least` permanents matching.
    YouControl {
        #[serde(default)]
        filter: ObjFilter,
        at_least: u32,
    },
    /// The effect's controller's library has no cards in it.
    YourLibraryEmpty,
    /// Some player in the game has this much life or less ("unless a player has 13 or less
    /// life", Lakeside Shack).
    APlayerHasLifeAtMost {
        life: i64,
    },
    /// The effect's controller's library has at least as many cards as the event's
    /// amount (Ashiok). Cards that are entering the battlefield don't count (CR 614.13b).
    YourLibraryAtLeastEventAmount,
    /// The player putting the object somewhere controls at least as many permanents
    /// matching `filter` as the effect's controller (Land Equilibrium).
    MoverControlsAtLeastAsManyAsYou {
        #[serde(default)]
        filter: ObjFilter,
    },
    Not {
        condition: Box<Condition>,
    },
    All {
        conditions: Vec<Condition>,
    },
}

/// A player in an instruction an effect produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerExpr {
    /// The effect's controller.
    You,
    /// The player the replaced event affects (CR 616.1: the player who chooses).
    EventPlayer,
    /// The player putting the replaced zone change's object somewhere (its `by`).
    Mover,
    /// The player bound by an enclosing `for_each`.
    Each,
    Is(PlayerId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjExpr {
    /// The object the replaced event moves or affects.
    EventObject,
    /// The effect's source.
    Source,
    Is(ObjectId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmountExpr {
    Fixed(u32),
    /// "that much" / "that many": the replaced event's amount. In an additional effect of a
    /// prevention effect, the damage prevented ("for each 1 damage prevented this way", "if
    /// damage is prevented this way, ... that much").
    EventAmount,
    /// In an additional effect of a prevention effect: the damage it was applied to,
    /// whether or not it could be prevented (CR 615.12): "prevent that damage and remove that
    /// many +1/+1 counters from it" (Polukranos, Unchained). Elsewhere as `event_amount`.
    /// README reading 28.
    EventDamage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipientExpr {
    /// "any target", chosen by the effect's controller as the effect applies.
    ChooseAny,
    /// The replaced event's damage recipient or counter holder.
    EventRecipient,
    Player(PlayerExpr),
    Object(ObjExpr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayersExpr {
    Each,
    EachOpponent,
}

/// An instruction an effect produces, resolved against the replaced event when the
/// effect applies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Template {
    /// Move the replaced event's object ("exile that card").
    MoveEventObject {
        to: Zone,
    },
    CreateTokens {
        controller: PlayerExpr,
        count: AmountExpr,
        #[serde(default)]
        token: TokenSpec,
    },
    Draw {
        player: PlayerExpr,
        count: AmountExpr,
    },
    GainLife {
        player: PlayerExpr,
        amount: AmountExpr,
    },
    LoseLife {
        player: PlayerExpr,
        amount: AmountExpr,
    },
    PayLife {
        player: PlayerExpr,
        amount: AmountExpr,
    },
    Damage {
        source: ObjExpr,
        to: RecipientExpr,
        amount: AmountExpr,
    },
    PutCounters {
        on: RecipientExpr,
        counter: String,
        amount: AmountExpr,
    },
    RemoveCounters {
        on: RecipientExpr,
        counter: String,
        amount: AmountExpr,
    },
    Sacrifice {
        player: PlayerExpr,
        #[serde(default)]
        filter: ObjFilter,
        /// `None`: every matching permanent.
        #[serde(default)]
        count: Option<u32>,
    },
    /// "Sacrifice that many permanents instead" (Dralnu, Lich Lord): as `sacrifice`, as many
    /// as the event's amount.
    SacrificeThatMany {
        player: PlayerExpr,
        #[serde(default)]
        filter: ObjFilter,
    },
    Discard {
        player: PlayerExpr,
        #[serde(default)]
        filter: ObjFilter,
        count: u32,
    },
    MoveChosen {
        player: PlayerExpr,
        zone: Zone,
        #[serde(default)]
        filter: ObjFilter,
        count: u32,
        to: Zone,
    },
    ExileTop {
        player: PlayerExpr,
        count: AmountExpr,
    },
    Mill {
        player: PlayerExpr,
        count: AmountExpr,
    },
    LookAtTopPutOneInHand {
        player: PlayerExpr,
        count: u32,
    },
    WinGame {
        player: PlayerExpr,
    },
    LoseGame {
        player: PlayerExpr,
    },
    /// "Your life total becomes N": the player gains or loses the necessary amount of
    /// life (CR 119.5); nothing if it's already N. The amount is worked out when everything
    /// else its step does to that life total is known, but for what the instructions after it
    /// do (608.2c; README reading 25).
    SetLife {
        player: PlayerExpr,
        amount: AmountExpr,
    },
    /// Every object the player owns in `zones` (on the battlefield: every permanent they
    /// own, whoever controls it) is put into `to` at the same time ("shuffle your hand,
    /// your graveyard, and all permanents you own into your library", Lich's Mirror): what
    /// is there when the instruction is carried out.
    MoveAll {
        player: PlayerExpr,
        zones: Vec<Zone>,
        to: Zone,
    },
    /// "Remove all damage marked on it" (umbra armor, CR 702.89a).
    RemoveAllDamage {
        object: ObjExpr,
    },
    /// "Destroy [it]" (CR 701.8): a destruction, so the effects on destructions apply to
    /// it. When the replaced event is itself a destruction, this one has its cause and
    /// its spell (umbra armor: "that spell or ability is what causes the Aura to be
    /// destroyed instead"; lethal damage: the state-based action).
    Destroy {
        object: ObjExpr,
    },
    /// "Reveal a [filter] card from your hand" (CR 701.20; nothing moves, 701.20b). With
    /// `behold`, "or choose a [filter] permanent you control" (CR 701.4a). Possible only
    /// if there is such a card (or permanent); no decision is recorded for which one.
    Reveal {
        player: PlayerExpr,
        #[serde(default)]
        filter: ObjFilter,
        #[serde(default)]
        behold: bool,
    },
    /// "You may [do it]": the effect's controller decides as it would happen ("you may have
    /// ~ deal that much damage to target creature", Channel Harm). It isn't offered if it
    /// can't happen (CR 608.2d).
    May {
        template: Box<Template>,
    },
    /// The same instruction for each player (bound as `each`), at once.
    ForEach {
        players: PlayersExpr,
        template: Box<Template>,
    },
}

/// The choices an "as this enters, choose ..." effect offers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoiceSet {
    Color,
    Player,
    Opponent,
    Labels(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreventAmount {
    /// Prevent all of that damage.
    All,
    /// Prevent N of that damage, each time it is applied (CR 615.10; `once_for`).
    Up(u32),
    /// Prevent half that damage, rounded up.
    HalfRoundedUp,
    /// Use the effect's `shield` (prevent the next N damage, CR 615.7).
    Shield,
}

/// What an effect does to an event it applies to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// "... [put it into zone] instead": the same event with another destination, and
    /// with `counters` on the object there ("instead exile it with a void counter on it",
    /// Dauthi Voidwalker; CR 122.1): the zone change's `with_counters`, or, onto the
    /// battlefield, counters it enters with.
    ChangeDestination {
        to: Zone,
        #[serde(default)]
        counters: BTreeMap<String, u32>,
    },
    /// "Instead [do these]": the event is replaced by these instructions, in order.
    ReplaceWith {
        events: Vec<Template>,
    },
    /// "Instead [do these], then [the event]" (Sheltered Valley): as far as possible (CR
    /// 609.3).
    Before {
        events: Vec<Template>,
    },
    /// "Instead [the event], then [do these]" (Land Equilibrium).
    After {
        events: Vec<Template>,
    },
    /// "[Do cost] instead. If you do, [the event]. If you don't, put it into
    /// [otherwise_to]." (Mox Diamond, Lotus Vale, Heart of Yavimaya.) The cost, all its
    /// parts together, is paid in full or not at all, also when it isn't `optional` (CR
    /// 118.3; README reading 4); instructions that aren't a cost are `before`'s.
    IfYouDo {
        #[serde(default)]
        optional: bool,
        cost: Vec<Template>,
        otherwise_to: Zone,
    },
    EnterTapped {
        tapped: bool,
    },
    EnterWithCounters {
        counter: String,
        amount: u32,
    },
    /// "... enters under your control instead" (CR 616.1b).
    EnterUnderYourControl,
    /// "... enters as a copy of ..." (CR 616.1c). Candidates: objects matching `of`, other
    /// than the entering object; on the battlefield (not entering at the same time,
    /// 614.12), unless `of.zone` names another zone ("any creature card in a graveyard",
    /// Body Double) or `of.is` names one object (in whatever zone it is: "the exiled
    /// card"). Cards in a zone other than the battlefield are candidates even when they
    /// are entering at the same time (README reading 15).
    EnterAsCopy {
        #[serde(default)]
        of: ObjFilter,
        #[serde(default)]
        optional: bool,
        #[serde(default)]
        add_types: Vec<CardType>,
        /// "... enter tapped as a copy of ...": it also enters tapped, only if a copy is
        /// chosen (Vesuva's ruling: "If you don't choose a land on the battlefield,
        /// Vesuva enters the battlefield untapped as itself").
        #[serde(default)]
        tapped: bool,
    },
    /// "As ~ enters, you may exile two creature cards from graveyards. If you do, it enters as
    /// a copy of one of those cards with a number of additional +1/+1 counters on it equal to
    /// the power of the other card" (The Mimeoplasm). `of` says which cards, in any graveyard;
    /// they are chosen as `enter_move_chosen`'s (614.13a), and `counter` is the kind of
    /// counter. A copy effect applied after it takes the counters away. README reading 29.
    EnterAsCopyOfOneExiled {
        #[serde(default)]
        of: ObjFilter,
        #[serde(default)]
        optional: bool,
        #[serde(default = "plus_one_counter")]
        counter: String,
    },
    /// "... enters transformed" (CR 616.1d).
    EnterBackFaceUp,
    /// "As this enters, choose a ..." (CR 614.12a: chosen before it enters).
    EnterChoose {
        label: String,
        options: ChoiceSet,
    },
    /// "As this enters, [sacrifice/exile] any number of ..." (devour, Sutured Ghoul,
    /// CR 614.13). Candidates are objects in `from` matching `filter` (its "you" is the
    /// entering permanent's controller), never objects entering or leaving any zone at
    /// the same time, nor objects already chosen for another such effect (614.13a).
    EnterMoveChosen {
        #[serde(default)]
        filter: ObjFilter,
        from: Zone,
        to: Zone,
        cause: Cause,
        #[serde(default)]
        min: u32,
        #[serde(default)]
        max: Option<u32>,
        /// "It enters with N [counter] counters for each one."
        #[serde(default)]
        counters_each: Option<(String, u32)>,
    },
    /// "As ~ enters, turn all other nontoken creatures face down" (Ixidron): the permanents
    /// matching `filter`, other than those face down already or entering at the same time.
    /// README reading 30.
    EnterTurnFaceDown {
        #[serde(default)]
        filter: ObjFilter,
    },
    /// "As this enters, remove all counters from [permanents matching `filter`]. It enters
    /// with N [counter] counters for each counter removed this way." (Thief of Blood).
    /// Counters another such effect removes as something else enters at the same time
    /// aren't removed again (its ruling).
    EnterRemoveCounters {
        #[serde(default)]
        filter: ObjFilter,
        counters_each: (String, u32),
    },
    /// "As this enters, you may [cost]. If you don't, it enters tapped." (Breeding Pool)
    /// Objects the cost moves are chosen as `enter_move_chosen`'s (614.13a).
    EnterOptionalCost {
        cost: Vec<Template>,
    },
    MultiplyDamage {
        factor: u32,
    },
    AddDamage {
        amount: u32,
    },
    Prevent {
        amount: PreventAmount,
        /// Additional effect, after the prevention (CR 615.5), except that life gained is
        /// a part of the damage event (`gain_life`; CR 120.4d's example, README reading
        /// 23). `event_amount` in these is the amount prevented, `event_damage` the amount it
        /// was applied to, which differs for damage that can't be prevented. Over damage dealt at the
        /// same time a resolved effect's happens once, with the total, or once for each
        /// recipient if it refers to it (`event_recipient` etc.); a static ability's once for
        /// each recipient (one worded about a source: `prevent_each`). Damage that can't be
        /// prevented counts as damage it applies to, but not in the amount (README reading 26).
        #[serde(default)]
        then: Vec<Template>,
    },
    /// `prevent` for a static ability worded about what deals the damage, "If a source (a
    /// spell, a creature ...) would deal damage to ..., prevent that damage and ..." (The
    /// Mindskinner, Hostility, Nine Lives): the additional effect happens once for each source
    /// and each recipient, an event of its own each time, one after another (README reading
    /// 26), whether or not the damage can be prevented. Nine Lives' ruling: "If more than one
    /// source deals damage to you at once, prevent the damage from each of them and put that
    /// many incarnation counters on Nine Lives"; Ironscale Hydra's: "only one +1/+1 counter ...
    /// per creature whose combat damage is prevented".
    PreventEach {
        amount: PreventAmount,
        #[serde(default)]
        then: Vec<Template>,
    },
    /// Redirect the damage to another recipient (CR 614.9).
    Redirect {
        to: Target,
    },
    /// `redirect`, if the effect's controller wants it: "if damage would be dealt to any
    /// creature, you may have that damage dealt to you instead" (Blood of the Martyr). They are
    /// asked (`optional`) each time it is applied (README reading 32).
    MayRedirect {
        to: Target,
    },
    /// "The next N damage that [pattern] would deal ... is dealt to [to] instead" (Harm's
    /// Way): redirects up to the effect's `shield` (the remaining N) of the damage, which
    /// is reduced by what it redirects (as a prevention shield is, CR 615.7). Of damage
    /// dealt at the same time, the effect's controller chooses how much each event gives
    /// up (Harm's Way's ruling: "You choose which 2 damage is redirected"); a damage
    /// event that gives up part of its damage becomes two (README reading 17). Nothing is
    /// redirected, and the shield stays, if `to` can't be dealt damage (614.9).
    RedirectNext {
        to: Target,
    },
    /// "Damage that would reduce your life total to less than N reduces it to N
    /// instead" (applies to the life loss that is damage's result, CR 120.4c, when the
    /// damage event would take a life total of N or more below N, the life the player gains
    /// in it counted, CR 120.4d's example, and leaves the total at N; not to a life total
    /// already less than N, Fortune Thief's ruling). README reading 23.
    LifeFloor {
        floor: i64,
    },
    /// Counters, tokens, cards milled, or life gained or lost: `count * multiply / divide +
    /// add`, the division rounded down ("half that many ..., rounded down", Vorinclex), never
    /// below 0. A `divide` of 0 is 1. Of counters several players put at the same time, a
    /// pattern with `by` changes the parts of the players it names, each rounded on its own, any
    /// other the whole; `add` is made once, in one part (README reading 6). The counters or
    /// tokens are an effect's from then on (CR 614.16, README reading 5).
    ModifyCount {
        multiply: u32,
        #[serde(default = "one")]
        divide: u32,
        add: i64,
    },
    /// CR 614.8, 701.19.
    Regenerate,
    /// One effect that modifies the event in several ways ("This creature enters tapped
    /// with three stun counters on it": one replacement effect, CR 614.1c, chosen once
    /// among the others, 616.1). Each action modifies the event in turn; only actions that
    /// modify the event (not ones that replace it with other events) belong here.
    /// `enter_with_counters` along with `enter_as_copy` are counters that go with the copy
    /// ("... as a copy of ..., except it enters with ..."; "If you do, it enters with ..."):
    /// only if something is copied, and a copy effect applied later takes them away (CR
    /// 707.9e; README reading 29).
    All {
        actions: Vec<Action>,
    },
    /// CR 614.10.
    Skip,
    /// "Skip X, then do Y" (CR 614.10b): Y happens as the first thing in the next
    /// occurrence that isn't skipped; the reference reports it as scheduled.
    SkipThen {
        then: Vec<Template>,
    },
}

/// Where an effect comes from, which decides when it exists.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    /// A static ability of `source`; it exists while the source is in one of `zones`
    /// (default: the battlefield) before the event. `self_only`: it affects only its
    /// own object, so it also applies as that object enters the battlefield (CR 614.12),
    /// and it belongs to whatever has that object's abilities (a copy of it).
    Static {
        #[serde(default)]
        self_only: bool,
        #[serde(default = "battlefield")]
        zones: Vec<Zone>,
    },
    /// Created by a resolved spell or ability (a shield, "this turn" effect); exists
    /// regardless of its source.
    Resolved,
    /// A self-replacement effect of the resolving spell or ability `spell`
    /// (CR 614.15): applies only to events that spell produces, and first (616.1a).
    SelfReplacement { spell: ObjectId },
}

fn battlefield() -> Vec<Zone> {
    vec![Zone::Battlefield]
}

fn one() -> u32 {
    1
}

/// What damage dealt at the same time one application of an effect is for. "The text of
/// triggered abilities and replacement effects defines the event they're looking for. One
/// 'happening' may be treated as a single event by one ability and as multiple events by
/// another" (CR 700.1; README reading 32). Neither: all the damage it applies to that one
/// player makes the choices for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnceFor {
    /// "If a source / creature / Zombie would deal damage ...": each source's damage by
    /// itself. False: "damage (that) would be dealt ...", whatever sources deal it.
    pub each_source: bool,
    /// "... to a permanent or player", "to another creature you control": the damage to each
    /// recipient by itself. False: "to you and permanents you control".
    pub each_recipient: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub id: EffectId,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source: Option<ObjectId>,
    /// "You" in the effect, but not in a static ability's: there it's whoever controls the
    /// `source` at the time, or its owner if it has no controller (CR 109.5).
    pub controller: PlayerId,
    #[serde(default)]
    pub timestamp: u64,
    pub origin: Origin,
    pub pattern: Pattern,
    #[serde(default)]
    pub condition: Option<Condition>,
    pub action: Action,
    /// How many more times it can apply (`None`: unlimited). "The next time ..." is
    /// `Some(1)`; it is used up when it prevents or replaces something (CR 609.7b: not
    /// by unpreventable damage, nor by a redirection that does nothing), by all events
    /// of one simultaneous batch it changes (CR 615.8).
    #[serde(default)]
    pub uses: Option<u32>,
    /// Remaining damage a "prevent the next N damage" shield prevents (CR 615.7), or a
    /// "the next N damage ... is dealt to ... instead" effect redirects (`redirect_next`).
    #[serde(default)]
    pub shield: Option<u32>,
    /// Which damage dealt at the same time the effect applies to at once. Left out: what
    /// the action's usual wording has, see [`Effect::damage_extent`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once_for: Option<OnceFor>,
}

/// A "can't" effect (CR 614.17): events matching its pattern can't happen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Restriction {
    pub id: EffectId,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source: Option<ObjectId>,
    /// As [`Effect::controller`].
    pub controller: PlayerId,
    pub origin: Origin,
    pub pattern: Pattern,
}

/// The tier of CR 616.1a–e an effect belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// 616.1a
    SelfReplacement,
    /// 616.1b
    ControlOnEnter,
    /// 616.1c
    CopyOnEnter,
    /// 616.1d
    BackFaceOnEnter,
    /// 616.1e
    Other,
}

impl Tier {
    pub fn rule(self) -> &'static str {
        match self {
            Tier::SelfReplacement => "616.1a",
            Tier::ControlOnEnter => "616.1b",
            Tier::CopyOnEnter => "616.1c",
            Tier::BackFaceOnEnter => "616.1d",
            Tier::Other => "616.1e",
        }
    }
}

impl Effect {
    pub fn tier(&self) -> Tier {
        if matches!(self.origin, Origin::SelfReplacement { .. }) {
            return Tier::SelfReplacement;
        }
        fn of(a: &Action) -> Tier {
            match a {
                Action::EnterUnderYourControl => Tier::ControlOnEnter,
                Action::EnterAsCopy { .. } | Action::EnterAsCopyOfOneExiled { .. } => {
                    Tier::CopyOnEnter
                }
                Action::EnterBackFaceUp => Tier::BackFaceOnEnter,
                // One effect modifying the event in several ways falls under the first of
                // 616.1b–d any of its modifications does ("If any of the ... effects would
                // modify under whose control an object would enter ...").
                Action::All { actions } => actions.iter().map(of).min().unwrap_or(Tier::Other),
                _ => Tier::Other,
            }
        }
        of(&self.action)
    }

    pub fn is_prevention(&self) -> bool {
        matches!(
            self.action,
            Action::Prevent { .. } | Action::PreventEach { .. }
        )
    }

    /// [`Effect::once_for`], or if the input doesn't say, what the wording that the effect's
    /// action stands for has (README reading 32):
    /// - `multiply_damage`, `add_damage`, `prevent_each`, and `prevent` of a number or half ("If
    ///   a source would deal damage to a permanent or player, ..."): each source and
    ///   recipient. (But "the next time [it] would deal damage, it deals double": all of it.)
    /// - `prevent` of all or of the next N damage, and redirections ("all damage that would be
    ///   dealt to you ..."): all sources.
    /// - Anything else ("instead [do this]"): each source if the pattern says which sources
    ///   ("a Zombie you control"), else all ("If damage would be dealt to you").
    /// - The latter two: each recipient if the instructions are about it ("on that
    ///   creature"), if a static ability's prevention has any (reading 26), or if it is
    ///   `may_redirect` ("to any creature"); else all recipients.
    pub fn damage_extent(&self) -> OnceFor {
        if let Some(x) = self.once_for {
            return x;
        }
        fn names_source(p: &Pattern) -> bool {
            match p {
                Pattern::Damage { source, .. } => *source != ObjFilter::any(),
                Pattern::AnyOf { patterns } => patterns.iter().any(names_source),
                _ => false,
            }
        }
        let about_event = |ts: &[Template]| {
            ts.iter()
                .map(Template::refers_to_event)
                .any(|(affected, object)| affected || object)
        };
        let is_static = matches!(self.origin, Origin::Static { .. });
        let of = |a: &Action| match a {
            Action::MultiplyDamage { .. } => (self.uses.is_none(), self.uses.is_none()),
            Action::AddDamage { .. }
            | Action::PreventEach { .. }
            | Action::Prevent {
                amount: PreventAmount::Up(_) | PreventAmount::HalfRoundedUp,
                ..
            } => (true, true),
            Action::Prevent { then, .. } => {
                (false, !then.is_empty() && (is_static || about_event(then)))
            }
            Action::MayRedirect { .. } => (false, true),
            Action::Redirect { .. } | Action::RedirectNext { .. } => (false, false),
            Action::ReplaceWith { events } | Action::After { events } => (
                self.uses.is_none() && names_source(&self.pattern),
                about_event(events),
            ),
            _ => (self.uses.is_none() && names_source(&self.pattern), false),
        };
        let (each_source, each_recipient) = match &self.action {
            Action::All { actions } => actions
                .iter()
                .map(of)
                .fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1)),
            a => of(a),
        };
        OnceFor {
            each_source,
            each_recipient,
        }
    }

    // ---- builders ----

    /// A static ability of `source` on the battlefield.
    pub fn static_ability(
        id: EffectId,
        source: ObjectId,
        controller: PlayerId,
        pattern: Pattern,
        action: Action,
    ) -> Effect {
        Effect {
            id,
            name: String::new(),
            source: Some(source),
            controller,
            timestamp: id as u64,
            origin: Origin::Static {
                self_only: false,
                zones: battlefield(),
            },
            pattern,
            condition: None,
            action,
            uses: None,
            shield: None,
            once_for: None,
        }
    }
    /// A static ability of `source` that affects only `source` ("this permanent").
    pub fn self_ability(
        id: EffectId,
        source: ObjectId,
        controller: PlayerId,
        pattern: Pattern,
        action: Action,
    ) -> Effect {
        let mut e = Self::static_ability(id, source, controller, pattern, action);
        e.origin = Origin::Static {
            self_only: true,
            zones: battlefield(),
        };
        e
    }
    /// An effect created by a resolved spell or ability.
    pub fn resolved(
        id: EffectId,
        source: Option<ObjectId>,
        controller: PlayerId,
        pattern: Pattern,
        action: Action,
    ) -> Effect {
        let mut e = Self::static_ability(id, 0, controller, pattern, action);
        e.source = source;
        e.origin = Origin::Resolved;
        e
    }
    pub fn named(mut self, name: &str) -> Self {
        self.name = name.into();
        self
    }
    pub fn once(mut self) -> Self {
        self.uses = Some(1);
        self
    }
    pub fn with_shield(mut self, n: u32) -> Self {
        self.shield = Some(n);
        self
    }
    /// See [`Effect::once_for`].
    pub fn once_for(mut self, each_source: bool, each_recipient: bool) -> Self {
        self.once_for = Some(OnceFor {
            each_source,
            each_recipient,
        });
        self
    }
    pub fn when(mut self, c: Condition) -> Self {
        self.condition = Some(c);
        self
    }
    pub fn at(mut self, timestamp: u64) -> Self {
        self.timestamp = timestamp;
        self
    }
}

impl Template {
    /// What of the replaced event the instruction is about, apart from its amount: the
    /// player or object it affects, and `ObjExpr::EventObject`.
    pub fn refers_to_event(&self) -> (bool, bool) {
        let player = |p: PlayerExpr| {
            (
                matches!(p, PlayerExpr::EventPlayer | PlayerExpr::Mover),
                false,
            )
        };
        let object = |o: ObjExpr| (false, o == ObjExpr::EventObject);
        let recipient = |r: RecipientExpr| match r {
            RecipientExpr::EventRecipient => (true, false),
            RecipientExpr::Player(p) => player(p),
            RecipientExpr::Object(o) => object(o),
            RecipientExpr::ChooseAny => (false, false),
        };
        match self {
            Template::MoveEventObject { .. } => (false, true),
            Template::Damage { source, to, .. } => {
                let (affected, to_object) = recipient(*to);
                (affected, to_object || object(*source).1)
            }
            Template::PutCounters { on, .. } | Template::RemoveCounters { on, .. } => {
                recipient(*on)
            }
            Template::RemoveAllDamage { object: o } | Template::Destroy { object: o } => object(*o),
            Template::ForEach { template, .. } | Template::May { template } => {
                template.refers_to_event()
            }
            _ => self.who().map_or((false, false), player),
        }
    }

    /// The player the instruction is for, if it names one.
    pub(crate) fn who(&self) -> Option<PlayerExpr> {
        match self {
            Template::CreateTokens {
                controller: who, ..
            }
            | Template::Draw { player: who, .. }
            | Template::GainLife { player: who, .. }
            | Template::LoseLife { player: who, .. }
            | Template::PayLife { player: who, .. }
            | Template::Sacrifice { player: who, .. }
            | Template::SacrificeThatMany { player: who, .. }
            | Template::Discard { player: who, .. }
            | Template::MoveChosen { player: who, .. }
            | Template::ExileTop { player: who, .. }
            | Template::Mill { player: who, .. }
            | Template::LookAtTopPutOneInHand { player: who, .. }
            | Template::WinGame { player: who }
            | Template::LoseGame { player: who }
            | Template::SetLife { player: who, .. }
            | Template::MoveAll { player: who, .. }
            | Template::Reveal { player: who, .. } => Some(*who),
            Template::ForEach { template, .. } | Template::May { template } => template.who(),
            Template::MoveEventObject { .. }
            | Template::Damage { .. }
            | Template::PutCounters { .. }
            | Template::RemoveCounters { .. }
            | Template::RemoveAllDamage { .. }
            | Template::Destroy { .. } => None,
        }
    }
}

fn plus_one_counter() -> String {
    "+1/+1".into()
}

// ---- filter builders ----

impl ObjFilter {
    pub fn any() -> Self {
        Self::default()
    }
    pub fn this() -> Self {
        ObjFilter {
            this: true,
            ..Default::default()
        }
    }
    pub fn is(id: ObjectId) -> Self {
        ObjFilter {
            is: Some(id),
            ..Default::default()
        }
    }
    pub fn typed(t: CardType) -> Self {
        ObjFilter {
            types: vec![t],
            ..Default::default()
        }
    }
    pub fn types(mut self, t: &[CardType]) -> Self {
        self.types = t.to_vec();
        self
    }
    pub fn controlled_by(mut self, p: PlayerRel) -> Self {
        self.controller = Some(p);
        self
    }
    pub fn owned_by(mut self, p: PlayerRel) -> Self {
        self.owner = Some(p);
        self
    }
    pub fn token(mut self, t: bool) -> Self {
        self.token = Some(t);
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.colors.push(c);
        self
    }
    pub fn subtype(mut self, s: &str) -> Self {
        self.subtypes.push(s.into());
        self
    }
    pub fn not_subtype(mut self, s: &str) -> Self {
        self.not_subtypes.push(s.into());
        self
    }
    pub fn named(mut self, n: &str) -> Self {
        self.name = Some(n.into());
        self
    }
    pub fn cast(mut self, c: bool) -> Self {
        self.cast = Some(c);
        self
    }
    pub fn tapped(mut self, t: bool) -> Self {
        self.tapped = Some(t);
        self
    }
    pub fn other(mut self) -> Self {
        self.other = true;
        self
    }
}

impl RecipientFilter {
    pub fn player(p: PlayerRel) -> Self {
        RecipientFilter {
            player: Some(p),
            object: None,
        }
    }
    pub fn object(f: ObjFilter) -> Self {
        RecipientFilter {
            player: None,
            object: Some(f),
        }
    }
    pub fn either(p: PlayerRel, f: ObjFilter) -> Self {
        RecipientFilter {
            player: Some(p),
            object: Some(f),
        }
    }
    pub fn any() -> Self {
        RecipientFilter {
            player: Some(PlayerRel::Any),
            object: Some(ObjFilter::any()),
        }
    }
}

impl Pattern {
    /// Whether it asks what becomes of this life total ([`Pattern::LifeReduced`]).
    pub(crate) fn watches_life(&self, player: impl Fn(PlayerRel) -> bool + Copy) -> bool {
        match self {
            Pattern::AnyOf { patterns } => patterns.iter().any(|p| p.watches_life(player)),
            Pattern::LifeReduced { player: rel, .. } => player(*rel),
            _ => false,
        }
    }
    /// The pattern of a "can't" effect: whether an event can happen isn't judged by what the
    /// step makes of a life total (no card says so), so `life_reduced` matches nothing there.
    pub(crate) fn of_restriction(self) -> Pattern {
        match self {
            Pattern::LifeReduced { .. } => Pattern::AnyOf { patterns: vec![] },
            Pattern::AnyOf { patterns } => Pattern::AnyOf {
                patterns: patterns.into_iter().map(Self::of_restriction).collect(),
            },
            other => other,
        }
    }
    pub fn enters(object: ObjFilter) -> Pattern {
        Pattern::ZoneChange {
            object,
            from: vec![],
            to: vec![Zone::Battlefield],
            causes: vec![],
            by: None,
            object_in_from_zone: false,
        }
    }
    pub fn dies(object: ObjFilter) -> Pattern {
        Pattern::ZoneChange {
            object,
            from: vec![Zone::Battlefield],
            to: vec![Zone::Graveyard],
            causes: vec![],
            by: None,
            object_in_from_zone: false,
        }
    }
    pub fn to_graveyard(object: ObjFilter) -> Pattern {
        Pattern::ZoneChange {
            object,
            from: vec![],
            to: vec![Zone::Graveyard],
            causes: vec![],
            by: None,
            object_in_from_zone: false,
        }
    }
    /// "Would be destroyed": by an effect or by a state-based action (CR 701.8, 704.5g–h).
    pub fn destroyed(object: ObjFilter) -> Pattern {
        Pattern::ZoneChange {
            object,
            from: vec![Zone::Battlefield],
            to: vec![],
            causes: vec![Cause::Destroy, Cause::StateBasedDestroy],
            by: None,
            object_in_from_zone: false,
        }
    }
    /// "Would be destroyed as the result of an effect" (CR 122.1c: shield counters).
    pub fn destroyed_by_effect(object: ObjFilter) -> Pattern {
        Pattern::ZoneChange {
            object,
            from: vec![Zone::Battlefield],
            to: vec![],
            causes: vec![Cause::Destroy],
            by: None,
            object_in_from_zone: false,
        }
    }
    pub fn damage(source: ObjFilter, recipient: RecipientFilter) -> Pattern {
        Pattern::Damage {
            source,
            recipient,
            combat: None,
        }
    }
    pub fn counters(on: RecipientFilter, counter: Option<&str>) -> Pattern {
        Pattern::PutCounters {
            on,
            counter: counter.map(Into::into),
            effect_only: false,
            by: None,
        }
    }
}

pub fn target_player(p: PlayerId) -> Target {
    Target::Player(p)
}
