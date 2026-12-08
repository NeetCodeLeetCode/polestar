-- Tokyo Night: the public Tokyo Night colour scheme (the "night" variant of folke's tokyonight palette) through the
-- Skin API (docs/skins in the HopHopQuest repository). Deep blue-black grounds, a lavender-blue text ladder, and the
-- palette's own hues for the subjects. Colours only: HopHopQuest's own frames, fonts and arrow, so it wears the Standard
-- layout and the Atlas layout alike.
--
-- Where the palette gives a hue, HopHopQuest's colour meanings keep their hue:
--   * pink    everything On the way: the arrow's line, the block, the map areas (token `faction`, which `detour`
--             follows; the shared On the way colour rule reads it): magenta2 #ff007c lifted until it reads on
--             every ground;
--   * blue    the accent, the main route and the arrow's far colour: the palette's blue #7aa2f7;
--   * green   gains, arrival and "done" (token `success`, which `arrive` follows): the palette's green #9ece6a.
-- The palette's red is pink-red, too close to the pink above, so `danger` takes a coral red.
--
-- Every other palette entry used here is the palette's own value, as folke's own editor themes lay them out
-- (bg #1a1b26 for the window, bg_dark #16161e for panels, bg_highlight #292e42 for controls, fg_gutter #3b4261 for
-- hairlines, blue0 #3d59a1 at 0.4 for a selection, fg #c0caf5, fg_dark #a9b1d6, blue #7aa2f7, cyan #7dcfff, magenta
-- #bb9af7, purple #9d7cd8, orange #ff9e64, yellow #e0af68, green1 #73daca). The muted step of the text ladder and the
-- lifted hues are the only values off the palette: the palette's own comment grey is under the 4.5:1 floor for hints.

local ADDON = "HopHopQuest" -- one of HopHopQuest's own skins: HopHopQuest_Skins/Skins/TokyoNight/

local Theme = HopHopQuest and HopHopQuest.Theme
if not (Theme and Theme.RegisterSkin and Theme.SkinBuilder and (Theme.API_VERSION or 0) >= 2) then return end

-- Built the first time this skin is wanted (Theme.SkinBuilder, #3881):
-- loading the folder builds none of its skins.
Theme.SkinBuilder("tokyonight", function()

local function check(what, ok, message)
	if not ok then
		print(("|cffff8040%s|r: %s refused: %s"):format(ADDON, what, tostring(message)))
	elseif message then
		print(("%s: %s: %s"):format(ADDON, what, message))
	end
end

-- The accent: the palette's blue, the colour of the main route (the arrow and the current goal read the accent).
local ACCENT = "#7aa2f7"

check("scheme tokyonight", Theme.RegisterScheme("tokyonight", {
	api = 2, name = "Tokyo Night", addon = ADDON, author = "HopHopQuest",
	desc = "The Tokyo Night colours: blue-black grounds, lavender text, a blue accent.",
	tokens = {
		bg = "#1a1b26f7", panel = "#16161efa", panelAlt = "#292e42", sidebar = "#16161e", footer = "#16161e", sky = "#1f2335",
		text = "#c0caf5", textDim = "#a9b1d6", textMuted = "#8e95ba",
		ink = "#c0caf5", star = "#c0caf533", shade = "#0c0e14", scrim = "#16161e", onAccent = "#16161e", shadow = "#0c0e14b3",
	},
	accent = ACCENT,
}))

check("skin tokyonight", Theme.RegisterSkin("tokyonight", {
	api = 2,
	name = "Tokyo Night",
	addon = ADDON,
	author = "HopHopQuest",
	desc = "The Tokyo Night colours on HopHopQuest's own frames: blue-black grounds, a blue accent, pink for On the way, green gains.",
	base = "hophopquest",
	scheme = "tokyonight",
	tokens = {
		accent = ACCENT,
		-- The lines and washes, from the palette: fg_gutter for hairlines, bg_highlight for rules, and the palette's
		-- own selection (blue0 at 0.4, its bg_visual) and hover (fg_gutter at half).
		border = "#3b4261", divider = "#292e42", separator = "#292e42",
		hover = "#3b426180", selected = "#3d59a166",
		success = "#9ece6a", warning = "#ff9e64", danger = "#ff6b6b", quest = "#e0af68", npc = "#7aa2f7", item = "#bb9af7",
		place = "#ffb27a", object = "#b4c2f0", level = "#c0caf5", skill = "#73daca", spell = "#7dcfff", faction = "#ff74b1",
		area = "#e8c79a", achievement = "#ff9e64", dungeon = "#a98be4", experimental = "#c7a9ff", rare = "#ff8f6b",
		-- The faint haze in a night header, in the palette's blue.
		haze = "#7aa2f71f",
		accent2 = "#7dcfff",
	},
	arrow = "3d",
	mapIcons = "hophopquest",
	preset = { ["ui.style"] = "standard" },
}))
end)
