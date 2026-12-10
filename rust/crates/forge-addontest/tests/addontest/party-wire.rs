//! Quests/PartyWire.lua (fork): party sync talks to members who still run the addon under its old name (the old prefix) and tells builds
//! apart. Against the fake client (tests/lua/stub_world.lua, tests/lua/stub_party.lua), as party.rs.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: &[&str] = &["Core/Core.xml", "Core/ForkFlags.lua", "Quests/PartyWire.lua", "Quests/Party.lua"];
// The prefix the addon's old name sends on (Quests/PartyWire.lua Wire.LEGACY).
const OLD: &str = "Polestar"; // rename:keep
const ON: &str = "HopHopQuestDB = { schema = 1, settings = { party = { share = true, show = true } } }";

const HELPERS: &str = r#"
local P, W, p, w = HopHopQuest.Party, HopHopQuest.PartyWire, stub.party, stub.world
local OLD = W.LEGACY
-- What went out since the last look: "prefix text", the unit messages left out unless `units`.
local function sent(units)
	local out = {}
	for _, m in ipairs(p.sent) do
		if units or m.text:sub(1, 3) ~= "2U|" then out[#out + 1] = m.prefix .. " " .. m.text end
	end
	p.sent = {}
	return out
end
local function counts()
	local out = {}
	for _, m in ipairs(P.Members()) do
		for q, c in pairs(m.quests) do out[#out + 1] = m.name .. " " .. q .. ":" .. c[1][1] .. "/" .. c[1][2] end
	end
	table.sort(out)
	return out
end
"#;

fn live(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_party.lua"],
		before: String::new(),
		saved: vec![("HopHopQuest".to_string(), ON.to_string())],
		addons: vec![Addon::files("HopHopQuest", FILES)],
		login: true,
		script: format!("{HELPERS}\nw.accept(33, {{ {{ text = \"Wolves slain: 0/8\", required = 8 }} }}, \"Wolves\")\nstub.advance(0.5)\n{script}"),
	})
}

// A friend on the old name says hello on the old prefix: heard, answered on both prefixes, their counts show, one notice.
#[test]
fn party_a_friend_on_the_old_name_is_heard_answered_and_shown() {
	let out = live(
		r#"
stub.messages = {}
p.join("Ana")
stub.advance(7)
sent()
p.receive("Ana-TestRealm", "1H|0.4.5", "PARTY", OLD)
stub.advance(7)
emit(sent())
p.receive("Ana-TestRealm", "1|33:3/8", "PARTY", OLD)
stub.advance(1)
emit(counts())
emit(stub.messages)
emit(C_ChatInfo.IsAddonMessagePrefixRegistered(OLD))"#,
	);
	let went: Vec<&str> = out[0].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
	assert!(went.contains(&"HopHopQuest 1R|33:0/8"), "{went:?}");
	assert!(went.contains(&format!("{OLD} 1R|33:0/8").as_str()), "the snapshot also goes where the friend reads: {went:?}");
	assert_eq!(out[1], json!(["Ana 33:3/8"]));
	let said = out[2].as_array().unwrap().iter().filter(|m| m.as_str().unwrap().contains(&format!("runs {OLD}, not HopHopQuest"))).count();
	assert_eq!(said, 1, "{:?}", out[2]);
	assert_eq!(out[3], true);
}

// Our hello goes on both prefixes, so a friend on the old name hears it; with nobody there the rest stays on ours.
#[test]
fn party_the_hello_goes_on_both_prefixes_the_rest_on_ours_alone() {
	let out = live(
		r#"
p.join("Ana")
stub.advance(7)
emit(sent())
p.receive("Ana-TestRealm", "1R|33:1/8")
stub.advance(7)
emit(sent())"#,
	);
	assert_eq!(out[0], json!(["HopHopQuest 1H|0.1.0-test", format!("{OLD} 1H|0.1.0-test")]));
	let went: Vec<&str> = out[1].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
	assert!(!went.is_empty() && went.iter().all(|t| t.starts_with("HopHopQuest ")), "{went:?}");
}

// A member on HopHopQuest sends on the old prefix too while a friend on the old name is in the party: that copy is not read twice.
#[test]
fn party_a_hophopquest_member_s_copy_on_the_old_prefix_is_dropped() {
	let out = live(
		r#"
p.join("Ana")
stub.advance(7)
p.receive("Ana-TestRealm", "1S|33:4/8")
p.receive("Ana-TestRealm", "1S|33:4/8", "PARTY", OLD)
p.receive("Ana-TestRealm", "1|33:5/8", "PARTY", OLD)
stub.advance(1)
emit(counts())"#,
	);
	assert_eq!(out[0], json!(["Ana 33:4/8"]), "the copy on the old prefix is not read");
}

// A build a friend on the old name runs is no HopHopQuest build: only a HopHopQuest member's unit message tells the
// update notices, and no chat line says a newer version is out for the old name.
#[test]
fn party_a_friend_on_the_old_name_tells_no_update_notice() {
	let out = live(
		r#"
local U = HopHopQuest.Update
stub.addonMeta.HopHopQuest = { ["X-Build-Number"] = "23" }
HopHopQuest.version = "0.1.0"
stub.messages = {}
p.join("Ana")
stub.advance(7)
p.receive("Ana-TestRealm", "1H|0.1.5", "PARTY", OLD)
p.receive("Ana-TestRealm", "2U|12|40|1|2|0.1.5|n=30", "PARTY", OLD)
stub.advance(1)
emit({ latest = U.Latest() or false, peer = (HopHopQuestDB.update or {}).peer or false })
local said = 0
for _, m in ipairs(stub.messages) do
	if tostring(m):find("newer version is out", 1, true) or tostring(m):find("is on HopHopQuest", 1, true) then said = said + 1 end
end
emit(said)
p.receive("Ana-TestRealm", "2U|12|41|1|2|0.1.5|n=30")
stub.advance(1)
emit({ latest = U.Latest() or false })"#,
	);
	assert_eq!(out[0], json!({ "latest": false, "peer": false }), "the old name's build counts for nothing");
	assert_eq!(out[1], json!(0), "no chat line says a newer HopHopQuest is out for the old name");
	assert_eq!(out[2], json!({ "latest": 30 }), "a HopHopQuest member's build still does");
}

// The switch off: the old prefix is neither read nor sent on.
#[test]
fn party_the_switch_off_keeps_to_hophopquest() {
	let out = live(
		r#"
HopHopQuest.Set("fork.partyOldName", false)
p.join("Ana")
stub.advance(7)
emit(sent())
p.receive("Ana-TestRealm", "1S|33:3/8", "PARTY", OLD)
stub.advance(1)
emit(counts())"#,
	);
	assert_eq!(out[0], json!(["HopHopQuest 1H|0.1.0-test"]));
	assert!(out[1] == json!([]) || out[1] == json!({}), "nothing read from the old prefix: {}", out[1]);
}

// The build rides after the version on "2U|", marked "b=": a reader that stops at the version reads the same version.
#[test]
fn party_the_unit_message_carries_the_build_after_the_version() {
	let out = live(
		r#"
local text = P.EncodeUnit({ level = 12, xp = 40, class = 1, race = 2, version = "0.4.5", build = "abc1234" })
emit(text)
local u = P.DecodeUnit(text)
emit({ u.version, u.build })
local old = P.DecodeUnit("2U|12|40|1|2|0.4.5")
emit({ old.version, old.build or false })
local later = P.DecodeUnit("2U|12|40|1|2|0.4.5|later")
emit({ later.version, later.build or false })"#,
	);
	assert_eq!(out[0], "2U|12|40|1|2|0.4.5|b=abc1234");
	assert_eq!(out[1], json!(["0.4.5", "abc1234"]));
	assert_eq!(out[2], json!(["0.4.5", false]));
	assert_eq!(out[3], json!(["0.4.5", false]), "a later field without the mark is not a build");
}

// A member on another build of the same version: one notice, and the step hint goes out before our place, so their copy
// of the guide finds our step by its quests. Before, the same version meant no hint and no notice.
#[test]
fn party_a_member_on_another_build_gets_the_hint_and_one_notice() {
	let out = live(
		r#"
stub.addonMeta.HopHopQuest = { ["X-Build"] = "aaa1111" }
stub.messages = {}
p.join("Ana")
stub.advance(7)
p.receive("Ana-TestRealm", "1R|33:1/8")
p.receive("Ana-TestRealm", "2U|12|40|1|2|0.1.0-test|b=bbb2222")
p.receive("Ana-TestRealm", "2U|12|41|1|2|0.1.0-test|b=bbb2222")
stub.advance(7)
local said = 0
for _, m in ipairs(stub.messages) do if m:find("runs another HopHopQuest build (bbb2222; yours is aaa1111)", 1, true) then said = said + 1 end end
emit(said)
emit(W.Differs("Ana"))
local units = {}
for _, m in ipairs(p.sent) do if m.text:sub(1, 3) == "2U|" then units[#units + 1] = m.text end end
emit(units[#units] or false)"#,
	);
	assert_eq!(out[0], 1);
	assert_eq!(out[1], true);
	assert!(out[2].as_str().unwrap_or("").ends_with("|0.1.0-test|b=aaa1111"), "our unit message carries our build: {}", out[2]);
}
