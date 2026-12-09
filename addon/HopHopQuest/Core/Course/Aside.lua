-- The step's quiet aside (fork): one line under the live step that names a spread-out objective of another step, one
-- the player can work on as they pass (bears all over a zone: "Bear Heart: 2/8 · kill Bear as you meet them"), while
-- the arrow keeps its course. Every kill counts in the quest log, so the guide's own step later asks only for what is
-- missing. With Autopilot on only (Core/Hands.lua): with it off, the While you're here rows say the same.
--
-- The Course holds it, so it has one writer (the Engine's poll, Own.hereWideTick) and the step view reads it
-- (Engine's stepView `aside`, shown in the guide window's quiet line under the header). It keeps no text: the step view
-- words it from the quest log at each render, so the count is always the log's.
--
--   Course.SetAside(who, a) -> changed   a = { key, goal, step, npc } or nil; a new key notes once in the decision log
--   Course.Aside() -> a | nil

local ADDON, ns = ...
local Course = ns.Course

local aside

function Course.SetAside(who, a)
	local was = aside and aside.key or nil
	local key = a and a.key or nil
	if was == key then return false end
	aside = a
	Course.Note(who, key and ("aside: " .. tostring(key) .. ", work it as you pass") or "aside: none", nil, "aside")
	return true
end

function Course.Aside()
	return aside
end
