-- Update notices (docs/ARCHITECTURE.md, "Update notices"): what HopHopQuest
-- knows of a newer build, and when to say so. Reports often come from players
-- a build or two behind, so it says so at every login until they update; the
-- card and the guide window's line are UI/UpdateCard.lua.
--
-- What is compared is the build number, never a version string. Every play zip
-- carries the same upstream version ("0.4.5.1") for many builds, so the version
-- cannot say which zip is newer; the build number can. The zip build stamps it
-- in the TOC (X-Build-Number, tools/fork/build-zip.sh); ns.BuildNumber() reads
-- it; a build without one (the repository's, "dev") hears nothing and says
-- nothing. A version a friend on the old Polestar name runs is no HopHopQuest
-- build (Quests/PartyWire.lua TellsUpdates).
--
-- Where a newer build comes from: other players' HopHopQuest, kept PEER_DAYS days.
--   - a party member's "2U|" unit message (Quests/Party.lua, field "n="),
--   - a guild member's (the guild hello below), or
--   - a stranger's (the build probe below: one hidden addon whisper to a
--     player of your faction you target, mouse over or see).
-- A build counts when it is a whole number newer than ours and at most
-- MAX_AHEAD builds ahead (a garbled or made-up "999999" is dropped).
-- Nothing knows: a build first run more than OLD_DAYS days ago says it may be
-- old (no card).
--
-- How far behind: the difference of the build numbers.
--
-- The guild hello: once a login (at most every HELLO_GAP), "1H|n=<build>" on the
-- guild's hidden addon channel, Party's message on Party's prefix (Party reads
-- only the party channel; older zips read no "n=" and ignore it). A guild member
-- on a newer build answers "1Y|n=<build>" after a random moment, unless someone
-- else answered with that build or newer first, and at most once per REPLY_GAP.
-- Only the build number goes out, and only while party sharing (party.share) is
-- on: a player who turned that off sends nothing here either, probes included.
-- Addon messages are listened to in a guild or while sharing; solo with sharing
-- off, not at all.
--
--   HopHopQuest.Update.Mine()        -> our build number | nil
--   HopHopQuest.Update.Number(v)     -> v as a build number (a number or digits) | nil
--   HopHopQuest.Update.Latest()      -> build, behind, source ("peer") | nil
--   HopHopQuest.Update.Notice()      -> { kind = "behind", latest, behind, mine } | { kind = "old", weeks } | nil
--   HopHopQuest.Update.NotePeer(n)   a peer's build number (true when it counts)
--   HopHopQuest.Update.Probe(unit), .ProbeTarget(unit), .Listen(), .Probing()  the build probe
--   HopHopQuest.Update.ReportNote(), .Outdated()  for the report window

local ADDON, ns = ...
local floor, max, type, tonumber, tostring, ipairs = math.floor, math.max, type, tonumber, tostring, ipairs

local U = {}
ns.Update = U

local DAY = 86400
U.PEER_DAYS = 7 -- a peer's build is kept this long
U.OLD_DAYS = 21 -- with nothing known, a build first run this long ago says it may be old
U.MAX_AHEAD = 500 -- a peer's build further ahead than this is made up
U.CLIENT_FRESH = 7 * DAY -- the Client's check this recent says we are current
U.HELLO_GAP = 1800 -- seconds between two guild hellos (a /reload sends none)
U.HELLO_DELAY = 20 -- seconds after login
U.REPLY_GAP = 300 -- seconds between two guild answers
U.PREFIX = "HopHopQuest" -- Party.PREFIX

ns.RegisterDefaults("update", { card = true, probe = true })

---------------------------------------------------------------------------
-- Builds
---------------------------------------------------------------------------

-- A build number: a whole number 1 to 999999, from a number or its digits ("24"); nil for anything else
-- ("dev", "0.4.5", "24.5", a nil, 0).
function U.Number(v)
	if type(v) == "string" then
		if #v > 6 or not v:match("^%d+$") then return nil end
		v = tonumber(v)
	end
	if type(v) ~= "number" or v ~= floor(v) or v < 1 or v > 999999 then return nil end
	return v
end

-- Our own build number (the TOC's X-Build-Number), nil in a build that has none.
function U.Mine()
	return U.Number(ns.BuildNumber and ns.BuildNumber())
end
local mine = U.Mine

-- A peer's build we believe: newer than ours, at most MAX_AHEAD ahead.
local function plausible(n)
	local m = mine()
	return m ~= nil and n ~= nil and n > m and n - m <= U.MAX_AHEAD
end

---------------------------------------------------------------------------
-- What is known
---------------------------------------------------------------------------

local function now() return time and time() or 0 end

-- Per account: HopHopQuestDB.update = { firstRun, since = { build, at },
-- peer, peerAt, snooze, shown, shownAt, helloAt, replyAt }.
function U.State()
	local db = ns.DB()
	local s = db.update
	if type(s) ~= "table" then
		s = {}
		db.update = s
	end
	return s
end
local state = U.State

-- When this build was first run on this account (a lower bound on its age).
local function since()
	local s = state()
	local b = tostring(mine() or "dev")
	if type(s.since) ~= "table" or s.since.build ~= b then s.since = { build = b, at = now() } end
	return s.since
end

-- HopHopQuestClientInfo (ClientInfo.lua, written by a companion app), checked: nil without one. Only its
-- probe switch and its presence count here: it knows upstream versions, which are no HopHopQuest builds.
function U.ClientInfo()
	local c = HopHopQuestClientInfo
	if type(c) ~= "table" then return nil end
	return { checked = tonumber(c.checked), probe = c.probe }
end

-- The newest build known that is newer than ours, how many builds we are
-- behind it, and where it came from. nil when none is known.
function U.Latest()
	local m = mine()
	if not m then return nil end
	local s = state()
	local p, at = U.Number(s.peer), tonumber(s.peerAt) or 0
	if p and plausible(p) and now() - at < U.PEER_DAYS * DAY then return p, p - m, "peer" end
	return nil
end

-- Whether a companion app is installed (it wrote ClientInfo.lua).
function U.HasClient()
	return U.ClientInfo() ~= nil
end

-- What there is to say: a newer build ({ kind = "behind", latest, behind,
-- mine, from }), or with nothing known, a build first run OLD_DAYS or more
-- ago ({ kind = "old", weeks }); nil otherwise.
function U.Notice()
	local m = mine()
	if not m then return nil end
	local latest, behind, from = U.Latest()
	if latest then return { kind = "behind", latest = latest, behind = behind, mine = m, from = from } end
	local days = (now() - since().at) / DAY
	if days >= U.OLD_DAYS then return { kind = "old", weeks = floor(days / 7) } end
	return nil
end

-- A peer's HopHopQuest build number. -> true when it counts (UPDATE_KNOWN
-- fires when it is newer than what was known).
function U.NotePeer(n)
	n = U.Number(n)
	if not (n and plausible(n)) then return false end
	local before = U.Latest()
	local s = state()
	local t = now()
	local fresh = U.Number(s.peer) and t - (tonumber(s.peerAt) or 0) < U.PEER_DAYS * DAY
	if not fresh or n > s.peer then
		s.peer, s.peerAt = n, t
	elseif n == s.peer then
		s.peerAt = t
	end
	local after = U.Latest()
	if after and (not before or after > before) and ns.Fire then ns.Fire("UPDATE_KNOWN", after) end
	return true
end

---------------------------------------------------------------------------
-- What the card has said
---------------------------------------------------------------------------

-- The card has shown for build n (or a newer one) on this account.
function U.Told(n)
	local shown = U.Number(state().shown)
	return shown ~= nil and U.Number(n) ~= nil and shown >= n
end

-- "Got it": the card waits SNOOZE seconds.
U.SNOOZE = DAY
function U.Snooze()
	state().snooze = now() + U.SNOOZE
end

function U.Snoozed()
	return (tonumber(state().snooze) or 0) > now()
end

-- The card went on screen for build n.
function U.MarkShown(n)
	local s = state()
	s.shown, s.shownAt = U.Number(n), now()
end

-- Seconds since the card last showed (huge when never).
function U.SinceShown()
	local at = tonumber(state().shownAt)
	return at and now() - at or math.huge
end

-- Seconds since this account first ran HopHopQuest (huge for an account from
-- before this was kept).
function U.SinceFirstRun()
	return now() - (tonumber(state().firstRun) or 0)
end

---------------------------------------------------------------------------
-- The report window (UI/Report.lua)
---------------------------------------------------------------------------

-- " (outdated: latest build 24)" after the version, or "".
function U.Outdated()
	local latest = U.Latest()
	return latest and (" " .. ns.L["(outdated: latest build %s)"]:format(latest)) or ""
end

-- The line at the top of the report window when a newer build is known.
function U.ReportNote()
	if not U.Latest() then return nil end
	return ns.L["You're on an old HopHopQuest (%s, build %s): please update first, your problem may already be fixed."]:format(tostring(ns.version), mine())
end

---------------------------------------------------------------------------
-- The guild hello and the build probe
---------------------------------------------------------------------------

-- Both send only while party sharing is on, from a build that has a number.
local function sendingOn()
	return mine() ~= nil and ns.Get("party.share") and C_ChatInfo ~= nil and C_ChatInfo.SendAddonMessage ~= nil and true or false
end

local function guildOn()
	return sendingOn() and IsInGuild and IsInGuild() and true or false
end

local function lockdown()
	local C = C_ChatInfo
	if not (C and C.InChatMessagingLockdown) then return false end
	local ok, locked = pcall(C.InChatMessagingLockdown)
	return ok and locked == true
end

-- Our prefix, registered once (Quests/Party.lua registers it in a group).
local function prefix()
	local C = C_ChatInfo
	if C and C.IsAddonMessagePrefixRegistered and not C.IsAddonMessagePrefixRegistered(U.PREFIX) and C.RegisterAddonMessagePrefix then
		C.RegisterAddonMessagePrefix(U.PREFIX)
	end
end

-- Sends text; a refusal (a throttle, a lockdown, a trial account, an
-- offline target: any result but Success) is skipped quietly.
local function sendTo(text, chatType, target)
	prefix()
	local ok, r = pcall(C_ChatInfo.SendAddonMessage, U.PREFIX, text, chatType, target)
	local success = Enum and Enum.SendAddonMessageResult and Enum.SendAddonMessageResult.Success or 0
	return ok and (r == nil or r == true or r == success)
end

local function sendGuild(text)
	return sendTo(text, "GUILD")
end

-- The guild messages: "1H|n=<build>" (hello) and "1Y|n=<build>" (answer).
local function guildText(mark, n) return "1" .. mark .. "|n=" .. n end

-- One hello a login, our build number only.
function U.Hello()
	U.Listen()
	local n = mine()
	if not (n and guildOn()) then return false end
	local s = state()
	if now() - (tonumber(s.helloAt) or 0) < U.HELLO_GAP then return false end
	s.helloAt = now()
	sendGuild(guildText("H", n))
	return true
end

-- The answer waiting to go out (a table, so a newer one replaces it).
local pending
function U.ReplyDelay() return 2 + math.random() * 10 end

local function answer(theirs)
	local n = mine()
	if pending or not (n and theirs and n > theirs and guildOn()) then return end
	local s = state()
	if now() - (tonumber(s.replyAt) or 0) < U.REPLY_GAP then return end
	local me = {}
	pending = me
	ns.After(U.ReplyDelay(), function()
		if pending ~= me then return end
		pending = nil
		if not guildOn() then return end
		state().replyAt = now()
		sendGuild(guildText("Y", n))
	end)
end

-- The build probe: HopHopQuest can't tell that a player it sees runs
-- HopHopQuest without asking, so it asks a few: a player of your faction you
-- target or mouse over (never from nameplates, which flood in crowds), not
-- in your group or guild (those hear the party sync and the guild hello),
-- while you are out of combat, outside instances, outside cities, inns and
-- other rest areas (IsResting) and outside the game's messaging lockdown,
-- gets one hidden addon whisper, "PSV2?<build>", to the unit's own name
-- as the game's Whisper writes it (Compat.UnitFullName: "Ana Smith" with the
-- client's surname separator). The client's whisper check
-- (RequestCanLocalWhisperTarget) answers first where it exists: only a
-- player it says can be whispered gets it, so no "not found" line shows.
-- Their HopHopQuest answers "PSV2=<build>" over a whisper, after a moment,
-- once per sender per ANSWER_GAP and ANSWER_SESSION a session, never to its
-- own echo; a "=" is never answered. An answer counts only over a whisper
-- from a player probed in the last ASK_WAIT seconds (by Compat.SenderName),
-- once: one answer per probe. Older HopHopQuests don't answer whispers, so
-- silence means nothing.
-- Messages are read only as ^PSV2([?=])<build>$, at most PROBE_BYTES bytes,
-- the build a whole number (Update.Number); anything else is dropped. A
-- newer build heard only this way needs two different players' answers
-- before it counts (Update.NoteWhisper; at most HEARD_KEEP players kept):
-- the second-highest of their builds is the one passed on (NotePeer).
-- Limits: one probe per player per PROBE_AGAIN (HopHopQuestDB.update.probed,
-- at most PROBE_KEEP players), one per PROBE_GAP seconds, PROBE_SESSION a
-- session. Once the session's probes are spent or a newer build is known,
-- the unit events are unregistered (until the next login); while they are
-- registered, a mouseover inside PROBE_GAP returns at the first comparison.
-- Off, no probes and no answers: party sharing off, update.probe off, or
-- the kill switch HopHopQuestClientInfo.probe = false (a companion app writes it).
U.PROBE_GAP = 30
U.PROBE_SESSION = 10
U.PROBE_AGAIN = 7 * DAY
U.PROBE_KEEP = 300
U.PROBE_BYTES = 24
U.ASK_WAIT = 60 -- seconds an answer to a probe is accepted
U.ANSWER_GAP = 60 -- seconds between two answers to one sender
U.ANSWER_SESSION = 20 -- answers a session at most
U.HEARD_KEEP = 50
U.CHECK_WAIT = 30 -- seconds a whisper check's answer is waited for
local TAG = "PSV2"
local probe = { sent = 0, at = -math.huge, waiting = {}, asked = {}, answered = {}, answers = 0 }

-- Probes and their answers may go out: sharing on, from a build that has a
-- number, update.probe on, and no kill switch from a companion app.
local function probeOn()
	local c = HopHopQuestClientInfo
	return sendingOn() and ns.Get("update.probe") and not (type(c) == "table" and c.probe == false) and true or false
end

-- "PSV2?24" -> "?", 24; nil for anything else.
function U.ParseProbe(text)
	if type(text) ~= "string" or #text > U.PROBE_BYTES then return nil end
	local kind, digits = text:match("^PSV2([%?=])(%d+)$")
	local n = kind and U.Number(digits)
	if not n then return nil end
	return kind, n
end

-- Drops entries of `list` (key -> time, or { at = time }) older than `ttl`,
-- then the oldest while more than `keep` are left.
local function prune(list, t, ttl, keep)
	local n = 0
	for k, e in pairs(list) do
		local at = type(e) == "table" and e.at or e
		if t - (tonumber(at) or 0) >= ttl then list[k] = nil else n = n + 1 end
	end
	while n > keep do
		local oldest, oldestAt = nil, math.huge
		for k, e in pairs(list) do
			local at = tonumber(type(e) == "table" and e.at or e) or 0
			if at < oldestAt then oldest, oldestAt = k, at end
		end
		list[oldest] = nil
		n = n - 1
	end
end

-- Whether a probe may go out now. The unit events are registered only while
-- probing is on and a probe is left (U.Listen), so this checks the moment:
-- the gap first, one comparison, as the mouseover event fires often.
local function probeDue()
	if GetTime() - probe.at < U.PROBE_GAP or probe.sent >= U.PROBE_SESSION then return false end
	local C = ns.Compat
	return not (C.InCombat() or C.IsInInstance() or lockdown() or (IsResting and IsResting()))
end

local function readable(v)
	if ns.Compat.IsSecret(v) then return nil end
	return v
end

-- A player to probe at `unit`: their whisper name and GUID, or nil.
function U.ProbeTarget(unit)
	if type(unit) ~= "string" or not (UnitIsPlayer and UnitFactionGroup) then return nil end
	if readable(UnitIsPlayer(unit)) ~= true then return nil end
	if UnitIsUnit and readable(UnitIsUnit(unit, "player")) ~= false then return nil end
	local theirs, ours = readable(UnitFactionGroup(unit)), readable(UnitFactionGroup("player"))
	if type(theirs) ~= "string" or theirs ~= ours then return nil end
	-- In your group (UnitInRaid gives an index) or guild: those hear the rest.
	for _, fn in ipairs({ UnitInParty or false, UnitInRaid or false, UnitIsInMyGuild or false }) do
		if fn then
			local v = fn(unit)
			if ns.Compat.IsSecret(v) or v then return nil end
		end
	end
	local name = ns.Compat.UnitFullName(unit)
	if type(name) ~= "string" then return nil end
	local guid = UnitGUID and readable(UnitGUID(unit))
	return name, type(guid) == "string" and guid or nil
end

-- The players probed: name -> when; the oldest go past PROBE_KEEP.
local function probed()
	local s = state()
	if type(s.probed) ~= "table" then s.probed = {} end
	return s.probed
end

local function remember(name)
	local list = probed()
	list[name] = now()
	prune(list, now(), U.PROBE_AGAIN, U.PROBE_KEEP)
end

-- A newer build a player answered a probe with: kept per player
-- (HopHopQuestDB.update.heard, HEARD_KEEP at most, PEER_DAYS long); once two
-- players have answered with newer builds, the lower of the two highest is
-- told as a peer's build. -> true when it counts
function U.NoteWhisper(name, v)
	local m = mine()
	v = U.Number(v)
	if not (m and type(name) == "string" and plausible(v)) then return false end
	local s = state()
	if type(s.heard) ~= "table" then s.heard = {} end
	s.heard[name] = { v = v, at = now() }
	prune(s.heard, now(), U.PEER_DAYS * DAY, U.HEARD_KEEP)
	local list = {}
	for _, e in pairs(s.heard) do
		if type(e) == "table" and plausible(U.Number(e.v)) then list[#list + 1] = e.v end
	end
	if #list < 2 then return false end
	table.sort(list, function(a, b) return a > b end)
	return U.NotePeer(list[2])
end

local function whisperProbe(target)
	if not probeOn() or lockdown() then return false end
	local key = ns.Compat.SenderName(target)
	if key then
		probe.asked[key] = GetTime()
		prune(probe.asked, GetTime(), U.ASK_WAIT, U.HEARD_KEEP)
	end
	return sendTo(TAG .. "?" .. mine(), "WHISPER", target)
end

-- Probe the player at `unit` when everything allows. -> true when asked
function U.Probe(unit)
	if not probeDue() then return false end
	local target, guid = U.ProbeTarget(unit)
	if not target then return false end
	if now() - (tonumber(probed()[target]) or 0) < U.PROBE_AGAIN then return false end
	remember(target)
	probe.sent, probe.at = probe.sent + 1, GetTime()
	local C = C_ChatInfo
	if guid and C.RequestCanLocalWhisperTarget then
		probe.waiting[guid] = { target = target, at = GetTime() }
		pcall(C.RequestCanLocalWhisperTarget, guid)
	else
		whisperProbe(target)
	end
	if probe.sent >= U.PROBE_SESSION then U.Listen() end
	return true
end

local function onWhisperCheck(_, guid, status)
	local w = type(guid) == "string" and probe.waiting[guid]
	if not w then return end
	probe.waiting[guid] = nil
	local can = Enum and Enum.ChatWhisperTargetStatus and Enum.ChatWhisperTargetStatus.CanWhisper or 0
	if status == can and GetTime() - w.at <= U.CHECK_WAIT then whisperProbe(w.target) end
end

-- Answers a probe after a moment, to the sender as it came.
function U.AnswerDelay() return 0.5 + math.random() * 2 end

local function answerProbe(sender, key)
	if probe.answers >= U.ANSWER_SESSION or not probeOn() then return end
	if GetTime() - (probe.answered[key] or -math.huge) < U.ANSWER_GAP then return end
	probe.answered[key] = GetTime()
	probe.answers = probe.answers + 1
	prune(probe.answered, GetTime(), U.ANSWER_GAP, U.HEARD_KEEP)
	ns.After(U.AnswerDelay(), function()
		if probeOn() and not lockdown() then sendTo(TAG .. "=" .. mine(), "WHISPER", sender) end
	end)
end

-- Whispers on our prefix: probes and their answers only (Party.lua reads
-- the party channel alone).
local function onWhisper(_, prefixIn, text, channel, sender)
	local C = ns.Compat
	if C.IsSecret(prefixIn) or C.IsSecret(channel) or C.IsSecret(text) or C.IsSecret(sender) then return end
	if prefixIn ~= U.PREFIX or channel ~= "WHISPER" or type(sender) ~= "string" then return end
	local kind, v = U.ParseProbe(text)
	if not kind or C.SenderIsMe(sender) then return end
	local key = C.SenderName(sender)
	if not key then return end
	if kind == "?" then
		answerProbe(sender, key)
	else
		local at = probe.asked[key]
		if not at or GetTime() - at > U.ASK_WAIT then return end
		probe.asked[key] = nil
		U.NoteWhisper(key, v)
	end
end

-- The guild hello and its answers.
local function onGuild(_, prefixIn, text, channel, sender)
	local C = ns.Compat
	if C.IsSecret(prefixIn) or C.IsSecret(channel) or C.IsSecret(text) or C.IsSecret(sender) then return end
	if prefixIn ~= U.PREFIX or channel ~= "GUILD" or type(text) ~= "string" or type(sender) ~= "string" then return end
	if C.SenderIsMe(sender) then return end
	local mark, digits = text:match("^1([HY])|n=(%d+)$")
	local v = mark and U.Number(digits)
	local m = mine()
	if not (v and m) then return end
	U.NotePeer(v)
	if mark == "H" then
		answer(v)
	elseif pending and v >= m then
		-- Someone answered with ours or newer: ours would say nothing more.
		pending = nil
	end
end

local function probeTarget() U.Probe("target") end
local function probeMouseover() U.Probe("mouseover") end

-- What HopHopQuest listens to, checked at login, at the hello, when the guild,
-- party sharing, update.probe or what is known changes, and as the
-- session's probes run out: the guild channel in a guild; whispers while
-- probing is on (probes and their answers); our prefix with either; the
-- target and mouseover while probing is on, a probe is left and no newer
-- build is known. Solo with sharing off, nothing.
local inGuild, whispers, probing = false, false, false
function U.Listen()
	local guild = IsInGuild and IsInGuild() and true or false
	if guild ~= inGuild then
		inGuild = guild
		local set = guild and ns.RegisterEvent or ns.UnregisterEvent
		set("CHAT_MSG_ADDON", onGuild)
	end
	local on = probeOn()
	if on ~= whispers then
		whispers = on
		local set = on and ns.RegisterEvent or ns.UnregisterEvent
		set("CHAT_MSG_ADDON", onWhisper)
	end
	if guild or on then prefix() end
	local wantProbe = on and probe.sent < U.PROBE_SESSION and U.Latest() == nil
	if wantProbe ~= probing then
		probing = wantProbe
		local set = wantProbe and ns.RegisterEvent or ns.UnregisterEvent
		set("PLAYER_TARGET_CHANGED", probeTarget)
		set("UPDATE_MOUSEOVER_UNIT", probeMouseover)
	end
end

-- Whether the target and mouseover events are registered (tests).
function U.Probing() return probing end

---------------------------------------------------------------------------
-- Lifecycle
---------------------------------------------------------------------------

ns.OnInit(function()
	local s = state()
	-- A fresh install starts its two quiet minutes now; an account from
	-- before this was kept has had HopHopQuest long enough.
	if s.firstRun == nil then s.firstRun = ns.IsNewAccount() and now() or 0 end
	since()
end)

ns.OnLogin(function()
	U.Listen()
	ns.After(U.HELLO_DELAY, U.Hello)
end)

ns.RegisterEvent("PLAYER_GUILD_UPDATE", function() U.Listen() end)
ns.On("SETTING_CHANGED", function(path)
	if path == "party.share" or path == "party" or path == "update.probe" or path == "update" then U.Listen() end
end)
ns.On("UPDATE_KNOWN", function() U.Listen() end)
-- The whisper check asked for the session's last probe still answers after
-- the unit events stop.
ns.RegisterEvent("CAN_LOCAL_WHISPER_TARGET_RESPONSE", onWhisperCheck)

ns.RegisterCommand("update", function()
	local UC = ns.UI and ns.UI.UpdateCard
	if UC and UC.Show(true) then return end
	ns.Print(ns.L["No newer HopHopQuest build is known."])
end, ns.L["Show the update card when a newer HopHopQuest build is out"])
