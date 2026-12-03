# Route icons in the quest log

Each quest in the quest log and the objective tracker shows an icon and a short word after its title. They tell you
where the quest stands against your route. The hover says why. The switch is "Route icons in the quest log" on the
"My features" page (`fork.questPath`, `docs/FORK-FLAGS.md`).

## The five states

| Icon | Word | Meaning |
|---|---|---|
| check | on route | The route hands the quest in, now or at a later step. A later pick-up that needs it first also counts. |
| arrow | later | A later guide, or another open tab's route, hands it in. Keep carrying it. |
| dungeon | dungeon | Only a dungeon run uses it. The route skips dungeons unless you run one. |
| ring | off route | The route does not hand it in. It can still pay well, and the hover says how much. |
| skip | skip | The route does not hand it in and it is not worth it: grey for you, a rare drop, or low XP for the walk. |

The word is dropped when the title has no room for it. The icon alone stays. The hover always gives the whole answer.

The hover has four parts: the state, the reason, the "New in Forever" line when the quest has it, and the five icons as a
legend.

## Rules

- The route decides "on route", "later" and "dungeon". `RoutePlan.GetTurnIn` gives the answer. A step behind a `when
  dungeon` answer the route holds back counts as "dungeon".
- A quest the route leaves out is "dungeon" if it belongs to a dungeon (`Dungeons.QuestMark`). If not, it is "skip" when it is grey
  or `RoutePlan.Worth` calls it a rare drop or low XP. Else it is "off route". `RoutePlan.Verdict` holds this grouping
  (skip, off, dungeon, keep): the Quest Room lists its groups under headings in that order, and the icons read the same call.
- A quest that `Core/FollowUps.lua` took (the follow-up of a hand-in, which no guide takes) is left out as "followup", not
  "unplanned". Its hover and its Quest Room row say that it was a follow-up, so the chat line that said it was taken and the
  list never disagree.
- `RoutePlan.LeftOut` is the one rule for "the route leaves it out". The Quest Room and the icons both read it, so they
  always agree.
- A change of route only ever gives "off route". "Skip" depends on the quest alone, and a level only goes up. A reroute
  and its Back button never flip a verdict.
- If the route cannot say (no guide, a guide still loading, a route choice ahead), the quest shows nothing.
- Autopilot does not change the icons. A quest that Autopilot defers is still on the route.
- Nothing is abandoned by an icon. The Quest Room offers the abandon button.

## Code

- `Quests/QuestPath.lua`: the state rule, the words and the hover text. No drawing.
- `Quests/QuestPathMarks.lua`: the quest log and tracker titles and the hover.
- `Plan.LeftOut` in `Core/RoutePlan.lua`: shared with `Plan.Unneeded`.
- `QuestPath.Owns` is read in `Quests/QuestGuides.lua` and `Quests/KeptFor.lua`. The older guide mark and the "kept
  for" text stay away from a log or tracker title the icon covers.
- Tests: `tests/quest-path.test.js`.
