//! HopHopQuest's addons: what GitHub releases of fitzforge/polestar offer, what
//! is installed in the game's `Interface/AddOns`, and installing, repairing
//! and removing them safely.
//!
//! Every download is checked against the SHA-256 GitHub publishes for the
//! asset and against the release's SHA256SUMS when it has one; it is unpacked
//! into a staging folder, checked for the folders it must hold (each with its
//! .toc), and only then swapped in: the old folders move to a backup first
//! and come back if anything fails. A product only ever touches its own
//! folders.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const REPO: &str = "fitzforge/polestar";
/// The largest zip this client will take (HopHopQuest with its walking maps is tens of MB).
const MAX_ZIP: u64 = 512 * 1024 * 1024;
pub(crate) const STAGING: &str = ".hophopquest-client-staging";
pub(crate) const BACKUP: &str = ".hophopquest-client-backup";
/// What a GitHub addon zip may unpack to, and how many entries it may hold.
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;
const MAX_ENTRIES: usize = 50_000;

/// A zip path component Windows treats as an ordinary file or folder name: no
/// `:` (alternate data streams), no control characters, no trailing `.` or space,
/// and no device name (`CON`, `NUL`, `COM1`, `LPT¹`, `CONIN$`, ...) with any extension.
pub(crate) fn safe_component(name: &str) -> bool {
	if name.is_empty() || name.ends_with(['.', ' ']) || name.chars().any(|c| c == ':' || c.is_control()) {
		return false;
	}
	let is_device = |stem: &str| {
		let stem = stem.trim_end_matches(' ').to_uppercase();
		match stem.as_str() {
			"CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" => true,
			s => {
				let mut chars = s.chars();
				let prefix: String = chars.by_ref().take(3).collect();
				let rest: Vec<char> = chars.collect();
				(prefix == "COM" || prefix == "LPT") && rest.len() == 1 && matches!(rest[0], '1'..='9' | '¹' | '²' | '³')
			}
		}
	};
	// Windows 10 looks at the part before the first dot, Windows 11 before the last.
	let first = name.split('.').next().unwrap_or(name);
	let last = name.rsplit_once('.').map_or(name, |(head, _)| head);
	!is_device(first) && !is_device(last)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Folders {
	/// One folder of this name.
	One(&'static str),
	/// `HopHopQuest` and the `HopHopQuest_*` folders whose .toc says `## Author: HopHopQuest` (and 0.4.2's walking-map
	/// region folders, which had no author line), except the Recorder (its own product): the main addon, guides,
	/// maps and languages. `HopHopQuest` itself must also be the real thing (`hophopquest_main`).
	HopHopQuest,
}

pub struct Product {
	pub id: &'static str,
	pub name: &'static str,
	pub blurb: &'static str,
	/// The folder whose .toc carries the installed version.
	pub main: &'static str,
	pub folders: Folders,
	asset_prefix: &'static str,
	tag: fn(&str) -> bool,
}

fn hophopquest_tag(tag: &str) -> bool {
	tag.strip_prefix('v').is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

fn lib_tag(tag: &str) -> bool {
	tag.starts_with("lib-v")
}

pub const PRODUCTS: [Product; 3] = [
	Product {
		id: "hophopquest",
		name: "HopHopQuest",
		blurb: "Leveling guides, the arrow, Lookup, Dungeons and Rares",
		main: "HopHopQuest",
		folders: Folders::HopHopQuest,
		asset_prefix: "HopHopQuest-",
		tag: hophopquest_tag,
	},
	Product {
		id: "recorder",
		name: "HopHopQuest Recorder",
		blurb: "Records your play for the recording program (off until you turn it on)",
		main: "HopHopQuest_Recorder",
		folders: Folders::One("HopHopQuest_Recorder"),
		asset_prefix: "HopHopQuest_Recorder-",
		tag: hophopquest_tag,
	},
	Product {
		id: "libforeverdata",
		name: "LibForeverData",
		blurb: "WoW: Forever's quests, NPCs and items as a library for other addons",
		main: "LibForeverData",
		folders: Folders::One("LibForeverData"),
		asset_prefix: "LibForeverData-",
		tag: lib_tag,
	},
];

pub fn product(id: &str) -> Option<&'static Product> {
	PRODUCTS.iter().find(|p| p.id == id)
}

#[derive(Clone, Debug)]
pub struct Asset {
	pub name: String,
	pub url: String,
	pub size: u64,
	/// `sha256:<hex>` when GitHub gives one.
	pub digest: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
	pub version: String,
	pub tag: String,
	pub title: String,
	pub page_url: String,
	pub published_at: Option<String>,
	pub prerelease: bool,
	#[serde(skip)]
	pub body: String,
	#[serde(skip)]
	pub asset: Asset,
	#[serde(skip)]
	pub sums: Option<Asset>,
}

#[derive(Deserialize)]
struct GhRelease {
	tag_name: String,
	#[serde(default)]
	name: Option<String>,
	#[serde(default)]
	body: Option<String>,
	html_url: String,
	draft: bool,
	prerelease: bool,
	#[serde(default)]
	published_at: Option<String>,
	#[serde(default)]
	assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
	name: String,
	browser_download_url: String,
	size: u64,
	#[serde(default)]
	digest: Option<String>,
}

/// Every release per product, newest first (pre-releases only on the Beta
/// channel), from the repository's last 100 releases. Tags of other kinds
/// (`forge-v*`, `data-pack`, `client-v*`) never match a product.
pub async fn releases(http: &reqwest::Client, beta: bool) -> Result<BTreeMap<&'static str, Vec<Release>>, String> {
	let response = http
		.get(format!("https://api.github.com/repos/{REPO}/releases?per_page=100"))
		.header("Accept", "application/vnd.github+json")
		.header("X-GitHub-Api-Version", "2022-11-28")
		.send()
		.await
		.map_err(|e| crate::net::unreachable(&e, "GitHub"))?;
	let status = response.status();
	if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS {
		return Err("GitHub is limiting requests from this network for now; try again in an hour.".to_owned());
	}
	if !status.is_success() {
		return Err(format!("GitHub answered {status}."));
	}
	let releases: Vec<GhRelease> = response.json().await.map_err(|e| format!("Could not read GitHub's answer ({}).", crate::net::cause(&e)))?;
	let mut out: BTreeMap<&'static str, Vec<Release>> = BTreeMap::new();
	for release in releases {
		if release.draft || (release.prerelease && !beta) {
			continue;
		}
		let sums = release.assets.iter().find(|a| a.name == "SHA256SUMS").map(|a| Asset { name: a.name.clone(), url: a.browser_download_url.clone(), size: a.size, digest: a.digest.clone() });
		for product in &PRODUCTS {
			if !(product.tag)(&release.tag_name) {
				continue;
			}
			let Some(asset) = release.assets.iter().find(|a| a.name.starts_with(product.asset_prefix) && a.name.ends_with(".zip")) else { continue };
			let version = asset.name[product.asset_prefix.len()..asset.name.len() - 4].trim_start_matches('v').to_owned();
			out.entry(product.id).or_default().push(
				Release {
					version,
					tag: release.tag_name.clone(),
					title: release.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| release.tag_name.clone()),
					page_url: release.html_url.clone(),
					published_at: release.published_at.clone(),
					prerelease: release.prerelease,
					body: release.body.clone().unwrap_or_default(),
					asset: Asset { name: asset.name.clone(), url: asset.browser_download_url.clone(), size: asset.size, digest: asset.digest.clone() },
					sums: sums.clone(),
				},
			);
		}
	}
	Ok(out)
}

/// `## Version:` from a folder's own .toc (or its first .toc).
pub fn toc_version(folder: &Path) -> Option<String> {
	toc_field(folder, "Version")
}

pub(crate) fn toc_field(folder: &Path, field: &str) -> Option<String> {
	let toc = toc_file(folder)?;
	let text = fs::read_to_string(toc).ok()?;
	let prefix = format!("## {field}:");
	text.lines().find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix(&prefix).map(|v| v.trim().to_owned())).filter(|v| !v.is_empty())
}

pub(crate) fn toc_file(folder: &Path) -> Option<PathBuf> {
	let name = folder.file_name()?.to_str()?;
	let own = folder.join(format!("{name}.toc"));
	if own.is_file() {
		return Some(own);
	}
	let mut tocs: Vec<PathBuf> = fs::read_dir(folder).ok()?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("toc"))).collect();
	tocs.sort();
	tocs.into_iter().next()
}

/// The folders HopHopQuest 0.4.3 folded into `HopHopQuest`, `HopHopQuest_Guides_Alliance`, `HopHopQuest_Guides_Horde` and
/// `HopHopQuest_Skins` (docs/client/sweep-0.4.3.md; the same list as FOLDED_ADDONS in
/// rust/crates/forge-release/src/addons.rs). HopHopQuest's by name, whatever their .toc says: the 0.4.3 previews'
/// Atlas folders name the skin's author, and every one of them must go on an update.
const FOLDED: [&str; 24] = [
	"HopHopQuest_Looks",
	"HopHopQuest_SkinAPI",
	"HopHopQuest_TabStyles",
	"HopHopQuest_Experimental",
	"HopHopQuest_Layout_Atlas",
	"HopHopQuest_Skin_Vellum",
	"HopHopQuest_Skin_Lumen",
	"HopHopQuest_Skin_Beacon",
	"HopHopQuest_Skin_Aurora",
	"HopHopQuest_Skin_Hairline",
	"HopHopQuest_Skin_Umbra",
	"HopHopQuest_Skin_Waymark",
	"HopHopQuest_Skin_Lanterns",
	"HopHopQuest_Skin_Sheen",
	"HopHopQuest_Skin_Atlas",
	"HopHopQuest_Guides_Human",
	"HopHopQuest_Guides_Orc",
	"HopHopQuest_Guides_Dwarf",
	"HopHopQuest_Guides_NightElf",
	"HopHopQuest_Guides_Scourge",
	"HopHopQuest_Guides_Tauren",
	"HopHopQuest_Guides_Gnome",
	"HopHopQuest_Guides_Troll",
	"HopHopQuest_Guides_Skyborne",
];

/// Is `name` one of HopHopQuest's own addon folders (a folded one, or by name and its .toc's author, or a
/// walking-map region folder)? Other `HopHopQuest_Skin_*` and `HopHopQuest_Layout_*` folders are skins and layouts
/// (the Skin API's names, docs/skins/publishing.md), the example included, never HopHopQuest's whatever their
/// .toc says or how the name is cased (Windows and macOS find `HopHopQuest_skin_Joes` all the same).
fn hophopquest_folder(addons: &Path, name: &str) -> bool {
	if FOLDED.contains(&name) {
		return true;
	}
	if name == "HopHopQuest" {
		return hophopquest_main(&addons.join(name));
	}
	let lower = name.to_ascii_lowercase();
	if lower.starts_with("hophopquest_skin_") || lower.starts_with("hophopquest_layout_") {
		return false;
	}
	name.starts_with("HopHopQuest_") && name != "HopHopQuest_Recorder" && (hophopquest_author(&addons.join(name)) || nav_region_folder(addons, name))
}

fn hophopquest_author(folder: &Path) -> bool {
	toc_field(folder, "Author").is_some_and(|a| a == "HopHopQuest" || a.starts_with("HopHopQuest;"))
}

/// Is `folder` HopHopQuest's main addon? Its .toc says `## Author: HopHopQuest` and it has `Core/Init.lua`, as every
/// release since 0.1.0 and a git checkout's `addon/HopHopQuest` do. A folder that only has the name (another
/// addon's stand-in that claims HopHopQuest's saved-data names, say) is not HopHopQuest, whatever its `## Version:`.
fn hophopquest_main(folder: &Path) -> bool {
	hophopquest_author(folder) && folder.join("Core").join("Init.lua").is_file()
}

/// HopHopQuest 0.4.2's walking-map region folders, `HopHopQuest_Nav_R<map>_<row>_<col>` with a .toc titled
/// `HopHopQuest Nav [<map>:<row>,<col>]`, carried no author line. Both the name and the title must match,
/// so a folder of the same name with another title is never taken for one.
fn nav_region_folder(addons: &Path, name: &str) -> bool {
	let Some(tile) = name.strip_prefix("HopHopQuest_Nav_R") else { return false };
	let mut parts = tile.split('_');
	parts.clone().count() == 3
		&& parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
		&& toc_field(&addons.join(name), "Title").is_some_and(|t| t.starts_with("HopHopQuest Nav ["))
}

/// The product's folders now in `addons`.
pub fn installed_folders(addons: &Path, product: &Product) -> Vec<String> {
	match product.folders {
		Folders::One(name) => {
			if addons.join(name).is_dir() {
				vec![name.to_owned()]
			} else {
				Vec::new()
			}
		}
		Folders::HopHopQuest => {
			let Ok(entries) = fs::read_dir(addons) else { return Vec::new() };
			let mut names: Vec<String> = entries.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| hophopquest_folder(addons, n)).collect();
			names.sort();
			names
		}
	}
}

/// Is there a folder of the product's main name in `addons` that is not the product? Only HopHopQuest can
/// tell (`hophopquest_main`): a folder named HopHopQuest that isn't HopHopQuest. Its version is not HopHopQuest's, an
/// install moves it into a kept backup instead of replacing it, and nothing else touches it.
pub fn foreign(addons: &Path, product: &Product) -> bool {
	product.folders == Folders::HopHopQuest && addons.join(product.main).is_dir() && !hophopquest_main(&addons.join(product.main))
}

/// The version in the main folder's .toc; none when the product isn't there or the folder is [`foreign`].
pub fn installed_version(addons: &Path, product: &Product) -> Option<String> {
	if foreign(addons, product) {
		return None;
	}
	toc_version(&addons.join(product.main))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
	bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// How far an install has got, for the Addons page: `download` counts bytes (`total` when GitHub
/// gave the size), then `verify` and `install`, which have no count; a removal is `remove`.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
	pub phase: &'static str,
	pub done: u64,
	pub total: Option<u64>,
}

impl Progress {
	pub const fn step(phase: &'static str) -> Progress {
		Progress { phase, done: 0, total: None }
	}
}

/// Downloads an asset, telling `progress` the bytes so far and the total when known.
async fn download(http: &reqwest::Client, asset: &Asset, progress: &(dyn Fn(u64, Option<u64>) + Sync)) -> Result<Vec<u8>, String> {
	if asset.size > MAX_ZIP {
		return Err(format!("{} is {} MB, far bigger than any HopHopQuest addon; not installing it.", asset.name, asset.size / 1_000_000));
	}
	let failed = |e: reqwest::Error| format!("Downloading {} failed: {}", asset.name, crate::net::cause(&e));
	let mut response = http.get(&asset.url).send().await.map_err(failed)?;
	if !response.status().is_success() {
		return Err(format!("Downloading {} failed: GitHub answered {}.", asset.name, response.status()));
	}
	let total = response.content_length().filter(|&n| n > 0).or((asset.size > 0).then_some(asset.size));
	let mut bytes = Vec::with_capacity(total.unwrap_or(0).min(MAX_ZIP) as usize);
	while let Some(chunk) = response.chunk().await.map_err(failed)? {
		bytes.extend_from_slice(&chunk);
		if bytes.len() as u64 > MAX_ZIP {
			return Err(format!("{} is far bigger than any HopHopQuest addon; not installing it.", asset.name));
		}
		progress(bytes.len() as u64, total);
	}
	Ok(bytes)
}

/// Checks the zip against GitHub's digest and the release's SHA256SUMS; at
/// least one of them must be there.
async fn verify(http: &reqwest::Client, release: &Release, bytes: &[u8]) -> Result<(), String> {
	let have = hex(&Sha256::digest(bytes));
	let mismatch = || format!("{} does not match the checksum published for it, so it was not installed. Try again later.", release.asset.name);
	let mut checked = false;
	if let Some(digest) = &release.asset.digest {
		let want = digest.strip_prefix("sha256:").ok_or_else(|| format!("GitHub gave a checksum this client cannot read ({digest})."))?;
		if !have.eq_ignore_ascii_case(want) {
			return Err(mismatch());
		}
		checked = true;
	}
	if let Some(sums) = &release.sums {
		let text = String::from_utf8(download(http, sums, &|_, _| {}).await?).map_err(|_| "SHA256SUMS is not text.".to_owned())?;
		let want = text.lines().find_map(|l| {
			let (sum, file) = l.split_once(char::is_whitespace)?;
			(file.trim().trim_start_matches('*') == release.asset.name).then(|| sum.trim().to_owned())
		});
		match want {
			Some(want) if want.eq_ignore_ascii_case(&have) => checked = true,
			Some(_) => return Err(mismatch()),
			None => return Err(format!("The release's SHA256SUMS does not list {}; not installing it.", release.asset.name)),
		}
	}
	if checked {
		Ok(())
	} else {
		Err(format!("GitHub publishes no checksum for {}, so it can't be checked; not installing it.", release.asset.name))
	}
}

/// Downloads, checks and installs a product's release, telling `report` how far it has got; returns the
/// folders installed and the kept backup a [`foreign`] folder of the product's name was moved into, if any.
pub async fn install(http: &reqwest::Client, product: &'static Product, release: &Release, addons: &Path, report: &(dyn Fn(Progress) + Sync)) -> Result<(Vec<String>, Option<PathBuf>), String> {
	let bytes = download(http, &release.asset, &|done, total| report(Progress { phase: "download", done, total })).await?;
	report(Progress::step("verify"));
	verify(http, release, &bytes).await?;
	report(Progress::step("install"));
	let addons = addons.to_owned();
	tauri::async_runtime::spawn_blocking(move || install_zip(&bytes, product, &addons)).await.map_err(|e| e.to_string())?
}

/// Unpacks a checked zip and swaps the product's folders in. A [`foreign`] folder of the product's name is
/// first moved into a backup of its own, which is kept (it is not the client's to delete) and put back if
/// the swap fails.
fn install_zip(bytes: &[u8], product: &Product, addons: &Path) -> Result<(Vec<String>, Option<PathBuf>), String> {
	fs::create_dir_all(addons).map_err(|e| format!("Could not create {}: {e}", addons.display()))?;
	let staging = fresh_dir(addons, STAGING).map_err(|e| format!("Could not prepare the install: {e}"))?;
	let result = unpack(bytes, &staging).and_then(|folders| {
		check(&staging, product, &folders)?;
		let set_aside = if foreign(addons, product) {
			Some(set_aside(addons, product.main).map_err(|e| format!("Could not move the folder named {} that isn't {} to a backup ({e}); nothing was changed.", product.main, product.name))?)
		} else {
			None
		};
		// HopHopQuest's update also clears its folders the new release no longer has.
		let obsolete: Vec<String> = installed_folders(addons, product).into_iter().filter(|f| !folders.contains(f)).collect();
		if let Err(e) = swap(addons, &staging, &folders, &obsolete) {
			return Err(match &set_aside {
				Some(kept) if fs::rename(kept.join(product.main), addons.join(product.main)).is_ok() => {
					let _ = fs::remove_dir(kept);
					e
				}
				Some(kept) => format!("{e} The folder named {} that was there is in {}.", product.main, kept.display()),
				None => e,
			});
		}
		Ok((folders, set_aside))
	});
	let _ = fs::remove_dir_all(&staging);
	result
}

/// Removes a product's folders (and nothing else).
pub fn uninstall(product: &Product, addons: &Path) -> Result<Vec<String>, String> {
	let folders = installed_folders(addons, product);
	if folders.is_empty() {
		return Ok(folders);
	}
	let staging = fresh_dir(addons, STAGING).map_err(|e| format!("Could not prepare the removal: {e}"))?;
	let result = swap(addons, &staging, &[], &folders).map(|()| folders);
	let _ = fs::remove_dir_all(&staging);
	result
}

pub(crate) fn fresh_dir(addons: &Path, name: &str) -> io::Result<PathBuf> {
	let dir = addons.join(name);
	if dir.exists() {
		fs::remove_dir_all(&dir)?;
	}
	fs::create_dir_all(&dir)?;
	Ok(dir)
}

/// Unpacks the zip's top-level folders into `staging`; returns their names.
/// Paths that would leave the folder (zip slip), names Windows would not treat as
/// plain files, too many entries or more than 1 GB unpacked make the whole zip fail.
fn unpack(bytes: &[u8], staging: &Path) -> Result<Vec<String>, String> {
	let bad = |e: String| format!("The download is not a usable zip: {e}");
	let mut archive = zip::ZipArchive::new(io::Cursor::new(bytes)).map_err(|e| bad(e.to_string()))?;
	if archive.len() > MAX_ENTRIES {
		return Err(bad("it holds too many files".to_owned()));
	}
	let mut folders: Vec<String> = Vec::new();
	let mut total: u64 = 0;
	for i in 0..archive.len() {
		let mut entry = archive.by_index(i).map_err(|e| bad(e.to_string()))?;
		let name = entry.name().map_err(|e| bad(format!("a file name that is not text ({e})")))?.into_owned();
		let Some(path) = entry.enclosed_name() else { return Err(bad(format!("unsafe path {name}"))) };
		if path.components().any(|c| !matches!(c, Component::Normal(n) if n.to_str().is_some_and(safe_component))) {
			return Err(bad(format!("unsafe path {name}")));
		}
		if entry.is_symlink() {
			return Err(bad(format!("it holds a link ({name})")));
		}
		let mut parts = path.components();
		let Some(Component::Normal(top)) = parts.next() else { continue };
		// Files at the top level (a README beside the folders) are not addons.
		if parts.as_path().as_os_str().is_empty() && !entry.is_dir() {
			continue;
		}
		let top = top.to_str().ok_or_else(|| bad("a folder name that is not text".to_owned()))?.to_owned();
		if top.starts_with('.') {
			return Err(bad(format!("unexpected folder {top}")));
		}
		if !folders.contains(&top) {
			folders.push(top);
		}
		let target = staging.join(&path);
		if entry.is_dir() {
			fs::create_dir_all(&target).map_err(|e| e.to_string())?;
			continue;
		}
		let room = MAX_UNPACKED - total;
		if entry.size() > room {
			return Err(bad("it unpacks to more than 1 GB".to_owned()));
		}
		if let Some(parent) = target.parent() {
			fs::create_dir_all(parent).map_err(|e| e.to_string())?;
		}
		let mut data = Vec::with_capacity(entry.size().min(64 * 1024 * 1024) as usize);
		// Never more than the cap, whatever the zip's header claims.
		(&mut entry).take(room + 1).read_to_end(&mut data).map_err(|e| bad(e.to_string()))?;
		total += data.len() as u64;
		if total > MAX_UNPACKED {
			return Err(bad("it unpacks to more than 1 GB".to_owned()));
		}
		fs::write(&target, data).map_err(|e| e.to_string())?;
	}
	folders.sort();
	Ok(folders)
}

/// The zip must hold exactly the product's folders, each with a .toc.
fn check(staging: &Path, product: &Product, folders: &[String]) -> Result<(), String> {
	let fail = |what: String| Err(format!("The {} download {what}; not installing it.", product.name));
	if !folders.iter().any(|f| f == product.main) {
		return fail(format!("has no {} folder", product.main));
	}
	for folder in folders {
		let ours = match product.folders {
			Folders::One(name) => folder == name,
			Folders::HopHopQuest => folder == "HopHopQuest" || (folder.starts_with("HopHopQuest_") && folder != "HopHopQuest_Recorder"),
		};
		if !ours {
			return fail(format!("holds a folder that is not part of it ({folder})"));
		}
		if toc_file(&staging.join(folder)).is_none() {
			return fail(format!("has no .toc in {folder}"));
		}
	}
	Ok(())
}

/// A `.hophopquest-client-backup-<unix time>` path in AddOns that is not taken yet.
fn backup_path(addons: &Path) -> PathBuf {
	let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
	let mut n = 0;
	loop {
		let name = if n == 0 { format!("{BACKUP}-{secs}") } else { format!("{BACKUP}-{secs}-{n}") };
		let path = addons.join(name);
		if !path.exists() {
			return path;
		}
		n += 1;
	}
}

/// Moves a backup out of the way under a unique `.hophopquest-client-backup-<unix time>`
/// name in AddOns (never deleted: it holds folders a failed restore left); returns it.
fn keep_backup(addons: &Path, backup: &Path) -> io::Result<PathBuf> {
	let kept = backup_path(addons);
	fs::rename(backup, &kept)?;
	Ok(kept)
}

/// Moves `AddOns/<name>` into a new backup kept like a failed restore's,
/// `.hophopquest-client-backup-<unix time>/<name>`; returns the backup.
fn set_aside(addons: &Path, name: &str) -> io::Result<PathBuf> {
	let kept = backup_path(addons);
	fs::create_dir(&kept)?;
	fs::rename(addons.join(name), kept.join(name)).inspect_err(|_| {
		let _ = fs::remove_dir(&kept);
	})?;
	Ok(kept)
}

/// The working backup folder, empty. One left with folders in it (a restore that
/// failed, or a crash mid-swap) is kept under its own name, never wiped.
fn fresh_backup(addons: &Path) -> io::Result<PathBuf> {
	let dir = addons.join(BACKUP);
	if dir.exists() && fs::read_dir(&dir)?.next().is_some() {
		keep_backup(addons, &dir)?;
	}
	fresh_dir(addons, BACKUP)
}

/// Moves `remove` and the folders being replaced into a backup, moves the
/// new folders from `staging` in, and deletes the backup. On any failure,
/// takes the new folders out again and puts the backup back; whatever can't
/// go back stays in a uniquely named backup the message names.
pub(crate) fn swap(addons: &Path, staging: &Path, install: &[String], remove: &[String]) -> Result<(), String> {
	let backup = fresh_backup(addons).map_err(|e| format!("Could not prepare a backup: {e}"))?;
	let mut backed: Vec<&String> = Vec::new();
	let mut moved: Vec<&String> = Vec::new();
	let result = (|| -> io::Result<()> {
		for name in install.iter().chain(remove) {
			if addons.join(name).exists() && !backed.contains(&name) {
				fs::rename(addons.join(name), backup.join(name))?;
				backed.push(name);
			}
		}
		for name in install {
			fs::rename(staging.join(name), addons.join(name))?;
			moved.push(name);
		}
		Ok(())
	})();
	match result {
		Ok(()) => {
			let _ = fs::remove_dir_all(&backup);
			Ok(())
		}
		Err(e) => {
			for name in moved {
				let _ = fs::remove_dir_all(addons.join(name));
			}
			let mut lost = Vec::new();
			for name in backed {
				if fs::rename(backup.join(name), addons.join(name)).is_err() {
					lost.push(name.as_str());
				}
			}
			if lost.is_empty() {
				let _ = fs::remove_dir_all(&backup);
				Err(format!("Could not replace the addon folders ({e}); everything was put back as it was. Is the game still running?"))
			} else {
				let kept = keep_backup(addons, &backup).unwrap_or(backup);
				Err(format!("Could not replace the addon folders ({e}), and {} could not be put back: copy them from {} into AddOns.", lost.join(", "), kept.display()))
			}
		}
	}
}

/// `1.2.10` > `1.2.9`; non-numeric parts compare as text; `1.0.0-beta` < `1.0.0`.
pub fn newer(candidate: &str, installed: &str) -> bool {
	let parse = |v: &str| v.trim_start_matches('v').split(['.', '-']).map(|p| p.parse::<u64>().map_err(|_| p.to_owned())).collect::<Vec<_>>();
	let (a, b) = (parse(candidate), parse(installed));
	for i in 0..a.len().max(b.len()) {
		match (a.get(i), b.get(i)) {
			(Some(Ok(x)), Some(Ok(y))) if x != y => return x > y,
			(Some(Err(x)), Some(Err(y))) if x != y => return x > y,
			(Some(Ok(_)), Some(Err(_))) => return true,
			(Some(Err(_)), Some(Ok(_))) => return false,
			(Some(Err(_)), None) => return false,
			(None, Some(Err(_))) => return true,
			(Some(_), None) => return true,
			(None, Some(_)) => return false,
			_ => {}
		}
	}
	false
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::io::Write;

	fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
		let mut out = io::Cursor::new(Vec::new());
		let mut w = zip::ZipWriter::new(&mut out);
		for (name, body) in files {
			w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
			w.write_all(body.as_bytes()).unwrap();
		}
		w.finish().unwrap();
		out.into_inner()
	}

	fn temp(name: &str) -> PathBuf {
		let dir = std::env::temp_dir().join(format!("hophopquest-client-test-{name}-{}", std::process::id()));
		let _ = fs::remove_dir_all(&dir);
		fs::create_dir_all(&dir).unwrap();
		dir
	}

	#[test]
	fn unpack_refuses_a_link_entry() {
		let staging = temp("link");
		let mut out = io::Cursor::new(Vec::new());
		let mut w = zip::ZipWriter::new(&mut out);
		w.start_file("HopHopQuest/HopHopQuest.toc", zip::write::SimpleFileOptions::default()).unwrap();
		w.write_all(b"## Author: HopHopQuest\n").unwrap();
		w.add_symlink("HopHopQuest/escape", "../../../../.bashrc", zip::write::SimpleFileOptions::default()).unwrap();
		w.finish().unwrap();
		let err = unpack(&out.into_inner(), &staging).unwrap_err();
		assert!(err.contains("link"), "{err}");
		assert!(!staging.join("HopHopQuest/escape").exists());
		let _ = fs::remove_dir_all(&staging);
	}

	#[test]
	fn hophopquest_update_replaces_its_folders_and_leaves_others() {
		let addons = temp("swap");
		for (dir, author) in [("HopHopQuest", "HopHopQuest"), ("HopHopQuest_Guides_deDE", "HopHopQuest"), ("HopHopQuest_MyPack", "Someone"), ("HopHopQuest_Recorder", "HopHopQuest"), ("Questie", "Aero")] {
			fs::create_dir_all(addons.join(dir)).unwrap();
			fs::write(addons.join(dir).join(format!("{dir}.toc")), format!("## Version: 0.1.0\n## Author: {author}\n")).unwrap();
		}
		let staging = fresh_dir(&addons, STAGING).unwrap();
		let zip = zip_of(&[("HopHopQuest/HopHopQuest.toc", "## Version: 0.2.0\n## Author: HopHopQuest\n"), ("HopHopQuest/Core/Init.lua", ""), ("HopHopQuest_Nav/HopHopQuest_Nav.toc", "## Author: HopHopQuest\n"), ("README.txt", "hi")]);
		let folders = unpack(&zip, &staging).unwrap();
		assert_eq!(folders, ["HopHopQuest", "HopHopQuest_Nav"]);
		let product = product("hophopquest").unwrap();
		check(&staging, product, &folders).unwrap();
		let obsolete: Vec<String> = installed_folders(&addons, product).into_iter().filter(|f| !folders.contains(f)).collect();
		assert_eq!(obsolete, ["HopHopQuest_Guides_deDE"]);
		swap(&addons, &staging, &folders, &obsolete).unwrap();
		assert_eq!(installed_version(&addons, product).as_deref(), Some("0.2.0"));
		assert!(addons.join("HopHopQuest_Nav").is_dir());
		assert!(!addons.join("HopHopQuest_Guides_deDE").exists());
		for keep in ["HopHopQuest_MyPack", "HopHopQuest_Recorder", "Questie"] {
			assert!(addons.join(keep).is_dir(), "{keep} must stay");
		}
		assert!(!addons.join(BACKUP).exists());
		let _ = fs::remove_dir_all(&addons);
	}

	#[test]
	fn an_update_clears_0_4_2s_walking_map_region_folders_and_nothing_else() {
		let addons = temp("regions");
		let toc = |dir: &str, body: &str| {
			fs::create_dir_all(addons.join(dir)).unwrap();
			fs::write(addons.join(dir).join(format!("{dir}.toc")), body).unwrap();
		};
		toc("HopHopQuest", "## Version: 0.4.2\n## Author: HopHopQuest\n");
		// 0.4.2's region folders: no author line, titled after their tile.
		for (dir, tile) in [("HopHopQuest_Nav_R0_6_6", "0:6,6"), ("HopHopQuest_Nav_R1_10_7", "1:10,7"), ("HopHopQuest_Nav_R2991_4_6", "2991:4,6"), ("HopHopQuest_Nav_R2991_5_7", "2991:5,7")] {
			toc(dir, &format!("## Interface: 16001\n## Title: HopHopQuest Nav [{tile}]\n## Version: 0.4.2\n## LoadOnDemand: 1\n"));
		}
		// A region-named folder that does carry the author line.
		toc("HopHopQuest_Nav_R0_1_0", "## Title: Something\n## Author: HopHopQuest\n");
		// A user's own folders: the name without the title, or the title without the name.
		toc("HopHopQuest_Nav_R0_7_7", "## Title: My Nav Notes\n## Version: 1.0\n");
		toc("HopHopQuest_Nav_R0_7", "## Title: HopHopQuest Nav [0:7]\n");
		toc("HopHopQuest_Nav_R0_7_7_x", "## Title: HopHopQuest Nav [0:7,7]\n");
		toc("HopHopQuest_Nav_Rx_7_7", "## Title: HopHopQuest Nav [x:7,7]\n");
		let staging = fresh_dir(&addons, STAGING).unwrap();
		// The new release still ships one of the region folders: replaced, not cleared.
		let zip = zip_of(&[("HopHopQuest/HopHopQuest.toc", "## Version: 0.4.2.1\n## Author: HopHopQuest\n"), ("HopHopQuest_Nav_R2991_5_7/HopHopQuest_Nav_R2991_5_7.toc", "## Title: HopHopQuest Nav [2991:5,7]\n## Author: HopHopQuest\n")]);
		let folders = unpack(&zip, &staging).unwrap();
		let product = product("hophopquest").unwrap();
		check(&staging, product, &folders).unwrap();
		let obsolete: Vec<String> = installed_folders(&addons, product).into_iter().filter(|f| !folders.contains(f)).collect();
		assert_eq!(obsolete, ["HopHopQuest_Nav_R0_1_0", "HopHopQuest_Nav_R0_6_6", "HopHopQuest_Nav_R1_10_7", "HopHopQuest_Nav_R2991_4_6"]);
		swap(&addons, &staging, &folders, &obsolete).unwrap();
		for gone in &obsolete {
			assert!(!addons.join(gone).exists(), "{gone} must be cleared");
		}
		assert_eq!(toc_field(&addons.join("HopHopQuest_Nav_R2991_5_7"), "Author").as_deref(), Some("HopHopQuest"));
		for keep in ["HopHopQuest_Nav_R0_7_7", "HopHopQuest_Nav_R0_7", "HopHopQuest_Nav_R0_7_7_x", "HopHopQuest_Nav_Rx_7_7"] {
			assert!(addons.join(keep).is_dir(), "{keep} must stay");
		}
		let _ = fs::remove_dir_all(&addons);
	}

	#[test]
	fn an_update_to_0_4_3_clears_the_folded_folders_whatever_their_author_3818() {
		let addons = temp("folded");
		let toc = |dir: &str, author: &str| {
			fs::create_dir_all(addons.join(dir)).unwrap();
			fs::write(addons.join(dir).join(format!("{dir}.toc")), format!("## Version: 0.4.2.2\n## Author: {author}\n")).unwrap();
		};
		// A 0.4.2.2 install, plus a 0.4.3 preview's Atlas folders (their TOCs name the skin's author).
		toc("HopHopQuest", "HopHopQuest");
		toc("HopHopQuest_Guides_Alliance", "HopHopQuest");
		for name in FOLDED {
			toc(name, if name.ends_with("_Atlas") { "TTik3r" } else { "HopHopQuest" });
		}
		// A folded folder whose .toc is gone still goes.
		fs::remove_file(addons.join("HopHopQuest_Looks").join("HopHopQuest_Looks.toc")).unwrap();
		let staging = fresh_dir(&addons, STAGING).unwrap();
		let zip = zip_of(&[
			("HopHopQuest/HopHopQuest.toc", "## Version: 0.4.3\n## Author: HopHopQuest\n"),
			("HopHopQuest/Core/Init.lua", ""),
			("HopHopQuest_Guides_Alliance/HopHopQuest_Guides_Alliance.toc", "## Author: HopHopQuest\n"),
			("HopHopQuest_Guides_Horde/HopHopQuest_Guides_Horde.toc", "## Author: HopHopQuest\n"),
			("HopHopQuest_Skins/HopHopQuest_Skins.toc", "## Author: HopHopQuest\n"),
		]);
		let folders = unpack(&zip, &staging).unwrap();
		let product = product("hophopquest").unwrap();
		check(&staging, product, &folders).unwrap();
		let obsolete: Vec<String> = installed_folders(&addons, product).into_iter().filter(|f| !folders.contains(f)).collect();
		let mut folded: Vec<String> = FOLDED.iter().map(|s| s.to_string()).collect();
		folded.sort();
		assert_eq!(obsolete, folded);
		swap(&addons, &staging, &folders, &obsolete).unwrap();
		for gone in FOLDED {
			assert!(!addons.join(gone).exists(), "{gone} must be cleared");
		}
		assert_eq!(installed_version(&addons, product).as_deref(), Some("0.4.3"));
		assert!(addons.join("HopHopQuest_Skins").is_dir());
		let _ = fs::remove_dir_all(&addons);
	}

	#[test]
	fn skins_and_layouts_by_others_stay_whatever_their_author_3818() {
		let addons = temp("skins");
		for dir in ["HopHopQuest", "HopHopQuest_Skin_Example", "HopHopQuest_Skin_Joes", "HopHopQuest_Layout_Joes", "HopHopQuest_skin_Ann"] {
			fs::create_dir_all(addons.join(dir)).unwrap();
			fs::write(addons.join(dir).join(format!("{dir}.toc")), "## Version: 0.4.2.2\n## Author: HopHopQuest\n").unwrap();
		}
		fs::create_dir_all(addons.join("HopHopQuest/Core")).unwrap();
		fs::write(addons.join("HopHopQuest/Core/Init.lua"), "").unwrap();
		let product = product("hophopquest").unwrap();
		// Not HopHopQuest's: neither an update nor an uninstall touches them.
		assert_eq!(installed_folders(&addons, product), ["HopHopQuest"]);
		let staging = fresh_dir(&addons, STAGING).unwrap();
		let folders = unpack(&zip_of(&[("HopHopQuest/HopHopQuest.toc", "## Version: 0.4.3\n## Author: HopHopQuest\n")]), &staging).unwrap();
		let obsolete: Vec<String> = installed_folders(&addons, product).into_iter().filter(|f| !folders.contains(f)).collect();
		assert!(obsolete.is_empty(), "{obsolete:?}");
		swap(&addons, &staging, &folders, &obsolete).unwrap();
		for keep in ["HopHopQuest_Skin_Example", "HopHopQuest_Skin_Joes", "HopHopQuest_Layout_Joes", "HopHopQuest_skin_Ann"] {
			assert!(addons.join(keep).is_dir(), "{keep} must stay");
		}
		let _ = fs::remove_dir_all(&addons);
	}

	#[test]
	fn the_folded_list_is_the_release_tools() {
		let source = include_str!("../../../../rust/crates/forge-release/src/addons.rs");
		let list = source.split("pub const FOLDED_ADDONS: &[&str] = &[").nth(1).and_then(|rest| rest.split("];").next()).expect("FOLDED_ADDONS in forge-release");
		let names: Vec<&str> = list.lines().map(|l| l.trim().trim_end_matches(',').trim_matches('"')).filter(|l| !l.is_empty()).collect();
		assert_eq!(names, FOLDED);
	}

	#[test]
	fn zip_slip_and_foreign_folders_are_refused() {
		let dir = temp("slip");
		let staging = fresh_dir(&dir, STAGING).unwrap();
		assert!(unpack(&zip_of(&[("../evil/x.lua", "x")]), &staging).is_err());
		let staging = fresh_dir(&dir, STAGING).unwrap();
		let folders = unpack(&zip_of(&[("HopHopQuest_Recorder/HopHopQuest_Recorder.toc", "x"), ("Questie/Questie.toc", "x")]), &staging).unwrap();
		assert!(check(&staging, product("recorder").unwrap(), &folders).is_err());
		let _ = fs::remove_dir_all(&dir);
	}

	#[test]
	fn windows_unsafe_names_are_refused() {
		for name in ["COM1.lua", "nul.lua", "Lpt¹.txt", "CON", "conin$.lua", "CONOUT$.x.y", "a.lua:hidden.lua", "x.lua.", "x.lua ", "a\nb.lua", "AUX.tar.gz", "com².lua", "lpt³"] {
			assert!(!safe_component(name), "{name:?} must be refused");
		}
		for name in ["HopHopQuest.lua", "COM10.lua", "CONSOLE.lua", "comet.lua", "LPT.lua", "Nullable.lua", "COM0.lua", "lpt0", "x.nul.lua"] {
			assert!(safe_component(name), "{name:?} is fine");
		}
		let dir = temp("winnames");
		let staging = fresh_dir(&dir, STAGING).unwrap();
		assert!(unpack(&zip_of(&[("HopHopQuest/HopHopQuest.toc", "x"), ("HopHopQuest/COM1.lua", "x")]), &staging).is_err());
		let _ = fs::remove_dir_all(&dir);
	}

	#[test]
	fn a_backup_left_by_a_failed_restore_is_kept() {
		let addons = temp("keep");
		fs::create_dir_all(addons.join(BACKUP).join("HopHopQuest")).unwrap();
		fs::write(addons.join(BACKUP).join("HopHopQuest").join("HopHopQuest.toc"), "x").unwrap();
		let staging = fresh_dir(&addons, STAGING).unwrap();
		swap(&addons, &staging, &[], &[]).unwrap();
		let kept: Vec<_> = fs::read_dir(&addons).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().into_string().unwrap()).filter(|n| n.starts_with(&format!("{BACKUP}-"))).collect();
		assert_eq!(kept.len(), 1, "the old backup moved aside: {kept:?}");
		assert!(addons.join(&kept[0]).join("HopHopQuest").join("HopHopQuest.toc").is_file());
		let _ = fs::remove_dir_all(&addons);
	}

	/// A folder named HopHopQuest that isn't HopHopQuest, as another addon left one in AddOns: its .toc names
	/// HopHopQuest's saved data and a version ahead of HopHopQuest's, and it runs no code.
	const FOREIGN_TOC: &str = "## Interface: 16001, 16002\n## Title: Another Addon (saved guide progress)\n## Notes: Keeps the guide progress saved by earlier versions loading. Runs no code.\n## Author: Another Addon\n## X-Publisher: Someone Else\n## Version: 0.9.9.4\n## X-License: GPL-3.0-only\n## SavedVariables: HopHopQuestDB\n## SavedVariablesPerCharacter: HopHopQuestCharDB\n## X-Another-StandIn: 1\n\nStandIn.lua\n";

	fn foreign_hophopquest(addons: &Path) {
		let dir = addons.join("HopHopQuest");
		fs::create_dir_all(&dir).unwrap();
		fs::write(dir.join("HopHopQuest.toc"), FOREIGN_TOC).unwrap();
		fs::write(dir.join("StandIn.lua"), "-- Runs no code: keeps the saved data loading.\n").unwrap();
		fs::write(dir.join("README.md"), "# Another Addon (saved guide progress)\n").unwrap();
	}

	/// A HopHopQuest release's zip, cut down: the main folder's .toc as releases write it, the file every
	/// release ships and one more folder.
	fn hophopquest_zip(version: &str) -> Vec<u8> {
		let toc = format!("## Interface: 16001\n## Title: HopHopQuest\n## Author: HopHopQuest\n## X-License: GPL-3.0-only\n## X-Website: https://github.com/fitzforge/polestar\n## Version: {version}\n## SavedVariables: HopHopQuestDB, HopHopQuestLanguage, HopHopQuestFlightsDB\n## SavedVariablesPerCharacter: HopHopQuestCharDB\n\nCore\\Core.xml\n");
		zip_of(&[("HopHopQuest/HopHopQuest.toc", &toc), ("HopHopQuest/Core/Core.xml", "<Ui/>"), ("HopHopQuest/Core/Init.lua", "local _, HopHopQuest = ...\n"), ("HopHopQuest_Guides/HopHopQuest_Guides.toc", "## Author: HopHopQuest\n")])
	}

	fn kept_backups(addons: &Path) -> Vec<String> {
		fs::read_dir(addons).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().into_string().unwrap()).filter(|n| n.starts_with(&format!("{BACKUP}-"))).collect()
	}

	/// What the Addons page says, from what is on disk, with `latest` published.
	fn status_of(addons: &Path, latest: &str) -> &'static str {
		let product = product("hophopquest").unwrap();
		crate::manager::status(true, foreign(addons, product), true, Some(latest), installed_version(addons, product).as_deref())
	}

	#[test]
	fn a_folder_named_hophopquest_that_isnt_hophopquest_is_not_taken_for_it() {
		let addons = temp("foreign");
		foreign_hophopquest(&addons);
		let product = product("hophopquest").unwrap();
		assert!(foreign(&addons, product));
		// Its 0.9.9.4 is not HopHopQuest's version: not "up to date", Replace is offered.
		assert_eq!(installed_version(&addons, product), None);
		assert_eq!(status_of(&addons, "0.4.4.2"), "foreign");
		// Neither HopHopQuest's update nor its uninstall counts it among HopHopQuest's folders.
		assert!(installed_folders(&addons, product).is_empty());
		assert!(uninstall(product, &addons).unwrap().is_empty());
		assert_eq!(fs::read_to_string(addons.join("HopHopQuest/HopHopQuest.toc")).unwrap(), FOREIGN_TOC);
		// HopHopQuest's author line alone (a .toc copied over) is not enough, nor is the file without it.
		fs::write(addons.join("HopHopQuest/HopHopQuest.toc"), "## Title: HopHopQuest\n## Author: HopHopQuest\n## Version: 0.9.9.4\n").unwrap();
		assert!(foreign(&addons, product));
		fs::create_dir_all(addons.join("HopHopQuest/Core")).unwrap();
		fs::write(addons.join("HopHopQuest/Core/Init.lua"), "").unwrap();
		fs::write(addons.join("HopHopQuest/HopHopQuest.toc"), FOREIGN_TOC).unwrap();
		assert!(foreign(&addons, product));
		// The other products have no such check.
		assert!(!foreign(&addons, super::product("recorder").unwrap()));
		let _ = fs::remove_dir_all(&addons);
	}

	#[test]
	fn replacing_a_foreign_hophopquest_folder_installs_hophopquest_and_keeps_the_folder_in_a_backup() {
		let root = temp("replace");
		let addons = root.join("Interface/AddOns");
		let saved = root.join("WTF/Account/ACCOUNT/SavedVariables");
		fs::create_dir_all(&saved).unwrap();
		fs::write(saved.join("HopHopQuest.lua"), "HopHopQuestDB = { old = true }\n").unwrap();
		foreign_hophopquest(&addons);
		fs::create_dir_all(addons.join("Questie")).unwrap();
		fs::write(addons.join("Questie/Questie.toc"), "## Author: Aero\n").unwrap();
		let product = product("hophopquest").unwrap();
		// A download that fails its checks changes nothing, the foreign folder included.
		assert!(install_zip(&zip_of(&[("HopHopQuest_Guides/HopHopQuest_Guides.toc", "## Author: HopHopQuest\n")]), product, &addons).is_err());
		assert_eq!(fs::read_to_string(addons.join("HopHopQuest/HopHopQuest.toc")).unwrap(), FOREIGN_TOC);
		assert!(kept_backups(&addons).is_empty());

		let (folders, set_aside) = install_zip(&hophopquest_zip("0.4.4.2"), product, &addons).unwrap();
		assert_eq!(folders, ["HopHopQuest", "HopHopQuest_Guides"]);
		assert!(!foreign(&addons, product));
		assert_eq!(installed_version(&addons, product).as_deref(), Some("0.4.4.2"));
		assert_eq!(status_of(&addons, "0.4.4.2"), "upToDate");
		// The folder that was there is kept whole in the client's backup, outside the game's reach.
		let kept = kept_backups(&addons);
		assert_eq!(kept.len(), 1, "{kept:?}");
		assert_eq!(set_aside.as_deref(), Some(addons.join(&kept[0]).as_path()));
		let backed = addons.join(&kept[0]).join("HopHopQuest");
		assert_eq!(fs::read_to_string(backed.join("HopHopQuest.toc")).unwrap(), FOREIGN_TOC);
		assert!(backed.join("StandIn.lua").is_file() && backed.join("README.md").is_file());
		// Other addons and the saved data are not touched.
		assert!(addons.join("Questie/Questie.toc").is_file());
		assert_eq!(fs::read_to_string(saved.join("HopHopQuest.lua")).unwrap(), "HopHopQuestDB = { old = true }\n");
		assert!(!addons.join(STAGING).exists() && !addons.join(BACKUP).exists());

		// The next update replaces HopHopQuest as before, with no new backup.
		let again = install_zip(&hophopquest_zip("0.4.5"), product, &addons).unwrap();
		assert_eq!(again.1, None);
		assert_eq!(installed_version(&addons, product).as_deref(), Some("0.4.5"));
		assert_eq!(kept_backups(&addons), kept);
		let _ = fs::remove_dir_all(&root);
	}

	#[test]
	fn hophopquest_old_and_new_and_a_git_checkout_are_hophopquest() {
		let product = product("hophopquest").unwrap();
		// 0.1.0 as it was released: no X-Website line yet.
		let old = temp("genuine-old");
		fs::create_dir_all(old.join("HopHopQuest/Core")).unwrap();
		fs::write(old.join("HopHopQuest/HopHopQuest.toc"), "## Interface: 11508\n## Title: HopHopQuest\n## Author: HopHopQuest\n## Version: 0.1.0\n").unwrap();
		fs::write(old.join("HopHopQuest/Core/Init.lua"), "").unwrap();
		assert!(!foreign(&old, product));
		assert_eq!(installed_version(&old, product).as_deref(), Some("0.1.0"));
		assert_eq!(installed_folders(&old, product), ["HopHopQuest"]);
		assert_eq!(status_of(&old, "0.4.4.2"), "update");
		let _ = fs::remove_dir_all(&old);

		let new = temp("genuine-new");
		assert_eq!(install_zip(&hophopquest_zip("0.4.4.2"), product, &new).unwrap().1, None);
		assert_eq!(status_of(&new, "0.4.4.2"), "upToDate");
		let _ = fs::remove_dir_all(&new);

		// This repository's own addon folder, as a developer's AddOns links it.
		let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../addon");
		let version = toc_version(&checkout.join("HopHopQuest")).expect("the checkout's HopHopQuest.toc has a version");
		assert!(!foreign(&checkout, product));
		assert_eq!(installed_version(&checkout, product), Some(version.clone()));
		#[cfg(unix)]
		{
			let linked = temp("genuine-link");
			std::os::unix::fs::symlink(checkout.join("HopHopQuest").canonicalize().unwrap(), linked.join("HopHopQuest")).unwrap();
			assert!(!foreign(&linked, product));
			assert_eq!(installed_version(&linked, product), Some(version));
			assert_eq!(installed_folders(&linked, product), ["HopHopQuest"]);
			let _ = fs::remove_dir_all(&linked);
		}
	}

	#[test]
	fn versions_compare() {
		assert!(newer("0.3.10", "0.3.9"));
		assert!(newer("1.0.0", "1.0.0-beta"));
		assert!(!newer("0.3.0", "0.3.0"));
		assert!(hophopquest_tag("v0.2.6") && !hophopquest_tag("vendor") && !hophopquest_tag("forge-v1"));
	}

	/// The real thing against GitHub: every product's newest release is
	/// downloaded, checked and installed into an empty AddOns folder, then
	/// removed. `cargo test -- --ignored live_github` (needs the network).
	#[test]
	#[ignore]
	fn live_github_install_and_uninstall() {
		let _ = rustls::crypto::ring::default_provider().install_default();
		let addons = temp("live").join("AddOns");
		let http = reqwest::Client::builder().user_agent("HopHopQuestClient-test").build().unwrap();
		tauri::async_runtime::block_on(async {
			let releases = releases(&http, false).await.unwrap();
			for product in &PRODUCTS {
				let Some(release) = releases.get(product.id).and_then(|r| r.first()) else { continue };
				let phases = std::sync::Mutex::new(Vec::new());
				let (folders, _) = install(&http, product, release, &addons, &|p| phases.lock().unwrap().push(p)).await.unwrap();
				let phases = phases.into_inner().unwrap();
				let last_download = phases.iter().rfind(|p| p.phase == "download").expect("download progress");
				assert_eq!(Some(last_download.done), last_download.total, "the download reports its whole size");
				assert_eq!(phases.iter().map(|p| p.phase).filter(|&p| p != "download").collect::<Vec<_>>(), ["verify", "install"]);
				println!("{} {} -> {:?} (toc {:?})", product.name, release.version, folders, installed_version(&addons, product));
				assert_eq!(installed_folders(&addons, product), folders);
			}
		});
		for product in &PRODUCTS {
			uninstall(product, &addons).unwrap();
			assert!(installed_folders(&addons, product).is_empty());
		}
		assert_eq!(fs::read_dir(&addons).unwrap().count(), 0, "nothing left behind");
	}
}
