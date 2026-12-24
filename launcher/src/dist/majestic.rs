//! Majestic's own builds in the releases list.
//!
//! The game Majestic Launcher installs is Majestic Edition: Horizon with Majestic's own work on top
//! (DLSS, frame generation, the shader fixes). Its builds are published by Majestic's repository
//! ([`REPO`]) as GitHub Releases (`.github/workflows/juego-windows.yml`), not by Horizon. So the
//! releases list the launcher works from is Horizon's signed list with Horizon's own game and
//! launcher builds taken out and Majestic's put in ([`merge`]):
//!
//! - Majestic's tags come first, with Majestic's download base first ([`BASE`]): its newest
//!   versions (`nightly-<date>-<commit>`, [`VERSIONS`] of them), the mod SDK of each
//!   (`sdk-<commit>`), with which native mods are built against that exact game, and, for a build
//!   from before versions were named, the `nightly` Release itself.
//! - The source of each of those versions (`horizon@<commit>`, which native mods that change game
//!   code build from) is pinned from the `objects` Release, whose files are named by their SHA-256
//!   as the launcher fetches them.
//! - Horizon's other tags (its mod SDKs, the mixins tool) and its pinned sources stay as Horizon
//!   signed them, with Horizon's bases after Majestic's, so the community's mods are fetched as
//!   before.
//! - The links are Majestic's (`launcher/links.json`), never the ones Horizon's list carries.
//! - The registry list (the community's mod catalog) is not touched: it stays Horizon's, verified
//!   by Horizon's keys.
//!
//! What is read from GitHub ([`refresh`]): the Releases' titles and file sizes from the API, in one
//! answer, and each chosen Release's `SHA256SUMS`. The list pins `SHA256SUMS` by its SHA-256 and
//! each file by the SHA-256 in it, so every download is checked as Horizon's are. While
//! `majestic-release-keys.txt` names no key, that trust is GitHub's HTTPS
//! ([`horizon_release_sign::unsigned_sums_for`]); once it names one, the build's
//! `SHA256SUMS.v2.sig` (an SDK's `SHA256SUMS.sig`) must be signed by it for the build's exact
//! version (the SDK's tag), or the build is not listed.
//!
//! The last list read is kept in the launcher's `dist` folder ([`RECORD`]), so the launcher still
//! knows the builds offline.
use horizon_release_sign::dist::{Body, File, List, Record, Releases, Tag};
use horizon_release_sign::{self as sign, Channel};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Majestic's repository: where its game builds are published.
pub const REPO: &str = sign::MAJESTIC;
/// Where Majestic's builds are downloaded from: `(tag, file)` of its GitHub Releases.
pub const BASE: &str = "https://github.com/Gato007-t/launch/releases/download/{tag}/{file}";
/// Majestic's Releases, one answer for all of them (not in the order they came out: [`chosen`]).
const API: &str = "https://api.github.com/repos/Gato007-t/launch/releases?per_page=100";
/// How many of Majestic's newest versions are offered, each with its SDK. The workflow keeps as
/// many (`tools/majestic/podar_releases.py`).
pub const VERSIONS: usize = 8;
/// The Release that holds each version's source, each file named by its SHA-256 and labelled
/// `horizon@<commit>`: what a list's `objects` are fetched from (`(objects, <sha256>)`).
pub const OBJECTS: &str = "objects";
/// The Release of the launcher itself: always the newest one, put up to date in its place
/// (`.github/workflows/launcher-windows.yml`).
pub const LAUNCHER: &str = "majestic-launcher";
/// The file the last list read is kept in, in the launcher's `dist` folder.
pub const RECORD: &str = "majestic-releases.json";
/// The most the API's answer is read to.
const MAX_API: usize = 8 << 20;

/// The list as it is kept: what [`refresh`] read, and when.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// When it was read from GitHub (`2026-12-20T10:00:00Z`): the list's age.
    pub read_at: String,
    pub tags: Vec<KeptTag>,
    /// The sources of Majestic's versions, as `horizon@<commit>`: what native mods that change game
    /// code build from. Absent from a list kept by an older launcher.
    #[serde(default)]
    pub objects: std::collections::BTreeMap<String, KeptObject>,
    /// The launcher Majestic publishes now ([`LAUNCHER`]).
    #[serde(default)]
    pub launcher: Option<KeptLauncher>,
}

/// The launcher on GitHub: what `majestic_update` compares with this one and downloads.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptLauncher {
    /// The first characters of the commit it was built from.
    pub commit: String,
    pub title: String,
    /// When it was published (RFC 3339, UTC).
    pub published: String,
    /// Its patch notes, in Markdown ([`notes_of`]).
    pub notes: String,
    pub size: u64,
}

/// A version's source in the `objects` Release: the file named by its SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptObject {
    pub sha256: String,
    pub size: u64,
    /// When it was published (shown only).
    #[serde(default)]
    pub date: String,
}

/// One of Majestic's builds, as it is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptTag {
    pub tag: String,
    pub title: String,
    /// SHA-256 of the build's `SHA256SUMS`.
    pub sums: String,
    /// Each file the `SHA256SUMS` names, with its SHA-256 there and its size on GitHub.
    pub files: Vec<KeptFile>,
    /// When it was published (RFC 3339, UTC): a build published again is read again.
    #[serde(default)]
    pub published: String,
    /// Its patch notes, in Markdown ([`notes_of`]).
    #[serde(default)]
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptFile {
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

/// What the GitHub API says of a Release (the fields read).
#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    assets: Vec<ApiAsset>,
    /// When it came out (RFC 3339, UTC); none for a draft.
    #[serde(default)]
    published_at: Option<String>,
    /// Its text: the patch notes, a line `---`, and what every Release says.
    #[serde(default)]
    body: Option<String>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    size: u64,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

/// The patch notes in a Release's text: what comes before its first line `---`. A Release from
/// before they were written has none.
pub fn notes_of(body: &str) -> String {
    let body = body.replace("\r\n", "\n");
    match body.split_once("\n---\n") {
        Some((notes, _)) => notes.trim().to_owned(),
        None => String::new(),
    }
}

/// The launcher in `releases`, from [`LAUNCHER`]: its commit is in its title («Majestic Launcher
/// 1.1 (6dc3589)»).
fn launcher_in(releases: &[ApiRelease]) -> Option<KeptLauncher> {
    let release = releases.iter().find(|r| r.tag_name == LAUNCHER)?;
    let title = release.name.clone().unwrap_or_default();
    let commit = title.rsplit_once('(')?.1.strip_suffix(')')?.to_owned();
    if commit.len() < 7 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(KeptLauncher {
        commit,
        published: release.published_at.clone().unwrap_or_default(),
        notes: notes_of(release.body.as_deref().unwrap_or_default()),
        size: (release.assets.iter())
            .find(|a| a.name == crate::majestic_update::FILE)?
            .size,
        title,
    })
}

/// Puts each version's patch notes in `releases`, from the list kept.
pub fn with_notes(releases: &mut [crate::backend::Release]) {
    let Some(kept) = kept_in(&super::record_dir()) else {
        return;
    };
    for release in releases {
        if let Some(tag) = kept.tags.iter().find(|t| {
            t.tag == release.tag
                || sign::build_title_version(Channel::Nightly, &t.title).as_ref()
                    == Some(&release.tag)
        }) {
            release.body = tag.notes.clone();
        }
    }
}

/// Majestic's links: the launcher's own `links.json`.
fn links() -> serde_json::Value {
    serde_json::from_str(include_str!("../../links.json")).unwrap_or(serde_json::Value::Null)
}

/// Whether `tag` is one of Horizon's own game or launcher builds, which Majestic Launcher never
/// offers: its releases, Nightlies, snapshots and launchers.
pub fn is_horizon_build(tag: &str) -> bool {
    crate::backend::is_game_tag(tag)
        || Channel::of(tag).is_some()
        || crate::backend::launcher_version(tag).is_some()
}

/// The releases record the launcher works from: Horizon's (`horizon`), with Majestic's builds
/// (`kept`) in place of Horizon's own. Without a list of Majestic's, Horizon's still gives its SDKs
/// and tools; without a readable list of Horizon's, Majestic's builds are still offered.
pub fn merge(horizon: Option<Record>, kept: Option<&Kept>) -> Option<Record> {
    let (base, horizon) = match horizon {
        Some(Record::Current(list)) => {
            let releases = match &list.body {
                Body::Releases(releases) => Some(releases.clone()),
                Body::Registry(_) => None,
            };
            (Some(list), releases)
        }
        // Damaged or superseded: Horizon's SDKs and tools are refused as before, and Majestic's
        // builds, which don't depend on it, are still offered.
        other if kept.is_none() => return other,
        _ => (None, None),
    };
    if base.is_none() && kept.is_none() {
        return None;
    }
    let mut tags: Vec<Tag> = kept
        .map(|k| k.tags.iter().map(tag_of).collect())
        .unwrap_or_default();
    let mut bases = vec![BASE.to_owned()];
    let mut objects = Default::default();
    if let Some(horizon) = horizon {
        tags.extend(
            horizon
                .tags
                .into_iter()
                .filter(|t| !is_horizon_build(&t.tag)),
        );
        bases.extend(horizon.bases.into_iter().filter(|b| b != BASE));
        objects = horizon.objects;
    }
    // Majestic's sources: fetched as Horizon's are, `(objects, <sha256>)`, from Majestic's base first.
    for (key, object) in kept.map(|k| &k.objects).into_iter().flatten() {
        objects.insert(
            key.clone(),
            horizon_release_sign::dist::Object {
                sha256: object.sha256.clone(),
                size: object.size,
                date: object.date.clone(),
            },
        );
    }
    let releases = Releases {
        tags,
        objects,
        links: links(),
        bases,
    };
    let issued_at = kept
        .map(|k| k.read_at.clone())
        .or_else(|| base.as_ref().and_then(|l| l.issued_at.clone()));
    Some(Record::Current(match base {
        Some(list) => List {
            issued_at,
            body: Body::Releases(releases),
            ..list
        },
        None => List {
            epoch: 0,
            seq: 0,
            digest: String::new(),
            issued_at,
            body: Body::Releases(releases),
            bytes: Vec::new(),
        },
    }))
}

fn tag_of(kept: &KeptTag) -> Tag {
    Tag {
        tag: kept.tag.clone(),
        title: kept.title.clone(),
        sums: kept.sums.clone(),
        files: kept
            .files
            .iter()
            .map(|f| File {
                name: f.name.clone(),
                sha256: f.sha256.clone(),
                size: f.size,
            })
            .collect(),
        minecraft: None,
    }
}

/// The list kept in `dir`, if there is one that reads.
pub fn kept_in(dir: &Path) -> Option<Kept> {
    let text = std::fs::read(dir.join(RECORD)).ok()?;
    serde_json::from_slice(&text).ok()
}

/// Keeps `kept` in `dir`, replacing the list there in one step.
fn keep_in(dir: &Path, kept: &Kept) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let text = serde_json::to_vec_pretty(kept).map_err(|e| e.to_string())?;
    let partial = dir.join(format!("{RECORD}.partial"));
    std::fs::write(&partial, text).map_err(|e| format!("{}: {e}", partial.display()))?;
    std::fs::rename(&partial, dir.join(RECORD)).map_err(|e| format!("{}: {e}", dir.display()))
}

/// The build `release` (the API's answer for one tag), from its `SHA256SUMS` (`sums`) and, when
/// Majestic has release keys (`keys`), the signature of it (`signature`). None when the Release has
/// no `SHA256SUMS`; an error when it is not one this launcher can trust.
fn build_of(
    release: &ApiRelease,
    sums: Option<&[u8]>,
    signature: Option<&str>,
    keys: &[sign::PublicKey],
) -> Result<Option<KeptTag>, String> {
    let Some(sums) = sums else {
        return Ok(None);
    };
    let tag = &release.tag_name;
    let title = release.name.clone().unwrap_or_default();
    let listed = if keys.is_empty() {
        let text =
            std::str::from_utf8(sums).map_err(|_| format!("{tag}'s {} is not text", sign::SUMS))?;
        sign::parse_sums(text)?
    } else {
        // Signed for the build's exact version, as Horizon's Nightlies are: an older build's
        // list can't pass for this one.
        let version = Channel::of(tag)
            .and_then(|channel| sign::build_title_version(channel, &title))
            .unwrap_or_else(|| tag.clone());
        let signature = signature.ok_or_else(|| {
            format!(
                "{tag} has no {}, and Majestic's builds are signed.",
                sign::SIGNATURE_V2
            )
        })?;
        sign::verify(&version, sums, signature, keys)?
    };
    let files = listed
        .into_iter()
        .filter_map(|(name, sha256)| {
            let size = release.assets.iter().find(|a| a.name == name)?.size;
            Some(KeptFile { name, sha256, size })
        })
        .collect();
    Ok(Some(KeptTag {
        tag: tag.clone(),
        title,
        sums: sign::sha256_hex(sums),
        files,
        published: release.published_at.clone().unwrap_or_default(),
        notes: notes_of(release.body.as_deref().unwrap_or_default()),
    }))
}

/// The commit an SDK's tag names (`sdk-<40 hex>`), or None for any other tag.
fn sdk_commit(tag: &str) -> Option<&str> {
    tag.strip_prefix("sdk-")
        .filter(|c| c.len() == 40 && c.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// The commit a version names (`nightly-<date>-<commit>`, shortened), or None.
fn version_commit(version: &str) -> Option<&str> {
    sign::is_build(Channel::Nightly, version)
        .then(|| version.rsplit('-').next())
        .flatten()
}

/// The Releases offered, newest first: the newest [`VERSIONS`] versions; the `nightly` Release
/// when it is a build none of them is (one published before versions were named); and the SDK of
/// each of those builds. GitHub's list is not in the order they came out (on 20 Dec 2026 it gave
/// the older of two versions of that day first, and two of one day are otherwise equal), so they
/// are put in it by when each was published.
fn chosen(releases: &[ApiRelease]) -> Vec<&ApiRelease> {
    let mut releases: Vec<&ApiRelease> = releases.iter().collect();
    // RFC 3339 times in UTC compare as text; stable, so those without one keep the API's order, last.
    releases.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    let versions: Vec<&ApiRelease> = releases
        .iter()
        .copied()
        .filter(|r| sign::is_build(Channel::Nightly, &r.tag_name))
        .take(VERSIONS)
        .collect();
    let alias = releases.iter().copied().find(|r| {
        r.tag_name == sign::NIGHTLY
            && r.name
                .as_deref()
                .and_then(|title| sign::build_title_version(Channel::Nightly, title))
                .is_none_or(|version| !versions.iter().any(|v| v.tag_name == version))
    });
    let commits: Vec<String> = versions
        .iter()
        .map(|r| r.tag_name.clone())
        .chain(alias.and_then(|r| {
            sign::build_title_version(Channel::Nightly, r.name.as_deref().unwrap_or_default())
        }))
        .filter_map(|version| version_commit(&version).map(str::to_owned))
        .collect();
    releases
        .into_iter()
        .filter(|r| {
            versions.iter().any(|v| v.tag_name == r.tag_name)
                || alias.is_some_and(|a| a.tag_name == r.tag_name)
                || sdk_commit(&r.tag_name)
                    .is_some_and(|sdk| commits.iter().any(|c| sdk.starts_with(c.as_str())))
        })
        .collect()
}

/// The sources (`horizon@<commit>`) of the SDKs in `tags`, from the `objects` Release among
/// `releases`: each file named by its SHA-256, labelled with its key.
fn sources(
    releases: &[ApiRelease],
    tags: &[KeptTag],
) -> std::collections::BTreeMap<String, KeptObject> {
    let commits: Vec<&str> = tags.iter().filter_map(|t| sdk_commit(&t.tag)).collect();
    releases
        .iter()
        .filter(|r| r.tag_name == OBJECTS)
        .flat_map(|r| &r.assets)
        .filter(|a| {
            a.name.len() == 64
                && a.name
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
        .filter_map(|a| {
            let key = a.label.as_deref()?;
            let commit = key.strip_prefix("horizon@")?;
            commits.contains(&commit).then(|| {
                (
                    key.to_owned(),
                    KeptObject {
                        sha256: a.name.clone(),
                        size: a.size,
                        date: a.updated_at.clone().unwrap_or_default(),
                    },
                )
            })
        })
        .collect()
}

/// Reads Majestic's builds from GitHub and keeps them in `dir`. When GitHub can't be reached, the
/// list kept before stays.
pub fn refresh_in(dir: &Path) -> Result<(), String> {
    let keys = sign::trusted_keys_for(REPO);
    let releases: Vec<ApiRelease> = match super::open(API)? {
        None => Vec::new(),
        Some(response) => {
            let mut body = Vec::new();
            std::io::Read::read_to_end(
                &mut std::io::Read::take(response.into_reader(), MAX_API as u64 + 1),
                &mut body,
            )
            .map_err(|e| format!("Download interrupted: {e}"))?;
            if body.len() > MAX_API {
                return Err("GitHub's list of Majestic's releases is too long.".into());
            }
            serde_json::from_slice(&body)
                .map_err(|e| format!("GitHub's list of Majestic's releases doesn't read: {e}"))?
        }
    };
    let before = kept_in(dir).unwrap_or_default();
    let mut tags = Vec::new();
    for release in chosen(&releases) {
        let tag = release.tag_name.as_str();
        // A build read before and not published again is as it was: its sums aren't fetched again.
        let same = before.tags.iter().find(|t| {
            t.tag == tag
                && !t.published.is_empty()
                && Some(&t.published) == release.published_at.as_ref()
        });
        if let (true, Some(same)) = (keys.is_empty(), same) {
            tags.push(KeptTag {
                notes: notes_of(release.body.as_deref().unwrap_or_default()),
                ..same.clone()
            });
            continue;
        }
        let small = |name: &str| -> Result<Option<Vec<u8>>, String> {
            super::small_from(&[BASE.to_owned()], tag, name, super::MAX_SUMS, |_| Ok(()))
        };
        let sums = small(sign::SUMS)?;
        let signature = match keys.is_empty() {
            true => None,
            // A build's is signed for its version; an SDK's for its tag (`tools/ci/sign_release.sh`).
            false if sdk_commit(tag).is_some() => small(sign::SIGNATURE)?,
            false => small(sign::SIGNATURE_V2)?,
        }
        .and_then(|s| String::from_utf8(s).ok());
        if let Some(build) = build_of(release, sums.as_deref(), signature.as_deref(), &keys)? {
            tags.push(build);
        }
    }
    let objects = sources(&releases, &tags);
    let read_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    keep_in(
        dir,
        &Kept {
            read_at,
            tags,
            objects,
            launcher: launcher_in(&releases),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_release_sign::dist::Body;

    fn horizon(tags: &[&str]) -> Record {
        let tag = |name: &str| Tag {
            tag: name.into(),
            title: name.into(),
            sums: "00".into(),
            files: vec![],
            minecraft: None,
        };
        Record::Current(List {
            epoch: 3,
            seq: 7,
            digest: "d".into(),
            issued_at: Some("2026-12-01T00:00:00Z".into()),
            body: Body::Releases(Releases {
                tags: tags.iter().map(|t| tag(t)).collect(),
                objects: Default::default(),
                links: serde_json::json!({"discord": "https://discord.gg/horizon"}),
                bases: vec!["https://dl.playhorizon.dev/{tag}/{file}".into()],
            }),
            bytes: b"signed".to_vec(),
        })
    }

    fn ours() -> Kept {
        Kept {
            read_at: "2026-12-20T10:00:00Z".into(),
            tags: vec![KeptTag {
                tag: "nightly".into(),
                title: "Nightly 2026-12-20 · 0123abc".into(),
                sums: "aa".into(),
                files: vec![KeptFile {
                    name: "horizon-windows-x64.zip".into(),
                    sha256: "bb".into(),
                    size: 10,
                }],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn releases(record: &Option<Record>) -> &Releases {
        match record {
            Some(Record::Current(List {
                body: Body::Releases(r),
                ..
            })) => r,
            other => panic!("not a current releases list: {other:?}"),
        }
    }

    #[test]
    fn horizons_builds_give_way_to_majestics_and_its_sdks_stay() {
        let merged = merge(
            Some(horizon(&[
                "nightly",
                "nightly-2026-12-19",
                "v0.3.0",
                "launcher@0.2.80",
                "snapshot-2026-12-19-abc1234",
                "sdk-0123456789012345678901234567890123456789",
                "horizon-mixins-v1",
            ])),
            Some(&ours()),
        );
        let r = releases(&merged);
        let tags: Vec<&str> = r.tags.iter().map(|t| t.tag.as_str()).collect();
        assert_eq!(
            tags,
            [
                "nightly",
                "sdk-0123456789012345678901234567890123456789",
                "horizon-mixins-v1"
            ]
        );
        assert_eq!(r.tags[0].title, "Nightly 2026-12-20 · 0123abc");
        assert_eq!(r.bases[0], BASE);
        assert_eq!(r.bases[1], "https://dl.playhorizon.dev/{tag}/{file}");
        assert_eq!(r.links["discord"], "https://github.com/Gato007-t/launch");
        let Some(Record::Current(list)) = &merged else {
            unreachable!()
        };
        assert_eq!((list.epoch, list.seq), (3, 7));
        assert_eq!(list.issued_at.as_deref(), Some("2026-12-20T10:00:00Z"));
    }

    #[test]
    fn without_a_list_of_majestics_horizons_tools_stay_and_no_build_of_horizons_is_offered() {
        let merged = merge(Some(horizon(&["nightly", "sdk-x"])), None);
        let r = releases(&merged);
        assert_eq!(r.tags.len(), 1);
        assert_eq!(r.tags[0].tag, "sdk-x");
    }

    #[test]
    fn majestics_builds_do_not_need_horizons_list() {
        let merged = merge(None, Some(&ours()));
        assert_eq!(releases(&merged).tags[0].tag, "nightly");
        let damaged = merge(Some(Record::Damaged("x".into())), Some(&ours()));
        assert_eq!(releases(&damaged).bases, [BASE]);
        assert!(merge(None, None).is_none());
        assert_eq!(
            merge(Some(Record::Damaged("x".into())), None),
            Some(Record::Damaged("x".into()))
        );
    }

    #[test]
    fn a_build_is_read_from_its_sums_with_the_sizes_github_gives() {
        let release = ApiRelease {
            assets: vec![
                asset("horizon-windows-x64.zip", 1234),
                asset("SHA256SUMS", 90),
            ],
            ..release("nightly", "Nightly 2026-12-20 · 0123abc")
        };
        let hex = "ab".repeat(32);
        let sums = format!("{hex}  horizon-windows-x64.zip\n");
        let build = build_of(&release, Some(sums.as_bytes()), None, &[])
            .unwrap()
            .unwrap();
        assert_eq!(build.sums, sign::sha256_hex(sums.as_bytes()));
        assert_eq!(
            build.files,
            [KeptFile {
                name: "horizon-windows-x64.zip".into(),
                sha256: hex,
                size: 1234
            }]
        );
        assert_eq!(build_of(&release, None, None, &[]).unwrap(), None);
        // With a key, an unsigned build is refused.
        assert!(build_of(&release, Some(sums.as_bytes()), None, &[[7; 32]]).is_err());
    }

    fn asset(name: &str, size: u64) -> ApiAsset {
        ApiAsset {
            name: name.into(),
            size,
            label: None,
            updated_at: None,
        }
    }

    fn release(tag: &str, title: &str) -> ApiRelease {
        ApiRelease {
            tag_name: tag.into(),
            name: Some(title.into()),
            assets: vec![],
            published_at: None,
            body: None,
        }
    }

    fn published(tag: &str, title: &str, at: &str) -> ApiRelease {
        ApiRelease {
            published_at: Some(at.into()),
            ..release(tag, title)
        }
    }

    #[test]
    fn the_patch_notes_are_what_comes_before_the_rule() {
        assert_eq!(
            notes_of("# 1.1\r\n\r\n- Uno\r\n---\r\nLegal"),
            "# 1.1\n\n- Uno"
        );
        // A Release from before they were written.
        assert_eq!(
            notes_of("Majestic Edition, el juego de Majestic Launcher."),
            ""
        );
    }

    #[test]
    fn the_launcher_published_is_read_from_its_release() {
        let mut r = ApiRelease {
            assets: vec![asset(crate::majestic_update::FILE, 95)],
            body: Some("# Majestic Launcher 1.1\n---\nLegal".into()),
            ..published(
                LAUNCHER,
                "Majestic Launcher 1.1 (6dc3589)",
                "2026-12-24T17:22:57Z",
            )
        };
        let found = launcher_in(std::slice::from_ref(&r)).unwrap();
        assert_eq!((found.commit.as_str(), found.size), ("6dc3589", 95));
        assert_eq!(found.notes, "# Majestic Launcher 1.1");
        r.name = Some("Majestic Launcher".into());
        assert_eq!(launcher_in(&[r]), None);
    }

    fn tags(releases: &[&ApiRelease]) -> Vec<String> {
        releases.iter().map(|r| r.tag_name.clone()).collect()
    }

    const A: &str = "aaaaaaa000000000000000000000000000000000";
    const B: &str = "bbbbbbb000000000000000000000000000000000";

    #[test]
    fn the_newest_versions_are_offered_with_their_sdks() {
        let a = A;
        let sdk = |c: &str| release(&format!("sdk-{c}"), "SDK");
        let releases = vec![
            release("nightly", "Nightly 2026-12-23 · ddddddd"),
            release("nightly-2026-12-23-ddddddd", "Nightly 2026-12-23 · ddddddd"),
            sdk(&"d".repeat(40)),
            release("nightly-2026-12-22-ccccccc", "Nightly 2026-12-22 · ccccccc"),
            release("majestic-launcher", "Majestic Launcher"),
            release("nightly-2026-12-21-bbbbbbb", "Nightly 2026-12-21 · bbbbbbb"),
            sdk(B),
            release(OBJECTS, "Sources"),
            // Not one of Majestic's SDKs by its name.
            release("sdk-ddddddd", "SDK"),
        ];
        let newest = [
            "nightly-2026-12-23-ddddddd".to_string(),
            format!("sdk-{}", "d".repeat(40)),
            "nightly-2026-12-22-ccccccc".into(),
            "nightly-2026-12-21-bbbbbbb".into(),
            format!("sdk-{B}"),
        ];
        assert_eq!(tags(&chosen(&releases)), newest);
        // With more of them than the launcher offers, the oldest stay out, SDK and all.
        let mut many = releases;
        for day in 0..VERSIONS {
            let day = 20 - day;
            let title = format!("Nightly 2026-12-{day} · aaaaaaa");
            many.push(release(&format!("nightly-2026-12-{day}-aaaaaaa"), &title));
        }
        many.push(sdk(a));
        let offered = tags(&chosen(&many));
        assert_eq!(offered[..newest.len()], newest);
        let versions = offered.iter().filter(|t| !t.starts_with("sdk-")).count();
        assert_eq!(versions, VERSIONS);
    }

    #[test]
    fn versions_are_offered_by_when_they_came_out_not_in_the_apis_order() {
        // As GitHub gave them on 20 Dec 2026: the older of two versions of that day first.
        let releases = vec![
            published(
                "majestic-launcher",
                "Majestic Launcher",
                "2026-12-20T18:51:54Z",
            ),
            published(&format!("sdk-{A}"), "SDK", "2026-12-20T17:42:22Z"),
            published(&format!("sdk-{B}"), "SDK", "2026-12-20T19:25:36Z"),
            published(
                "nightly-2026-12-20-aaaaaaa",
                "Nightly 2026-12-20 · aaaaaaa",
                "2026-12-20T17:42:34Z",
            ),
            published(
                "nightly-2026-12-20-bbbbbbb",
                "Nightly 2026-12-20 · bbbbbbb",
                "2026-12-20T19:25:58Z",
            ),
            published(
                "nightly",
                "Nightly 2026-12-20 · bbbbbbb",
                "2026-12-20T19:26:06Z",
            ),
        ];
        assert_eq!(
            tags(&chosen(&releases)),
            [
                "nightly-2026-12-20-bbbbbbb".to_string(),
                format!("sdk-{B}"),
                "nightly-2026-12-20-aaaaaaa".into(),
                format!("sdk-{A}"),
            ]
        );
    }

    #[test]
    fn a_nightly_from_before_named_versions_is_still_offered() {
        let releases = vec![
            release("nightly", "Nightly 2026-12-20 · 98f95b3"),
            release("majestic-launcher", "Majestic Launcher"),
        ];
        assert_eq!(tags(&chosen(&releases)), ["nightly"]);
        // With its SDK, when there is one.
        let sdk = format!("sdk-98f95b3{}", "0".repeat(33));
        let releases = vec![
            release("nightly", "Nightly 2026-12-20 · 98f95b3"),
            release(&sdk, "SDK"),
        ];
        assert_eq!(tags(&chosen(&releases)), ["nightly".to_string(), sdk]);
    }

    #[test]
    fn each_offered_sdk_brings_its_source() {
        let a = A;
        let source = |name: &str, label: Option<&str>| ApiAsset {
            label: label.map(str::to_owned),
            updated_at: Some("2026-12-20T09:00:00Z".into()),
            ..asset(name, 70)
        };
        let objects = ApiRelease {
            assets: vec![
                source(&"1".repeat(64), Some(&format!("horizon@{a}"))),
                // Another version's, not offered.
                source(&"2".repeat(64), Some(&format!("horizon@{B}"))),
                // Not a source by its name or label.
                source("notes.txt", Some(&format!("horizon@{a}"))),
                source(&"3".repeat(64), None),
            ],
            ..release(OBJECTS, "Sources")
        };
        let offered = KeptTag {
            tag: format!("sdk-{a}"),
            title: "SDK".into(),
            sums: "00".into(),
            ..Default::default()
        };
        let found = sources(&[objects], &[offered]);
        assert_eq!(
            found.into_iter().collect::<Vec<_>>(),
            [(
                format!("horizon@{a}"),
                KeptObject {
                    sha256: "1".repeat(64),
                    size: 70,
                    date: "2026-12-20T09:00:00Z".into(),
                }
            )]
        );
    }

    #[test]
    fn majestics_sources_are_pinned_beside_horizons() {
        let mut kept = ours();
        kept.objects.insert(
            format!("horizon@{}", A),
            KeptObject {
                sha256: "1".repeat(64),
                size: 70,
                date: String::new(),
            },
        );
        let Some(Record::Current(mut horizons)) = Some(horizon(&["sdk-x"])) else {
            unreachable!()
        };
        if let Body::Releases(r) = &mut horizons.body {
            r.objects.insert(
                "horizon-mixins@e59da90".into(),
                horizon_release_sign::dist::Object {
                    sha256: "2".repeat(64),
                    size: 9,
                    date: "2026-11-09T16:06:37Z".into(),
                },
            );
        }
        let merged = merge(Some(Record::Current(horizons)), Some(&kept));
        let objects = &releases(&merged).objects;
        assert_eq!(objects.len(), 2);
        assert_eq!(objects[&format!("horizon@{}", A)].sha256, "1".repeat(64));
        assert_eq!(objects["horizon-mixins@e59da90"].size, 9);
    }

    #[test]
    fn a_list_kept_by_an_older_launcher_still_reads() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(RECORD),
            r#"{"read_at": "2026-12-20T10:00:00Z", "tags": []}"#,
        )
        .unwrap();
        assert_eq!(kept_in(dir.path()).unwrap().objects.len(), 0);
    }

    #[test]
    fn the_kept_list_is_read_back() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(kept_in(dir.path()), None);
        keep_in(dir.path(), &ours()).unwrap();
        assert_eq!(kept_in(dir.path()), Some(ours()));
    }
}
