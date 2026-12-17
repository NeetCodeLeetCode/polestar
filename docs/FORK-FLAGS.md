# My features

Each feature this copy of HopHopQuest adds has one switch. The switches are on the "My features" page of the settings window.
If a switch is off, the game acts as the original HopHopQuest acts. The code is `addon/HopHopQuest/Core/ForkFlags.lua`.

## The page

The page has four sections: "Routing and arrow" (the switches that change the route you drive: Fastest XP, the order of
the next steps, the arrow that takes nearby objectives, the toast and advisor words, the cards, skip slow quests, rare
drops, land speed), "Small fixes, on by default", "Placement" and "Guide window and tools". A switch moves between
sections by its `group` in `Core/ForkFlags.lua`. Its id and its setting do not change.

## Two kinds of switch

- A feature with a setting of its own (`key`): the row on the page is a reference to that setting.
  The feature is off when the setting is off. The code has no hook.
- A feature that always ran: the setting `fork.<id>`, on by default. The code asks `ns.Fork.On("<id>")` and
  keeps the original behavior when it reads false.

## The API

- `ns.Fork.Add{ id, group, label, help, search, order, key?, off?, kind? }` adds a switch.
- `ns.Fork.On(id)` is true when the feature is on. An id nobody added reads on.
- `ns.Fork.StartsOff(id)` is true when the feature is off at its default. The page tags that row "Off by default" (`rowTag` in `HopHopQuest_Options/UI/Options.lua`). No row is listed by hand.
- `needs = "<id>"` in `Add` names a switch that this one waits for. If that switch is off, the page greys the row out and its tooltip says "Turn on <label> first." `ns.Fork.Needs(id)` gives that switch, or nil.
- `ns.Fork.List(group?)` lists the switches in order. `ns.Fork.GROUPS` lists the page's sections.
- `ns.Fork.AllOff()` and `ns.Fork.Defaults()` are the page's two buttons.

## Rule for new features

If you add a feature to this copy, add its switch in the same change.
Add a test that runs the feature with the switch off. Add the setting key to `tests/fixtures/settings/registered-keys.json`
and the page row to `settings-controls.json`.

## The switches

| Id | Feature | Hook |
|---|---|---|
| fastestXp, nextStop, routeAdvice, stepReorder, stepReorderXp, whileHereAim, skipSlow, rareDrops, liminalScroll, hideButtonsWithGuide | Settings that already existed | none |
| handPicked | Include quests picked up by hand (off by default, Settings and Quick settings): Autopilot leaves their work alone unless a guide of the route plans them. Ticking it on asks first (`ns.ConfirmOn`, `W.FlipSetting`) | `OffGuide.Included` (Core/OffGuide.lua), read by `OffGuide.Ignores` |
| routePicks | Vendor, inn and trainer picks that favor the route | `Own.routeFirst` call in `Engine.lua` |
| objectivesFirst | Arrow leads to an open objective before the hand-in | `findWaypoint` |
| followUps | Take the follow-up of the quest just handed in | `enabled` in `Core/FollowUps.lua` |
| guideOrder | HopHopQuest Plus guide: our own guide changes (Core/OwnGuide.lua); today runs of plain steps in a shorter order | `OwnGuide.Apply` (from `RegisterGuide` and `Guides.Steps`) and `OwnGuide.Legs` (from `Guides.Legs`) run each kind; the order kind is `GuideOrder` |
| campOrder | HopHopQuest Plus guide camp picks: a picked goal keeps only the camps that finish its step soonest in the camp sim; the rest become alternatives. Needs guideOrder. A primary camp the camp release leaves is noted in the routing report | `Core/CampOrder.lua` (`CampOrder.Apply`, `CampOrder.NoteDry`), data `Core/CampOrderData.lua` from `tools/camp-order.js` |
| capitalHandins | Hand-ins across a capital in While you are here | `Own.hereDistance` |
| travelShown | A walk to a flight master the arrow does not take reads as not needed | `Own.flyShown` (goalView) |
| passedWork | Work of a quest in the log whose step the route passed comes back on the way | `Own.passedWork`, `Own.leftOutOnWay` (Own.hereCollect, Own.hereFits) |
| questAnswers | At an NPC who asks a quest's question (Test of Lore: Braug Dimspirit, Parqual Fintallas), the one gossip option that names the checked answer is picked while the quest is in the log and not ready to hand in; English clients only, Shift stops it | `Answers.OnGossip` in `QoL/Answers.lua` (GOSSIP_SHOW in `QoL/Toggles.lua`) |
| sharedWork | A line whose item the creatures killed for the guide's open goal also drop costs no work for the units that goal still has, so the arrow takes it at once | `Own.hereCovered`, `Own.liveUnits`, `Own.goalCreatures` (Core/Engine.lua), read by `Own.hereWork` |
| onTheWayToast | The guide window says where the arrow leads while it holds a line off the guide's stop, of any size; a bigger detour also gets a toast with Skip. With this switch or the list's on, the arrow, the map's dotted lines and the clicked or taken row wear the detour color while the arrow leads to an On the way line (`Course.Colour`) | `OnTheWay.Due` (Core/OnTheWay.lua), `Detour.Line` (Core/Detour.lua), `Course.Colour` (Core/Course/Colour.lua), UI/OnTheWayToast.lua, UI/RouteStrip.lua, `Nav.LiveRGB` |
| onTheWayList | The While you're here panel is the On the way list: rows in walking order, each with how the route meets it; with Autopilot on, only the work the route passes | `Own.wayList`, `Own.wayRank`, `Own.waySub`, `Own.wayHides` (Core/Engine.lua), UI/OnTheWayList.lua |
| betterWay | The toast for work on the way and the Next stop card say what the guide says, the better way with its next stops, and why | `Core/Advice.lua` (UI/OnTheWayToast.lua, UI/NextStopCard.lua `NSC.Model`) |
| campRelease | A camp fought at with no progress on the step for 2 minutes (3 kills over the best drop chance, longer for rare drops) lets go to a fresh camp of the goal within 400 yd; the routing report says why | `Own.campDry`, `Own.campRelease`, `Own.releaseSeconds`, `Own.stepSign` (Core/Engine.lua), `Spots.repick` with `"dry"` |
| landSpeed | The travel planner times its walks at the speed the player keeps on land; straight lines count at most 40% faster | `Nav/LandSpeed.lua` (Nav/Travel.lua `Travel.LandSpeeds`, `p.land` in `Nav.PlanRoute`) |
| holdOnFlights | Hold route suggestions during a flight: the Next stop card, Route advice and the toast for work on the way wait until a look after the landing | `FlightHold.Aloft` and `FlightHold.OnLanding` (Core/FlightHold.lua), called from `OnTheWay.Due`, `NSC.Look`, `RAC.Look` |
| holdWhenBusy | Hold route suggestions while you cannot act: the Next stop card, the first-login card, Route advice and the dungeon heads-up (with its offer) wait while you are dead, in an instance, on a timed quest, escorting, or casting a Hearthstone | `Busy.Why` (Core/Busy.lua), called from `NSC.Look`, `RC.Look`, `RAC.Look`, `DT.Check`; `Engine.Blocked` is one line in Engine.lua |
| deathskipCap | Deathskips stop at level 10 | `Own.deathskips` |
| placementHistory | Start guides where your finished quests leave off, quests skipped earlier | `place`, `Own.applyEarlier`, `Engine.SkippedEarlier` |
| placeWhilePlaying | Place again on a new zone or a tab return | `Own.placeIfMoved` |
| placementTools | Placement line with Undo, Sync with my quests | `Own.notePlacement`, `Own.placementUndone`, the menu row, two commands |
| prereqHandoff | Open the earlier guide at the first step you can start | `Engine.OpenFreshSource` |
| firstLoginPick | Start where the quest log is, with the first-login card | `Engine.StartingGuide` |
| resetEverything | Reset everything | `Engine.ResetProgress`, the menu row |
| routingReport | Copy routing report | the menu row, `/hophopquest routing`, the Course decision log, the guide, step and arrow change logs (`Core/GuideLog.lua`), `Course.Stats` |
| sessionLog | Session log, off by default: a play session's timeline and routing reports in a saved file of its own (`docs/SESSION-LOG.md`). It needs routingReport. | `UI/RoutingReportSession.lua` loads the folder `HopHopQuest_SessionLog`, which listens to `ROUTING_LOGGED` |
| courseClaims | Only one feature moves the arrow at a time | `Own.move` in `Engine.lua` |
| liveOrder | The next goals of the guide in the order that pays XP soonest, built from the character as it is now | `Own.liveOn` in `Own.orderFill` and `Own.orderPoll`, `Core/Course/Solve.lua` |
| setupPage | The setup page of Install: Autopilot, Free mode, Custom, and the layout page (`docs/SETUP-PAGE.md`) | `pageList` in `UI/Welcome.lua` through `WEL.Kit.Pages`, `UI/WelcomeSetup.lua`, `UI/WelcomeLayout.lua` |
| menuGroups | Short guide menu: the rows used while questing in view, the rest on one More page | `GF.GroupMenu` in `UI/GuideMenuGroups.lua`, called from `UI/GuideFrameMenu.lua` |
| killMark | The quest marker (a sword or bag by default; shape and colour from Questing) with the count beside the cursor (or the crosshair in mouselook) on a quest kill target; on by default (a raid marker is protected for addon code) | `Quests/KillMark.lua` |
| killPing | A quiet ping, with a pulse of the marker, once per quest kill target the aim lands on; at most once a second, never in a fight | `Quests/KillMark.lua` |
| plateLoud | The marker on a quest mob's nameplate grows and, each by its own setting (`qol.markGlow`, `qol.markPulse`, `qol.markFrame`), glows, pulses and gets a frame round the bar in the marker colour; it follows `qol.nameplateIcons`, now on by default | `Quests/PlateLoud.lua`, called from `place` in `Quests/Tooltips.lua` |
| plateRange | Enemy nameplates on and at the longest range the game gives, for the quest markers; on by default; lends the player's two CVars and puts them back | `Quests/PlateRange.lua` |
| noteHover | Hover on a step note the guide window cut short shows the whole note and says a click keeps it open; a whole note shows nothing | `GF.NoteTip` in `UI/GuideFrameLayout.lua`, called from the tip's OnEnter in `UI/GuideFrame.lua` |
| dragAnywhere | A press and drag on a tab, the blank of the guide window or an Atlas card moves the window; a locked window says so when you try to drag it (a plain click shows nothing); the XP pace row moves it too; a tab click still switches | `GF.DragZone` in `UI/GuideFrameWindow.lua`, called by the tabs (`UI/GuideFrameTabs.lua`, `UI/TabStyles/TabStyles.lua`), the window frame (`UI/GuideFrame.lua`) and Atlas's card backings (`HopHopQuest_Skins/Layouts/Atlas/Atlas.lua`) |
| questPath | Route icons in the quest log and the tracker: on route, later, dungeon, off route, skip (`docs/QUEST-PATH.md`) | `Quests/QuestPathMarks.lua`; `QuestPath.Owns` in `Quests/KeptFor.lua` and `Quests/QuestGuides.lua` |
| spellVerdict | The new spells card has an OK button and a Train now or Wait line, from your money, the guide's next training stop and the nearest class trainer | `UI/SpellVerdict.lua`, called from `SC.LevelModel` in `UI/SpellCards.lua` |
| cozyBag | One card at level 27 for a Horde character that recommends the Cozy Sleeping Bag chain (3% XP for the rest of the leveling), with Ask me later at 30, 33 and 36 and Never ask me again | `UI/CozyBagOffer.lua` |
| automationClash | One card, once for each addon, when Leatrix Plus Automate quests is on while HopHopQuest's auto-accept or auto-turn-in is on; offers to open Leatrix Plus, turn off HopHopQuest's, or keep both | `Core/OtherAutomation.lua`, `UI/AutomationClash.lua` |
| addonLog | The addon log: which other addons the addon found, how it works beside each, and every call or hook into another addon that failed, in the routing report and the session log (`docs/ADDON-LOG.md`) | `Core/AddonLog.lua`, `UI/RoutingReportAddons.lua` |
| questItemCleanup | A list of the leftover quest items in the bags (the rule the red border reads, `Q.IsObsoleteQuestItem`): the guide window's menu row "Clean up quest items (N)" and `/hophopquest questitems` open it; each row has its own Delete button, and deleting asks twice (first press arms it for 5 seconds). Nothing is deleted on its own | `Q.PressLeftover` (Quests/QuestLeftovers.lua), `UI.ShowQuestItemRoom`, `UI.QuestItemCount` (UI/QuestItemRoom.lua) |
| bankWarn | A row line and one notice when the live step or one of the next three needs an item that is in your bank and not in your bags (`docs/BANK-WARN.md`) | `BankWarn.Line` in `UI.GoalSubline` (`UI/UI.lua`); `Core/BankWarn.lua` |
| partyOldName | Party sync reads and answers party members who still run the addon under its old name (the old prefix, `PartyWire.LEGACY`), besides HopHopQuest | `PartyWire.Reads`, `PartyWire.Prefixes` (`Quests/PartyWire.lua`), read by `Quests/Party.lua` |
| minimapGoalAreas | The faint map areas of the step's other goals also shade the minimap (marks of exact places stay on the world map) | `updateAreas` in `Nav/Layers.lua`; `worldOnly` in `Nav/Pins.lua` |
| partyOneRoute | With a party member nearby whose progress party sync has, the planners keep to what the party shares: the step reorder shows the guide's own order, the arrow takes only lines of quests a member nearby has (and pick-ups), and Next stop asks before a trip or a guide switch even with Autopilot | `PartyRoute.Together`, `PartyRoute.Shares` (`Quests/PartyRoute.lua`), read by `Own.orderPoll`, `Own.partyShares` (Core/Engine.lua) and `NSC.PartyAsks` (UI/NextStopCard.lua) |
| partyLink | The party plays one guide: a yes to a member's Sync to my guide, or Join on the party line, makes your guide follow theirs (`CharState().partyFollow`). Their next guide opens in yours at their step, never in a fight, dead or on a flight; a guide picked by hand holds until theirs changes; their Sync to my guide moves you with no prompt. Every sync move passes steps for the party (`Engine.SkipUpTo` with `"party"`, `Own.markPassed`), never as the player's own skips, so their work comes back on the way. The party line offers Sync party, Join or Catch up when a member is on another guide or 3 steps apart | `PartyLink.Action`, `PartyLink.Takes`, `PartyLink.Look` (`Quests/PartyLink.lua`), read by `Party.AcceptSync`, `Party.RequestSync` and `Party.SyncPrompt` (Quests/Party.lua) and `GF.UpdateParty` (UI/GuideFrameStatus.lua) |
| bestSettings | The Best settings row on the page: Autopilot on and every lever of `FX.LEVERS` in force, in one click (`docs/FASTEST-XP.md`) | `FX.Best` (Core/FastestXP.lua), the row in `HopHopQuest_Options/UI/ForkFeatures.lua` |
| worthIt | Each Still to do row says if the trip back pays more than the route ahead; a row not worth the trip stays hidden until it pays | `Own.tripWorth`, `UI.StillVerdict`, `UI.StillHush.Shows` |
| campPick | The arrow weighs the mobs each camp holds against the walk there, so it takes a larger camp a little farther away over a small near one | `Spots.campUnits` in `Engine.lua` |
| campNearestFirst | In a step with several goals at one camp, the arrow leads to the nearest goal; off takes the maintainer's rule that leads to single items and mobs first (#5933) | `Own.pointFields` in `Engine.lua` |
| dungeonOffer | The dungeon card keeps your answer per dungeon (Pick up the quests, Not this one, Ask me later); Install asks whether to offer dungeons at all | `UI.DungeonOffer.On` in `UI/DungeonOffer.lua`, the Next stop card |
