# Register entries already decided, checked against outside sources (decided_7.md, 29 entries)

Researched Dec 23, 2026. Every quote was read on the page named (rules, Oracle texts and rulings in the repo's data or the Dec 22 Scryfall files), unless marked (search). Each quote was matched word for word against the saved page. What the engine does was read from its code and tests; nothing was built or run.

| Verdict | Count | Entries |
|---|---|---|
| SETTLED-KEEP | 24 | 1, 3, 4, 5, 7, 8, 9, 10, 12, 13, 14, 16-25, 27, 28, 29 |
| LEAN-KEEP | 4 | 2, 6, 15, 26 |
| LEAN-SWITCH | 1 | 11 |
| SETTLED-SWITCH, OPEN | 0 | |

Against something the user decided: **11** (medium to strong), **15** (medium: Gatherer still shows a ruling that says the opposite), **26** (weak: an unofficial judge blog).

Sources used often:
- **CI** = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER. I searched the text of 1,055 articles.
- **NTR** = "The Name of the Rule", judge blog by Simon Matthee, unofficial, https://blogs.magicjudges.org/nametherule/.
- **NG** = rec.games.trading-cards.magic.rules, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/THREAD. David DeLaney answered there as Wizards' network representative.
- **Forum** = https://apps.magicjudges.org/forum/topic/NUMBER/. Daniel Kitachewsky answered there as Rules NetRep.
- **Mirror** = github.com/maxmakesmagic/ormos, a copy of Wizards' articles up to 2024.
- Forge and XMage are hobby engines, the weakest evidence; their current scripts were read on GitHub.

---

## The one that leans towards a change

### 11. alteration-host-of-two-types (Enchantment Alteration) - CONTRADICTS-USER, medium to strong
- **Question:** "Attach target Aura attached to a creature or land to another permanent of that type." Wild Growth is on an animated Treetop Village. Can you move it to a plain Forest?
- **Engine and user (Nov 4):** no. A host that's a creature counts as a creature, the first type named, so the Aura can only move to another creature. In practice Wild Growth then can't move, unless there's another land creature.
- **Evidence for letting the caster use either type:**
  - CR 205.2b, not cited in the entry: "Some objects have more than one card type (for example, an artifact creature). Such objects satisfy the criteria for any effect that applies to any of their card types."
  - The older card text, quoted in NG threads of 2000 and 2002 (WQBqXJYIbGI): "Move target enchantment from one creature to another or from one land to another." For a land creature both halves work.
  - A sister card's wording went the same way. Legerdemain once said "target permanent of the same type"; it now says "that shares one of those types with it". Gauntlets of Chaos also says "shares one of those types with it".
  - Wizards' rulings always let such an object count as any of its types. Aminatou's Augury ("a spell of that type"), 2018-07-13: "If a nonland card has multiple types, such as an artifact creature, you may cast it as either of those types." Storage Matrix, 2005-08-01: "Permanents with multiple types untap if any of their types is chosen." Also Cataclysm, Atraxa, Grand Unifier, Tragic Arrogance and others. I found none that picks the first type named.
  - Forge and XMage both allow either type.
- **For the decision:** only the simplest reading of "that type" as one type.
- **Searched:** CI, forum, NG, NTR, Wizards' articles, web. Nobody answers it for a land creature by name.
- **Verdict: LEAN-SWITCH, medium to strong.** The caster would choose another creature or another land that the Aura can enchant.
- **What would change:** `crates/mtg-engine/src/oracle/patterns/attach_moves.rs` (`to_another_permanent_of_that_type` now picks one branch by whether the host is a creature) and the test `enchantment_alteration_treats_a_land_creature_host_as_a_creature`.

---

## Kept, but not certain

### 15. mdfc-back-face-up-enters-transformed - CONTRADICTS-USER, medium
- **Question:** Corruption of Towashi draws when "a permanent you control enters transformed". You play the back-face land of a modal double-faced card. Do you draw?
- **Engine and user (Nov 5):** yes. The entry calls the 2023 ruling against it outdated and says there is "no post-update ruling on it".
- **Against:** Gatherer still says no today (read Dec 23, 2026, https://gatherer.wizards.com/MOM/en-us/53/corruption-of-towashi): "Only a double-faced permanent can enter the battlefield "transformed," ... modal double-faced permanents can't enter transformed, even if they enter with their back faces up." And its opening words were edited in December 2025, after the rules change, with the rest left standing. So the entry's "no post-update ruling" needs correcting.
- **For the user:**
  - CR 701.27h: a transformed permanent is "a double-faced permanent on the battlefield with its back face up", with no exception for modal ones since September 2025.
  - The Spider-Man rulings (2025-09-19) contradict the same sentence: put onto the battlefield transformed, a modal card "will enter transformed if its back face has a permanent type."
  - NTR, Dec 17, 2025 (https://blogs.magicjudges.org/nametherule/december-2025-uub/), names the edit as one of wording only: other changes "were not applied to existing rulings. For example, many rulings still state that modal double-faced cards cannot transform or enter transformed."
  - Forge and XMage both count a modal card that enters back face up as transformed.
- CI 3987 (Apr 17, 2023) says you don't draw, but under the old rule.
- **Verdict: LEAN-KEEP, medium.** The rules text favors the decision, but an official page still says otherwise, and the user should know that.

### 26. exactly-n-cards-are-n-or-none - CONTRADICTS-USER, weak (a judge blog)
- **Question:** Burning-Rune Demon searches for "exactly two cards" with different names. Your library has only one other name. Do you get that one card, or nothing?
- **Engine and user (Nov 19):** nothing. "Exactly N" is N or none.
- **For, official and new:** Wizards used the word this way on purpose in 2026.
  - Spry and Mighty first said "Choose two creatures you control", and the Lorwyn Eclipsed Release Notes took that to mean as many as you can. With one creature, "you'll choose that creature. X will be 0, but the chosen creature will still get trample."
  - The Secrets of Strixhaven Update Bulletin (Eric Levine, Apr 15, 2026, https://magic.wizards.com/en/news/announcements/secrets-of-strixhaven-update-bulletin) then added "exactly": "With the updated wording, if you can't choose exactly two creatures you control, the spell just won't do anything."
- **Against:** NTR, Mar 19, 2026 (…/uub-tmt/), on Turtles Forever itself: "whether the player is instructed to search for "four" cards, "up to four" cards, or "exactly four" cards, they can always choose to find less than four cards" (CR 701.23b). On Aug 20, 2026 (…/uub-sos/) it also calls Levine's change nonfunctional, by CR 609.3.
- The bulletin is about choosing, not searching. No official word on Turtles Forever, Burning-Rune Demon or Extrapolate the Impossible with too few cards.
- **Verdict: LEAN-KEEP, medium to good.** The one official statement on what "exactly" does agrees with the user.

### 2. until-another-per-ability-instance (decided in review)
- **Question:** Myr Welder has the ability of two different Unstable Amulets ("You may play it until you exile another card with this artifact"). Does using one end the other's permission?
- **Engine:** no, each instance only ends its own.
- **Evidence:** CI 3214, Jan 27, 2020, Charlotte Sable, on Furious Rise: "if you haven't exiled another card with that same Furious Rise". That tells two permanents apart, not two abilities on one. CR 607.5 and Mairsil's rulings point the same way.
- **Searched:** CI, forum, the rulings of all five cards, web. Nothing on two instances.
- **Verdict: LEAN-KEEP, good.**

### 6. first-turn-skips-one-draw-step
- **Question:** You go first and get an extra beginning phase on turn one (Shadow of the Second Sun). Do you draw in it?
- **Engine and user (Nov 19):** yes; only the turn's first draw step is skipped.
- **For:** when a turn has several combat phases, CR 506.8d ties a limit to "the stated point of the first combat phase", the same way of counting. RulesGuru question 1718 says players "skip their first draw step". One hobby engine decided the same; another left it open (both search).
- **Searched:** CI, forum, every ruling on extra or skipped draw steps, Wizards' articles, web. No direct answer.
- **Verdict: LEAN-KEEP, medium.**

---

## Settled for the engine

**1. reveal-as-drawn-for-each-ability.** You control Primitive Etchings and Inquisitor Eisenhorn. Does a card revealed for one count for the other? Engine: only if you also choose to reveal it for Eisenhorn.
CI 3902, Dec 19, 2022, Carsten Haese, on Kefnet with a miracle card: "you choose for each effect whether to use it." CI 2487, Oct 30, 2017, Callum Milne, on Etchings with Rowen: "Exactly the same as if the other weren't around".
SETTLED-KEEP: direct answers for two different cards together; the entry had found none.

**3. next-adapt-effects-all-used-by-that-adapt.** Two Biomancer's Familiar abilities on one creature: does its next adapt use up both? Engine: yes.
Official rulings on several "next" effects: Scout's Warning, 2013-04-15, "they'll all apply to the very next creature spell you cast"; Savage Summoning, 2013-07-01, the same. Prevention effects do wait their turn (Dazzling Reflection, 2016-01-22), but this isn't one, as Eli Shiffrin explains for "next untap step" effects in CI 1499 (Jan 19, 2015).
SETTLED-KEEP. It also backs the user's Nov 4 decision on "the next time" die rolls.

**4. state-trigger-for-each-object.** Two creatures reach four fuse counters at once: does Bomb Squad trigger once or twice? Engine: once for each creature.
DeLaney, Nov 4, 2001, NG x-iWsBBVjO4: it "can't trigger -again- for that same creature while one 'use' of that ability is still on the stack."
SETTLED-KEEP: "for that same creature" is the engine's reading.

**5. with-this-ability-is-this-objects-ability.** Does one Kodama of the East Tree trigger for what another Kodama put there? Engine: yes.
CI 3420, Nov 16, 2020, Justin Hovdenes: a Kodama and a Sakashima copying it each trigger for the other's permanents, so one Relentless Rats lets you put all the others from your hand onto the battlefield.
SETTLED-KEEP: an exact answer.

**7. outside-the-game-is-the-sideboard.** Engine policy. The Magic Tournament Rules (Feb 27, 2026) agree: "In tournament play, these are cards in that player's sideboard." SETTLED-KEEP.
One addition: rulings since 2021 (Wish; North Wind Avatar, 2026-01-27; Extrapolate the Impossible, 2026-08-21) count "an arbitrary number of basic lands" as part of a Limited sideboard.

**8. looked-at-hand-card-stays-seen** (user, Nov 4) and **9. looked-at-face-down-permanent-stays-seen** (user, Nov 20). What a player's screen shows; no rule reads it. SETTLED-KEEP, both.

**10. the-token-another-ability-created.** Dance of Many's "the token" is the one its own ability made. Its rulings say so in as many words. SETTLED-KEEP.

**12. ice-cauldron-last-exiled** (user, Nov 5). A charge counter comes from Coretapper: does the Cauldron still remember the last card? Engine: yes.
CI 157, Jan 7, 2008, Ted Dickinson, on that very play, about the mana: the Cauldron "simply "remembers" what mana was last used to pay the activation cost of its first ability", "even if the charge counter was created by some other ability."
SETTLED-KEEP: the memory isn't tied to the counter.

**13. cyclopean-tomb-land-choice** (user, Nov 5). Policy for which land loses its counters. Nothing new found. SETTLED-KEEP.

**14. library-in-any-order-arranged-by-instructing-player** (user, Nov 4). Misinformation puts cards on an opponent's library "in any order". Who orders them? Engine: you do.
DeLaney, "[WotC] February Rulings from the Rules Team", Feb 19, 2000, NG Jfl3Fg7DKkY: "if a spell -says- to put cards on someone else's library "in any order", you choose that order. This rule's just for the default case".
SETTLED-KEEP: an official statement of the exact rule, and it confirms the user.

**16. attach-as-it-transforms-to-a-legal-player.** Curse of Leeches transforms: may you attach it to a player it can't enchant, so as to lose it? Engine: no, only legal players are offered.
CR 303.4k, for an Aura turned face up in place, the closest rule: "they must choose a legal object or player". Inventory Management, 2024-03-08: "You can't try to attach an Aura or Equipment to a creature if that Aura or Equipment can't legally be attached to it." With no legal choice it stays unattached and is lost (Fumble, 2018-06-08).
SETTLED-KEEP. These are better support than the entry's 303.4f.

**17. self-shuffle-gone-library-still-shuffled** (user, Nov 5). Blitz Hellion has left when its trigger resolves: is the library shuffled? Engine: yes (CR 701.24c).
Matt Tabak's Magic Origins bulletin (2015-07-16, mirror) checked: "you shuffle even if no cards are being added to your library."
SETTLED-KEEP: the 2009 ruling is older than the change.

**18. each-player-exiled-this-way** (user, Nov 4). Wheel of Potential: which are the "cards you own exiled this way"? Engine: yours, among all the cards every player exiled.
The two readings can't differ in play: a hand only ever holds its owner's cards (CR 400.3). Triple Triad (2025) uses the same words the engine's way, and Forge and XMage agree.
SETTLED-KEEP. The entry's case of another player exiling your card from their hand can't happen.

**19. chosen-card-power-after-leaving** (user, Nov 4). Close Encounter's chosen card leaves exile first: what power? Engine: its last power in exile.
Titan's Presence (2015-08-25) and Calamity of the Titans (2023-07-28) say the same of a card revealed from hand: "as it last existed in your hand". CR 608.2h.
SETTLED-KEEP: confirms the user.

**20. guff-players-who-controlled.** Guff Rewrites History, but your targeted permanent became illegal: do you still get a free spell? Engine: no.
CI 4404, Jun 2, 2025, Justin Hovdenes: "your permanent being targeted is no longer legal when it resolves, you won't get the free random non-land spell."
SETTLED-KEEP.

**21. cost-moved-source-found-only-by-own-cost** (user, Nov 5). Arcbound Ravager sacrifices itself: does the counter go on the card in the graveyard? Engine: no.
CI 1551, Mar 9, 2015, Callum Milne: "you can't put counters on something that's not there"; CI 2443 (2017) agrees. A judge article of May 22, 2015, on Ghost Council: "Since it's in the graveyard, it will not be exiled" (https://blogs.magicjudges.org/articles/2015/05/22/modern-rules-problems-going-through-modern-masters-2015/). CI 1185 (2014) confirms the other half, Rescue from the Underworld finding the sacrificed card.
SETTLED-KEEP: confirms the user.

**22. rimescale-dragon-creatures-only** (user, Nov 5). Does a noncreature permanent with an ice counter untap? Engine: yes.
CI 78, Jul 10, 2006, Tom Fowler, days before release: the Dragon "will prevent any creature with an ice counter on it from untapping, regardless of how that creature got an ice counter."
SETTLED-KEEP: a judge at the time read it as creatures only.

**23. limited-free-basics-have-a-basic-land-type** (user, Nov 5). Can a Limited deck add Wastes or snow lands freely? Engine: no.
Magic Tournament Rules 7.2 (effective Feb 27, 2026, https://media.wizards.com/ContentResources/WPN/MTG_MTR_2026_Feb27_EN.pdf), now read directly: "They may not add additional snow basic land cards (e.g., Snow-Covered Forest, etc) or Wastes basic land cards, even in formats in which they are legal."
SETTLED-KEEP: confirms the user.

**24. face-down-instant-or-sorcery-stays-face-down.** Three CR rules and two cards' rulings all say so. SETTLED-KEEP.

**25. exiled-card-power-as-it-last-existed-in-the-graveyard** (user, Nov 9). Tarmogoyf exiled to Dread Defiler: which power? Engine: its power in the graveyard.
Beyond the rulings in the entry, those of Varolz, Morgue Burst, Boneyard Mycodrax, Dodgy Jalopy, Corpse Explosion and Soul Separator say the same.
SETTLED-KEEP: confirms the user.

**27. unrevealed-top-card-grants-no-abilities** (user, Nov 20). While you cast the top card, does Skill Borrower have the hidden next card's abilities? Engine: no.
Conspicuous Snoop, 2020-06-23, same wording: "While the top card isn't revealed, Conspicuous Snoop doesn't have any abilities of that card." On Skill Borrower by name, Kitachewsky, NetRep, Dec 12, 2013 (forum 7236): once the top card "ceases to be revealed for any period of time", it later has "a brand new ability". CI 1144 (Dec 23, 2013) and CI 4027 (Jun 12, 2023) agree.
SETTLED-KEEP: confirms the user, and matches the Dec 23 answer on row 41.

**28. shuffle-into-owners-library-by-the-instructions-player.** An opponent casts your Green Sun's Zenith: who shuffles it into your library? Engine: they do.
Its ruling: "That opponent then shuffles Green Sun's Zenith into your library." CR 721.3d says the same for Omens. CI 4383 (Apr 14, 2025, Nathan Long) is consistent.
SETTLED-KEEP.

**29. put-onto-the-battlefield-flipped-any-card.** A Clone of Homura dies and returns "flipped". Is the Clone flipped? Engine: yes.
CI 46, Nov 28, 2005, Thijs van Ommen, on that exact play: "the Clone will also be in play flipped", and copying a creature without a flip half, "the fact that the Clone is flipped will have no effect on the game." CI 19 (May 30, 2005, Eli Shiffrin) says the same of Sakashima.
SETTLED-KEEP: an exact answer.

---

## Engine notes

- **Likely bug (11):** Enchantment Alteration can't move a land Aura from an animated land to a plain land.
- **Gap (7):** in a Limited game, a player's cards outside the game should include any number of Plains, Islands, Swamps, Mountains and Forests, by the rulings above and Tournament Rules 7.2 ("to their deck and sideboard"). The engine has only the cards set up as a sideboard.
- **Entries to correct or strengthen:** 15 (Gatherer's ruling was edited after the change and still says no); 11 (add CR 205.2b and the old text); 26 (add the 2026 bulletin, the release note before it, CR 701.23j and the judge blog); 18 (the disputed case can't happen); 16 (add CR 303.4k); 23 (the Tournament Rules are now read directly); 14 (add the Rules Team post); 1 and 3 (direct answers found).

## What couldn't be read
- Stack Exchange's API refused this address for the day, so it was searched only through the web search.
- mtgsalvation.com and Reddit: only what a search shows, marked (search).
