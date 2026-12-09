---
section: contributors
---
- HopHopQuest Diagnostics no longer raises "Cannot get memory usage for secure
  AddOns" for Blizzard's addons. Every read of an addon's memory goes through
  one door, `Compat.AddonMemory`, that leaves secure addons out.
