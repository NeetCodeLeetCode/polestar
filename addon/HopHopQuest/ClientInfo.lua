-- What a companion app knows (docs/RECORDING.md, "Client info"). It may rewrite this file:
--   HopHopQuestClientInfo = { checked = <unix time>, probe = false }
-- Core/Update.lua reads only the probe switch (probe = false stops the build probe). It tells no update:
-- an update notice compares HopHopQuest build numbers, which only other HopHopQuest players send.
-- The release ships it empty.
HopHopQuestClientInfo = nil
