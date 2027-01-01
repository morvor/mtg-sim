# N1 (id 190): a phased-out Banisher Priest is exiled by 800.4a as its controller leaves the game

CR used: effective November 6, 2026 (`data/comprehensive-rules.txt`, line numbers in brackets). Research done
January 1, 2027. Quotations are short and verbatim.

## Verdict

No official source treats the case, and no rule decides it without a judgment. The rule that lets 800.4a reach phased-out
permanents (now 702.26n, added in 2018) says nothing about what follows from the exile. The two texts that define "leaves
the battlefield" were written in July 2009, when a phased-out permanent couldn't change zones.

| Question | Verdict | Percentages |
|---|---|---|
| (a) Does P2's creature return? | **OPEN**, leaning to no | stays in exile 55 %, returns 45 % |
| (b1) Do other permanents' abilities that see creatures leave trigger? | **LIKELY no** | no 80 %, yes 20 % |
| (b2) The Priest's own leaves-the-battlefield ability, if it had one | **SETTLED for this board: never on the stack** (P0 controlled it and has left: 800.4d, God-Eternal rulings) | if its controller is still in the game (800.4c, board G): no trigger 85 % |

Whole readings: **R2 (invisible: nothing returns, nothing triggers) 54 %**, R3 (the creature returns, nothing triggers) 26 %,
R1 (it left in every sense) 19 %, anything else 1 %. If one has to be picked now: **R2**, as a judgment call in the register.

Nearest source: Eli Shiffrin (then rules manager), Core Set 2020 Comprehensive Rules Changes, July 3, 2019,
https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes : an Aura with bestow that was
phased out when its creature died "didn't "become unattached" since it was phased out when the attachment was broken".
It's an analogy, not an answer (see "Official statements", 1).

With the OWNER leaving instead (Priest phased out) the text is explicit and all readings agree: it does not "leave the
battlefield", nothing triggers, P2's creature stays exiled for good.

## Oracle texts

- Banisher Priest {1}{W}{W} 2/2: "When this creature enters, exile target creature an opponent controls until this
  creature leaves the battlefield."
- Reanimate {B}: "Put target creature card from a graveyard onto the battlefield under your control. You lose life
  equal to that card's mana value." So P0 controls the Priest by default (110.2), not through an effect that could end:
  when P0 leaves, the Priest is exiled, it doesn't go back to P1.
- Same template: Colossal Whale, Banishing Light, Fairgrounds Warden, Hostage Taker, Grasp of Fate, Pinnacle Starcage ...

## Rules of the current CR

Definition
- Glossary [8263]: "A permanent "leaves the battlefield" when it's moved from the battlefield to another zone, or (if
  it's phased in) when it leaves the game because its owner leaves the game. See rules 603.6c and 603.10."
- 603.6c [2614]: such abilities "trigger when a permanent moves from the battlefield to another zone, or when a
  phased-in permanent leaves the game because its owner leaves the game."
  -> "phased in" stands only in the second limb, in both texts.
- 603.10 [2646], 603.10a: they "look back in time", "using the existence of those abilities and the appearance of
  objects immediately prior to the event".
- 701.13a [3390]: to exile is to "move it to the exile zone from wherever it is".

Until-effects
- 610.3 [2885]: "A second one-shot effect is created immediately after the specified event." 610.3a/b: no exile if the
  event came first (not our case); 610.3c: returns under its owner's control (P2); 610.3d: several at once are
  simultaneous. Nothing here looks back in time and nothing mentions phasing. 610.4 is the twin for phasing out.

Phasing
- 702.26b [4211]: "Except for rules and effects that specifically mention phased-out permanents, a phased-out
  permanent is treated as though it does not exist. It can't affect or be affected by anything else in the game."
- 702.26d [4217]: phasing "doesn't actually cause a permanent to change zones or control, even though it's treated as
  though it's not on the battlefield and not under its controller's control while it's phased out. Zone-change triggers
  don't trigger when a permanent phases in or out. Tokens continue to exist on the battlefield while phased out."
- 702.26e [4219]: effects that would change a permanent don't reach a phased-out one even if they "reference the permanent
  specifically, unless they also specifically refer to the permanent as phased out".
- 702.26f [4221]: "for as long as" durations that track the permanent end "because they can no longer see it".
  (Until-effects don't end: see the rulings.)
- 702.26k [4231]: "Phased-out permanents owned by a player who leaves the game also leave the game. This doesn't cause
  zone-change abilities to trigger. See rule 800.4."
- 702.26n [4235]: "In a multiplayer game, game rules may cause a phased-out permanent to leave the game or to be exiled
  once a player leaves the game. (See rules 800.4a and 800.4c.)" Then: others phase in at the untap step after the
  departed player's turn would have begun. It has NO sentence on triggers, unlike k.
- Wherever else the CR means to include phased-out permanents it says so: 514.2, 708.5, 728.2, 730.5 (and 702.103g, a repair made
  as the permanent phases in: see "Official statements", 1).

Leaving the game
- 800.4a [6468]: owned objects leave, control effects end, non-card stack objects cease, "Then, if there are any objects
  still controlled by that player, those objects are exiled. ... It happens as soon as the player leaves the game."
- 800.4b: nothing changes to a departed player's control. 800.4c [6476]: exile when the control effect of a remaining
  player ends and the default controller has left. 800.4d [6478]: a triggered ability a departed player would control
  "isn't put on the stack". 800.4e-p: nothing that bears.

## History (versions of the CR downloaded, and api.academyruins.com/cr/trace/<rule>)

- To May 2009 (e.g. ARB): phased out was a zone; 217.8c: "Phased-out objects are not in play", "nor are they controlled by
  anyone". Nothing that happened to such a card was "leaving play".
- M10 (July 11, 2009): phasing becomes a status; 702.23b/d/e/i are today's b/d/f/k. The SAME update wrote "phased-in" into
  603.6c and "(if it's phased in)" into the glossary. I found no rule of that time that could move a phased-out permanent
  to another zone: 800.4a couldn't see it (702.23b), tokens ceased to exist. So the one case that existed was qualified.
- M14 (July 13, 2013): 610.3 and Banisher Priest.
- C17 (August 25, 2017): phased-out tokens no longer cease to exist.
- DOM (April 27, 2018): 702.25m = today's 702.26n. It created the first way for a phased-out permanent to go from the
  battlefield to another zone. 603.6c, the glossary and j (now k) were left as they were.
- M20 (July 2019): 702.102f = today's 702.103g (bestow and phasing, below). 2XM (August 2020): today's 702.26e.
- Otherwise only renumbering (2XM, STX), a full stop in n (BBD), k's "doesn't cause zone-change abilities to trigger" (DFT), and in
  603.6c "(See also rule 603.10.)" (C16).

## Official statements

1. **Core Set 2020 Comprehensive Rules Changes**, Eli Shiffrin, July 3, 2019 (link above), on 702.102f: "If an Aura bestowed upon a
   Runeclaw Bear is phased out, and then the Bear is booped unto death, the Aura phases in unattached. It didn't "become
   unattached" since it was phased out when the attachment was broken, but we definitely want the bestow effect to end.
   This rule makes that happen."
   The parallel: 701.3d [3301] (same text in 2018, 2020 and now) defines "becoming unattached" without a word on phasing and
   includes that "the object leaves the zone it was in". To the letter the phased-out Aura became unattached. The rules
   manager who had written 702.25m fifteen months before says that it did not, because it was phased out, so the effect that lasted
   until that event went on, and a rule of its own was needed. For "leaves the battlefield" there is no such rule.
   The limits: nothing was done to the Aura itself, while the Priest is really moved; and the wish behind the note ("we
   definitely want the bestow effect to end") would rather bring P2's creature back.
2. **Dominaria Comprehensive Rules Changes**, Eli Shiffrin, April 13, 2018,
   https://archive.ormos.uk/en/articles/feature/2018/04-13-dominaria-comprehensive-rules-changes , on 702.25m: it "makes sure
   that the leaves-the-game procedure for multiplayer rules can find phased-out objects, and it makes sure that objects
   never get locked in phased-out limbo forever when players leave the game." Confirms the exile at once; silent on the consequences.
3. July 2009 Update Bulletin, Mark Gottlieb (rules manager), July 8, 2009,
   https://archive.ormos.uk/en/articles/feature/2009/07-08-july-2009-update-bulletin-3 : "My model for a phased-out
   permanent was simply to put my hand over it during a game, not to move it elsewhere. The game continued on around it,
   but it had become invisible." For R2.
4. Marvel Super Heroes Update Bulletin, Jess Dunks, June 30, 2026,
   https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin , "Phasing and "Last Known
   Information"": "As far as the game is concerned, the phased-out permanent isn't there anymore, but it also didn't
   technically change zones." Rules on last known information went from "changes zones" to "is no longer on the
   battlefield" so that they cover phasing out. Cuts both ways: for the game the Priest isn't there to leave (R2), but the
   CR's "changes zones / moves from the battlefield" means the technical move, which the exile is (R1, R3).
5. Jess Dunks, April 28, 2026, https://bsky.app/profile/wotcjess.bsky.social/post/3mklrs5yjcs2a : a duration "ends at the
   time it phases out because the game doesn't see it on the battlefield anymore (except for rules and effects that
   specifically mention phased out objects)". Matt Tabak, May 12, 2026,
   https://bsky.app/profile/wotcmatt.bsky.social/post/3mloctrrm5k2d : the same model for last known information. For R2.
6. Magic 2014 Update Bulletin, Matt Tabak (rules manager), July 12, 2013,
   https://archive.ormos.uk/en/articles/feature/2013/07-12-magic-2014-update-bulletin-2 , on 610.3: with Oblivion Ring, if its
   controller leaves a multiplayer game, "I think you'd expect to get your Ingot Chewer back". The new effects make sure "they can
   find their way back to the battlefield"; the return "just happens as soon as the Banisher Priest leaves the battlefield." The
   purpose, for the return (R1, R3); phasing isn't considered.
7. Rulings (`data/rulings.jsonl.gz`):
   - Reanimate (2025-09-19): "If you leave the game, the creature you control from Reanimate is exiled."
   - Out of Time (2021-06-18; 12 cards have it, 2017 to 2026): one-shot effects "that are waiting "until [this] leaves the battlefield,"
     such as that of Banisher Priest, won't happen when a permanent phases out." They keep waiting.
   - The City on the Edge of Forever (2026-10-07) and many: phased-out permanents' "triggered abilities can't trigger".
   - Colossal Whale (2013-07-01), Pinnacle Starcage (2025-07-25) and many: if the OWNER leaves, the exiled card "will return to the
     battlefield"; the effect isn't an ability on the stack. None speaks of a phased-out permanent.
   - Fiend Hunter (2018-12-07): "if you lose the game, the creature exiled with Fiend Hunter remains exiled indefinitely.
     This is also different from abilities on other cards that exile a permanent "until" something happens." The purpose again.
   - God-Eternal Oketra (2019-05-03) and three more, a God exiled as you leave: "you would control its triggered ability but you
     have left the game; that ability won't resolve". Settles (b2) for the asked board.

Searched for it without a find: 273 pages of rules bulletins (1999 to May 2024) and 109 of release notes and FAQs (to June 2024) in the
archive, the 11 later bulletins on magic.wizards.com (Foundations to Star Trek, all that its sitemap has), all rulings, and the whole
Bluesky feeds of Matt Tabak (2904 items), Jess Dunks (209), Eric Levine (223) and Serge Yager (1792).

## Judges and community (none decides)

- Judge forum 14045, November 14, 2014, https://apps.magicjudges.org/forum/topic/14045/ : **this very question** (Gather Specimens,
  A's Banisher Priest under B's control, phased out by Vodalian Illusionist, B leaves). Closed **without an answer**.
- Daniel Kitachewsky (L3, Rules NetRep) on leaves-the-battlefield abilities: they "use the game state before the zone change to determine
  what triggers and how" (topic 7344, December 2013); "you look at the game state just before the move to see whether it
  triggers" (topic 6237, October 2013). For no trigger.
- Kitachewsky, March 26, 2014, https://apps.magicjudges.org/forum/topic/9153/ : "the game needs to know that Banisher Priest is gone in order
  to move whatever it was exiling." The return is judged on the state AFTER the event. For R3.
- Irina Samonova (L2), https://cantrip.ru/en/mtg-cards/Banisher-Priest.shtml (October 2026): "The Priest must actually leave the
  battlefield", by being "moved to another zone (hand, graveyard, exile, library)" or by its owner losing. Her phasing article
  doesn't treat the case. For the return, without thinking of phasing.
- Simon Matthee, "The Name of the Rule", on the MSH update (September 12, 2026), https://blogs.magicjudges.org/nametherule/uub-msh/ :
  "a permanent that phases out is no longer on the battlefield, but it has not left the battlefield". Open either way.
- A player's blog, June 9, 2014, http://cornerofmagic.blogspot.com/2014/06/phasing-out-banisher-priest.html : a token copy of the Priest phases
  out and, under the rules of then, ceases to exist. "It seems that the official interpretation from Wizards is that the creature
  does not return and will remain exiled indefinitely." No source is given and I found none. Weak support for R2: ceasing to
  exist is no zone change, so that result follows from the definition anyway, but "exiled for good" was accepted.
- Cranial Insertion 2422, 770, 3606, 3713: "It's still on the battlefield, just nothing affects it"; the game "can't see it". Not our case.

## The readings

### R2: invisible, so nothing returns and nothing triggers (54 %)
For: 702.26b is general, and neither 603.6c's first limb nor 610.3 nor the Priest's effect mentions phased-out permanents; n makes an
exception for the exile itself and for nothing more; the Priest is "treated as though it's not on the battlefield", so for everything
else it isn't moved from there. A rules manager has read a like definition that way (statement 1), and the CR gets a mention of its own where
another result is wanted (702.26n, 702.103g, 730.5). Same result as for the owner (k, glossary). One model for both halves.
Against: the definition's first limb has no "phased in"; after the exile the card is no longer phased out (110.5d) and the effect would wait
forever for something that has happened; against the purpose of 610.3 (statement 6, Fiend Hunter's ruling).

### R3: the creature returns, nothing triggers (26 %)
For: two different tests. 610.3 isn't an ability and doesn't look back: after the event the Priest is in exile, "moved from the
battlefield to another zone" (Kitachewsky 9153). Leaves-the-battlefield abilities do look back (603.10a) and find no permanent.
The rulings let the effect tell "phased out" from "has left", so it seems to follow the real zone.
Against: one definition gets two answers for one event; the asymmetry with the owner's leaving; statement 1 is about an effect that
lasts until an event, just like this one, and there the event did not count.

### R1: it left the battlefield in every sense (19 %)
For: both definitions require "phased in" only for leaving the game, and 603.6c clearly had phasing in mind; the permanent is really on the
battlefield (702.26d) and really moved (701.13a, 702.26n); k's sentence against triggers isn't repeated in n.
Against: the wording is from 2009, when the case couldn't arise, so its silence is no choice; 603.10 takes the appearance "immediately prior
to the event", when the Priest was "treated as though it does not exist"; a phased-out permanent's abilities can't trigger (rulings); k.

Dropped: "the Priest is exiled only when it would phase in". 702.26n's first sentence and statement 2 say that 800.4a finds it at once.

What moves the percentages. (b): 603.10, 702.26b, k and the rulings all point one way, against the bare words of 603.6c. (a): the letter of the
definition and the purpose of 610.3 stand against 702.26b, the owner's parallel and the reading of 2019. A rules-team answer could well
follow the purpose, hence no more than 55 %.

## Test boards (three players, 20 life each)

Cards: Super Shredder {1}{B} 1/1 "Whenever another permanent leaves the battlefield, put a +1/+1 counter on Super Shredder" (no "may");
Extractor Demon ("another creature leaves ... may have target player mill two cards") works too. Reality Ripple {1}{U}: "Target artifact,
creature, or land phases out." P0 and P1 have no other permanents (those would trigger the Shredder as their owner leaves).

Board A, the question. P1's graveyard: Banisher Priest. P2: Grizzly Bears, Super Shredder. P0 casts Reanimate on the Priest (P0: 17 life),
the Priest exiles the Bears (Shredder: 1 counter, for the Bears). P2 casts Reality Ripple on the Priest: still 1 counter, Bears still
exiled. P0 concedes.

| After P0 left | R2 | R3 | R1 |
|---|---|---|---|
| Banisher Priest | P1's card in exile | same | same |
| Grizzly Bears | **exile, for good** | battlefield, P2 | battlefield, P2 |
| Shredder's counters | 1 (2/2) | 1 (2/2) | **2** (3/3) |

Controls, on which all readings agree:

| Board | Bears | Shredder's counters | By |
|---|---|---|---|
| B: Priest phased out, its OWNER P1 concedes | stay in exile for good | 1 | glossary, 603.6c, 702.26k |
| C: Priest phased in, P0 concedes | return | 2 | 800.4a, 603.6c, 610.3 |
| D: Priest phased in, P1 concedes | return | 2 | glossary, Colossal Whale's ruling |
| E: Priest phases out and in, nobody leaves | stay in exile | 1 | 702.26d, Out of Time's ruling |
| F: Fiend Hunter in the Priest's place, phased in, P0 concedes | stay in exile | 2 | 800.4d, its ruling |

Board G, the permanent's own ability with a controller who is still there (800.4c). P0 Reanimates P1's Thragtusk. On P2's turn P2 casts Act of
Treason on it, then Reality Ripple on it. P0 concedes: it stays phased out (P2 controls it). In the cleanup step the control effect ends (514.2,
702.26f) and it's exiled (800.4c, 702.26n). R1: P2 (still its controller, 800.4b) creates a 3/3 Beast. R2 and R3: no Beast. With the Priest in
Thragtusk's place the Bears return in that cleanup step in R1 and R3, not in R2.

Probably the same in all readings: "put into exile from anywhere" (The War Doctor) triggers; that is no leaves-the-battlefield ability (603.6c) and
looks at the state after the event (603.10).

## What would settle it

One question to the rules team (Matt Tabak and Jess Dunks answer on Bluesky; not sent, that is for the user to decide): "I Reanimate your Banisher
Priest, it exiles a third player's creature, it phases out, I leave the game, so it's exiled (702.26n, 800.4a). Does the creature return, and does
Super Shredder trigger?" Or a later CR that adds "phased-in" to 603.6c's first limb or a sentence on triggers to 702.26n.

## Limits, refusals

- No 403 or 429. Plain 404: several guessed bulletin addresses on magic.wizards.com (not in its sitemap), two judge blogs, one old mtgcommander.net
  thread. Google Groups (the Usenet rules group) forbids its search by robots.txt: not searched there, only through ordinary web searches.
- Not opened, on the leave-alone list: an mtgsalvation thread "Interaction of Phasing/Control-Changing Effects/Losing the Game" (from before 2018, by
  the search summary). Nothing was sent to rulesguru.org, the Stack Exchange API or Bluesky's searchPosts.
- One web search listed issue pages of other rules engines with a summary line each (they want no triggers here). Not opened, given no weight.
- Nothing of the repository was read beyond the allowed files; nothing in it was changed. Downloads: dl-N, scripts: scripts-N.
