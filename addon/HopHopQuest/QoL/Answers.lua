-- Quest questions answered for the player (fork.questAnswers, on by default;
-- Shift suppresses). Some quests ask a question in an NPC's gossip, and a
-- wrong answer costs a long walk back: Test of Lore at Braug Dimspirit sends
-- the player to Camp Taurajo. At that NPC, while the quest is in the log and
-- not yet ready to hand in, the one option that names the checked answer is
-- picked. Nothing is picked when the answer is not in exactly one option, in
-- a client language with no checked answer text, or while the NPC has a
-- quest to pick up or hand in (the quest automation goes first).
--
-- The options are read by their text: Forever sends the answers' gossip
-- option ids from its server, and no checked list of them exists. The
-- answers' names are the same words in every English client.
--
--   Answers.Wanted(options, npc) -> option, quest | nil
--   Answers.OnGossip() -> true when it picked an option (GOSSIP_SHOW, Toggles.lua)
--   Answers.QUESTIONS   quest -> { npc, answer }

local ADDON, ns = ...
local QoL = ns.QoL

local Answers = {}
QoL.Answers = Answers

-- An answer here agrees with every report of its quest. A quest with a
-- mechanics record (data/mechanics-public.json) has the same answer in that
-- record's fact; tests/quest-answers.test.js holds the two together.
Answers.QUESTIONS = {
	-- Test of Lore (6627), Braug Dimspirit in Stonetalon: a Forever player's report (#3028) and every Classic
	-- report. Options Ysera, Neltharion, Nozdormu, Alexstrasza.
	[6627] = { npc = 4489, answer = "Neltharion" },
	-- Test of Lore (6628), Parqual Fintallas in the Undercity: the question asks who became the Lich King, and
	-- every Classic report answers Ner'zhul. Options Gul'dan, Kel'Thuzad, Ner'zhul.
	[6628] = { npc = 4488, answer = "Ner'zhul" },
}

-- Client languages whose option texts carry the answers as written above.
local LOCALES = { enUS = true, enGB = true }

local picked -- the quest answered in the open gossip window

-- Lower-case letters only: "My answer is Ner'zhul." -> "myanswerisnerzhul".
local function letters(s)
	return (tostring(s or "")):lower():gsub("[^a-z]", "")
end

local function on()
	return ns.Fork == nil or ns.Fork.On("questAnswers")
end

-- The one option of `options` that names quest q's answer, or nil.
local function answerOption(options, rec)
	local want = letters(rec.answer)
	if want == "" then return nil end
	local found
	for _, o in ipairs(options or {}) do
		if letters(o.name):find(want, 1, true) then
			if found then return nil end -- two options name it: not sure which
			found = o
		end
	end
	return found
end

function Answers.Wanted(options, npc)
	if not npc then return nil end
	local locale = GetLocale and GetLocale() or "enUS"
	if not LOCALES[locale] then return nil end
	local C = ns.Compat
	for q, rec in pairs(Answers.QUESTIONS) do
		if rec.npc == npc and C.IsOnQuest(q) and not C.IsQuestReadyForTurnIn(q) then
			local o = answerOption(options, rec)
			if o then return o, q end
		end
	end
	return nil
end

function Answers.OnGossip()
	if not on() or QoL.Shift() or QoL.HasQuestBusiness() then return false end
	local G = C_GossipInfo
	local options = G and G.GetOptions and G.GetOptions() or {}
	local o, q = Answers.Wanted(options, ns.Compat.GetNpcID("npc"))
	if not o or picked == q then return false end
	picked = q
	return QoL.SelectGossip(o)
end

ns.RegisterEvent("GOSSIP_CLOSED", function() picked = nil end)
