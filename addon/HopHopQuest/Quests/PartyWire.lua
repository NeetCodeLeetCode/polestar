-- Party sync's wire (fork): which addon-message prefixes party sync speaks and reads, and which build each member runs.
-- Quests/Party.lua asks it; the message formats stay Party.lua's.
--
-- Two prefixes. A friend who still runs the addon under its old name sends and reads the old prefix (Wire.LEGACY). With
-- the switch fork.partyOldName on (My features), party sync reads both prefixes. It sends its hello on both, and the
-- rest on the old prefix too once a member was heard there. Off: "HopHopQuest" only, as before.
--
-- Builds. Every play zip says Version 0.4.5 while its guide steps differ (the Plus guide changes, the step order). Party
-- sync sent its step hint ("2K|") and said "your guides can differ" only for another version. So a friend on another zip
-- of the same version got a step key their copy lacked, and no hint to find the step by. The "2U|" message now carries
-- the build after the version (older readers stop at the version), and a member on another build, or on the old
-- name, gets the hint and one notice a session.
--
--   Wire.Main(), Wire.LEGACY           party sync's own prefix (Party.PREFIX), the old prefix
--   Wire.Register() -> result          register the prefixes (the result of "HopHopQuest"'s registration)
--   Wire.Reads(prefix) -> bool         a party message on this prefix is party sync's
--   Wire.TellsUpdates(prefix) -> bool  a version heard on this prefix may tell the update notices: only HopHopQuest's own
--                                      prefix does (the old name's releases are another product's)
--   Wire.Takes(key, prefix, name) -> bool   member `key` (first name `name`) spoke on `prefix`: true when party sync reads
--                                      it. A member heard on "HopHopQuest" sends on the old prefix too while a
--                                      member on the old name is in the party: that copy is dropped, so nothing is
--                                      read twice.
--   Wire.Prefixes(hello) -> { prefix, ... }   where a message goes: "HopHopQuest", and the old prefix for a hello, or once a
--                                      member spoke there (switch on)
--   Wire.Build() -> build | nil        this client's build stamp (ns.Build), nil for "dev" or none
--   Wire.NoteBuild(key, name, build, version)   a member's build from their "2U|"; one notice a session per member and
--                                      build when it differs from ours on the same version
--   Wire.Differs(key) -> bool          the member's guides can differ from ours: another build, or the old name
--   Wire.Forget(key) / Wire.Reset()    a member left / the group ended

local ADDON, ns = ...

local Wire = {}
ns.PartyWire = Wire

-- Party sync's own prefix: Party.PREFIX, the one place it is written (Party.lua loads after this file).
function Wire.Main() return ns.Party.PREFIX end
Wire.LEGACY = "Polestar" -- rename:keep (the prefix the addon's old name still sends on)

local via = {} -- roster key -> the prefix the member last spoke on
local builds = {} -- roster key -> the member's build stamp
local told = {} -- roster key -> the build or prefix the notice named

local function legacyOn() return ns.Fork == nil or ns.Fork.On("partyOldName") end

function Wire.Register()
	local reg = C_ChatInfo and C_ChatInfo.RegisterAddonMessagePrefix
	if not reg then return nil end
	local result = reg(Wire.Main())
	if legacyOn() then reg(Wire.LEGACY) end
	return result
end

function Wire.Reads(prefix)
	return prefix == Wire.Main() or (prefix == Wire.LEGACY and legacyOn())
end

function Wire.TellsUpdates(prefix)
	return prefix == Wire.Main()
end

function Wire.Takes(key, prefix, name)
	if key == nil then return true end
	if prefix == Wire.Main() then
		via[key] = prefix
		return true
	end
	if via[key] == Wire.Main() then return false end
	if via[key] ~= Wire.LEGACY then
		via[key] = Wire.LEGACY
		if told[key] ~= Wire.LEGACY and ns.Get("party.show") then
			told[key] = Wire.LEGACY
			ns.Print(ns.L["%s runs Polestar, not HopHopQuest: your guides can differ."]:format(name or "?")) -- rename:keep
		end
	end
	return true
end

local ONE, BOTH
function Wire.Prefixes(hello)
	if not ONE then ONE, BOTH = { Wire.Main() }, { Wire.Main(), Wire.LEGACY } end
	if not legacyOn() then return ONE end
	if hello then return BOTH end
	for _, p in pairs(via) do
		if p == Wire.LEGACY then return BOTH end
	end
	return ONE
end

function Wire.Build()
	local b = ns.Build and ns.Build()
	if b == nil or b == "dev" then return nil end
	return b
end

function Wire.NoteBuild(key, name, build, version)
	if key == nil then return end
	builds[key] = build
	local mine = Wire.Build()
	if not (build and mine and build ~= mine and version == ns.version) or told[key] == build or not ns.Get("party.show") then return end
	told[key] = build
	ns.Print(ns.L["%s runs another HopHopQuest build (%s; yours is %s): your guides can differ."]:format(name or "?", build, mine))
end

function Wire.Differs(key)
	if via[key] == Wire.LEGACY then return true end
	local theirs, mine = builds[key], Wire.Build()
	return theirs ~= nil and mine ~= nil and theirs ~= mine
end

function Wire.Forget(key)
	via[key], builds[key] = nil, nil
end

function Wire.Reset()
	via, builds = {}, {}
end
