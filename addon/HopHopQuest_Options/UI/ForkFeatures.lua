-- The "My features" page: one switch for each feature the fork adds (HopHopQuest/Core/ForkFlags.lua). A feature with a
-- setting of its own shows that setting's row (a reference to its home); the others show a switch of fork.<id>.
-- Part of the settings' addon.

local ns = HopHopQuest
local L = ns.L
local W = ns.Widgets
local Fork = ns.Fork

if not (Fork and W and ns.RegisterOptions) then return end

local PAGE = L["My features"]

local function register(spec)
	local ok, err = ns.RegisterOptions(spec)
	if not ok and geterrorhandler then geterrorhandler()(err) end
end

-- The tag of a switch that starts off, read when its row is built (the defaults of every module are in by then).
local function offTag(s)
	return function()
		if Fork.StartsOff(s.id) then return L["Off by default"] end
	end
end

-- The rows of one group, in the registry's order.
local function rows(group)
	local out = {}
	for _, s in ipairs(Fork.List(group)) do
		if s.key then
			out[#out + 1] = W.Ref(s.kind, s.key, { rowTag = offTag(s) })
		else
			local row = { kind = "toggle", key = s.path, label = s.label, help = s.help, search = s.search, rowTag = offTag(s) }
			-- A switch that works only while another is on (spec.needs): greyed out, and its tooltip says which.
			if s.needs then
				row.disabled = function() return Fork.Needs(s.id) ~= nil end
				row.offWhy = function()
					local need = Fork.Needs(s.id)
					return need and string.format(L["Turn on %s first."], need.label or need.id) or nil
				end
			end
			out[#out + 1] = row
		end
	end
	return out
end

for i, g in ipairs(Fork.GROUPS) do
	local controls = rows(g.key)
	-- Best settings: first in the Routing and arrow section, shown while its switch is on (Autopilot's own table, FX.LEVERS).
	if g.key == "routing" and ns.FastestXP then
		table.insert(controls, 1, { kind = "button", button = L["Apply"], label = L["Best settings"],
			help = L["Turns Autopilot on and sets the routing switches to the mix Autopilot uses. After a change by hand, click again to put the mix back. Autopilot off puts back what it changed."],
			search = "best settings, preset, one click, recommended, fastest, autopilot, mix, routing switches, reset routing",
			needs = function() return Fork.On("bestSettings") end,
			onClick = function() ns.FastestXP.Best() end })
	end
	if i == #Fork.GROUPS then
		controls[#controls + 1] = { kind = "button", button = L["Turn all off"], label = L["All my features off"],
			help = L["Switches every feature on this page off, so the game acts as the original HopHopQuest does."],
			confirm = true, confirmTitle = L["Turn all my features off?"], confirmAction = L["Turn all off"],
			onClick = function() Fork.AllOff() end }
		controls[#controls + 1] = { kind = "button", button = L["Defaults"], label = L["Back to the defaults"],
			help = L["Puts every switch on this page back to its default."],
			onClick = function() Fork.Defaults() end }
	end
	register({
		page = PAGE, key = "myfeatures", icon = "flag", order = 66, group = "setup",
		subtitle = L["The features added in this copy of HopHopQuest, each with its own switch. Off, the game acts as the original does."],
		section = g.label, controls = controls,
	})
end
