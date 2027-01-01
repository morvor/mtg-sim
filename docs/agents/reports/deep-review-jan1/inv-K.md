# K1 (id 171): does a merged permanent with a daybound/nightbound card in it transform as it becomes night or day?

Example: Gemrazer mutates onto Wing Shredder (back face of Bird Admirer), on top or underneath.

## Verdict: LIKELY, about 80%: it transforms, in both positions

| Reading | Gemrazer on top | Gemrazer underneath | Probability |
|---|---|---|---|
| A. The double-faced component's own face counts: it transforms | transforms | transforms | about 80% |
| B. The topmost component's face counts | nothing happens | transforms | about 9% |
| C. A merged permanent is never "front/back face up": never transforms | nothing happens | nothing happens | about 11% |

By position: double-faced card on top about 89% that it transforms (A+B), double-faced card underneath about 80% (A).

No official source found answers this question by name. The verdict rests on CR 731.2i (second sentence) with 702.140e, on the
CR's own explanation in the example of 701.27j, and on Wizards' stated intent. It is not SETTLED, because the condition
"if this permanent is front/back face up" (702.145b, c, e, f) isn't defined for a merged permanent.

What happens under A: as it becomes day, a pile with Wing Shredder turns that card to Bird Admirer; as it becomes night it turns
back. Which card is on top doesn't change. With Gemrazer on top the creature stays Gemrazer (4/4 Beast) and only swaps nightbound
for daybound and back. It happens immediately, not as a state-based action.

## The rules (data/comprehensive-rules.txt, effective 2026-11-06; merging is 731, day and night 732)

- 702.145b: "As it becomes night, if this permanent is front face up, transform it"; 702.145c: "Any time a player controls a permanent that is front face up with daybound and it's night, that player transforms that permanent."
- 702.145e: "As it becomes day, if this permanent is back face up, transform it"; 702.145f is the matching "any time" rule.
- 702.140e: "A mutated permanent has all abilities of each card and token that represents it."
- 731.2: a merged permanent is "represented by the card or copy that represented that object in addition to any other components that were representing it."
- 731.2i: "A merged permanent is not a double-faced permanent even if it contains one or more double-faced components. If a merged permanent contains one or more double-faced components that can transform (see rule 712), transforming or converting that permanent causes each of those double-faced components to turn so that its other face is up."
- 701.27a and 712.7: only permanents *represented by* double-faced tokens and cards can transform. 701.27d: otherwise nothing happens.
- 701.27h: a merged permanent "is never considered a transformed permanent, even if it has components that are back face up."
- 701.27j, example, on a Clone that is a copy of Bird Admirer at night: "that permanent can't transform because it isn't represented by a double-faced card."
- Glossary, Daybound and Nightbound: "Cards with daybound and nightbound are face up when it's day and face down when it's night."

## Reading A: it transforms, whichever card is on top

For:
1. The merged permanent has the ability (702.140e), and it meets the only requirement the CR sets for being able to transform: it is represented by a double-faced card (731.2 with 701.27a, 712.7). 731.2i then says what transforming it does.
2. The CR's own reason why a permanent with daybound doesn't transform at night is that "it isn't represented by a double-faced card" (701.27j example), not that it isn't a double-faced permanent. A merged permanent with Bird Admirer in it is represented by one.
3. The CR calls components "back face up" (701.27h). The only component with a front or back face is the one that supplies the ability, and nightbound is there only while that component is back face up. So read by component, the condition is always met.
4. The face condition matters for permanents that have the ability without the matching face up. Ruling on Ludevic, Necrogenius // Olag, Ludevic's Hubris (2021-09-24): if Olag becomes a copy of a daybound card, "it doesn't transform as it becomes night." It looks at the physical card, not at the characteristics, and the physical double-faced card in the pile has the right face up.
5. Wizards' intent, Innistrad: Midnight Hunt Mechanics (2021-09-02), https://archive.ormos.uk/en/articles/feature/2021/09-02-innistrad-midnight-hunt-mechanics : "As it becomes day, all double-faced cards with nightbound transform to their daybound faces. As it becomes night, all double-faced cards with daybound transform to their nightbound faces. In other words, these double-faced cards should always be in sync, no matter who controls them." It says cards, like the glossary. The release notes (2021-09-15) say the same: "As long as it's day, the face with daybound will be face up on the battlefield."
6. Official helper card Day // Night (2021-11-19): "As it becomes day, transform all nightbound permanents." / "As it becomes night, transform all daybound permanents." No condition on faces.
7. Matt Tabak, Comprehensive Rules Changes (2020-09-22), https://archive.ormos.uk/en/articles/feature/2020/09-22-comprehensive-rules-changes : "If a merged permanent contains any transforming double-faced cards, transforming that permanent will cause each of those double-faced cards to turn to their other face."
8. By analogy, Tabak for Wizards (2025-03-31) on mutating over an animated Room with one door locked, https://bsky.app/profile/wotcmatt.bsky.social/post/3llozcqdgtc27 : "So the resulting creature still has whichever half unlocked at that half's ability". The state of the card underneath keeps counting.

Against:
- 731.2i's first sentence and 701.27h separate the permanent from its components. Strictly, a *component* is back face up, while nightbound asks whether *this permanent* is. No rule connects the two.
- Elsewhere the CR names the component when it means the component's own state: 708.9, "If a face-down permanent or a face-down component of a merged permanent moves from the battlefield to any other zone". 702.145 says only "this permanent". I read that as a gap (daybound's rules and bulletins never consider merging), but it is why this isn't SETTLED.

## Reading B: the topmost component decides

For: by analogy with 731.2a (characteristics come from the topmost component) and 731.2e (face up or face down follows the topmost component).
Against: front/back face up is not a status. 110.5 lists four (tapped, flipped, face up/face down, phased in), and 701.27b keeps transforming apart from turning face down. No rule gives the topmost component this role; for flip cards, 731.2h lets a flipped component count wherever it is in the pile.

## Reading C: it never transforms

For:
- 731.2i, first sentence: not a double-faced permanent. Rulings on daybound say "Double-faced permanents with daybound transform to their nightbound faces as it becomes night" (Bird Admirer, 2021-09-24).
- The rules team treats the two as separate categories and adds text when a double-faced-permanent rule is to cover merged permanents too: 731.2j, and the Marvel Super Heroes Update Bulletin (2026), https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin , on turning permanents face down. Nothing like it was added for daybound.

Against:
- 702.145 never says "double-faced permanent". 731.2i goes straight on to say how such a permanent transforms, so the first sentence isn't there to stop that.
- The first sentence is newer than daybound: added with March of the Machine (April 2023, then 725.2i), together with the definition of "transformed permanent". Daybound (September 2021) was written when the merging rule contained only the sentence about turning each card. Nothing published with the change mentions daybound.
- It would leave a nightbound card on its night side all day, against "always be in sync", and stuck for good: nightbound also stops every other way of transforming it.

## Does older evidence still hold?

- History (https://api.academyruins.com/cr/trace/731.2i and the same for 702.145b, c, e, f): the face conditions are unchanged since 2021. Commander Legends: Battle for Baldur's Gate (June 2022) added "is represented by a double-faced card" to daybound's *enters* clause only. Marvel's Spider-Man (September 2025) widened 731.2i to all double-faced components "that can transform". The 2020 statement holds for Bird Admirer, a nonmodal double-faced card.
- Mystery Booster Commander Edition Update Bulletin (2026), https://magic.wizards.com/en/news/announcements/mystery-booster-commander-edition-update-bulletin : reorganizes the double-faced card rules and takes meld cards out of them. No change that bears on this.
- The Ikoria release notes (2020-04-10) never mention double-faced cards, and the Midnight Hunt ones never mention mutate. No ruling in the data is about a merged permanent with a double-faced card.

## Judges and community (weak; none joins daybound with merging)

- The Name of the Rule (judge blog, 2025-11-12), https://blogs.magicjudges.org/nametherule/spm-uub/ : lists "merged permanents with a non-meld double-faced component" among the permanents able to transform, and applies the first sentence of 731.2i only to timestamps: "merged permanents do not receive a new timestamp when they transform".
- Cranial Insertion, "November Rain", https://www.cranial-insertion.com/article/3660 , on a Clone of Bird Admirer: "it doesn't have a front face or a back face. It can't be "front face up."" The condition is about having a physical face. That supports A for a pile with such a card in it, and B or C if the pile as a whole is thought to have none.
- Blue Monkey Gaming (shop blog, no judge standing), https://bluemonkeygaming.com/mtg-mutate-how-it-works/ : with a transform card in a mutated permanent "you'll still be able to transform it", and "this doesn't change which card is on top". General, not about daybound.

## Test boards

Real cards make the merge at night: mutate needs a non-Human target, and the only daybound front faces that aren't Human creatures
are an Aura (Curse of Leeches), a planeswalker (Arlinn, the Pack's Hope) and the playtest card Werewhat. So the first change is to day.

It is night. You control Wing Shredder, Cult of the Waxing Moon ("Whenever a permanent you control transforms into a non-Human
creature, create a 2/2 green Wolf creature token.") and The Celestus ("{3}, {T}: If it's night, it becomes day. Otherwise, it
becomes night. Activate only as a sorcery."). Cast Gemrazer for its mutate cost on Wing Shredder. Use The Celestus: it becomes
day. Later let it become night (The Celestus on your next turn, or a turn in which the active player casts no spell).

| | | A | B | C |
|---|---|---|---|---|
| 1. Gemrazer on top | day | 4/4 Beast, daybound, no nightbound; 1 Wolf | 4/4 Beast, still nightbound; 0 | as B |
| | night again | 4/4 Beast, nightbound; 2 Wolves in all | unchanged; 0 | as B |
| 2. Gemrazer underneath | day | Bird Admirer 1/4 Human Archer Werewolf, daybound, trample; 0 Wolves (Human) | as A | Wing Shredder 3/5 Werewolf, nightbound, trample; 0 |
| | night again | Wing Shredder 3/5, nightbound; 1 Wolf | as A | unchanged; 0 |

Wolves after one full cycle (board 1, board 2): A 2 and 1, B 0 and 1, C 0 and 0. The Wolf count follows 701.27f: a permanent
"transforms into" a creature with a quality if it has that quality right after transforming, so Gemrazer on top counts as a
non-Human creature.

Not reachable with real cards: two double-faced components out of step with each other (all mutate cards are single-faced), where
702.145c and f would pull in opposite directions.

## Searched

- data/: the CR rules above with all subrules of 701.27, 702.140, 702.145, 709.5, 712, 713, 731, 732 and the glossary; every ruling mentioning merged, mutated or double-faced permanents, daybound or nightbound; all 34 mutate cards and 37 faces with daybound.
- Wizards: 57 release-notes pages from 2020 to 2026; every rules-changes article and update bulletin I could find from Ikoria (April 2020) to Star Trek (November 2026); the Ikoria and Midnight Hunt mechanics articles. Merging with double-faced cards comes up only in the Zendikar Rising and Marvel Super Heroes ones, daybound only in those for Midnight Hunt, Crimson Vow and Baldur's Gate; no passage deals with both.
  - Gaps: no bulletin found at the addresses tried for Spider-Man, Avatar, Final Fantasy and Aetherdrift, and none listed in the site's sitemap. The rules-changes addresses for Strixhaven, Modern Horizons 2 and Adventures in the Forgotten Realms serve the Ikoria article instead. The rule history covers these sets: of them, only Spider-Man edited the rules in question.
- Bluesky, complete public feeds of Jess Dunks, Matt Tabak and Eric Levine: nothing on daybound with mutate, nor on a merged permanent transforming.
- Judge forum, Cranial Insertion (56 matching articles), judge blogs, outsidetheasylum.blog, mtg.wiki, mtgwiki.com, mtg-jp.com, and web searches in English and Japanese: no direct answer.
- Usenet: not searched. Daybound is from 2021, so little was to be expected there.

## Refused or left alone

- Bluesky's searchPosts answered 403; not retried or reached another way. The feeds were read through the public feed endpoint.
- In search results but not opened, as they are on the leave-alone list: mtgnexus, mtg.fandom.com, Cardmarket. The Cardmarket article is "Tricky Rules Interactions, Explained: Ikoria Edition"; going by the search summary it says double-faced cards in a merged permanent contribute according to their current side. Given no weight.
- Search summaries showed snippets of two other programs' GitHub pages. Not opened, given no weight.
- No request went to rulesguru.org or the Stack Exchange API. In the repository I read only what the brief allows; CLAUDE.md was shown to me automatically and says nothing on this question.
