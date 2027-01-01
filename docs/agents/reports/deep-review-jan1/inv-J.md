# inv-J: blind investigation of J1 (168), J2 (169), J3 (170)

Sources read: CR effective 2026-11-06 (data/), Oracle texts and rulings (data/), rule histories
(api.academyruins.com/cr/trace/<rule>, old CR files of the same site), Wizards release notes and CR
bulletins, Bluesky feeds of the rules staff (complete for wotcmatt back to July 2023, wotcjess = Jess
Dunks, raginglevine.com = Eric Levine, grandpabelcher), judge forum 73 (apps.magicjudges.org),
Cranial Insertion (own archive search; its newest article is of July 2025), blogs.magicjudges.org, the Wizards
article archive (archive.ormos.uk with its own search) and the Usenet group rec.games.trading-cards.magic.rules
(groups.google.com, robots.txt allows /g/). "Read directly" = I opened the page; "search only" = seen as a search
engine shows it, never opened.

## J1 (id 168). Colossal Clone Master as a copy of Lhurgoyf

### Texts
- Colossal Clone Master {5}{U}, 0/0 (trc, 2026-11-13): "You may have this creature enter as a copy of any creature on the
  battlefield, except it isn't legendary and it has "This creature's power and toughness are each equal to the number of
  differently named lands you control.""
- Lhurgoyf */1+*: "Lhurgoyf's power is equal to the number of creature cards in all graveyards and its toughness is equal
  to that number plus 1."
- It is the only card in the data whose copy exception GIVES AN ABILITY that defines power and toughness. Of the 78 cards whose
  copy exception mentions P/T (own count), 75 set numbers or a value computed once (Saw in Half, Hulking Metamorph, Benthic
  Anomaly), and Gigantoplasm and Curie give an activated and a triggered ability.
- N = differently named lands the copy's controller controls; G = creature cards in all graveyards.

### Readings
- R2 REPLACED: the exception's ability takes the place of Lhurgoyf's, which isn't copied. One ability, N/N.
- R1 BOTH: 707.9a literally, the exception's ability comes "along with any other abilities that were copied". Both apply in
  7a, from the same object, with the same timestamp, neither depending on the other (613.8a(b)); the CR gives no order for
  that (613.7m orders objects, not two abilities of one object): N/N or G/(G+1), undefined.
- V (a variant of R1): the exception's ability isn't a characteristic-defining one (604.3a(4): "it is not an ability that an
  object grants to itself"), so it sets P/T in 7b, after every CDA: N/N although Lhurgoyf's ability is there too.

### For R2
1. 707.9d: "When applying a copy effect that ... provides a specific set of values for a certain characteristic, any
   characteristic-defining ability (see rule 604.3) of the object being copied that defines that characteristic is not
   copied." The CR calls a formula such a value: 613.4b "set power and/or toughness to a specific number or value", and the
   example of 613.6 applies "power and toughness are each equal to the number of creature cards in your graveyard" in 7b.
   604.3: a CDA "conveys information ... that would normally be found elsewhere on that object (such as in its ...
   power/toughness box)": a P/T exception in the form of such an ability is still a P/T exception. 208.2a names exactly this
   wording ("power and toughness are each equal to ...") as the one of a CDA.
2. What the rule is for. Matt Tabak (rules manager), February 2011 Update Bulletin, 27 Jan 2011,
   https://archive.ormos.uk/en/articles/feature/2011/01-27-february-2011-update-bulletin-3 : "706.8d A new rule ... Before, if
   a copy effect didn't copy a certain characteristic, it still copied any CDAs defining that characteristic, which led to
   some weird results." September 2011 bulletin, 22 Sep 2011,
   https://archive.ormos.uk/en/articles/feature/2011/09-22-september-2011-update-bulletin : "characteristic-defining
   abilities that define a characteristic that's specifically exempted from the copying process are not copied." The words
   "provides a specific set of values for" date from Kaldheim (until then "modifies the final value of"); Tabak, 2 Feb 2021,
   https://archive.ormos.uk/en/articles/feature/2021/02-02-comprehensive-rules-changes : "without changing their underlying
   meaning". So the exception was always meant to win over a copied CDA. (The February 2011 bulletin adds that the copy "'ll still
   copy that ability (so Muraganda Petroglyphs doesn't mess anything up), but you won't consider it"; the rule as published, the
   September bulletin and every ruling since say "not copied". For the P/T it makes no difference.)
3. Under R1 the card would do what the rules team says it avoids. Asked about one permanent's two effects with the same
   timestamp whose order would matter, Jess Dunks (Wizards rules, 17 Feb 2026,
   https://bsky.app/profile/wotcjess.bsky.social/post/3mf2amqt5ac2w ): "Part of my job is making sure we don't ever print
   something that does what you're suggesting."
4. Rulings of the siblings, all "not copied": Quicksilver Gargantuan (2011-06-01), Volrath, the Shapestealer (2019-08-23),
   Nightmare Shepherd (2020-01-24), Offspring's Revenge (2020-04-17), Dollhouse of Horrors (2021-11-19), Kinzu (2023-02-04),
   Soul Separator (2025-01-24), and Saw in Half (2025-09-19), whose exception is a formula: "If the original creature had a
   characteristic-defining ability that determined its power and/or toughness, that ability is not copied." Same on the
   official forum: Callum Milne, 2 Aug 2017, https://apps.magicjudges.org/forum/topic/37260/ (God-Pharaoh's Gift).

### Against R2 / for R1
- The letter: 707.9a is the rule for an exception that gives an ability. Tabak's September 2010 bulletin (22 Sep 2010,
  https://archive.ormos.uk/en/articles/feature/2010/09-22-september-2010-update-bulletin-4 ) sorts exceptions in three kinds:
  "Abilities gained by the copy", "Characteristics not copied", "Modifications or additions to copied characteristics"; the
  later 707.9d names only the last two. And the box */1+* is still copied, so strictly the exception doesn't supply the box.
- Nobody official has said it about this card. Its six rulings (2026-10-07) and the Star Trek release notes, the Star Trek
  and Reality Fracture bulletins, the staff feeds and a web search have nothing. The silence of the rulings means little: only
  8 of the 78 cards with a P/T exception have the "isn't copied" note.

### Is the exception's ability itself a CDA (7a) or not (7b)?
- CDA: 604.3a(2) "it was acquired by the object it affects as the result of a copy effect". If clause (4) reached what an
  object gets from its own copy effect, a Clone's copied Tarmogoyf ability would be no CDA either, against (2). Clause (4) was
  written for Svogthos (it came with Ravnica's CR of 1 Oct 2005; the Usenet NetRep David DeLaney, 13 Oct 2005, thread 1Mfmg52js_8 of
  rec.games.trading-cards.magic.rules: "405.2 got tweaked at the same time - this is an ability Svogthos is giving to itself").
- Not a CDA: clause (4) by its letter; Gigantoplasm's rulings, same template, say "The activated ability Gigantoplasm gives
  itself" (2015-11-04, again 2024-01-12).
- About 75-80% CDA. It matters only beside an older 7b effect: Godhead of Awe ("Other creatures have base power and toughness
  1/1") on the battlefield first: CDA 1/1, not a CDA N/N. For a Clone of the copy it is a CDA in any case.

### Answers
| situation | R2 | R1 |
|---|---|---|
| now | N/N | N/N or G/(G+1), undefined (V: N/N) |
| it loses all abilities (Merfolk Trickster) | 0/1 | 0/1 |
| the copied creature was an animated land (Treetop Village) | a land with the ability and no P/T (208.3); animated, its 3/3 (7b) wins | same |
| a Clone copies it (Clone's controller has M such lands) | M/M, only the exception's ability (707.9a, 707.3) | both abilities again |
| Quicksilver Gargantuan copies it | 7/7, no P/T ability (707.9d) | 7/7, no P/T ability |
| a second Colossal Clone Master copies it | M/M, the ability once | the ability twice, plus Lhurgoyf's |
| a later copy effect turns it into something else (Cytoshape) | that thing's values, the exception's ability gone (613.2a) | same |
0/1 from Merfolk Trickster's ruling (2018-04-27): "If the target creature has power and toughness written as */* with an
ability that defines its power and toughness, it's 0/0 when it loses all abilities. If its power and toughness are written as
*/*+1, it's 0/1". A copied Serra Angel would fall back to its copied 4/4. No differently named land at all: 0/0, it dies.

### Verdict J1
- Power and toughness N/N: LIKELY, 93% (R2, V and the sane order under R1 all give it; only a wrong order under R1 doesn't).
- Lhurgoyf's ability isn't on the copy (R2): LIKELY, 72%; no official source decides it by name. Deciding text: 707.9d.
- After losing all abilities 0/1: 90% (the exception only says "it has" an ability, so the box */1+* stays copied. If one reads the
  exception as supplying the whole characteristic, there is no such box to fall back to, and it would be 0/0).
- A Clone of it M/M: 92%. Quicksilver Gargantuan 7/7: 92%. 707.9d takes the ability away only if it counts as a CDA on the Clone
  Master; by clause (4)'s letter it doesn't, and the Gargantuan would copy it and be M/M. Surely not what is meant.

### Test
Lhurgoyf on the battlefield, 3 creature cards in graveyards (Lhurgoyf 3/4). P0 controls Plains, Island, Swamp, Mountain,
Forest and a second Forest (N = 5); Colossal Clone Master enters as a copy: 5/5 (R1 in the wrong order 3/4). Put two more
creature cards into graveyards: still 5/5 (wrong order 5/6). Play a Wastes: 6/6. Merfolk Trickster: 0/1. P1's Clone with two
differently named lands copies it: 2/2. Quicksilver Gargantuan copies it: 7/7.

## J2 (id 169). Gemrazer on top of a face-down Serra Angel

### Readings
- (b) NONE: the face-down component contributes none of its face's abilities. Permanent: Gemrazer 4/4
  with its own abilities only.
- (a) ALL: 702.140e literally, "all abilities of each card and token that represents it", read off the
  card's face: also flying and vigilance.

### For (b)
1. Cranial Insertion, 4 May 2020, "The Real Monster" (Nathan Long, moderator and rules NetRep of the judge forum),
   https://www.cranial-insertion.com/article/3284 (read directly), on "What happens if I mutate onto a
   face-down creature?": "If the face down creature doesn't end up on top of the stack, then it
   effectively contributes nothing to the mutate stack - it doesn't have any abilities since it's face
   down, and since the top card isn't face down, it's not considered to be a face down permanent and you
   can't turn the face down part face up via morph".
2. Cranial Insertion, 22 June 2020, "Summer Solsquiz 2" (Carsten Haese),
   https://www.cranial-insertion.com/article/3319 (read directly), the very case, with Ixidron: "If you
   put the new card on top, the creature will have the characteristics and abilities of that card; the
   face-down cards under it don't have any abilities, so they don't contribute any abilities."
3. Text: the component stays face down (731.2e "contains face-up and face-down components"; 731.2f turns
   "each face-down component" up later; 708.9 "a face-down component of a merged permanent" is revealed
   only when it leaves). 708.2a: what Ixidron turned down has "no text". 701.40a (manifest) and 702.37a
   (morph) are about the CARD: "It becomes a 2/2 face-down creature card with no text, no name, no
   subtypes, and no mana cost"; the effect "works while the card is face down" and ends only "when it's
   turned face up", which 731.2e says hasn't happened.
4. Practical (only for morph, manifest, cloak, disguise cards): no rule shows the face-down component to the
   opponents (708.9 only on leaving), so under (a) they would meet a permanent whose abilities they can't
   know. Not an argument in Ixidron's case: Ixidron's ruling of 2006-09-25 says all players must be able to
   figure out what each creature it turned face down is.
5. Search only (not opened, mirrors Reddit, which we leave alone): a Wizards staff answer of April 2020 in
   r/magicTCG, mirrored at outof.games/devtracker, "the face-down card doesn't contribute any abilities to
   the merged permanent"; and Cardmarket's "Tricky Rules Interactions, Explained: Ikoria Edition"
   ("doesn't contribute anything and you can't turn it face up").

### Against (b) / for (a)
- 702.140e has no exception, 731.2a neither, and 708.2/613.2b speak only of face-down spells and
  PERMANENTS: the merged permanent is face up, so layer 1b has nothing to take away. No source draws that
  conclusion; I found none for (a).
- The Ikoria release notes (10 Apr 2020,
  https://magic.wizards.com/en/news/feature/ikoria-lair-behemoths-and-commander-2020-edition-release-notes-2020-04-10)
  give only the status ("The merged creature is face up if its topmost object is face up. If its topmost
  object is face down, it's a face-down creature, even if it contains face-up cards.") and "it also has all
  abilities from its other cards and tokens"; nothing on what a face-down one below contributes. Same for
  the staff feeds (no post on mutate and face-down cards) and judge forum 73 (no topic).
- 702.140e, 731.2a, 731.2e unchanged since Ikoria (rule trace), so the 2020 answers still fit today's text.

### Morph, manifest, cloak, disguise
- Morph, manifest: same answer, with an even clearer text (point 3). It can't be turned face up for its
  morph or mana cost: that is for "a face-down permanent" (702.37e, 701.40b), and the merged one is face up.
- Cloak, disguise: the face's own abilities: none, as above. But the face-down card itself is "a 2/2
  face-down creature card with ward {2}" (701.58a; 702.168a likewise), and that effect "works while the
  card is face down". By 702.140e's letter the merged permanent then has WARD {2} from that component. The
  two Cranial Insertion answers ("don't have any abilities") are older than cloak/disguise (Feb 2024).
  Against: 613.2b applies what face-down status lists in layer 1b and only to face-down permanents, after
  the merging in 1a. No answer found (CI, forum, staff feeds, web search). OPEN, about 60-65% ward {2}.

### Verdict J2
LIKELY, 95%: no flying, no vigilance (b). Not "settled": no official document says it, two named judges do.
Side question ward {2} from a cloaked/disguised component: OPEN, 60-65% yes.

### Test
Serra Angel (4/4 flying, vigilance) face up; Ixidron enters, Angel is a face-down 2/2. Cast Gemrazer for
mutate {1}{G}{G} targeting it, on top: (b) a face-up 4/4 green Beast with reach, trample and its mutate
trigger; no flying, no vigilance. (a) the same plus flying and vigilance. Afterwards turn the whole permanent
face down (second Ixidron) and face up again: every component is then face up (731.2f) and Gemrazer on top
has flying and vigilance in both readings. With a cloaked card below instead: ward {2} or not (open).

## J3 (id 170). Timestamp of a static ability a permanent has only through a copy effect

### Readings
- A LATER: the later of the permanent's own timestamp and that of the copy effect which gave it the ability (613.7a, second half).
- B OWN: a copy effect only changes the permanent's text; the ability is then the permanent's own, with its own timestamp.
They differ only for a permanent that BECOMES a copy (Mirage Mirror, Thespian's Stage, Cytoshape, Mirrorweave). What ENTERS as
a copy has both timestamps at the same moment.

### The text and its history
613.7a: "A continuous effect generated by a static ability has the same timestamp as the object the static ability is on, or the
timestamp of the effect that created the ability, whichever is later." (Second sentence and the Rune of Flight example: Feb
2021.) 613.7b: an effect from a resolving ability (the Mirror's) is timestamped "at the time it's created". 613.7d-g list what
gives a PERMANENT a new timestamp (entering, attaching, turning face up or down, transforming); becoming a copy isn't there.
- Until Ninth Edition (CR of 1 Aug 2005, https://api.academyruins.com/file/cr/9ED ) 418.5f said only: "Continuous effects
  generated by static abilities have the same timestamp as the objects that generate them." David DeLaney, then Wizards' official
  Usenet NetRep, drew B from it on 16 Dec 2004 (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/7zXDg81Q3KU ):
  "418.5e/f don't have an exception for updating the timestamp when a permanent changes what it looks like on the copy level
  (or, even, when it gets a new ability from something else's _static_ ability)."
- Ravnica's CR (1 Oct 2005, https://api.academyruins.com/file/cr/RAV ) put that exception in: "..., or the timestamp of the effect
  that created the ability, whichever is later", unchanged since (418.5f, 612.6a, 613.6a, 613.7a). No bulletin explains it. It came
  together with the Svogthos example and the clause on abilities "an object grants to itself", so Svogthos, not copies, was
  probably the occasion (my inference); the words are general.
- Still earlier, when the rulebook (so DeLaney there) didn't "say very much at -all- about 'timestamp'", the NetRep's answer to this
  very question was A (29 Aug 1999, on Volrath's Shapeshifter, then a copy effect,
  https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/7HNG6-YOfYk ): "...Should be "the time it gained the ability
  which creates the effect", _if_ there's a difference. ... when it gains a new ability, that ability should be timestamped when
  _it_ first appeared, I believe." Laurie Cheers, the day before, the same: "the abilities it gains from this new form are
  timestamped "now"."

### For A
1. The words. Before the copy effect the Mirror has no such ability, so nothing else can be "the effect that created" it.
2. The CR speaks of copy effects as making abilities: 305.7 "all abilities generated from its rules text, its old land types, and
   any copiable effects affecting that land" (added so because, Theros Update Bulletin, Tabak, 24 Sep 2013,
   https://archive.ormos.uk/en/articles/feature/2013/09-24-theros-update-bulletin-3 , the rule "inadvertently left out abilities it may
   have had due to copy effects"); 604.3a(2) "acquired by the object it affects as the result of a copy effect"; 707.9a "cause the copy
   to gain an ability".
3. Judge forum, official answers put together: Callum Milne (forum moderator), 29 Jan 2019,
   https://apps.magicjudges.org/forum/topic/48187/ : "the effect from a static ability usually has the same timestamp as the object it's
   on, unless the ability was given to that object by some other effect, in which case the timestamp is the same as that of the
   effect that created the ability"; the same Milne on Mirage Mirror, 24 Apr 2018, https://apps.magicjudges.org/forum/topic/42839/ :
   "an ability is added temporarily, the effect ceases to exist, and then a different effect later grants it a similar-looking
   ability". Also Cranial Insertion, 15 Feb 2021 (Haese), https://www.cranial-insertion.com/article/3484 : "When Mirage Mirror becomes
   Synod Sanctum again, it acquires new versions of Synod Sanctum's abilities."
4. The same for the other copiable effect, merging (731.2a): the South-East Asia judges' blog, 10 May 2020 (rulings help from Eric
   Levine, now of the rules team), https://blogs.magicjudges.org/searegion/2020/05/10/mutated-mutations/ , orders the abilities a
   merged creature got from several cards by timestamp and quotes 613.7a whole, which needs its second half.
5. Official rulings on effects that overwrite each other speak of when the effect came into being. Godhead of Awe (2009-10-01): it
   doesn't "overwrite effects that set power and toughness which come into existence after the Godhead enters". Kudo, King Among Bears
   (2024-06-07): "Any power- or toughness-setting effects that start to apply after Kudo enters the battlefield will overwrite this
   effect." Gravity Sphere (2004-10-04): "It does not prevent the Flying ability being given to the creature *after* the Sphere is on
   the battlefield." Read literally they give A on boards 1 and 2. They are simplified, though, and not about copies.
6. Judge Todd Bussey, 13 Jan 2026, https://apps.magicjudges.org/forum/topic/56566/ (own view, nobody answered): with Mirrorweave "the
   object's rules text was added at a different time stamp ... which can be loosely derived from the second part of CR613.7a".

### For B / against A
- 707.2a: a copy has the abilities "because those values are derived from its rules text"; 613.7d-g give no new timestamp for
  becoming a copy. (A doesn't need one: it is the ability's effect that is later, not the permanent.)
- DeLaney 2004, but under the wording that was changed ten months later.
- Simplified texts ("that timestamp is when the permanent entered the battlefield", Cranial Insertion 3280) don't think of copies.
- Nothing official names the case: none of the rulings that mention timestamps, no post of the rules staff, no bulletin, not the
  rules blog, no forum topic on Mirage Mirror, Blood Moon or Urborg with timestamps. Blood Moon against Urborg is a dependency
  (613.8), so timestamps don't matter there and the many answers about it say nothing here.

### Verdict J3
A, the later timestamp: LIKELY, 88%. Deciding text: 613.7a itself, read with 305.7. No official answer names the case.

### Boards (every permanent in the order it entered; then P0 activates Mirage Mirror)
| board | A (later) | B (own) |
|---|---|---|
| 1. P0's Mirage Mirror and Grizzly Bears; P1's Levitation ("Creatures you control have flying"); P1's Gravity Sphere ("All creatures lose flying"). The Mirror becomes Levitation | the Bears fly | the Bears don't fly |
| 2. P0's Mirage Mirror and Serra Angel; P1's Kudo, King Among Bears ("Other creatures have base power and toughness 2/2 ..."); P1's Godhead of Awe ("Other creatures have base power and toughness 1/1"). The Angel is 1/1. The Mirror becomes Kudo | Angel 2/2, and P1's Kudo and Godhead 2/2 | Angel 1/1, P1's Kudo 1/1 (Godhead 2/2) |
| 3. P0's Mirage Mirror and Ancient Tomb; P1's Blood Moon; P0's Prismatic Omen. The Mirror becomes Blood Moon | the Tomb is a Mountain only, {R} | the Tomb is every basic land type, any color (as before) |
| 4. P0's Mirage Mirror and Forest; P1's Urborg; P1's Spreading Seas on the Forest. The Mirror becomes Urborg | the Forest is an Island Swamp, {U} or {B} | only an Island |
None of these pairs is a dependency (613.9's own example for board 1; in the others no effect changes what another applies to or
does). At end of turn the Mirror is itself again and everything is as before. Control: a permanent that ENTERS as the copy after
all of them (Copy Enchantment as Levitation on board 1, Clone as Kudo on board 2) gives the A column in both readings.
Boards 1 and 2 are the cleanest tests.

## Refused, left alone, slips, seen by accident
- Refused: Bluesky's searchPosts (403, one try, then left). The staff's posts were read from their feeds (getAuthorFeed, as the brief
  provides) and three threads found there through getPostThread. No other site and not the proxy refused anything. A page of
  blogs.magicjudges.org ("ftw/.../continuous-effects") came back empty.
- SLIP OF MINE: one request went to rulesguru.org, for its robots.txt (404), on 2027-01-01 at 12:23 UTC, in a loop over six candidate
  sites, although only the rulesguru items may send requests there. Nothing else was sent there. Whoever fetches from it should
  count that request in its pace.
- Not found (404): the CR file of Saviors of Kamigawa at api.academyruins.com; guessed addresses of the Ikoria release notes, of CR-change
  articles of 2020 and 2021 and of two Star Trek pages. The right pages were then found at Wizards or in its archive.
- The archive's search (search.ormos.uk) and api.academyruins.com have robots files that explain content signals but set none.
- Left alone: Stack Exchange (limit used up), Reddit and its mirrors, Cardmarket, mtg-forum.de (its robots file names Claude's agents),
  outsidetheasylum.blog, mtgthesource.com and api.scryfall.com (robots.txt read, nothing more), web.archive.org, every site of the
  leave-alone list, and GitHub pages of other programs.
- Seen by accident: in docs/agents/worker-session.md a few lines around the two allowed sections (nothing on J1-J3); in search
  results, titles of pull requests of two other programs about 613.7a. Not opened, not used.
