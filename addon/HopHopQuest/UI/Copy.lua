-- A small window holding text to copy (a position from /hophopquest where, a
-- link): the band with a title, a read-only copy box with the text selected
-- and focused, and how to copy it. The ✕ and Escape close it.
-- UI.ShowCopy(title, text, opts), or SHOW_COPY(title, text) from Core.
-- opts: { icon = media name shown before the title, iconColor = palette
-- name (default text), hint = the line above the box, view = the most
-- lines the box shows at once, width = the window's width }; the HopHopQuest
-- Discord's invite comes with its mark (UI/Report.lua). A text of more
-- lines than `view` scrolls in a well of that height (the routing report,
-- UI/RoutingReport.lua); a shorter one is as tall as it is.
--
-- Built on first use; colours are Theme tokens only.

local ADDON, ns = ...
local UI, Theme, W, Anim = ns.UI, ns.Theme, ns.Widgets, ns.Anim
local L = ns.L

local WIDTH = 360
local PAD = 24
local HEAD_H = 56

local VIEW_LINE = 12 -- the scrolling box's small font: points of one line
local F

local function build()
	F = CreateFrame("Frame", "HopHopQuestCopy", ns.UIParent)
	F:SetFrameStrata("DIALOG")
	F:SetToplevel(true)
	F:SetClampedToScreen(true)
	F:EnableMouse(true)
	F:SetMovable(true)
	F:SetWidth(WIDTH)
	F:SetPoint("CENTER", UIParent, "CENTER", 0, 120)
	F:Hide()
	Theme.Skin(F, "window")

	local head = CreateFrame("Frame", nil, F)
	head:SetPoint("TOPLEFT", F, "TOPLEFT", 1, -1)
	head:SetPoint("TOPRIGHT", F, "TOPRIGHT", -1, -1)
	head:SetHeight(HEAD_H)
	ns.DragWindow(head, F)
	F.Head = head
	F.Band = Theme.Band(head, "BACKGROUND", -5)
	F.Band:SetAllPoints(head)
	F.Band:SetTexCoord(Theme.BandCoords(WIDTH - 2, HEAD_H))
	-- The house window's light: the gold rim over a faint haze in the band.
	W.Haze(head, { width = WIDTH * 0.9, height = HEAD_H })
	W.Rim(F, { width = WIDTH * 0.7 })
	F.Close = W.IconButton(head, "close", 28, L["Close"], function() F:Hide() end, 14)
	F.Close:SetPoint("TOPRIGHT", head, "TOPRIGHT", -12, -14)
	W.FrameClose(F, F.Close)
	F.Icon = head:CreateTexture(nil, "ARTWORK")
	F.Icon:SetSize(28, 28)
	F.Icon:SetPoint("LEFT", head, "LEFT", PAD - 2, 0)
	F.Icon:Hide()
	F.Title = W.Text(head, "title", "text")
	F.Title:SetPoint("RIGHT", F.Close, "LEFT", -8, 0)
	F.Title:SetJustifyH("LEFT")
	F.Title:SetWordWrap(false)

	F.Hint = W.Text(F, "note", "textDim")
	F.Hint:SetPoint("TOPLEFT", F, "TOPLEFT", PAD, -(HEAD_H + 12))
	F.Hint:SetWidth(WIDTH - PAD * 2)
	F.Hint:SetJustifyH("LEFT")
	F.Hint:SetWordWrap(true)

	F:SetScript("OnShow", function(self) Anim.To(self, "alpha", 0, 1, Anim.FAST, "out") end)
	ns.CloseOnEscape("HopHopQuestCopy")
	if ns.Gamepad and ns.Gamepad.Register then ns.Gamepad.Register(F, {}) end
end

-- One line (a link): a box of one line, which scrolls sideways. F.Box is
-- the box showing, this one or a scrolled one.
local function single()
	local b = rawget(F, "Single")
	if not b then
		b = W.CopyBox(F, { lines = 1 })
		-- Escape in the box closes the window (the text is copied by then).
		b:SetScript("OnEscapePressed", function() F:Hide() end)
		F.Single = b
	end
	return b
end

-- More lines (a perf report, the login times, the routing report): a box as tall as its text wraps to, measured in its
-- font at its inner width, in a well that shows at most VIEW_MAX of it (or opts.view lines, in the report's small font)
-- and scrolls the rest, as the report window's box (UI/Report.lua). It was a box of one row per line break, which a long
-- line's wrapped rows ran out of, past the window's edge. One per font, built once.
local VIEW_MAX = 300
local function scrolled(small)
	F.scrolls = F.scrolls or {}
	local key = small and "small" or "plain"
	local s = F.scrolls[key]
	if s then return s end
	local well = CreateFrame("Frame", nil, F)
	local sf = W.Scroll(well)
	sf:SetAllPoints(well)
	local b = W.ScrollChild(sf, W.CopyBox(sf, { lines = 2, well = well }))
	if small then Theme.Font(b, "small") end
	b:SetScript("OnEscapePressed", function() F:Hide() end)
	well:EnableMouse(true)
	well:SetScript("OnMouseUp", function() W.SelectCopy(b) end)
	-- The text in the box's font at its inner width: what its height is measured on. Hidden, never alpha 0
	-- (UI/Report.lua's measure, #1753).
	local m = W.Text(F, small and "small" or "label", "text")
	m:SetJustifyH("LEFT")
	m:SetWordWrap(true)
	m:SetNonSpaceWrap(true)
	m:Hide()
	s = { well = well, scroll = sf, box = b, measure = m }
	-- The report's box (opts.view) keeps its own names (tests and the report window read them); the plain one is F.Long.
	if small then
		F.ScrollWell, F.ScrollView, F.ScrollBox, F.ScrollMeasure = well, sf, b, m
	else
		F.Well, F.Scroll, F.Long, F.Measure = well, sf, b, m
	end
	F.scrolls[key] = s
	return s
end

function UI.ShowCopy(title, text, opts)
	if not F then build() end
	opts = opts or {}
	text = text or ""
	local lines = 1
	for _ in text:gmatch("\n") do lines = lines + 1 end
	local width = opts.width or WIDTH
	F:SetWidth(width)
	F.Band:SetTexCoord(Theme.BandCoords(width - 2, HEAD_H))
	F.Hint:SetWidth(width - PAD * 2)
	F.Title:SetText(title or "")
	F.Title:ClearAllPoints()
	F.Title:SetPoint("RIGHT", F.Close, "LEFT", -8, 0)
	if opts.icon then
		F.Icon:SetTexture(Theme.Media(opts.icon))
		W.Color(F.Icon, opts.iconColor or "text")
		F.Icon:Show()
		F.Title:SetPoint("LEFT", F.Icon, "RIGHT", 10, 0)
	else
		F.Icon:Hide()
		F.Title:SetPoint("LEFT", F.Head, "LEFT", PAD, 0)
	end
	F.Hint:SetText(opts.hint or L["Selected for you: copy it with Ctrl+C (Cmd+C on a Mac), then press Escape."])
	local inner = width - PAD * 2
	if rawget(F, "Single") then F.Single:Hide() end
	if rawget(F, "Box") then F.Box:Hide() end
	for _, s in pairs(F.scrolls or {}) do s.well:Hide() end
	local b, shown, scroll
	if lines == 1 then
		b = single()
		b:SetWidth(inner)
		shown = b
	else
		local small = opts.view ~= nil
		scroll = scrolled(small)
		b = scroll.box
		scroll.well:SetWidth(inner)
		b:SetWidth(inner)
		scroll.measure:SetWidth(inner - 20)
		scroll.measure:SetText(text)
		local unit = small and VIEW_LINE or 16
		local content = math.floor(math.max(scroll.measure:GetStringHeight(), lines * unit) + 16 + 0.5)
		local view = math.min(content, small and opts.view * VIEW_LINE + 16 or VIEW_MAX)
		b:SetHeight(content)
		scroll.well:SetHeight(view)
		W.SetScrollContent(scroll.scroll, content, view)
		shown = scroll.well
	end
	shown:ClearAllPoints()
	shown:SetPoint("TOPLEFT", F.Hint, "BOTTOMLEFT", 0, -10)
	shown:Show()
	b:Show()
	-- F.Box is the plain box showing (a link, or a text of some lines); the report's scrolled box is F.ScrollBox.
	if not (scroll and opts.view ~= nil) then F.Box = b end
	W.SetCopyText(b, text)
	if scroll then W.ScrollTo(scroll.scroll, 0) end
	F:SetHeight(HEAD_H + 12 + F.Hint:GetStringHeight() + 10 + shown:GetHeight() + PAD)
	F:Show()
	F:Raise()
	W.SelectCopy(b)
end

ns.On("SHOW_COPY", function(title, text) UI.ShowCopy(title, text) end)
