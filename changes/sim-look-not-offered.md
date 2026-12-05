---
section: contributors
---
- The simulated player no longer accepts a quest that the giver does not offer
  yet. A step you look at with Next can hold an accept whose prerequisite is
  handed in on a later step. The sim now takes nothing there, counts it as
  `notOffered`, and the rule break "accept with its prerequisites not handed
  in" stays for the live step only.
