# Next stop

`ns.NextStop` (`addon/HopHopQuest/Core/NextStop.lua`) ranks places by XP for each minute.
A place is a hub, a zone or a dungeon. The file holds plain numbers: no game calls, no settings read.

## Rank

`NS.Rank(state, places)` returns `{ ranked, top, stay }`.
Each entry holds the place, its XP (percent of a level), its minutes (trip and work), its rate and a reason.
The reasons are `stay`, `leave`, `best`, `near`, `guide`, `level` and `next`.

## Rules

- Finish the hub before leaving it. The top is another place only when its rate is 1.5 times the rate of staying, or more.
- The open guide comes first. While it fits your level, a place in another zone is the top only when its rate is 1.5 times the rate of the best place in the guide's zone, or more. Else the card stays quiet.
- The guide for your level comes first once you are above the open guide's top level (`Places.LevelGuide`). It is the
  guide to go on with (`Engine.SuggestFor`), weighed by its quests left for your level. Only the quests it starts and
  the quests you carry count: a quest it only hands in was given elsewhere. A place in the world is the top
  only when its rate is 1.5 times that guide's rate, or more. The guide itself must clear staying as any place must.
- If nothing is left to do here, any place with a rate beats staying.
- A dungeon is a candidate with a group of 3 or more, or when "Dungeons in my route" is not "Skip them".
- A Hardcore character gets no escort and no quest more than 2 levels above the player.
- A tie goes to the shorter trip, then to the id.

The numbers (1.5, 3 players, 2 levels) are first guesses. The speed test and the in-game test set them.

## The card

`UI/NextStopCard.lua` shows the top place on the guide window's card, with Go and Turn these off.
`Core/NextStopPlaces.lua` builds the places from the Codex, a slice a frame, once for each level.
The look ranks the places every 20 seconds, and each place's trip is a route plan. The plans are made through
`Core/PlanSpread.lua`: one plan a frame, the first pass only finding which are due, and a trip is kept for the player's
50 yards of ground for a minute (`ns.TravelCost`'s `coarse`), so a look from the same spot plans nothing. The card
shows a few frames later than a look that made every plan at once, never at another place.

- A level-range guide must be open, and "Suggest the next stop" (`behavior.nextStop`, on by default) must be on. Autopilot may be on or off.
- The guide's own arrow must be 5 minutes away or more. Nearer, the guide has work here.
- No card while the open guide fits your level and its arrow is in your zone, however far its next goal is.
- The card shows once for each place and level. Never in combat or while HopHopQuest is hidden.
- Go starts a trip to the place's givers (`Nav.StartTrip`). "Back to the guide" ends it. With Autopilot off, the card asks once and moves the arrow only on Go. With Autopilot on, the trip goes by itself and a notice has a Back button.
- The trip visits each giver of the place's quests, nearest first (`Places.Stops`). On arrival a chat line says what to
  pick up. The arrow stays on the giver until its quests are in the log, 90 seconds pass, or you walk off. Then it goes to
  the next giver, and back to the guide after the last one.
- A quest in the log or done does not count toward a place (`Places.Live`), so a card does not return for it.
- Go switches the guide and the route together when the place is in another zone than the open guide's, or the open
  guide is outgrown. Go then opens the guide for your level in the place's zone (`NSC.SwitchTo`), and its own arrow
  leads there. There is no trip. The card names that guide, and says "You have outleveled (guide)" when that is the reason.
- After a switch, the quests left in the old guide come back only on the way: as While-here lines for a finished
  quest's hand-in and an open quest's objective nearby, which the arrow that takes objectives weighs as any other line.
- If the guide for your level is the top and Autopilot is off, the guide window's banner says it, not the card:
  "You are level 29, past this guide's 24 to 27. We suggest (guide)." Jump opens that guide. The close button is Stay,
  and the banner comes back at your next level. With Autopilot on, that guide opens by itself, and Back opens the old
  guide again.
- A zone you do not stand in is a place with the quests of its richest hub, the stops that the trip walks. The card counts
  the same quests, so "N quests" never counts a quest that the trip does not reach. In the zone you stand in, each hub is a place.
- Work is 4 minutes for each quest: the Codex has no times. This is a first guess.
- The Codex has no escort flag, so the Hardcore escort filter does nothing here. The level filter works.

## Dungeons

A dungeon is a place when the maintainer's dungeon list (`Dungeons.List`) has one in range for the character and
`Dungeons.QuestXP` says quests inside are ready to take or in the log. Its XP is those quests, in levels, so kills are not counted:
the number is a floor. A run is 40 minutes of work, a first guess. Rank offers a dungeon only to a group of 3 or more,
or when Guide, Automation, "Dungeons in my route" is not "Skip them". The card then says "Go do (dungeon) now".
The dungeon files are read, not changed.

## Not built yet

- The check against the shipped guides: for each level, the top 2 places contain the zone of the route.
