//! A group quest the player said yes to (Engine.AnswerGroup "do", per character) is the player's choice: placement
//! never passes it as skipped earlier (Own.groupSaidYes in Own.earlierBefore and Own.applyEarlier). From a routing
//! report (Tauren Druid 43, Horde Stranglethorn 40-50, in a party): the login showed The Bloodsail ships (Cortello's
//! Riddle, `when group 624`), then the placement with the quest log in passed it as skipped earlier and sent the party
//! to Zul'Mamwe, also after Recalibrate. A "skip" still leaves the step out, and so does the answer for every group
//! quest (behavior.groupQuests "do"): it names no quest, so a character far on is not pulled back.

use super::engine_returning::{scene_of, Char, Open, Place};
use super::engine_scenarios::{play, FASTEST};
use serde_json::Value;

const GUIDE: &str = "forever/horde/40-50/01-stranglethorn-vale";

// The report's character (tools/replay-report.js made this start): finished quests, quest log, place, guide.
const SNAP: &str = r#"{"level":43,"xp":10630,"xpMax":106300,"map":1434,"x":33.58,"y":56.37,"done":[2,23,24,25,27,28,30,31,185,186,187,
188,189,190,191,192,194,195,201,213,216,235,356,421,422,423,424,425,429,430,435,437,438,439,440,441,447,449,450,
451,477,478,479,481,482,493,495,496,498,499,501,502,503,506,516,527,528,529,533,544,545,546,549,552,556,557,568,
569,575,577,581,582,583,584,595,596,597,599,600,605,606,607,629,638,639,642,651,655,662,663,664,665,666,668,669,
672,674,675,676,677,678,703,710,711,742,743,744,745,746,747,748,749,750,751,752,753,755,757,761,763,764,765,766,
767,768,769,771,772,773,775,776,780,781,819,824,832,833,843,844,845,846,848,849,850,851,852,853,855,858,860,861,
863,865,867,869,870,871,872,875,876,877,878,879,880,881,882,883,885,886,887,890,891,892,893,894,895,896,898,899,
900,901,902,903,905,906,908,909,914,959,962,1013,1014,1048,1049,1058,1087,1088,1098,1102,1104,1105,1106,1108,1109,
1111,1113,1130,1131,1144,1149,1150,1151,1152,1154,1159,1160,1175,1176,1177,1178,1180,1181,1182,1201,1202,1203,1206,
1218,1238,1239,1240,1251,1268,1269,1270,1273,1321,1322,1323,1358,1359,1365,1366,1419,1480,1483,1486,1487,1489,1490,
1491,1492,1656,1918,2258,2841,2842,2843,3094,3221,3261,3281,3341,3366,3369,3376,3523,3525,3921,3922,3923,4542,4767,
4770,4821,4841,4865,4881,4904,4921,4966,5041,5052,5062,5064,5147,5151,5361,5381,5561,5581,5722,5723,5724,5725,5726,
5727,5728,5729,5730,5741,5761,5762,5763,5881,5922,5930,5932,6002,6126,6132,6134,6142,6143,6161,6301,6361,6362,6363,
6364,6382,6383,6441,6462,6482,6503,6521,6522,6541,6544,6561,6563,6564,6565,6621,6627,6628,6641,6921,6922,6981,7926,
76156,78143,78145,78823,79007,79096,79097,79192,79624,79947,79950,79952,79974,79975,79976,79980,81570,91920,91921,
92401,92421,92422,92434,92458,92519,92706,93224,93225,93680,95189,95204,95216,95511,95663,95664,95682,95697,95748,
95770,95773,95775,95776,95791,95805,95883,95884,95885,95981,95998,96031,96047,96050,96056,96101,96130,96259,96261,
96294,96604,96605,96606,96607,96608,96626,96627,96628,96629,96630,96634,96638,96646,96652,96655,96656,96658,96659,
96661,96774,96982,96984,96986,96987,96988,96989,96994,96996,96997,97003,97017,97018,97045,97046,97074,97170,97171,
97188,97194,97196,97200,97203,97204,97205,97250,97253,97265,97287,97288,97289,97290,97291,97292,97328,97329,97331,
97446,97485,97538,97539,97903,97904,97906,97908,97919,97920,97922,97924,97931,97932,97934,97936,97942,97943,97946,
97949,97955,97956,97958,97960,97965,97967,97969,97971,98069,98070,98093,98094,98166,98251,98252,98289,98340,98341,
98342,98362,98393,98394,98396,98397,98404,98405,98424,98427,98430,98731,98738,98739,98823,99079,99080,99081,99082,
99101,99108,99156,99326,99411,99582],"log":[{"q":628,"title":"Quest 628","lines":[[0,1,"event"]],"pre":[]},{"q":95141,
"title":"Quest 95141","lines":[[1,1,"event"]],"pre":[]},{"q":193,"title":"Quest 193","lines":[[0,1,"event"]],"pre":[]},
{"q":196,"title":"Quest 196","lines":[[1,1,"event"]],"pre":[]},{"q":97332,"title":"Quest 97332","lines":[[1,1,"event"]],
"pre":[]},{"q":587,"title":"Quest 587","lines":[[0,1,"event"]],"pre":[]},{"q":576,"title":"Quest 576","lines":[[0,
1,"event"]],"pre":[]},{"q":209,"title":"Quest 209","lines":[[0,1,"event"]],"pre":[]},{"q":598,"title":"Quest 598",
"lines":[[0,1,"event"]],"pre":[]},{"q":617,"title":"Quest 617","lines":[[0,1,"event"]],"pre":[]},{"q":604,"title":"Quest 604",
"lines":[[0,3,"event"]],"pre":[]},{"q":97386,"title":"Quest 97386","lines":[[0,4,"event"]],"pre":[]},{"q":609,"title":"Quest 609",
"lines":[[0,3,"event"]],"pre":[]},{"q":621,"title":"Quest 621","lines":[[0,1,"event"]],"pre":[]},{"q":348,"title":"Quest 348",
"lines":[[0,1,"event"]],"pre":[]},{"q":1420,"title":"Quest 1420","lines":[[1,1,"event"]],"pre":[]},{"q":6626,"title":"Quest 6626",
"lines":[[0,3,"event"]],"pre":[]},{"q":93644,"title":"Quest 93644","lines":[[1,1,"event"]],"pre":[]},{"q":95789,
"title":"Quest 95789","lines":[[0,1,"event"]],"pre":[]},{"q":2932,"title":"Quest 2932","lines":[[0,1,"event"]],
"pre":[]},{"q":1394,"title":"Quest 1394","lines":[[1,1,"event"]],"pre":[]},{"q":1183,"title":"Quest 1183","lines":[[1,
1,"event"]],"pre":[]},{"q":1137,"title":"Quest 1137","lines":[[1,1,"event"]],"pre":[]},{"q":709,"title":"Quest 709",
"lines":[[0,1,"event"]],"pre":[]},{"q":2864,"title":"Quest 2864","lines":[[1,1,"event"]],"pre":[]},{"q":96775,"title":"Quest 96775",
"lines":[[0,1,"event"]],"pre":[]},{"q":8746,"title":"Quest 8746","lines":[[0,2,"event"]],"pre":[]},{"q":6963,"title":"Quest 6963",
"lines":[[1,1,"event"]],"pre":[]},{"q":6964,"title":"Quest 6964","lines":[[1,1,"event"]],"pre":[]},{"q":6962,"title":"Quest 6962",
"lines":[[0,2,"event"]],"pre":[]}],"items":[],"known":[],"recent":[],"guide":"forever/horde/40-50/01-stranglethorn-vale"}"#;

// The guide steps the report names, as planned with the guide's 3 feeder steps.
const RIDDLE: &str = "63:1"; // The Bloodsail ships: collect Cortello's Riddle, accept 624
const ZULMAMWE: &str = "65:1"; // Zul'Mamwe: collect Skullsplitter Tusk (209)

// The guide goal the arrow takes first after `lua` set the saved answers and the player pressed Recalibrate
// (Engine.SyncPlacement), at `level`.
fn first_goal(level: u32, lua: &str) -> String {
	let mut snap: Value = serde_json::from_str(SNAP).expect("the start is JSON");
	snap["level"] = level.into();
	let c: &'static Char = Box::leak(Box::new(("replay-tauren-druid", "Horde", "Tauren", "DRUID", level, "")));
	let start = ("replay-tauren-druid", "replay-tauren-druid", level);
	let (mut scene, _, _) = scene_of(c, &start, &snap, 0, Place::Left, Open::Own);
	assert_eq!(scene.guide, GUIDE);
	scene = scene.with(FASTEST);
	scene.seconds = 20;
	scene.stop_level = 0;
	scene.lua = format!("{}\n{lua}\nHopHopQuest.Engine.SyncPlacement(); stub.advance(1)\n", scene.lua);
	scene.opts = format!("{} arrowLog = true,", scene.opts);
	let m = play(&scene);
	let first = m["arrowLog"].as_array().and_then(|l| l.iter().find(|e| e["from"] == "guide"));
	first.and_then(|e| e["key"].as_str()).unwrap_or("none").to_string()
}

fn answer(q: u32, a: &str) -> String {
	format!("HopHopQuest.Engine.AnswerGroup({q}, \"{a}\"); stub.advance(0.3)")
}

// The report's case: the player said yes to Cortello's Riddle, so Recalibrate keeps its step.
#[test]
fn a_group_quest_said_yes_to_is_not_passed_as_skipped_earlier() {
	assert_eq!(first_goal(43, &answer(624, "do")), RIDDLE);
}

// A save from zip 34 already lists the Riddle as skipped earlier: the yes takes it back.
#[test]
fn a_saved_skipped_earlier_mark_gives_way_to_a_yes() {
	let lua = format!("HopHopQuest.CharState().earlier[\"{GUIDE}\"] = {{ [624] = true }}\nHopHopQuest.CharState().groupQuests[624] = \"do\"");
	assert_eq!(first_goal(43, &lua), RIDDLE);
}

// Unanswered, the step asks (Own.groupPending), as before.
#[test]
fn an_unanswered_group_quest_still_holds_its_step() {
	assert_eq!(first_goal(43, ""), RIDDLE);
}

// A "skip" leaves the step out: the guide goes on to Zul'Mamwe.
#[test]
fn a_skipped_group_quest_still_passes() {
	assert_eq!(first_goal(43, &answer(624, "skip")), ZULMAMWE);
}

// The answer for every group quest names no quest: placement passes the untaken Riddle behind the progress, as it
// did before Own.groupSaidYes, so a character far on is not pulled back to it.
#[test]
fn the_answer_for_every_group_quest_does_not_pull_the_player_back() {
	assert_eq!(first_goal(43, "HopHopQuest.Set(\"behavior.groupQuests\", \"do\"); stub.advance(0.3)"), ZULMAMWE);
}

// A character far past the guide (level 58) with an old yes: the Riddle is grey, so the catch-up leaves it out and
// placement does not pull them back to it.
#[test]
fn a_far_past_character_is_not_pulled_back_by_an_old_yes() {
	assert_ne!(first_goal(58, &answer(624, "do")), RIDDLE);
}
