'use strict';
// Tab styles (addon/HopHopQuest/UI/TabStyles): with edge tabs the window's lines
// along the tabs' edge are cut under the active tab (drawn again as two
// pieces), and come back whole, at their own alpha, with another style.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const GUIDE_WINDOW = `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({ id = "test/tabs", pack = "test", title = "Tabs", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 7, title = "Kobold Camp Cleanup", npc = 197, npcName = "Marshal McBride" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
HopHopQuest.Set("ui.border", true)
HopHopQuest.Set("guideWindow.border", true)
HopHopQuest.Set("guideWindow.tabs", true)
local GF = HopHopQuest.UI.GuideFrame
local function draw() GF.Layout(); if GF.Render then GF.Render() end; stub.advance(1) end
local F = _G.HopHopQuestGuideFrame
`;

const SCRIPT = GUIDE_WINDOW + `
local function state()
	local top = F.psBorder and F.psBorder[1]
	local pieces, pieceAlpha = 0, nil
	for _, r in ipairs({ F:GetRegions() }) do
		if r ~= top and r:IsShown() and r.GetVertexColor and top and r:GetHeight() == top:GetHeight() and r:GetAlpha() ~= 0 then
			local a, b = { r:GetVertexColor() }, { top:GetVertexColor() }
			if a[1] == b[1] and a[2] == b[2] and a[3] == b[3] and r:GetDrawLayer() == top:GetDrawLayer() and select(2, r:GetDrawLayer()) == select(2, top:GetDrawLayer()) then pieces = pieces + 1; pieceAlpha = select(4, r:GetVertexColor()) end
		end
	end
	-- A texture's alpha is its colour's (as in the client).
	return { border = top ~= nil and top:IsShown(), alpha = top and select(4, top:GetVertexColor()), pieces = pieces, pieceAlpha = pieceAlpha }
end
local first = state()
HopHopQuest.Set("guideWindow.tabStyle", "edge"); draw()
local edge = state()
HopHopQuest.Set("guideWindow.tabStyle", "underline"); draw()
local underline = state()
-- The strip in compact mode stands as edge tabs; back out of it, the line
-- has its own alpha again.
HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw()
HopHopQuest.Set("ui.compact", true); draw()
local compact = state()
HopHopQuest.Set("ui.compact", false); draw()
local stripped = state()
HopHopQuest.Set("guideWindow.tabStyle", "underline")
emit({ first = first, edge = edge, underline = underline, compact = compact, strip = stripped })`;

test('WoW Forever tab artwork meets the guide border with bars at the top or bottom (#6388)', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		script: GUIDE_WINDOW + `
			HopHopQuest.Set("ui.skin", "forever")
			HopHopQuest.Set("guideWindow.tabStyle", "underline")
			HopHopQuest.Set("ui.growUp", true)
			local function overhang(bottom)
				HopHopQuest.Set("ui.barsBottom", bottom)
				draw()
				local strip = F.psStrip
				for _, tab in ipairs({ strip:GetChildren() }) do
					if tab.psActive and tab.Label then
						local art = tab.psSkin.kit.tab
						local border = F.psSkin.kit.edge
						local point, relative, _, _, offset = art:GetPoint(1)
						assert(relative == tab and art:IsShown(), "expected visible tab artwork")
						-- Measure from the strip's bottom, using anchors rather than the stub's frame bounds.
						local artBottom = offset + (point == "TOPLEFT" and tab:GetHeight() - art:GetHeight() or 0)
						local borderOffset = select(5, border:GetPoint(bottom and 2 or 1))
						if bottom then return borderOffset - artBottom - art:GetHeight() end
						return artBottom - strip:GetHeight() - borderOffset
					end
				end
				error("no active tab")
			end
			local above = overhang(false)
			local below = overhang(true)
			emit({ above = above, below = below, aboveAgain = overhang(false) })`,
	}).emitted;
	assert.deepEqual(out, { above: 0, below: 0, aboveAgain: 0 });
});

for (const [skin, variant] of [['forever', 'forever'], ['blizzard', 'blizzard'], ['umbra', 'forever'], ['umbra', 'blizzard']]) {
	test(`${skin}/${variant} mirrors the tab artwork and keeps its backdrop inside the guide (#6388)`, () => {
		const [out] = runAddon({
			stubs: ['stub_world.lua'],
			addons: ['HopHopQuest', 'HopHopQuest_Skins'],
			script: GUIDE_WINDOW + `
				-- Forever asks the client for these atlas regions at runtime.
				local getAtlas = C_Texture and C_Texture.GetAtlasInfo
				C_Texture = C_Texture or {}
				C_Texture.GetAtlasInfo = function(name)
					if name:match("^Options_Tab_") then
						return { file = 1, width = 14, height = 26, leftTexCoord = 0.2,
							rightTexCoord = 0.3, topTexCoord = 0.1, bottomTexCoord = 0.4 }
					end
					if getAtlas then return getAtlas(name) end
				end
				HopHopQuest.Set("ui.skinVariants.umbra", "${variant}")
				HopHopQuest.Set("ui.skin", "${skin}")
				HopHopQuest.Set("guideWindow.tabStyle", "underline")
				HopHopQuest.Set("ui.growUp", true)
				local function read(bottom)
					HopHopQuest.Set("ui.barsBottom", bottom)
					draw()
					local strip, tab = F.psStrip
					for _, c in ipairs({ strip:GetChildren() }) do if c.psActive and c.Label then tab = c end end
					local kit = tab.psSkin.kit
					local r = { slices = {}, fill = { select(5, kit.tabFill:GetPoint(1)), select(5, kit.tabFill:GetPoint(2)) } }
					for i, tx in ipairs(kit.tabArt) do r.slices[i] = { unpack(tx.texCoord) } end
					if HopHopQuest.Theme.SkinKey() == "blizzard" then
						local base = F.psSkin
						local edge = base.kit.edge
						local _, topParent = base.bg:GetPoint(1)
						local _, bottomParent = base.bg:GetPoint(2)
						local p, rel, q = strip.psSkin.kit.stripHost:GetPoint(1)
						r.backdrop = base.bg:IsShown() and topParent == edge and bottomParent == edge
						r.content = select(5, edge:GetPoint(2))
						r.navigator = rel == strip and (p .. ":" .. q)
						if "${skin}" == "umbra" then
							local v = HopHopQuest.Theme.SkinKit.store(F).vignette.bottom
							r.vignette = select(2, v:GetPoint(1)) == edge
						end
					end
					return r
				end
				local top = read(false)
				local bottom = read(true)
				emit({ top = top, bottom = bottom, restored = read(false), stripHeight = F.psStrip:GetHeight(),
					base = HopHopQuest.Theme.SkinKey() })`,
		}).emitted;
		assert.equal(out.base, variant);
		assert.deepEqual(out.top.fill, [-3, 0]);
		assert.deepEqual(out.bottom.fill, [0, 3]);
		assert.equal(out.top.slices.length, 3);
		for (const [i, [left, right, top, bottom]] of out.top.slices.entries()) {
			assert.ok(top < bottom, 'top bars use the original texture orientation');
			assert.deepEqual(out.bottom.slices[i], [left, right, bottom, top]);
		}
		if (variant === 'blizzard') {
			assert.equal(out.top.backdrop, false);
			assert.equal(out.bottom.backdrop, true);
			assert.equal(out.bottom.content, out.stripHeight);
			assert.equal(out.bottom.navigator, 'BOTTOMLEFT:TOPLEFT');
			assert.equal(out.top.navigator, 'TOPLEFT:BOTTOMLEFT');
			if (skin === 'umbra') assert.equal(out.bottom.vignette, true);
		}
		assert.deepEqual(out.restored, out.top);
	});
}

test('edge tabs cut the window border under the active tab; another style gives it back whole', () => {
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: SCRIPT }).emitted;
	assert.equal(out.edge.border, true, JSON.stringify(out));
	assert.equal(out.edge.alpha, 0, 'the whole line is hidden under edge tabs');
	assert.ok(out.edge.pieces >= 2, `two pieces stand for it: ${JSON.stringify(out)}`);
	assert.ok(out.first.alpha > 0, `the line's own alpha: ${out.first.alpha}`);
	assert.equal(out.underline.alpha, out.first.alpha, 'whole again with another style, at its own alpha (not 1)');
	assert.equal(out.edge.pieceAlpha, out.first.alpha, 'the pieces at the line\'s own alpha');
	assert.equal(out.compact.alpha, 0, 'compact mode: the strip as edge tabs cuts it');
	assert.equal(out.compact.pieceAlpha, out.first.alpha, 'and its pieces at its alpha');
	assert.ok(out.compact.pieces >= 2, 'two pieces stand for it');
	assert.equal(out.strip.alpha, out.first.alpha, 'out of compact mode: its own alpha again');
});

// The side strip and the edge tabs wear the window's own paint, in every
// look: the strip's line on the window's side is open, and the window's left
// line is cut beside the lit tab, so the two read as one shape.
test('the side strip and edge tabs take the window paint in every look, the lit tab joined to the window, no shadow of their own', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\); draw\(\)[\s\S]*$/, `
		local Theme = HopHopQuest.Theme
		local out = {}
		for _, c in ipairs(Theme.SkinChoices()) do
			HopHopQuest.Set("ui.skin", c.value)
			HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw()
			local own = GF.TabStyleFrames()
			local s = own.side
			local sb = rawget(s, "psBorder")
			local left = F.psBorder and F.psBorder[3]
			local below = not (rawget(s, "psShadow") and s.psShadow:IsShown())
			local leftCut = left == nil or left:GetAlpha() == 0
			HopHopQuest.Set("guideWindow.tabStyle", "edge"); draw()
			local tab = own.edge.tabs[1]
			local tb = rawget(tab, "psBorder")
			out[#out + 1] = { skin = c.value, painted = s.psSkin ~= nil and s.psSkin.skin ~= nil, below = below,
				open = sb == nil or sb[4]:GetAlpha() == 0, leftCut = leftCut,
				tabPainted = tab.psSkin ~= nil, tabFoot = tb == nil or tb[2]:GetAlpha() == 0,
				tabBelow = not (rawget(tab, "psShadow") and tab.psShadow:IsShown()) }
		end
		HopHopQuest.Set("guideWindow.tabStyle", "underline"); draw()
		emit({ looks = out, whole = F.psBorder and F.psBorder[3]:GetAlpha() })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.ok(out.looks.length >= 3, `looks tried: ${out.looks.length}`);
	for (const l of out.looks) {
		assert.deepEqual(l, { skin: l.skin, painted: true, below: true, open: true, leftCut: true, tabPainted: true, tabFoot: true, tabBelow: true }, l.skin);
	}
	assert.equal(out.whole, 1, 'with the underline style the left line is whole again');
});

// Down the right side: the same strip outside the window's right edge, in
// every look. Its line on the window's side (its left one) is open and the
// window's right line is cut beside the lit tab; the accent mark and the
// tab's menu are on the outer side. Switching sides gives each line back.
test('the right side strip stands outside the right edge, joined to the window; switching sides gives the lines back', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\); draw\(\)[\s\S]*$/, `
		HopHopQuest.RegisterGuide({ id = "test/tabs2", pack = "test", title = "Tabs two", minLevel = 1, maxLevel = 20,
			steps = { { goals = { { t = "accept", quest = 33, title = "Wolves Across the Border" } } } } })
		HopHopQuest.Engine.OpenTab("test/tabs2", false)
		stub.advance(0.6)
		local Theme = HopHopQuest.Theme
		-- A line's alpha is its colour's (the client's; the stub's GetAlpha keeps only SetAlpha's).
		local function va(t) return select(4, t:GetVertexColor()) end
		local function at(f, point, relPoint)
			local p, rel, rp = f:GetPoint(1)
			return p == point and rel == F and rp == relPoint
		end
		local out = {}
		for _, c in ipairs(Theme.SkinChoices()) do
			HopHopQuest.Set("ui.skin", c.value)
			HopHopQuest.Set("guideWindow.tabStyle", "underline"); draw()
			local wb = F.psBorder
			local own3, own4 = wb and va(wb[3]), wb and va(wb[4])
			HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw()
			HopHopQuest.Set("guideWindow.tabStyle", "stripRight"); draw()
			local s = GF.TabStyleFrames().side
			local sb = rawget(s, "psBorder")
			local on
			for _, b in ipairs(s.tabs) do if b:IsShown() and b.psActive then on = b end end
			local ol, ot, oR = GF.TabsOutside()
			local r = { skin = c.value,
				outside = at(s, "TOPLEFT", "TOPRIGHT"),
				open = sb == nil or va(sb[3]) == 0,
				outerLine = sb == nil or not sb[4]:IsShown() or va(sb[4]) == va(sb[1]),
				rightCut = wb == nil or va(wb[4]) == 0,
				leftBack = wb == nil or va(wb[3]) == own3,
				mark = on ~= nil and on.Bar:GetPoint(1) == "TOPRIGHT",
				menu = on ~= nil and on.psMenuAt.point == "TOPLEFT" and on.psMenuAt.relPoint == "TOPRIGHT",
				reach = ol == 0 and ot == 0 and oR > 0 }
			HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw()
			r.leftOpen = sb == nil or va(sb[4]) == 0
			r.rightBack = wb == nil or va(wb[4]) == own4
			r.leftOutside = at(s, "TOPRIGHT", "TOPLEFT")
			out[#out + 1] = r
		end
		HopHopQuest.Set("guideWindow.tabStyle", "underline"); draw()
		emit({ looks = out })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.ok(out.looks.length >= 3, `looks tried: ${out.looks.length}`);
	for (const l of out.looks) {
		assert.deepEqual(l, { skin: l.skin, outside: true, open: true, outerLine: true, rightCut: true, leftBack: true, mark: true, menu: true, reach: true,
			leftOpen: true, rightBack: true, leftOutside: true }, l.skin);
	}
});

// Compact mode keeps the player's tab style: the strip down either side stands
// as the edge tabs above the window, edge and the switcher stay; underline
// gives way to the slim strip, with one guide open too (compact keeps its tabs).
test('compact mode keeps the tab style; strip goes on the top edge; underline is the slim strip from one tab', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
HopHopQuest.RegisterGuide({ id = "test/tabs2", pack = "test", title = "Tabs two", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 33, title = "Wolves Across the Border" } } } } })
local function at(style, compact)
	HopHopQuest.Set("guideWindow.tabStyle", style)
	HopHopQuest.Set("ui.compact", compact)
	draw()
	return { style = GF.TabStyle() or false, strip = GF.StripShown() }
end
local out = {}
for _, s in ipairs({ "underline", "switcher", "edge", "strip", "stripRight" }) do out[s .. "1"] = at(s, true) end
HopHopQuest.Engine.OpenTab("test/tabs2", false)
stub.advance(0.6)
for _, s in ipairs({ "underline", "switcher", "edge", "strip", "stripRight" }) do
	out[s .. "2"] = at(s, true)
	out[s .. "Full"] = at(s, false)
end
emit(out)`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.deepEqual(out.underline1, { style: false, strip: true }, 'one guide: the slim strip still shows');
	assert.deepEqual(out.underline2, { style: false, strip: true }, 'two guides: the slim strip');
	assert.deepEqual(out.underlineFull, { style: 'underline', strip: true });
	for (const s of ['switcher', 'edge']) {
		assert.deepEqual(out[`${s}2`], { style: s, strip: false }, `${s} in compact mode`);
		assert.deepEqual(out[`${s}Full`], { style: s, strip: false }, `${s} out of it`);
	}
	for (const s of ['strip', 'stripRight']) {
		assert.deepEqual(out[`${s}1`], { style: 'edge', strip: false }, `${s} in compact mode: the edge tabs`);
		assert.deepEqual(out[`${s}2`], { style: 'edge', strip: false });
		assert.deepEqual(out[`${s}Full`], { style: s, strip: false }, `${s} out of compact mode`);
	}
});

// The edge tabs join the window without a seam: they take its ground colour
// and border setting, the house look's shade under a tab's foot is gone, and
// the tabs not lit stand just past the window's own lines (a thick border, the
// shade), so its edge runs whole under them; the lit one stands on the edge.
test('edge tabs join the window: its ground and border, no shade at the foot, the unlit ones past its edge', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
HopHopQuest.RegisterGuide({ id = "test/tabs2", pack = "test", title = "Tabs two", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 33, title = "Wolves Across the Border" } } } } })
HopHopQuest.Engine.OpenTab("test/tabs2", false)
stub.advance(0.6)
HopHopQuest.Set("ui.skin", "hophopquest")
HopHopQuest.Set("ui.borderSize", 3)
HopHopQuest.Set("guideWindow.bgColor", { 0.2, 0.3, 0.4 })
local px = HopHopQuest.Theme.Pixel(F)
local function at(style, compact)
	HopHopQuest.Set("ui.style", style)
	HopHopQuest.Set("ui.compact", compact)
	HopHopQuest.Set("guideWindow.tabStyle", "edge"); draw(); draw()
	local e = GF.TabStyleFrames().edge
	local on, off
	for _, b in ipairs(e.tabs) do
		if b:IsShown() then if b.psActive then on = b else off = b end end
	end
	local function lift(b) return select(5, b:GetPoint(1)) end
	local sk = rawget(on, "psSkin")
	local shade = sk and sk.edge and sk.edge[3]
	local fe = rawget(F, "psSkin") and F.psSkin.edge
	return { bare = on.psBare == F.psBare, color = on.psBgColor == F.psBgColor and on.psBgColor ~= nil,
		noBorder = on.psNoBorder == F.psNoBorder, footShade = shade == nil or shade:GetAlpha() == 0,
		onLift = lift(on), offLift = lift(off), addLift = lift(e.Add),
		windowShade = fe and fe[2] and fe[2]:IsShown() or false }
end
local out = { opaque = at("standard", true), full = at("standard", false), clear = at("transparent", true) }
HopHopQuest.Set("guideWindow.border", false)
out.noBorder = at("standard", true)
out.noBorder.tabBorder = GF.TabStyleFrames().edge.tabs[1].psNoBorder
out.px = px
emit(out)`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	for (const k of ['opaque', 'full', 'noBorder']) {
		const o = out[k];
		assert.equal(o.bare, true, `${k}: ${JSON.stringify(o)}`);
		assert.equal(o.color, true, `${k}: the window's ground colour on the tab`);
		assert.equal(o.noBorder, true, `${k}: the window's border setting on the tab`);
		assert.equal(o.footShade, true, `${k}: no shade under the tab's foot`);
		assert.equal(o.onLift, 0, `${k}: the lit tab stands on the window's edge`);
	}
	// A 3px border reaches two pixels past the edge, the shade one more.
	const past = 2 * out.px + (out.opaque.windowShade ? out.px : 0);
	assert.ok(Math.abs(out.opaque.offLift - past) < 1e-6, `unlit tab past the window's lines: ${JSON.stringify(out.opaque)}`);
	assert.ok(Math.abs(out.opaque.addLift - past) < 1e-6, 'the + tab too');
	assert.ok(Math.abs(out.full.offLift - past) < 1e-6, 'the same out of compact mode');
	assert.equal(out.clear.bare, true, 'transparent: the tab is bare with the window');
	assert.equal(out.clear.offLift, 0, 'transparent: no lines to stand past');
	assert.equal(out.noBorder.tabBorder, true, 'no window border: none on the tab');
	assert.ok(out.noBorder.offLift <= out.px + 1e-6, 'no border: past the shade alone');
});

test('Default tab style: nothing saved, so the layout\'s style shows and follows the layout', () => {
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: `
stub.login()
local P = HopHopQuest
P.Set("guideWindow.tabStyle", "edge")
local saved = P.Get("guideWindow.tabStyle")
P.SetLayoutDefaults({ ["guideWindow.tabStyle"] = "strip" })
local kept = P.Get("guideWindow.tabStyle")
-- The Default choice: nothing stored.
P.Set("guideWindow.tabStyle", nil)
local layout = P.Get("guideWindow.tabStyle")
local stored = P.GetStored("guideWindow.tabStyle")
P.SetLayoutDefaults(nil)
emit({ saved = saved, kept = kept, layout = layout, stored = stored == nil, base = P.Get("guideWindow.tabStyle") })` }).emitted;
	assert.equal(out.saved, 'edge');
	assert.equal(out.kept, 'edge', 'a saved style beats the layout\'s default');
	assert.equal(out.layout, 'strip', 'Default shows the layout\'s style');
	assert.equal(out.stored, true, 'Default stores nothing');
	assert.equal(out.base, 'underline', 'and follows the layout back to HopHopQuest\'s own');
});

// Three tabs in a narrow window: the tabs not in view keep a few letters of
// their title, the level range gives way first (a range with no name tells
// nothing).
test('a narrow tab keeps its title before its level range', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
for i = 2, 3 do
	HopHopQuest.RegisterGuide({ id = "test/tabs" .. i, pack = "test", title = "Westfall and the Dead Mines " .. i, minLevel = 10, maxLevel = 20,
		steps = { { goals = { { t = "accept", quest = 30 + i, title = "Quest " .. i } } } } })
end
HopHopQuest.Set("guideWindow.tabStyle", "underline")
HopHopQuest.Engine.OpenTab("test/tabs2", false)
HopHopQuest.Engine.OpenTab("test/tabs3", false)
stub.advance(0.6)
F:SetWidth(300)
draw()
local strip
for _, c in ipairs({ F:GetChildren() }) do if type(c) == "table" and c.psCount then strip = c end end
local tabs = {}
for _, b in ipairs({ strip:GetChildren() }) do
	if type(b) == "table" and type(rawget(b, "Label")) == "table" and type(rawget(b, "Range")) == "table" and b:IsShown() then
		tabs[#tabs + 1] = { title = b.Label:IsShown() and b.Label:GetWidth() or 0, full = b.psTitleW, range = b.Range:IsShown(), w = b:GetWidth(), active = b.psActive and true or false }
	end
end
emit({ n = strip.psCount, tabs = tabs })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.equal(out.n, 3, JSON.stringify(out));
	assert.equal(out.tabs.length, 3, JSON.stringify(out));
	for (const t of out.tabs) {
		assert.ok(t.title >= 1, `every tab shows some of its title: ${JSON.stringify(out.tabs)}`);
		if (t.range) assert.ok(t.title >= Math.min(t.full, 30), `a range shows only beside a few letters of the title: ${JSON.stringify(t)}`);
	}
});

// The tab in view reads its whole title ("Thousand Needles", not "Thousand N..."): where the title and the
// range do not both fit, the range gives way on that tab, and the title takes the room.
test('the active tab shows its whole title before its level range', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
for i = 2, 3 do
	HopHopQuest.RegisterGuide({ id = "test/tabs" .. i, pack = "test", title = "Westfall and the Dead Mines " .. i, minLevel = 10, maxLevel = 20,
		steps = { { goals = { { t = "accept", quest = 30 + i, title = "Quest " .. i } } } } })
end
HopHopQuest.Set("guideWindow.tabStyle", "underline")
HopHopQuest.Engine.OpenTab("test/tabs2", false)
HopHopQuest.Engine.OpenTab("test/tabs3", false)
HopHopQuest.Engine.SelectTab(2)
stub.advance(0.6)
local out = {}
for _, width in ipairs({ 300, 380, 460 }) do
	F:SetWidth(width)
	draw()
	local strip
	for _, c in ipairs({ F:GetChildren() }) do if type(c) == "table" and c.psCount then strip = c end end
	for _, b in ipairs({ strip:GetChildren() }) do
		if type(b) == "table" and b.psActive and type(rawget(b, "Label")) == "table" and b:IsShown() then
			out[#out + 1] = { width = width, title = b.Label:IsShown() and b.Label:GetWidth() or 0, full = b.psTitleW, range = b.Range:IsShown() }
		end
	end
end
emit(out)`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.equal(out.length, 3, JSON.stringify(out));
	for (const t of out) {
		if (t.range) assert.ok(t.title >= t.full, `a range shows only beside the whole title: ${JSON.stringify(t)}`);
		else assert.ok(t.title >= Math.min(t.full, 1), `the title stays: ${JSON.stringify(t)}`);
	}
	assert.ok(out.some((t) => !t.range && t.title > 0), `one width is too narrow for both, so the range gave way: ${JSON.stringify(out)}`);
	const wide = out.find((t) => t.width === 460);
	assert.ok(wide.title >= wide.full, `at 460 the tab in view reads its whole title: ${JSON.stringify(wide)}`);
});

// A game look leaves its frame open on the window's side of the side strip
// (Theme.KitOpen), and in Classic stretches its tile there. In the
// transparent style the tabs are bare like the window, in every skin: no
// ground, no frame, on the strip, its unlit tabs and the edge tabs; the lit
// tab keeps only its mark.
test('transparent: the side strip and edge tabs draw no ground or frame in any skin', () => {
	const fs = require('node:fs');
	const path = require('node:path');
	// Our skins are folders of HopHopQuest_Skins since 0.4.3 (#3507): one add-on, every skin inside.
	const ownSkins = fs.readdirSync(path.join(__dirname, '..', 'addon', 'HopHopQuest_Skins', 'Skins')).sort();
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
HopHopQuest.RegisterGuide({ id = "test/tabs2", pack = "test", title = "Tabs two", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 33, title = "Wolves Across the Border" } } } } })
HopHopQuest.Engine.OpenTab("test/tabs2", false)
stub.advance(0.6)
HopHopQuest.Theme._testShowHidden = true
-- Every texture under f that would draw: shown up the chain, not clear.
local function painted(f, out, name)
	if not f:IsShown() then return end
	for _, r in ipairs({ f:GetRegions() }) do
		if r:GetObjectType() == "Texture" and r:IsShown() and (r:GetDrawLayer() == "BACKGROUND" or r:GetDrawLayer() == "BORDER") then
			local a = r:GetAlpha() * (select(4, r:GetVertexColor()) or 1)
			if a > 0.01 then out[#out + 1] = name .. ":" .. tostring(r:GetTexture()) end
		end
	end
	-- The lit tab keeps its mark (the accent bar, or a skin's own: Lanterns' pill).
	for i, c in ipairs({ f:GetChildren() }) do if not c.psActive then painted(c, out, name .. "." .. i) end end
end
local res = {}
for _, c in ipairs(HopHopQuest.Theme.SkinChoices()) do
	HopHopQuest.Set("ui.skin", c.value)
	for _, style in ipairs({ "standard", "transparent" }) do
		HopHopQuest.Set("ui.style", style)
		for _, tabs in ipairs({ "strip", "stripRight", "edge" }) do
			HopHopQuest.Set("guideWindow.tabStyle", tabs); draw(); draw()
			local fr = GF.TabStyleFrames()
			local f = tabs == "edge" and fr.edge or fr.side
			local out, own = {}, {}
			painted(f, out, tabs)
			-- What the window itself still draws (a skin's marks of its
			-- extent while transparent: Lumen's corner ticks): the tabs may
			-- draw that too, nothing else.
			local win = {}
			for _, r in ipairs({ F:GetRegions() }) do
				if r:GetObjectType() == "Texture" and r:IsShown() and (r:GetDrawLayer() == "BACKGROUND" or r:GetDrawLayer() == "BORDER") then
					local a = r:GetAlpha() * (select(4, r:GetVertexColor()) or 1)
					if a > 0.01 then win[tostring(r:GetTexture())] = true end
				end
			end
			for _, k in ipairs(out) do
				if not win[k:match(":(.*)$")] then own[#own + 1] = k end
			end
			res[#res + 1] = { skin = c.value, style = style, tabs = tabs, shown = f:IsShown(), bare = F.psBare and true or false, painted = out, own = own }
		end
	end
end
emit(res)`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest', 'HopHopQuest_Skins'], script }).emitted;
	const skins = new Set(out.map((r) => r.skin));
	for (const k of ['hophopquest', 'classic', 'forever']) assert.ok(skins.has(k), `${k} among the skins: ${[...skins]}`);
	assert.ok(skins.size >= 4 + ownSkins.length, `every skin of HopHopQuest_Skins: ${[...skins]}`);
	for (const r of out) {
		const at = `${r.skin} ${r.style} ${r.tabs}`;
		assert.equal(r.shown, true, `${at}: shown`);
		if (r.style === 'transparent') {
			assert.equal(r.bare, true, at);
			assert.deepEqual(Object.values(r.own), [], `${at}: nothing painted under the tabs the window does not paint`);
		}
	}
	// The opaque look has its ground (the check sees a painted ground).
	assert.ok(out.some((r) => r.style === 'standard' && Object.values(r.painted).length > 0), 'an opaque strip draws its ground');
});

// Lanterns' lit tab spills a pool of light: below a tab in a row, and out
// past the outer side of a side-strip tab (parts.side), its inner half
// ending inside the tab, so down either side none of it lies on the window.
test('a lit side-strip tab tells its side; Lanterns pours its pool outward, off the window, down either side', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
HopHopQuest.RegisterGuide({ id = "test/tabs2", pack = "test", title = "Tabs two", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 33, title = "Wolves Across the Border" } } } } })
HopHopQuest.Engine.OpenTab("test/tabs2", false)
stub.advance(0.6)
HopHopQuest.Set("ui.skin", "lanterns")
local res = {}
for _, tabs in ipairs({ "strip", "stripRight", "edge" }) do
	HopHopQuest.Set("guideWindow.tabStyle", tabs); draw(); draw()
	local fr = GF.TabStyleFrames()
	local lit
	for _, b in ipairs((tabs == "edge" and fr.edge or fr.side).tabs) do if b:IsShown() and b.psActive then lit = b end end
	local pool = lit and HopHopQuest.Theme.SkinKit.store(lit)["glow:pool"]
	local point, rel, relPoint, x, y
	if pool then point, rel, relPoint, x, y = pool:GetPoint(1) end
	res[tabs] = { side = lit and lit.psParts.side, shown = pool and pool:IsShown(), at = relPoint, onTab = rel == lit, x = x, y = y,
		w = pool and pool:GetWidth(), h = pool and pool:GetHeight(), tabW = lit and lit:GetWidth() }
end
emit(res)`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest', 'HopHopQuest_Skins'], script }).emitted;
	assert.equal(out.strip.side, 'left', JSON.stringify(out));
	assert.equal(out.stripRight.side, 'right');
	assert.equal(out.edge.side, undefined, 'an edge tab stands on no side');
	for (const [tabs, outer, dir] of [['strip', 'LEFT', -1], ['stripRight', 'RIGHT', 1]]) {
		const p = out[tabs];
		assert.equal(p.shown, true, `${tabs}: the lit tab's pool`);
		assert.equal(p.onTab, true, `${tabs}: on the tab`);
		assert.equal(p.at, outer, `${tabs}: centred on the tab's outer side: ${JSON.stringify(p)}`);
		assert.ok(p.x * dir >= 0, `${tabs}: pushed outward, not in: ${p.x}`);
		// Its inner half reaches back over the tab, no further: the window starts past the tab.
		assert.ok(p.w / 2 - Math.abs(p.x) <= p.tabW, `${tabs}: the pool's inner half (${p.w / 2 - Math.abs(p.x)}) ends inside the tab (${p.tabW})`);
	}
	assert.equal(out.edge.at, 'BOTTOM', 'a tab on the top edge keeps its pool below it');
});

// A tab's menu moves it along its strip: up and down in the side strip,
// left and right in the styles along the top.
test('the tab menu moves a side-strip tab up and down, other tabs left and right', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
HopHopQuest.RegisterGuide({ id = "test/tabs2", pack = "test", title = "Tabs two", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 33, title = "Wolves Across the Border" } } } } })
HopHopQuest.Engine.OpenTab("test/tabs2", false)
stub.advance(0.6)
HopHopQuest.Widgets.ShowMenu = function(anchor, items) stub.lastMenu = items end
local function moves(tab)
	GF.TabMenu(tab)
	local out = {}
	for _, it in ipairs(stub.lastMenu or {}) do
		if it.text:find("^Move") then out[#out + 1] = { text = it.text, icon = it.icon } end
	end
	return out
end
HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw()
local strip = moves(GF.TabStyleFrames().side.tabs[1])
HopHopQuest.Set("guideWindow.tabStyle", "stripRight"); draw()
local right = moves(GF.TabStyleFrames().side.tabs[1])
HopHopQuest.Set("guideWindow.tabStyle", "edge"); draw()
local edge = moves(GF.TabStyleFrames().edge.tabs[1])
HopHopQuest.Set("guideWindow.tabStyle", "underline"); draw()
local underline = moves(GF.tabs[1])
emit({ strip = strip, right = right, edge = edge, underline = underline })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	const across = [{ text: 'Move left', icon: 'chevron-left' }, { text: 'Move right', icon: 'chevron-right' }];
	assert.deepEqual(out.strip, [{ text: 'Move up', icon: 'chevron-up' }, { text: 'Move down', icon: 'chevron-down' }]);
	assert.deepEqual(out.right, out.strip, 'the right side strip moves up and down too');
	assert.deepEqual(out.edge, across);
	assert.deepEqual(out.underline, across);
});

// The settings preview's copy over a stand-in engine with no step total (tests/lua/stub_ui.lua's) draws its
// navigator's count, a profession tab's section counter included, without an error.
test('a copy of the window draws its tabs and step count over an engine with no step total', () => {
	const [out] = runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'] }],
		script: `uistub.install()
stub.login()
HopHopQuest.UI.LoadOptions()
local GF = HopHopQuest.UI.GuideFrame
uistub.openTabs({ { uistub.elwynn, 3 }, { uistub.tailoring, 2 }, { uistub.stormwindRep, 2 } }, 2)
stub.advance(1)
local content = {}
for _, k in ipairs(GF.CONTENT) do
	content[k] = function(...) local E = HopHopQuest.Engine; if E[k] then return E[k](...) end end
end
local copy = GF.Copy(UIParent, content)
HopHopQuest.Set("guideWindow.tabStyle", "strip"); stub.advance(1)
copy.Draw()
emit({ count = copy.parts.nav.Steps.Count:GetText(), side = copy.parts.tabSide ~= nil and copy.parts.tabSide:IsShown() })`,
	}).emitted;
	assert.equal(typeof out.count, 'string');
	assert.equal(out.side, true);
});

// The window's left line is cut beside the lit tab of the side strip and drawn again as two pieces. A texture's alpha is
// its colour's, so the cut has to take the line's own alpha before it hides the line: the pieces were drawn at alpha 1,
// a solid white line down the window's side, until the next repaint.
test('the left line cut beside the side strip is drawn again at the line\'s own alpha, not at 1', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\); draw\(\)[\s\S]*$/, `
local left = F.psBorder[3]
local own = select(4, left:GetVertexColor())
HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw()
local pieces = {}
for _, r in ipairs({ F:GetRegions() }) do
	if r ~= left and r:IsShown() and r:GetObjectType() == "Texture" and r:GetDrawLayer() == left:GetDrawLayer() and r:GetWidth() == left:GetWidth() then
		local cr, cg, cb, ca = r:GetVertexColor()
		if cr == 1 and cg == 1 and cb == 1 and r:GetAlpha() ~= 0 and r:GetHeight() == 0 then pieces[#pieces + 1] = ca end
	end
end
emit({ own = own, cut = left:GetAlpha(), pieces = pieces })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.ok(out.own > 0 && out.own < 1, `the line has an alpha of its own: ${out.own}`);
	assert.equal(out.cut, 0, 'the whole line is hidden beside the lit tab');
	assert.ok(out.pieces.length >= 2, `two pieces stand for it: ${JSON.stringify(out)}`);
	for (const a of out.pieces) assert.equal(a, out.own, `a piece at the line's own alpha: ${JSON.stringify(out)}`);
});

// The strip's first cut after the window had no lines (the transparent
// style, or a look change with no repaint after the cut): the pieces above
// and below the lit tab, and the line given back afterwards, keep the
// line's own alpha, not 1 (a bright line down the window's left edge).
test('the side strip cut first made after the transparent style keeps the left line at its own alpha', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\); draw\(\)[\s\S]*$/, `
		HopHopQuest.Set("guideWindow.tabStyle", "strip")
		HopHopQuest.Set("ui.style", "transparent"); draw()
		HopHopQuest.Set("ui.style", "standard"); draw()
		local border = F.psBorder
		local left = border[3]
		local own = {}
		for _, t in ipairs(border) do own[t] = true end
		local cut = { line = select(4, left:GetVertexColor()), pieces = {} }
		for _, r in ipairs({ F:GetRegions() }) do
			if not own[r] and r:IsShown() and r.GetVertexColor and r:GetWidth() == left:GetWidth() and r:GetLeft() == left:GetLeft()
				and r:GetDrawLayer() == left:GetDrawLayer() and select(2, r:GetDrawLayer()) == select(2, left:GetDrawLayer()) then
				cut.pieces[#cut.pieces + 1] = select(4, r:GetVertexColor())
			end
		end
		HopHopQuest.Set("guideWindow.tabStyle", "underline"); draw()
		emit({ cut = cut, whole = select(4, left:GetVertexColor()), first = first.alpha })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted;
	assert.ok(out.first > 0 && out.first < 1, `the line's own alpha: ${out.first}`);
	assert.equal(out.cut.line, 0, 'the whole line is hidden beside the strip');
	assert.equal(out.cut.pieces.length, 2, `two pieces stand for it: ${JSON.stringify(out)}`);
	for (const a of out.cut.pieces) assert.equal(a, out.first, 'each piece at the line\'s own alpha');
	assert.equal(out.whole, out.first, 'whole again with the underline style, at its own alpha');
});

// The + (new tab) button in both strip (Atlas side strip) and edge styles:
// in Standard style it has a visible backing matching its skin (individual
// floating tile on curated skins where the strip container is bare; window /
// kit backing on House and Game skins; individual window-painted tab on edge
// in every skin) and a high-contrast + glyph in the skin's "icon" / "iconHover"
// colours; when six tabs are open it disables and dims to 0.35 without
// lighting up on hover; in Transparent style it drops its backing cleanly.
test('strip and edge + buttons have visible backing, icon contrast, disabled dimming, and transparent parity across skins', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\); draw\(\)[\s\S]*$/, `
for i = 2, 6 do
	HopHopQuest.RegisterGuide({ id = "test/tabs" .. i, pack = "test", title = "Tabs " .. i, minLevel = 1, maxLevel = 20,
		steps = { { goals = { { t = "accept", quest = 30 + i, title = "Quest " .. i } } } } })
end
HopHopQuest.Theme._testShowHidden = true
local Theme = HopHopQuest.Theme
local function hasBg(f)
	if not (f and f:IsShown()) then return false end
	for _, r in ipairs({ f:GetRegions() }) do
		if r:GetObjectType() == "Texture" and r:IsShown() and r:GetDrawLayer() == "BACKGROUND" then
			local a = r:GetAlpha() * (select(4, r:GetVertexColor()) or 1)
			if a > 0.5 then return true end
		end
	end
	for _, c in ipairs({ f:GetChildren() }) do
		if c:IsShown() and c.GetObjectType and c:GetObjectType() == "Frame" and not c.psStyle and hasBg(c) then
			return true
		end
	end
	return false
end
local function hasPainted(f)
	if not (f and f:IsShown()) then return false end
	for _, r in ipairs({ f:GetRegions() }) do
		if r:GetObjectType() == "Texture" and r:IsShown() and (r:GetDrawLayer() == "BACKGROUND" or r:GetDrawLayer() == "BORDER") then
			local a = r:GetAlpha() * (select(4, r:GetVertexColor()) or 1)
			if a > 0.01 then return true end
		end
	end
	for _, c in ipairs({ f:GetChildren() }) do
		if c:IsShown() and c.GetObjectType and c:GetObjectType() == "Frame" and not c.psStyle and hasPainted(c) then
			return true
		end
	end
	return false
end
local function rgba(t)
	local r, g, b, a = t:GetVertexColor()
	return { math.floor((r or 0) * 1000 + 0.5), math.floor((g or 0) * 1000 + 0.5), math.floor((b or 0) * 1000 + 0.5), math.floor((a or 0) * 1000 + 0.5) }
end
local function tok(name, alpha)
	local r, g, b, a = Theme.Color(name)
	return { math.floor((r or 0) * 1000 + 0.5), math.floor((g or 0) * 1000 + 0.5), math.floor((b or 0) * 1000 + 0.5), math.floor((alpha or a or 1) * 1000 + 0.5) }
end
local SKINS = {
	"hophopquest", "halo", "hearth", "forever", "blizzard", "classic",
	"celestial", "folio", "tactical", "obsidian", "halo_craft",
	"ember", "forest", "mocha", "nord", "rose_pine",
	"class_hunter", "class_mage", "class_paladin", "class_priest",
	"class_rogue", "class_shaman", "class_warlock", "class_warrior",
}
local res = {}
for _, skin in ipairs(SKINS) do
	HopHopQuest.Set("ui.skin", skin)
	HopHopQuest.Set("ui.style", "standard")
	for _, tabs in ipairs({ "strip", "edge" }) do
		HopHopQuest.Set("guideWindow.tabStyle", tabs); draw(); draw()
		local fr = GF.TabStyleFrames()
		local holder = tabs == "strip" and fr.side or fr.edge
		local add = holder.Add
		local restColor = rgba(add.Icon)
		local wantRest = tok("icon", 1)
		local hoverScript = add:GetScript("OnEnter")
		local leaveScript = add:GetScript("OnLeave")
		hoverScript(add)
		local hoverColor = rgba(add.Icon)
		local wantHover = tok("iconHover", 1)
		leaveScript(add)
		local afterLeave = rgba(add.Icon)
		local selfBg = hasBg(add)
		local holderBg = tabs == "strip" and hasBg(holder) or false
		local noShadow = not (rawget(add, "psShadow") and add.psShadow:IsShown())
		local activeSkin = Theme.SkinId()
		HopHopQuest.Set("ui.style", "transparent"); draw(); draw()
		local transPainted = hasPainted(add) or (tabs == "strip" and hasPainted(holder))
		local transRest = rgba(add.Icon)
		HopHopQuest.Set("ui.style", "standard"); draw(); draw()
		res[#res + 1] = {
			skin = skin, activeSkin = activeSkin, tabs = tabs,
			selfBg = selfBg, holderBg = holderBg, noShadow = noShadow,
			restMatch = restColor[1] == wantRest[1] and restColor[2] == wantRest[2] and restColor[3] == wantRest[3] and restColor[4] == wantRest[4],
			hoverMatch = hoverColor[1] == wantHover[1] and hoverColor[2] == wantHover[2] and hoverColor[3] == wantHover[3] and hoverColor[4] == wantHover[4],
			leaveMatch = afterLeave[1] == wantRest[1] and afterLeave[2] == wantRest[2] and afterLeave[3] == wantRest[3] and afterLeave[4] == wantRest[4],
			transPainted = transPainted,
			transIconAlpha = transRest[4],
			restColor = restColor, wantRest = wantRest,
		}
	end
end
-- Disabled state when 6 tabs are open: dimmed to 0.35 and does not brighten on hover.
HopHopQuest.Set("ui.skin", "celestial")
HopHopQuest.Set("ui.style", "standard")
for i = 2, 6 do HopHopQuest.Engine.OpenTab("test/tabs" .. i, false) end
stub.advance(0.6)
local full = {}
for _, tabs in ipairs({ "strip", "edge" }) do
	HopHopQuest.Set("guideWindow.tabStyle", tabs); draw(); draw()
	local fr = GF.TabStyleFrames()
	local add = (tabs == "strip" and fr.side or fr.edge).Add
	local disabled = not add:IsEnabled()
	local before = rgba(add.Icon)
	add:GetScript("OnEnter")(add)
	local onHover = rgba(add.Icon)
	add:GetScript("OnLeave")(add)
	full[tabs] = { disabled = disabled, restAlpha = before[4], hoverAlpha = onHover[4], selfBg = hasBg(add) }
end
-- barsBottom flips edge Add's open foot to side 1 (TOP), matching edge tabs.
HopHopQuest.Set("ui.skin", "hophopquest")
HopHopQuest.Set("ui.growUp", true)
HopHopQuest.Set("ui.barsBottom", true)
HopHopQuest.Set("guideWindow.tabStyle", "edge"); draw(); draw()
local e = GF.TabStyleFrames().edge
local bottomFoot = { add = e.Add.psFootOf and e.Add.psFootOf() or 0, tab = e.tabs[1].psFootOf and e.tabs[1].psFootOf() or 0 }
emit({ rows = res, full = full, bottomFoot = bottomFoot })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest', 'HopHopQuest_Skins'], script }).emitted;
	const curated = new Set([
		'celestial', 'folio', 'tactical', 'obsidian', 'halo_craft',
		'ember', 'forest', 'mocha', 'nord', 'rose_pine',
		'class_hunter', 'class_mage', 'class_paladin', 'class_priest',
		'class_rogue', 'class_shaman', 'class_warlock', 'class_warrior',
	]);
	for (const r of out.rows) {
		const at = `${r.skin} ${r.tabs}`;
		assert.equal(r.activeSkin, r.skin, `${at}: skin applied without error/fallback`);
		assert.equal(r.noShadow, true, `${at}: no shadow of its own`);
		if (r.tabs === 'edge') {
			assert.equal(r.selfBg, true, `${at}: edge + button has visible backing`);
		} else if (curated.has(r.skin)) {
			assert.equal(r.selfBg, true, `${at}: curated strip + button has its own floating backing tile`);
		} else {
			assert.equal(r.selfBg || r.holderBg, true, `${at}: strip + button sits on visible backing`);
		}
		assert.equal(r.restMatch, true, `${at}: + glyph rests in icon color (${JSON.stringify(r.restColor)} vs ${JSON.stringify(r.wantRest)})`);
		assert.equal(r.hoverMatch, true, `${at}: + glyph brightens to iconHover on hover`);
		assert.equal(r.leaveMatch, true, `${at}: + glyph returns to icon color on leave`);
		assert.equal(r.transPainted, false, `${at}: transparent style draws no backing or border on +`);
		assert.equal(r.transIconAlpha, 1000, `${at}: transparent style keeps + glyph visible`);
	}
	for (const tabs of ['strip', 'edge']) {
		assert.equal(out.full[tabs].disabled, true, `${tabs}: + is disabled at 6 tabs`);
		assert.equal(out.full[tabs].restAlpha, 350, `${tabs}: + icon dims to 0.35 when full`);
		assert.equal(out.full[tabs].hoverAlpha, 350, `${tabs}: + icon stays dimmed on hover when full`);
		assert.equal(out.full[tabs].selfBg, true, `${tabs}: backing stays intact when full`);
	}
	assert.equal(out.bottomFoot.add, 1, 'barsBottom: edge + opens its top foot');
	assert.equal(out.bottomFoot.add, out.bottomFoot.tab, 'barsBottom: edge + matches edge tabs');
});

test('tab style dropdown reads a stored style matching the active layout default as Default (#6407)', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest', 'HopHopQuest_Skins', 'HopHopQuest_Options'],
		login: true,
		script: `
local ctrl
HopHopQuest.Widgets.OnOptionsRegistered(function(spec)
	for _, c in ipairs(spec.controls or {}) do
		if c.key == "guideWindow.tabStyle" and c.get and c.choices then ctrl = c end
	end
end)
assert(ctrl, "tabStyle dropdown registered")
-- Save "strip" while on Default layout (where Default is "underline"), then switch to Atlas (where Default is "strip").
HopHopQuest.Theme.SetLayout()
HopHopQuest.Set("guideWindow.tabStyle", "strip")
HopHopQuest.Theme.SetLayout("atlas")
local val = ctrl.get()
local choices = ctrl.choices()
local hasChoice = false
for _, c in ipairs(choices) do
	if c.value == val then hasChoice = true end
end
-- Saving a style that differs from Atlas's default ("edge") still returns that style.
HopHopQuest.Set("guideWindow.tabStyle", "edge")
local edgeVal = ctrl.get()
emit({ val = val, hasChoice = hasChoice, def = HopHopQuest.GetDefault("guideWindow.tabStyle"), stored = HopHopQuest.GetStored("guideWindow.tabStyle"), edgeVal = edgeVal })`,
	}).emitted;

	assert.equal(out.def, 'strip', 'Atlas layout default is strip');
	assert.equal(out.val, 'default', `Dropdown get() should return "default" when stored value matches active layout default: ${JSON.stringify(out)}`);
	assert.equal(out.hasChoice, true, 'Dropdown value must exist in choices() so raw internal key is never shown');
	assert.equal(out.edgeVal, 'edge', 'Explicit non-default style is still preserved');
});

test('Lanterns active pill tabs match tab height and hide stacked edge box rim (#6456)', () => {
	const script = SCRIPT.replace(/HopHopQuest\.Set\("guideWindow\.tabStyle", "edge"\)[\s\S]*$/, `
HopHopQuest.Set("ui.skin", "lanterns")
local function inspect(b)
	local caps, capRims, boxRims, capWidths = 0, 0, 0, {}
	for _, r in ipairs({ b:GetRegions() }) do
		if r:GetObjectType() == "Texture" and r:IsShown() then
			local tex = tostring(r:GetTexture() or "")
			if tex:find("cap%-rim") then
				capRims = capRims + 1
				capWidths[#capWidths + 1] = r:GetWidth()
			elseif tex:find("cap$") then
				caps = caps + 1
				capWidths[#capWidths + 1] = r:GetWidth()
			elseif tex:find("corner%-rim") then
				boxRims = boxRims + 1
			end
		end
	end
	return { h = b:GetHeight(), caps = caps, capRims = capRims, boxRims = boxRims, capWidths = capWidths }
end
HopHopQuest.Set("guideWindow.tabStyle", "edge"); draw(); draw()
local edge = inspect(GF.TabStyleFrames().edge.tabs[1])
HopHopQuest.Set("guideWindow.tabStyle", "strip"); draw(); draw()
local strip = inspect(GF.TabStyleFrames().side.tabs[1])
emit({ edge = edge, strip = strip, skin = HopHopQuest.Theme.SkinId() })`);
	const [out] = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest', 'HopHopQuest_Skins'], script }).emitted;
	assert.equal(out.skin, 'lanterns');
	assert.equal(out.edge.caps, 2, 'active edge tab draws both pill fill caps');
	assert.equal(out.edge.capRims, 2, 'active edge tab draws both pill rim caps');
	assert.equal(out.edge.boxRims, 0, 'active edge tab hides roundFrame corner-rim so rims never stack');
	assert.deepEqual(out.edge.capWidths, [12.5, 12.5, 12.5, 12.5], 'edge pill cap width tracks 25/2 instead of 10');
	assert.equal(out.strip.caps, 2);
	assert.equal(out.strip.capRims, 2);
	assert.deepEqual(out.strip.capWidths, [15, 15, 15, 15], 'strip pill cap width tracks floor(30/2)');
});
