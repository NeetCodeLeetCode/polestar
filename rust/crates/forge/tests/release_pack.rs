//! `forge release pack` on the compiler's fixtures (tests/fixtures/dsl, tests/fixtures/packs) and fake addon
//! folders: our release's two zips and SHA256SUMS, reproducible, with the GPL and the players' README in
//! HopHopQuest/, the built data addons in and the others named, the Codex refused unless release-safe; another
//! pack's zip with exactly its built files; the missing-data, invalid-pack and foreign-folder refusals.

use forge_release::zip::read_zip;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap()
}

fn fixture(rel: &str) -> String {
	repo().join(rel).to_string_lossy().into_owned()
}

fn tmp(name: &str) -> PathBuf {
	let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-pack").join(name);
	let _ = std::fs::remove_dir_all(&d);
	std::fs::create_dir_all(&d).unwrap();
	d
}

struct Run {
	status: i32,
	stdout: String,
	stderr: String,
}

impl Run {
	fn out(&self) -> String {
		format!("{}{}", self.stdout, self.stderr)
	}
}

fn forge(cwd: &Path, args: &[&str]) -> Run {
	let o = Command::new(env!("CARGO_BIN_EXE_forge")).current_dir(cwd).arg("release").arg("pack").args(args).output().unwrap();
	Run { status: o.status.code().unwrap_or(-1), stdout: String::from_utf8(o.stdout).unwrap(), stderr: String::from_utf8(o.stderr).unwrap() }
}

const VERSION: &str = "0.1.0";
const RELEASE: [&str; 7] = ["HopHopQuest", "HopHopQuest_Guides", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Recorder", "HopHopQuest_Codex"];

/// Addon folders as the release reads them (tests/helpers/cli.js fakeAddons): a TOC with the version, a
/// Main.lua, a hidden file never shipped, and a release-safe Codex.
fn fake_addons(dir: &Path, names: &[&str]) {
	for n in names {
		let d = dir.join(n);
		std::fs::create_dir_all(&d).unwrap();
		let files = if *n == "HopHopQuest_Guides" { format!("{}\n\nPack.lua\nMapFrames.lua\nGuides.lua", forge_guide::format::toc_marker()) } else { "\nMain.lua".into() };
		std::fs::write(d.join(format!("{n}.toc")), format!("## Interface: 16001\n## Title: {n}\n## Version: {VERSION}\n{files}\n")).unwrap();
		if *n != "HopHopQuest_Guides" {
			std::fs::write(d.join("Main.lua"), format!("local ADDON, ns = ...\n-- {n}\n")).unwrap();
		}
		if *n == "HopHopQuest_Codex" {
			std::fs::write(d.join("Meta.lua"), "C.Register(\"meta\", {\n\tlocalExtras = false,\n\tsources = {\n\t\t{\n\t\t\tname = \"pfQuest\",\n\t\t},\n\t},\n})\n").unwrap();
			std::fs::write(d.join("LICENSE-DATA.txt"), "HopHopQuest Codex: third-party notices\n").unwrap();
		}
		if *n == "HopHopQuest_QuestDB" || *n == "HopHopQuest_ItemDB" || forge_guide::locales::LOCALE_CODES.iter().any(|l| *n == forge_guide::toc::language_addon(l)) {
			std::fs::write(d.join("LICENSE-DATA.txt"), format!("{n}: third-party notices\n")).unwrap();
		}
		std::fs::write(d.join(".hidden"), "not shipped\n").unwrap();
	}
}

/// A checkout of our release: package.json, guides/pack.json, LICENSE and addon/ with `addons`.
fn checkout(name: &str, addons: &[&str]) -> PathBuf {
	let root = tmp(name);
	std::fs::write(root.join("package.json"), format!("{{\n  \"name\": \"hophopquest\",\n  \"version\": \"{VERSION}\",\n  \"private\": true\n}}\n")).unwrap();
	std::fs::create_dir_all(root.join("guides")).unwrap();
	std::fs::write(root.join("guides/pack.json"), format!("{{\n\t\"id\": \"guides\",\n\t\"title\": \"HopHopQuest Guides\",\n\t\"author\": \"HopHopQuest\",\n\t\"version\": \"{VERSION}\",\n\t\"license\": \"GPL-3.0-only\",\n\t\"folder\": \"HopHopQuest_Guides\"\n}}\n")).unwrap();
	std::fs::copy(repo().join("LICENSE"), root.join("LICENSE")).unwrap();
	fake_addons(&root.join("addon"), addons);
	root
}

/// `forge release pack` of our release from checkout `root` with the fixture guides and data.
fn pack_ours(root: &Path, dist: &Path) -> Run {
	let (g, d) = (fixture("tests/fixtures/dsl/guides"), fixture("tests/fixtures/dsl/data"));
	forge(root, &["--root", &root.to_string_lossy(), "--guides", &g, "--data", &d, "--dist", &dist.to_string_lossy()])
}

fn names(zip: &Path) -> Vec<String> {
	read_zip(&std::fs::read(zip).unwrap(), u64::MAX).unwrap().into_iter().map(|e| e.name).collect()
}

fn list(dir: &Path) -> Vec<String> {
	let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
	v.sort();
	v
}

fn python_ok(args: &[&str]) -> Option<bool> {
	Command::new("python3").arg("-m").arg("zipfile").args(args).output().ok().map(|o| o.status.success())
}

#[test]
fn pack_zips_hophopquest_guides_nav_and_codex_and_the_recorder_separately_reproducibly() {
	let root = checkout("ours", &RELEASE);
	let dists = [root.join("dist1"), root.join("dist2")];
	for d in &dists {
		let r = pack_ours(&root, d);
		assert_eq!(r.status, 0, "{}", r.out());
		assert_eq!(list(d), [format!("HopHopQuest-{VERSION}.zip"), format!("HopHopQuest_Recorder-{VERSION}.zip"), "SHA256SUMS".into()]);
	}
	for f in [format!("HopHopQuest-{VERSION}.zip"), format!("HopHopQuest_Recorder-{VERSION}.zip"), "SHA256SUMS".into()] {
		assert_eq!(std::fs::read(dists[0].join(&f)).unwrap(), std::fs::read(dists[1].join(&f)).unwrap(), "{f} differs between runs");
	}
	let zip = dists[0].join(format!("HopHopQuest-{VERSION}.zip"));
	assert_eq!(
		names(&zip),
		[
			"HopHopQuest/",
			"HopHopQuest/LICENSE",
			"HopHopQuest/README.txt",
			"HopHopQuest/Main.lua",
			"HopHopQuest/HopHopQuest.toc",
			"HopHopQuest_Guides/",
			"HopHopQuest_Guides/Guides.lua",
			"HopHopQuest_Guides/LICENSE-DATA.txt",
			"HopHopQuest_Guides/MapFrames.lua",
			"HopHopQuest_Guides/Pack.lua",
			"HopHopQuest_Guides/HopHopQuest_Guides.toc",
			"HopHopQuest_Nav/",
			"HopHopQuest_Nav/Main.lua",
			"HopHopQuest_Nav/HopHopQuest_Nav.toc",
			"HopHopQuest_FreeMode/",
			"HopHopQuest_FreeMode/Main.lua",
			"HopHopQuest_FreeMode/HopHopQuest_FreeMode.toc",
			"HopHopQuest_Options/",
			"HopHopQuest_Options/Main.lua",
			"HopHopQuest_Options/HopHopQuest_Options.toc",
			// The fixture guides are Alliance guides: our pack's Alliance part, built by the pack (format 8).
			"HopHopQuest_Guides_Alliance/",
			"HopHopQuest_Guides_Alliance/Guides.lua",
			"HopHopQuest_Guides_Alliance/LICENSE-DATA.txt",
			"HopHopQuest_Guides_Alliance/HopHopQuest_Guides_Alliance.toc",
			"HopHopQuest_Codex/",
			"HopHopQuest_Codex/LICENSE-DATA.txt",
			"HopHopQuest_Codex/Main.lua",
			"HopHopQuest_Codex/Meta.lua",
			"HopHopQuest_Codex/HopHopQuest_Codex.toc",
		]
	);
	assert_eq!(
		names(&dists[0].join(format!("HopHopQuest_Recorder-{VERSION}.zip"))),
		["HopHopQuest_Recorder/", "HopHopQuest_Recorder/LICENSE", "HopHopQuest_Recorder/Main.lua", "HopHopQuest_Recorder/HopHopQuest_Recorder.toc"]
	);
	// Another implementation reads them too, when there is one.
	if python_ok(&["--help"]).is_some() {
		assert_eq!(python_ok(&["-t", &zip.to_string_lossy()]), Some(true));
	}
}

#[test]
fn pack_leaves_hophopquest_arcade_out_of_the_release_even_when_present() {
	let mut addons = RELEASE.to_vec();
	addons.push("HopHopQuest_Arcade");
	let root = checkout("with-arcade", &addons);
	// HopHopQuest_Arcade lives in its own repository with its own version numbers: pack neither ships it nor
	// checks its TOC version.
	let arcade_toc = root.join("addon/HopHopQuest_Arcade/HopHopQuest_Arcade.toc");
	std::fs::write(&arcade_toc, "## Interface: 16001\n## Title: HopHopQuest Arcade\n## Version: 0.5.0\n\nMain.lua\n").unwrap();
	let dists = [root.join("dist1"), root.join("dist2")];
	let want_files = [format!("HopHopQuest-{VERSION}.zip"), format!("HopHopQuest_Recorder-{VERSION}.zip"), "SHA256SUMS".into()];
	for d in &dists {
		let r = pack_ours(&root, d);
		assert_eq!(r.status, 0, "{}", r.out());
		assert_eq!(list(d), want_files);
		assert!(!r.stderr.contains("HopHopQuest_Arcade.toc"), "{}", r.stderr);
	}
	for f in &want_files {
		assert_eq!(std::fs::read(dists[0].join(f)).unwrap(), std::fs::read(dists[1].join(f)).unwrap(), "{f} differs between runs");
	}
	// Main release zip never contains HopHopQuest_Arcade, and no HopHopQuest_Arcade zip is written.
	assert!(!dists[0].join(format!("HopHopQuest_Arcade-{VERSION}.zip")).exists());
	let main_zip = dists[0].join(format!("HopHopQuest-{VERSION}.zip"));
	assert!(!names(&main_zip).iter().any(|n| n.starts_with("HopHopQuest_Arcade/")));
	let main_files = read_zip(&std::fs::read(&main_zip).unwrap(), u64::MAX).unwrap();
	let readme = String::from_utf8(main_files.iter().find(|e| e.name == "HopHopQuest/README.txt").unwrap().data.clone()).unwrap();
	assert!(!readme.contains("     HopHopQuest_Arcade\r\n"));
	assert!(readme.contains("\r\nHopHopQuest Arcade is a separate optional addon (Polestar Client or CurseForge).\r\n"));
	assert!(!readme.contains("HopHopQuest_Arcade (a separate zip)"));
	// SHA256SUMS covers only HopHopQuest and HopHopQuest_Recorder.
	let sums = std::fs::read_to_string(dists[0].join("SHA256SUMS")).unwrap();
	assert!(!sums.contains("HopHopQuest_Arcade"));
	let want_sums: String = [format!("HopHopQuest-{VERSION}.zip"), format!("HopHopQuest_Recorder-{VERSION}.zip")]
		.iter()
		.map(|f| format!("{}  {f}\n", forge_release::pack::sha256_hex(&std::fs::read(dists[0].join(f)).unwrap())))
		.collect();
	assert_eq!(sums, want_sums);
	if Command::new("sha256sum").arg("--version").output().is_ok() {
		assert!(Command::new("sha256sum").arg("-c").arg("SHA256SUMS").current_dir(&dists[0]).output().unwrap().status.success());
	}
}

#[test]
fn the_hophopquest_folder_carries_the_gpl_and_install_steps_naming_every_folder_shipped() {
	let mut addons = RELEASE.to_vec();
	addons.extend(["HopHopQuest_QuestDB", "HopHopQuest_ItemDB"]);
	let root = checkout("readme", &addons);
	let r = pack_ours(&root, &root.join("dist"));
	assert_eq!(r.status, 0, "{}", r.out());
	let files = read_zip(&std::fs::read(root.join(format!("dist/HopHopQuest-{VERSION}.zip"))).unwrap(), u64::MAX).unwrap();
	let get = |n: &str| files.iter().find(|e| e.name == n).unwrap().data.clone();
	assert_eq!(get("HopHopQuest/LICENSE"), std::fs::read(repo().join("LICENSE")).unwrap());
	let readme = String::from_utf8(get("HopHopQuest/README.txt")).unwrap();
	assert!(readme.starts_with(&format!("HopHopQuest {VERSION}\r\n")));
	for n in ["HopHopQuest", "HopHopQuest_Guides", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_QuestDB", "HopHopQuest_ItemDB", "HopHopQuest_Codex"] {
		assert!(readme.contains(&format!("\r\n     {n}\r\n")), "{n}");
	}
	assert!(!readme.contains("     HopHopQuest_Recorder\r\n"));
	// The adapted GPL-3.0-or-later code inside HopHopQuest/ is named where it ships.
	assert!(String::from_utf8(get("HopHopQuest/LICENSE")).unwrap().contains("\nPortions Copyright (C) 2026 Cillian Berragan (Shortest Path Forever,\n"));
}

#[test]
fn pack_writes_sha256sums_for_the_zips_it_wrote() {
	let root = checkout("sums", &RELEASE);
	let dist = root.join("dist");
	assert_eq!(pack_ours(&root, &dist).status, 0);
	let want: String = [format!("HopHopQuest-{VERSION}.zip"), format!("HopHopQuest_Recorder-{VERSION}.zip")]
		.iter()
		.map(|f| format!("{}  {f}\n", forge_release::pack::sha256_hex(&std::fs::read(dist.join(f)).unwrap())))
		.collect();
	assert_eq!(std::fs::read_to_string(dist.join("SHA256SUMS")).unwrap(), want);
	if Command::new("sha256sum").arg("--version").output().is_ok() {
		assert!(Command::new("sha256sum").arg("-c").arg("SHA256SUMS").current_dir(&dist).output().unwrap().status.success());
	}
}

#[test]
fn the_release_zip_includes_the_built_data_addons_and_leaves_out_ones_not_built() {
	let mut addons = RELEASE.to_vec();
	addons.push("HopHopQuest_QuestDB");
	let root = checkout("data-addons", &addons);
	let dist = root.join("dist");
	let r = pack_ours(&root, &dist);
	assert_eq!(r.status, 0, "{}", r.out());
	assert!(r.stdout.contains("note: HopHopQuest_ItemDB not built"), "{}", r.out());
	let tops = |zip: &Path| {
		let mut t: Vec<String> = Vec::new();
		for n in names(zip) {
			let top = n.split('/').next().unwrap().to_string();
			if !t.contains(&top) {
				t.push(top);
			}
		}
		t
	};
	let zip = dist.join(format!("HopHopQuest-{VERSION}.zip"));
	assert_eq!(tops(&zip), ["HopHopQuest", "HopHopQuest_Guides", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Guides_Alliance", "HopHopQuest_QuestDB", "HopHopQuest_Codex"]);
	fake_addons(&root.join("addon"), &["HopHopQuest_ItemDB"]);
	assert_eq!(pack_ours(&root, &dist).status, 0);
	assert_eq!(
		tops(&zip),
		["HopHopQuest", "HopHopQuest_Guides", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Guides_Alliance", "HopHopQuest_QuestDB", "HopHopQuest_ItemDB", "HopHopQuest_Codex"]
	);
	// The language folders last; the folders they replaced are named, never shipped, and so are the ones 0.4.3
	// folded into others (#3507).
	fake_addons(&root.join("addon"), &["HopHopQuest_frFR", "HopHopQuest_Guides_deDE", "HopHopQuest_Names_deDE", "HopHopQuest_Looks", "HopHopQuest_Guides_Orc", "HopHopQuest_Skin_Vellum", "HopHopQuest_GroupFinder"]);
	let r = pack_ours(&root, &dist);
	assert_eq!(r.status, 0, "{}", r.out());
	assert_eq!(
		tops(&zip),
		["HopHopQuest", "HopHopQuest_Guides", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Guides_Alliance", "HopHopQuest_QuestDB", "HopHopQuest_ItemDB", "HopHopQuest_Codex", "HopHopQuest_frFR"]
	);
	for old in ["HopHopQuest_Guides_deDE", "HopHopQuest_Names_deDE"] {
		assert!(r.stdout.contains(&format!("note: {old} is left from before 0.3.0")), "{}", r.out());
	}
	for old in ["HopHopQuest_Looks", "HopHopQuest_Guides_Orc", "HopHopQuest_Skin_Vellum", "HopHopQuest_GroupFinder"] {
		assert!(r.stdout.contains(&format!("note: {old} was folded into another folder")), "{}", r.out());
	}
}

#[test]
fn pack_refuses_a_release_without_the_codex_or_with_a_local_one_and_writes_no_zip() {
	let none = checkout("no-codex", &["HopHopQuest", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Recorder"]);
	let r = pack_ours(&none, &none.join("dist"));
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("forge release pack: HopHopQuest_Codex not built (run `forge data codex`)"), "{}", r.out());
	assert!(!none.join("dist").exists());

	let local = checkout("local-codex", &RELEASE);
	let meta = local.join("addon/HopHopQuest_Codex/Meta.lua");
	std::fs::write(&meta, std::fs::read_to_string(&meta).unwrap().replace("localExtras = false", "localExtras = true")).unwrap();
	let r = pack_ours(&local, &local.join("dist"));
	assert_eq!(r.status, 1);
	assert!(r.stderr.contains("HopHopQuest_Codex it is a --local-extras build"), "{}", r.out());
	assert!(!local.join("dist").exists());
}

// professions.json is kept, not built, by `forge data build`: pack ships only this forge's build of it from the
// same data and sources, naming the professions that differ; without the source cache it says it did not check.
#[test]
fn pack_refuses_a_professions_json_this_forge_does_not_build_from_the_data_and_writes_no_zip() {
	let unchecked = checkout("professions-unchecked", &RELEASE);
	let r = pack_ours(&unchecked, &unchecked.join("dist"));
	assert_eq!(r.status, 0, "{}", r.out());
	assert!(r.stderr.contains("professions.json not checked against this forge's build: no "), "{}", r.out());

	let root = checkout("professions-stale", &RELEASE);
	copy_dir(&repo().join("tests/fixtures/professions"), &root.join("data/sources"));
	let data = root.join("reference");
	copy_dir(&repo().join("tests/fixtures/dsl/data"), &data);
	let mut o = forge_data::professions::Options::new(&root);
	o.data = data.clone();
	forge_data::professions::write(&data, &forge_data::professions::build(&o).unwrap()).unwrap();
	let (g, d, dist) = (fixture("tests/fixtures/dsl/guides"), data.to_string_lossy().into_owned(), root.join("dist"));
	let pack = || forge(&root, &["--root", &root.to_string_lossy(), "--guides", &g, "--data", &d, "--dist", &dist.to_string_lossy()]);
	let r = pack();
	assert_eq!(r.status, 0, "this forge's build passes: {}", r.out());
	assert!(!r.stderr.contains("professions.json not checked"), "{}", r.out());

	// Another build's file: Tailoring's first rank capped elsewhere.
	let file = data.join("professions.json");
	let mut p: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
	assert_eq!(p["197"]["name"], "Tailoring");
	p["197"]["ranks"][0]["max"] = serde_json::json!(70);
	std::fs::write(&file, p.to_string()).unwrap();
	std::fs::remove_dir_all(&dist).unwrap();
	let r = pack();
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("professions.json is not what this forge builds from the same data and sources (differs in Tailoring)"), "{}", r.out());
	assert!(!dist.exists());
}

#[test]
fn inside_a_pack_pack_writes_its_zip_with_exactly_its_five_files_reproducibly() {
	let dir = tmp("mini");
	copy_dir(&repo().join("tests/fixtures/packs/mini"), &dir);
	let (d, c) = (fixture("tests/fixtures/dsl/data"), fixture("tests/fixtures/packs/context"));
	let run = || forge(&dir.join("guides"), &["--root", &repo().to_string_lossy(), "--data", &d, "--context", &c, "--context-data", &d]);
	let first = run();
	assert_eq!(first.status, 0, "{}", first.out());
	assert_eq!(list(&dir.join("dist")), ["HopHopQuestPack_MiniPack-0.3.0.zip"]);
	let zip = dir.join("dist/HopHopQuestPack_MiniPack-0.3.0.zip");
	let bytes = std::fs::read(&zip).unwrap();
	let entries = read_zip(&bytes, u64::MAX).unwrap();
	let want: Vec<String> = std::iter::once("HopHopQuestPack_MiniPack/".to_string())
		.chain(["Guides.lua", "LICENSE-DATA.txt", "MapFrames.lua", "Pack.lua", "HopHopQuestPack_MiniPack.toc"].iter().map(|f| format!("HopHopQuestPack_MiniPack/{f}")))
		.collect();
	assert_eq!(entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>(), want);
	assert!(String::from_utf8_lossy(&entries.iter().find(|e| e.name.ends_with(".toc")).unwrap().data).contains("## Version: 0.3.0"));
	assert_eq!(run().status, 0);
	assert_eq!(std::fs::read(&zip).unwrap(), bytes, "identical across runs");
}

#[test]
fn a_packs_license_ships_as_license_txt_byte_for_byte() {
	let dir = tmp("license");
	copy_dir(&repo().join("tests/fixtures/packs/mini"), &dir);
	let text = "Mini Pack by Ann is dedicated to the public domain.\n\nThe full licence text.\n";
	std::fs::write(dir.join("LICENSE"), text).unwrap();
	let (d, c) = (fixture("tests/fixtures/dsl/data"), fixture("tests/fixtures/packs/context"));
	let r = forge(&repo(), &["--pack", &dir.to_string_lossy(), "--data", &d, "--context", &c, "--context-data", &d]);
	assert_eq!(r.status, 0, "{}", r.out());
	let entries = read_zip(&std::fs::read(dir.join("dist/HopHopQuestPack_MiniPack-0.3.0.zip")).unwrap(), u64::MAX).unwrap();
	assert_eq!(entries.iter().find(|e| e.name == "HopHopQuestPack_MiniPack/LICENSE.txt").unwrap().data, text.as_bytes());
}

#[test]
fn pack_refuses_a_pack_with_errors_and_writes_nothing() {
	let dir = tmp("escape");
	copy_dir(&repo().join("tests/fixtures/packs/mini"), &dir);
	std::fs::write(dir.join("pack.json"), r#"{"id":"mini","title":"Mini","author":"Ann","version":"1","license":"CC0-1.0","folder":"../escape"}"#).unwrap();
	let (d, c) = (fixture("tests/fixtures/dsl/data"), fixture("tests/fixtures/packs/context"));
	let r = forge(&repo(), &["--pack", &dir.to_string_lossy(), "--data", &d, "--context", &c, "--context-data", &d]);
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("folder \"../escape\" is malformed"), "{}", r.out());
	assert!(!dir.join("dist").exists());
}

#[test]
fn pack_without_reference_data_stops_with_one_error_and_no_data_is_for_a_pack_only() {
	let dir = tmp("nodata");
	copy_dir(&repo().join("tests/fixtures/packs/mini"), &dir);
	let missing = tmp("nodata-missing").join("nope");
	let (d, c) = (fixture("tests/fixtures/dsl/data"), fixture("tests/fixtures/packs/context"));
	let r = forge(&repo(), &["--pack", &dir.to_string_lossy(), "--data", &missing.to_string_lossy(), "--context", &c, "--context-data", &d]);
	assert_eq!(r.status, 1, "{}", r.out());
	assert_eq!(r.stderr.lines().filter(|l| l.contains("error:")).count(), 1, "{}", r.out());
	assert!(r.stderr.contains("error: no reference data: the folder does not exist"), "{}", r.out());
	assert!(r.stderr.trim_end().ends_with("forge release pack: no reference data"), "{}", r.out());
	assert!(!dir.join("dist").exists());
	let ours = forge(&repo(), &["--no-data", "--guides", &fixture("tests/fixtures/dsl/guides")]);
	assert_eq!(ours.status, 2, "{}", ours.out());
	assert!(ours.stderr.contains("--no-data builds a community addon; our release needs the reference data"));
}

#[test]
fn our_guide_folder_is_generated_before_its_toc_is_checked_and_a_foreign_one_is_refused() {
	let root = checkout("generated", &["HopHopQuest", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Recorder", "HopHopQuest_Codex"]);
	let ok = pack_ours(&root, &root.join("dist"));
	assert_eq!(ok.status, 0, "{}", ok.out());
	assert!(!ok.stderr.contains("HopHopQuest_Guides.toc says version"));
	assert!(root.join("addon/HopHopQuest_Guides/HopHopQuest_Guides.toc").exists());

	let foreign = checkout("foreign", &["HopHopQuest", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Recorder", "HopHopQuest_Codex"]);
	std::fs::create_dir_all(foreign.join("addon/HopHopQuest_Guides")).unwrap();
	std::fs::write(foreign.join("addon/HopHopQuest_Guides/mine.txt"), "mine\n").unwrap();
	let bad = pack_ours(&foreign, &foreign.join("dist"));
	assert_eq!(bad.status, 1, "{}", bad.out());
	assert!(bad.stderr.contains("forge release pack: refusing to write into ") && bad.stderr.contains("HopHopQuest_Guides"), "{}", bad.out());
	assert!(!foreign.join("dist").exists());
}

#[test]
fn a_hophopquest_toc_without_an_interface_line_is_a_clear_error() {
	let root = checkout("no-interface", &["HopHopQuest", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Recorder", "HopHopQuest_Codex"]);
	std::fs::write(root.join("addon/HopHopQuest/HopHopQuest.toc"), "## Title: HopHopQuest\n## Version: 0.1.0\nMain.lua\n").unwrap();
	let r = pack_ours(&root, &root.join("dist"));
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.lines().any(|l| l.starts_with("forge release pack: ") && l.ends_with("HopHopQuest.toc has no ## Interface line")), "{}", r.out());
}

#[test]
fn a_guides_pack_json_with_another_version_is_a_warning_and_the_zips_are_still_written() {
	let root = checkout("other-version", &RELEASE);
	let file = root.join("guides/pack.json");
	std::fs::write(&file, std::fs::read_to_string(&file).unwrap().replace(VERSION, "0.0.1")).unwrap();
	let r = pack_ours(&root, &root.join("dist"));
	assert_eq!(r.status, 0, "{}", r.out());
	assert!(r.stderr.lines().any(|l| l == format!("warning: guides/pack.json says version 0.0.1, package.json says {VERSION}")), "{}", r.out());
	assert!(r.stdout.contains("SHA256SUMS"));
}

/// HopHopQuest's experimental pack in the checkout: experimental/pack.json (`manifest_extra` appended to it) and
/// one guide the fixture data knows.
fn with_experimental(root: &Path, manifest_extra: &str) {
	let dir = root.join("experimental/guides");
	std::fs::create_dir_all(&dir).unwrap();
	std::fs::write(
		root.join("experimental/pack.json"),
		format!("{{\n\t\"id\": \"hophopquest-experimental\",\n\t\"title\": \"HopHopQuest Experimental\",\n\t\"author\": \"HopHopQuest\",\n\t\"version\": \"{VERSION}\",\n\t\"license\": \"GPL-3.0-only\",\n\t\"notes\": \"Experimental guides.\"{manifest_extra}\n}}\n"),
	)
	.unwrap();
	std::fs::write(
		dir.join("elwynn.guide"),
		"guide hophopquest-experimental/elwynn\ntitle Elwynn preview\nfaction Alliance\nlevels 1-6\nzone Elwynn Forest\n\nstep Kobold camp\n  goto 47.6,35.1 \"Kobold camp\"\n",
	)
	.unwrap();
}

fn tops(zip: &Path) -> Vec<String> {
	let mut t: Vec<String> = Vec::new();
	for n in names(zip) {
		let top = n.split('/').next().unwrap().to_string();
		if !t.contains(&top) {
			t.push(top);
		}
	}
	t
}

#[test]
fn pack_builds_the_experimental_pack_from_experimental_into_hophopquest_and_ships_it_there() {
	let root = checkout("experimental", &RELEASE);
	with_experimental(&root, "");
	let dists = [root.join("dist1"), root.join("dist2")];
	for d in &dists {
		let r = pack_ours(&root, d);
		assert_eq!(r.status, 0, "{}", r.out());
		assert!(r.stdout.contains("HopHopQuest/Experimental: 1 guide"), "{}", r.out());
	}
	let file = format!("HopHopQuest-{VERSION}.zip");
	assert_eq!(std::fs::read(dists[0].join(&file)).unwrap(), std::fs::read(dists[1].join(&file)).unwrap(), "reproducible");
	let zip = dists[0].join(&file);
	// Inside HopHopQuest (#3507): no folder of its own.
	assert_eq!(tops(&zip), ["HopHopQuest", "HopHopQuest_Guides", "HopHopQuest_Nav", "HopHopQuest_FreeMode", "HopHopQuest_Options", "HopHopQuest_Guides_Alliance", "HopHopQuest_Codex"]);
	let files = read_zip(&std::fs::read(&zip).unwrap(), u64::MAX).unwrap();
	let mine: Vec<&str> = files.iter().map(|e| e.name.as_str()).filter(|n| n.starts_with("HopHopQuest/Experimental/")).collect();
	assert_eq!(mine, ["HopHopQuest/Experimental/", "HopHopQuest/Experimental/Guides.lua", "HopHopQuest/Experimental/LICENSE-DATA.txt", "HopHopQuest/Experimental/MapFrames.lua", "HopHopQuest/Experimental/Pack.lua"]);
	let get = |n: &str| String::from_utf8(files.iter().find(|e| e.name == n).unwrap().data.clone()).unwrap();
	let pack = get("HopHopQuest/Experimental/Pack.lua");
	for field in ["id = \"hophopquest-experimental\"", "title = \"HopHopQuest Experimental\"", "author = \"HopHopQuest\"", &format!("version = \"{VERSION}\""), "notes = \"Experimental guides.\""] {
		assert!(pack.contains(field), "{field} in\n{pack}");
	}
	let guides = get("HopHopQuest/Experimental/Guides.lua");
	assert!(guides.contains("\nHopHopQuest.DeferGuides(\"hophopquest-experimental\", function()\n") && guides.contains("id = \"hophopquest-experimental/elwynn\""), "{guides}");
	// Written into the checkout too, as our guides are.
	assert_eq!(std::fs::read_to_string(root.join("addon/HopHopQuest/Experimental/Pack.lua")).unwrap(), pack);
}

#[test]
fn the_experimental_pack_json_is_checked_as_a_community_pack_s_its_errors_stop_the_release_and_it_never_ships_alone() {
	// A HopHopQuest_ folder in its pack.json: the community rule holds for it too.
	let folder = checkout("experimental-folder", &RELEASE);
	with_experimental(&folder, ",\n\t\"folder\": \"HopHopQuest_Experimental\"");
	let r = pack_ours(&folder, &folder.join("dist"));
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("folder \"HopHopQuest_Experimental\" looks like one of HopHopQuest's own addons"), "{}", r.out());
	assert!(!folder.join("dist").exists());
	// Not HopHopQuest's.
	let author = checkout("experimental-author", &RELEASE);
	with_experimental(&author, "");
	let file = author.join("experimental/pack.json");
	std::fs::write(&file, std::fs::read_to_string(&file).unwrap().replace("\"author\": \"HopHopQuest\"", "\"author\": \"Joe\"")).unwrap();
	let r = pack_ours(&author, &author.join("dist"));
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("experimental/pack.json: author is \"Joe\""), "{}", r.out());
	// An error in its guides stops the release before anything is written.
	let broken = checkout("experimental-broken", &RELEASE);
	with_experimental(&broken, "");
	std::fs::write(broken.join("experimental/guides/stray.guide"), "guide joe/stray\ntitle Stray\nlevels 1-6\nzone Elwynn Forest\n\nstep Camp\n  goto 47.6,35.1 \"Kobold camp\"\n").unwrap();
	let r = pack_ours(&broken, &broken.join("dist"));
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("1 error in experimental (forge guide lint experimental for details)"), "{}", r.out());
	assert!(!broken.join("dist").exists());
	assert!(!broken.join("addon/HopHopQuest/Experimental").exists());
	// Without experimental/ HopHopQuest ships without it, saying so.
	let none = checkout("no-experimental", &RELEASE);
	let r = pack_ours(&none, &none.join("dist"));
	assert_eq!(r.status, 0, "{}", r.out());
	assert!(r.stdout.contains("note: no experimental/pack.json; HopHopQuest ships without addon/HopHopQuest/Experimental"), "{}", r.out());
	assert!(!names(&none.join(format!("dist/HopHopQuest-{VERSION}.zip"))).iter().any(|n| n.starts_with("HopHopQuest/Experimental/")));
	// Never a zip of its own: it ships inside ours.
	let root = checkout("experimental-alone", &RELEASE);
	with_experimental(&root, "");
	let d = fixture("tests/fixtures/dsl/data");
	let alone = forge(&root.join("experimental"), &["--root", &root.to_string_lossy(), "--data", &d]);
	assert_eq!(alone.status, 1, "{}", alone.out());
	assert!(alone.stderr.contains("is HopHopQuest's own pack, shipped inside our release"), "{}", alone.out());
	assert!(!root.join("experimental/dist").exists());
}

#[test]
fn pack_takes_the_pack_folder_as_its_one_argument_and_two_folders_exit_2() {
	let dir = tmp("joe");
	copy_dir(&repo().join("tests/fixtures/packs/joe"), &dir);
	let other = tmp("joe-other");
	copy_dir(&repo().join("tests/fixtures/packs/joe"), &other);
	let elsewhere = tmp("joe-elsewhere");
	let (d, c) = (fixture("tests/fixtures/dsl/data"), fixture("tests/fixtures/packs/context"));
	let root = repo().to_string_lossy().into_owned();
	let dist_before = std::fs::read_dir(repo().join("dist")).map(|r| r.count()).ok();
	let ctx = ["--root", &root, "--data", &d, "--context", &c, "--context-data", &d];
	let with = |first: &[&str]| forge(&elsewhere, &[first, &ctx[..]].concat());
	let (p, o, e) = (dir.to_string_lossy().into_owned(), other.to_string_lossy().into_owned(), elsewhere.to_string_lossy().into_owned());
	let ok = with(&[&p]);
	assert_eq!(ok.status, 0, "{}", ok.out());
	assert_eq!(list(&dir.join("dist")), ["HopHopQuestPack_Joe-1.2.0.zip"]);
	// Our own release folder and the working directory are left alone.
	assert_eq!(std::fs::read_dir(repo().join("dist")).map(|r| r.count()).ok(), dist_before);
	assert!(list(&elsewhere).is_empty());
	let two = with(&[&p, &o]);
	assert_eq!(two.status, 2, "{}", two.out());
	assert!(two.stderr.contains("one pack folder only, got 2"), "{}", two.out());
	let both = with(&[&p, "--pack", &p]);
	assert_eq!(both.status, 2);
	assert!(both.stderr.contains("the pack folder is named twice"), "{}", both.out());
	let none = with(&[&e]);
	assert_eq!(none.status, 2);
	assert!(none.stderr.contains("no pack.json in "), "{}", none.out());
}

/// The fixture guides copied into `root/guides` with a legs.json for every leveling guide but `unbaked`:
/// baked on their current leg ends, 02-elwynn's on ends it has since changed unless `fresh`.
fn guides_with_legs(root: &Path, fresh: bool, unbaked: Option<&str>) -> PathBuf {
	let guides = root.join("guides");
	copy_dir(&repo().join("tests/fixtures/dsl/guides"), &guides);
	let mut diag = forge_guide::diag::Diagnostics::new();
	let data = forge_guide::project::load_project_data(&repo().join("tests/fixtures/dsl/data"), &mut diag).unwrap();
	let (manifest, _) = forge_guide::manifest::read_manifest(&guides, true);
	let project = forge_guide::project::compile_project(&guides, &manifest.unwrap(), &data, diag, false, None);
	let mut legs = serde_json::Map::new();
	for g in project.guides.iter() {
		let Some(sides) = forge_guide::project::legs_sides(g) else { continue };
		let id = g.get("id").to_js_string();
		if Some(id.as_str()) == unbaked {
			continue;
		}
		let entry = |side: Option<&str>| {
			let hash = if fresh || id != "forever/alliance/human/02-elwynn" { forge_guide::bake::guide_hash_for(g, &data.map_frames, side) } else { "000000000000".into() };
			serde_json::json!({ "hash": hash, "steps": { "1": "CgA" } })
		};
		let e = match sides.as_slice() {
			[(None, _)] => entry(None),
			_ => {
				let by: serde_json::Map<String, serde_json::Value> = sides.iter().map(|(f, _)| (f.unwrap_or_default().to_string(), entry(*f))).collect();
				let mut m = serde_json::Map::new();
				m.insert(forge_guide::bake::SIDES.to_string(), serde_json::Value::Object(by));
				serde_json::Value::Object(m)
			}
		};
		legs.insert(id.clone(), e);
	}
	let doc = serde_json::json!({ "schema": 1, "grid": "test maps", "legs": legs });
	std::fs::write(guides.join("legs.json"), serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
	guides
}

#[test]
fn pack_refuses_leveling_guides_legs_json_has_no_legs_for() {
	let root = checkout("unbaked-legs", &RELEASE);
	let guides = guides_with_legs(&root, true, Some("forever/alliance/human/02-elwynn"));
	let dist = root.join("dist");
	let d = fixture("tests/fixtures/dsl/data");
	let r = forge(&root, &["--root", &root.to_string_lossy(), "--guides", &guides.to_string_lossy(), "--data", &d, "--dist", &dist.to_string_lossy()]);
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("1 leveling guide has no legs in"), "{}", r.out());
	assert!(r.stderr.contains("\n  forever/alliance/human/02-elwynn\n"), "{}", r.out());
	assert!(!r.stderr.contains("changed since"), "{}", r.out());
	assert!(!dist.exists(), "no zip");
}

#[test]
fn pack_refuses_guides_whose_legs_are_stale_naming_each_and_writes_no_zip() {
	let root = checkout("stale-legs", &RELEASE);
	let guides = guides_with_legs(&root, false, None);
	let dist = root.join("dist");
	let d = fixture("tests/fixtures/dsl/data");
	let r = forge(&root, &["--root", &root.to_string_lossy(), "--guides", &guides.to_string_lossy(), "--data", &d, "--dist", &dist.to_string_lossy()]);
	assert_eq!(r.status, 1, "{}", r.out());
	assert!(r.stderr.contains("1 guide changed since"), "{}", r.out());
	assert!(r.stderr.contains("\n  forever/alliance/human/02-elwynn\n"), "{}", r.out());
	assert!(r.stderr.contains("--bake"), "{}", r.out());
	assert!(!dist.exists(), "no zip: {:?}", std::fs::read_dir(&dist).map(|d| d.count()).ok());
}

// Since 0.4.3 (#3507) our pack's legs ship in the faction part: shared legs in Legs.lua and race-only legs
// in Legs_<race>.lua (the fixture guides are Alliance's: 02-elwynn shared in Legs.lua, 01-northshire Human
// in Legs_Human.lua), and no race part does.
#[test]
fn pack_ships_current_legs_in_the_faction_part() {
	let root = checkout("fresh-legs", &RELEASE);
	let guides = guides_with_legs(&root, true, None);
	let dist = root.join("dist");
	let d = fixture("tests/fixtures/dsl/data");
	let r = forge(&root, &["--root", &root.to_string_lossy(), "--guides", &guides.to_string_lossy(), "--data", &d, "--dist", &dist.to_string_lossy()]);
	assert_eq!(r.status, 0, "{}", r.out());
	let names = names(&dist.join(format!("HopHopQuest-{VERSION}.zip")));
	assert!(names.iter().any(|n| n == "HopHopQuest_Guides_Alliance/Legs.lua"), "{names:?}");
	assert!(names.iter().any(|n| n == "HopHopQuest_Guides_Alliance/Legs_Human.lua"), "{names:?}");
	assert!(!names.iter().any(|n| n == "HopHopQuest_Guides_Alliance/Legs_Dwarf.lua" || n.starts_with("HopHopQuest_Guides_Human/")), "{names:?}");
}

#[test]
fn bake_options_go_with_bake_and_our_release_only() {
	let root = checkout("bake-usage", &RELEASE);
	let r = forge(&root, &["--root", &root.to_string_lossy(), "--grid", "/nowhere"]);
	assert_eq!(r.status, 2, "{}", r.out());
	assert!(r.stderr.contains("--grid goes with --bake"), "{}", r.out());
	let joe = tmp("joe-bake");
	copy_dir(&repo().join("tests/fixtures/packs/joe"), &joe);
	let r = forge(&root, &[&joe.to_string_lossy(), "--root", &root.to_string_lossy(), "--bake"]);
	assert_eq!(r.status, 2, "{}", r.out());
	assert!(r.stderr.contains("--bake is for our release"), "{}", r.out());
}

fn copy_dir(from: &Path, to: &Path) {
	std::fs::create_dir_all(to).unwrap();
	for e in std::fs::read_dir(from).unwrap().flatten() {
		let p = e.path();
		if p.is_dir() {
			copy_dir(&p, &to.join(e.file_name()));
		} else {
			std::fs::copy(&p, to.join(e.file_name())).unwrap();
		}
	}
}
