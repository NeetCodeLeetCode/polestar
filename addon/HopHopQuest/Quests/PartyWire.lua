-- Party sync's wire (fork): which addon-message prefixes party sync speaks and reads, and which build each member runs.
-- Quests/Party.lua asks it; the message formats stay Party.lua's.
--
-- Two prefixes. The addon was Polestar before the rename, so a friend on Polestar sends and reads "Polestar". With the
-- switch fork.partyPolestar on (My features), party sync reads both prefixes. It sends its hello on both, and the rest on
-- "Polestar" too once a member was heard there. Off: "HopHopQuest" only, as before.
--
-- Builds. Every play zip says Version 0.4.5 while its guide steps differ (the Plus guide changes, the step order). Party
-- sync sent its step hint ("2K|") and said "your guides can differ" only for another version. So a friend on another zip
-- of the same version got a step key their copy lacked, and no hint to find the step by. The "2U|" message now carries
-- the build after the version (older readers stop at the version), and a member on another build, or on Polestar,
-- gets the hint and one notice a session.
--
--   Wire.PREFIX, Wire.LEGACY           "HopHopQuest", "Polestar"
--   Wire.Register() -> result          register the prefixes (the result of "HopHopQuest"'s registration)
--   Wire.Reads(prefix) -> bool         a party message on this prefix is party sync's
--   Wire.Takes(key, prefix, name) -> bool   member `key` (first name `name`) spoke on `prefix`: true when party sync reads
--                                      it. A member heard on "HopHopQuest" sends on "Polestar" too while a Polestar
--                                      member is in the party: that copy is dropped, so nothing is read twice.
--   Wire.Prefixes(hello) -> { prefix, ... }   where a message goes: "HopHopQuest", and "Polestar" for a hello, or once a
--                                      member spoke there (switch on)
--   Wire.Build() -> build | nil        this client's build stamp (ns.Build), nil for "dev" or none
--   Wire.NoteBuild(key, name, build, version)   a member's build from their "2U|"; one notice a session per member and
--                                      build when it differs from ours on the same version
--   Wire.Differs(key) -> bool          the member's guides can differ from ours: another build, or Polestar
--   Wire.Forget(key) / Wire.Reset()    a member left / the group ended

local ADDON, ns = ...

local Wire = {}
ns.PartyWire = Wire

Wire.PREFIX = "HopHopQuest"
Wire.LEGACY = "Polestar"

local via = {} -- roster key -> the prefix the member last spoke on
local builds = {} -- roster key -> the member's build stamp
local told = {} -- roster key -> the build or prefix the notice named

local function legacyOn() return ns.Fork == nil or ns.Fork.On("partyPolestar") end

function Wire.Register()
	local reg = C_ChatInfo and C_ChatInfo.RegisterAddonMessagePrefix
	if not reg then return nil end
	local result = reg(Wire.PREFIX)
	if legacyOn() then reg(Wire.LEGACY) end
	return result
end

function Wire.Reads(prefix)
	return prefix == Wire.PREFIX or (prefix == Wire.LEGACY and legacyOn())
end

function Wire.Takes(key, prefix, name)
	if key == nil then return true end
	if prefix == Wire.PREFIX then
		via[key] = Wire.PREFIX
		return true
	end
	if via[key] == Wire.PREFIX then return false end
	if via[key] ~= Wire.LEGACY then
		via[key] = Wire.LEGACY
		if told[key] ~= Wire.LEGACY and ns.Get("party.show") then
			told[key] = Wire.LEGACY
			ns.Print(ns.L["%s runs Polestar, not HopHopQuest: your guides can differ."]:format(name or "?"))
		end
	end
	return true
end

local ONE, BOTH = { Wire.PREFIX }, { Wire.PREFIX, Wire.LEGACY }
function Wire.Prefixes(hello)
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
