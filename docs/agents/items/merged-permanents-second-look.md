# merged-permanents-second-look: check the merge of two designs for merged and melded permanents

WHY: engine-fixes-dec23-6 (4316dda91) and cards7-trek (5cc31d5b1) both built "find every card of a merged or melded permanent" (713.8c, 731.3c). The designs didn't combine, so the merge 6c6911c57 kept cards7-trek's: instructions store
each card and note which were one permanent (`merge::found_moved`, `count_moved`). It removed engine-fixes-dec23-6's, which expanded variables as they are read (`merge::found_in_variable`, `left_before`, `picked_some`, `note_left`, `note_moved`, `first_of_each`, `Ctx::left_as_one`, `Window::objects`).
All tests of both passed after it, but the deeper checks ran only before it.

DO (effort max; a session that worked on neither item):
1. Read both items' diffs and the merge. For every case engine-fixes-dec23-6 fixed ("Melded and merged permanents" in its yield row, and its tests in tests/cr/engine_fixes_dec23_6*.rs), check that the kept design covers the general case, not just the test's card. The cards it named: Specter of
   Mortality, Scroll Rack, Undying Evil, Banisher Priest, Cosmic Intervention, Faith's Reward, Endless Whispers, Tawnos's Coffin, God-Eternal Bontu.
2. Repeat on today's code: the sweeps of permanents merged in either order, faults put into `merge.rs` and what calls it, and the whole-pool comparison of compiled forms.
3. Borg Queen, Perfection Manifest dropped to round-trip ("slow": two Queens and the legend rule, a loop the loop watch doesn't see). Confirm on the code before cards7-trek whether it's older. Loop recognition itself is set aside by the user: change nothing there.
4. Solstice Revelations and Bre of Clan Stoutarm: "if the spell's mana value ..." for split and Adventure cards must judge the spell each face would be (601.3e).
5. DONE by rulings-oct26-4 (Dec 31): layer 1a applies each merge at its timestamp among the copy effects (`merge::merges`), the register has the sources (`merging-adds-to-what-an-earlier-copy-effect-made`: underneath, a Hill Giant with Gemrazer's abilities), and `tests/cr/r731_merging_and_copying.rs` plays both
   examples. One rare case beside it is left in `docs/agents/engine-gaps.md` ("Left by rulings-oct26-4"). What it said: added Dec 31 by the review of engine-fixes-dec25-1 (points 7 and 8): copy effects from before the merge. The merge is a copiable effect with a timestamp of its own (731.2a, 613.2a), so an older copy effect changes only the component it was on; here every layer 1 effect on the permanent goes on applying to the merged permanent
   (`merge::merge` replaces `base`, layer 1a in `layers.rs` starts from it). Gemrazer mutated onto a Clone that copied Hill Giant: the permanent is a Hill Giant without abilities whichever is on top. On top it must be Gemrazer; underneath, a Hill Giant with Gemrazer's abilities, unless "the characteristics of its topmost component" are the Clone
   card's printed ones (look for sources; a register entry). The same on a token copy: Gemrazer on top of Endless Evil's 1/1 copy of Screeching Bat is 1/1 instead of 4/4. (The other way round is right: a copy of a merged permanent, and since Dec 31 a mutating spell's copy with exceptions, Donal's, and a token copy of a merged permanent with a
   double-faced card on top, which isn't double-faced.)
