# Bank warning

An item that the guide needs in the bags can sit in the bank. A `collect`, `use` or item-start `accept` goal counts the bags only. The bank never counts, because a hand-in takes the item from the bags. A banked item leaves the step open, and the arrow leads to a second farm.

The switch "Warn about quest items left in the bank" (My features, `fork.bankWarn`, on by default) says so. The code is `addon/HopHopQuest/Core/BankWarn.lua`.

## What it checks

- The window is the live step and the next three steps that apply and are not passed (`BankWarn.Window`).
- A goal counts when its kind is `collect`, `use` or `accept` with an item, the goal is open, the bags hold less than it needs, and the bank holds some (`BankWarn.Hit`).
- Profession materials already have "Take … from your bank" (`Core/Materials.lua`). A goal that carries a `materials` view is left out.
- A `deposit` goal in the window puts the item in the bank on purpose. That item is left out.

## The bank count

The bank reports its count while it is open. Away from the bank, the count is the one taken at the last visit (`BANKFRAME_OPENED`, `PLAYERBANKSLOTS_CHANGED`, `BANKFRAME_CLOSED`) for the items the active guide asks for. Before the first visit, it is what the client reports (`Compat.GetItemCount(item, true)` less the bags).

## What shows

- A row line: "2 in your bank: take it out first" at the end of the goal's line in the guide window (`UI.GoalSubline`).
- One notice at the top of the screen (`Nav/Alerts.lua`, `ShowNotice`): "Take it out of your bank", with the first item and the count of the rest. It stays 12 seconds.

The notice shows once per item. The item is told again only after the bank held none of it and holds some again.

The notice waits (`Busy.CardWaits`) while the player is in combat, dead, in an instance, on a flight, or has another card up. It waits while the notice banner shows something else. With Autopilot on (`Hands.On`) it stays quiet and only the row line shows.

## Left out on purpose

- Sending the arrow to a banker.
- Items in the mail.
