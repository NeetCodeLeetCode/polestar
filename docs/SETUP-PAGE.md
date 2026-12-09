# Setup page

The setup page is a page of the Install window (`addon/HopHopQuest/UI/WelcomeSetup.lua`).
It has three choices. The switch `fork.setupPage` (My features) turns the page off.

## The choices

- Recommended: Autopilot on. `docs/FASTEST-XP.md` lists the settings it writes and how it puts them back.
- Customize: Autopilot on, and a second page with seven rows. Each row writes the real setting.
- Power user: Autopilot off. If Autopilot was on, it puts the old values back.

The choice in use comes from the settings. If Autopilot is off, it is Power user.
If Autopilot is on and reads "customized", or you picked Customize, it is Customize. Else it is Recommended.

## Skip install and use best settings

The footer's left button reads "Skip install and use best settings" in the first Install of an account, on every page.
Any close of Install ends that, so Install opened again keeps the plain "Skip install", which changes nothing.
The line under each page says which one the button does (`WEL.KeepText` in `UI/Welcome.lua`), so the line never contradicts the button.
The switch `fork.setupPage` turns it off with the page.

- It picks Autopilot through `FX.Best` (the Best settings button of My features), so the lever table stays in `FX.LEVERS`.
  The quiet helpers come with the pick, as for the Autopilot card.
- It skips the other pages and ends Install, then opens the guide for the character, as the last page does with Start guide.
- It leaves the layout and the answers the skipped pages ask (group quests, dungeons and so on) at their defaults.
  Each stays in Settings. A dungeon offer still asks when it comes up.
- After a pick of Free mode, it turns Free mode off and Free mode does not start.
- Escape closes Install and changes nothing.
- The code is `WS.UseBest` and `WS.SkipDue` in `UI/WelcomeSetup.lua`. `UI/Welcome.lua` reads them through `WEL.Kit.SkipBest`.

## The starting look

A new account starts on the Aurora skin (`UI/NewAccountSkin.lua`). It writes `ui.skin` once, when the account is new.
An account HopHopQuest knew before keeps its look. A pick in Settings or Install replaces it. Without the skin installed the house style draws.

## The quiet helpers

A pick of the Autopilot mode also turns on a helper that shows more where the player looks already. It is not a popup. The nameplate skulls (`qol.nameplateIcons`) are on by default, and Autopilot adds their loud look and enemy plate range through its levers (`FX.LEVERS`).

| Setting | What it shows |
|---|---|
| `qol.questDropChance` | How often a mob drops the quest item, on its tooltip |

- A helper turns on only if it has its default (off). A helper the player turned on stays as it is.
- `HopHopQuestDB.setupHelpers` holds the settings the pick turned on. A later pick of Free mode puts those back. Custom changes nothing.
- An account that picked a mode before the helpers came reads `"kept"`: a pick of Autopilot never writes the helpers there.
- The list is `WS.HELPERS` in `UI/WelcomeSetup.lua`. The Quests page of Settings still turns each one off.

## The rows of Customize

| Row | Settings |
|---|---|
| Accept and turn in quests for me | autoAccept, autoTurnin |
| Skip grey and slow quests | skipGrey, skipSlow |
| Let the arrow take nearby objectives | whileHereAim |
| Put my next steps in the best order | stepReorder, stepReorderXp |
| Suggest where to go next | nextStop |
| Route advice cards | routeAdvice |
| Hide quests that start from a rare drop | rareDrops (hide or optional) |

## When it shows

- Install is the only place that shows the page. It is page 2, in the first Install of an account and in every Install opened again.
- A new account: when the page shows, Recommended is set. A pick of another card changes it.
- Install opened again marks the mode in use and changes nothing until the player picks.
- No other window shows the page alone. After the rename every account starts fresh, so every player meets Install on the first login.
- The account keeps `HopHopQuestDB.setupChoice` (the last pick).

## The hook in Welcome.lua

`UI/Welcome.lua` gives the page list and the choice blocks in `WEL.Kit`.
`tests/addontest/ui-welcome.rs` takes the two setup pages out of the list, so it tests the maintainer's pages as before.
`ui-welcome-setup.rs` tests the setup pages.

## The layout page

The layout page comes right before the look page (`addon/HopHopQuest/UI/WelcomeLayout.lua`), so the two choices about looks sit together. It has one card for each layout.
The switch `fork.setupPage` turns it off with the setup page.

- Standard is first and in use by default. It puts the On the way block under the step.
- Atlas follows when its addon is installed. It puts the On the way card on top, with a compact guide below.
- Each card shows the real guide window in that layout with two On the way rows. `UI.DrawLayoutCard` draws it.
  The Presets row of Settings, Guide window uses the same drawing code.
- A click writes `ui.layout` through `Theme.SetLayout`. A right-click puts Standard back.
- The page shows only in the full Install, and only while a layout besides Standard is installed.
- Later, the layout is in Settings, Guide window, Presets.
- While the page shows, the look page leaves out its own "Guide window layout" group.

## One flow

Install has one look and one order. The pages are: welcome, mode, the Custom rows (only after a pick of Custom), questing, targeting, groups, route, layout, look, finish.

- The footer keeps its places. Skip install is on the left. Back sits left of the main button on every page, the last page included.
- The first page and the last page have the bigger hero. Every other page has the compact hero.
- The window takes the height of its tallest page, so it never changes size from page to page.
- The questing page holds the row "Hide the game's quest tracker". It is the setting `qol.hideQuestTracker`, on by default.
  The Best settings button turns it on again once (`FX.BEST_ON`). Off gives the game's tracker back.
