//! Majestic's own builds in the releases list.
//!
//! The game Majestic Launcher installs is Majestic Edition: Horizon with Majestic's own work on top
//! (DLSS, frame generation, the shader fixes). Its builds are published by Majestic's repository
//! ([`REPO`]) as the GitHub Release `nightly` (`.github/workflows/juego-windows.yml`), not by
//! Horizon. So the releases list the launcher works from is Horizon's signed list with Horizon's own
//! game and launcher builds taken out and Majestic's put in ([`merge`]):
//!
//! - Majestic's tags come first, with Majestic's download base first ([`BASE`]).
//! - Horizon's other tags (mod SDKs, the mixins tool) and its pinned sources stay as Horizon signed
//!   them, with Horizon's bases after Majestic's, so the community's mods are fetched as before.
//! - The links are Majestic's (`launcher/links.json`), never the ones Horizon's list carries.
//! - The registry list (the community's mod catalog) is not touched: it stays Horizon's, verified
//!   by Horizon's keys.
//!
//! What is read from GitHub ([`refresh`]): the Release's title and file sizes from the API, and its
//! `SHA256SUMS`. The list pins `SHA256SUMS` by its SHA-256 and each file by the SHA-256 in it, so
//! every download is checked as Horizon's are. While `majestic-release-keys.txt` names no key, that
//! trust is GitHub's HTTPS ([`horizon_release_sign::unsigned_sums_for`]); once it names one, the
//! build's `SHA256SUMS.v2.sig` must be signed by it for the build's exact version, or the build is
//! not listed.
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
/// The Releases of Majestic's game builds, as the GitHub API gives them.
const API: &str = "https://api.github.com/repos/Gato007-t/launch/releases/tags/";
/// The tags read: the current build. The launcher lists it under its version
/// (`nightly-<date>-<commit>`, from its title).
const TAGS: [&str; 1] = [sign::NIGHTLY];
/// The file the last list read is kept in, in the launcher's `dist` folder.
pub const RECORD: &str = "majestic-releases.json";
/// The most the API's answer is read to.
const MAX_API: usize = 1 << 20;

/// The list as it is kept: what [`refresh`] read, and when.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// When it was read from GitHub (`2026-12-20T10:00:00Z`): the list's age.
    pub read_at: String,
    pub tags: Vec<KeptTag>,
}

/// One of Majestic's builds, as it is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptTag {
    pub tag: String,
    pub title: String,
    /// SHA-256 of the build's `SHA256SUMS`.
    pub sums: String,
    /// Each file the `SHA256SUMS` names, with its SHA-256 there and its size on GitHub.
    pub files: Vec<KeptFile>,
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
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    size: u64,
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
    }))
}

/// Reads Majestic's builds from GitHub and keeps them in `dir`. A tag GitHub doesn't have is left
/// out; when GitHub can't be reached, the list kept before stays.
pub fn refresh_in(dir: &Path) -> Result<(), String> {
    let keys = sign::trusted_keys_for(REPO);
    let mut tags = Vec::new();
    for tag in TAGS {
        let release = match super::open(&format!("{API}{tag}"))? {
            None => continue,
            Some(response) => {
                let mut body = Vec::new();
                std::io::Read::read_to_end(
                    &mut std::io::Read::take(response.into_reader(), MAX_API as u64 + 1),
                    &mut body,
                )
                .map_err(|e| format!("Download interrupted: {e}"))?;
                if body.len() > MAX_API {
                    return Err(format!("GitHub's answer for {tag} is too long."));
                }
                serde_json::from_slice::<ApiRelease>(&body)
                    .map_err(|e| format!("GitHub's answer for {tag} doesn't read: {e}"))?
            }
        };
        let small = |name: &str| -> Result<Option<Vec<u8>>, String> {
            super::small_from(&[BASE.to_owned()], tag, name, super::MAX_SUMS, |_| Ok(()))
        };
        let sums = small(sign::SUMS)?;
        let signature = match keys.is_empty() {
            true => None,
            false => small(sign::SIGNATURE_V2)?.and_then(|s| String::from_utf8(s).ok()),
        };
        if let Some(build) = build_of(&release, sums.as_deref(), signature.as_deref(), &keys)? {
            tags.push(build);
        }
    }
    let read_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    keep_in(dir, &Kept { read_at, tags })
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
            }],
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
            tag_name: "nightly".into(),
            name: Some("Nightly 2026-12-20 · 0123abc".into()),
            assets: vec![
                ApiAsset {
                    name: "horizon-windows-x64.zip".into(),
                    size: 1234,
                },
                ApiAsset {
                    name: "SHA256SUMS".into(),
                    size: 90,
                },
            ],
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

    #[test]
    fn the_kept_list_is_read_back() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(kept_in(dir.path()), None);
        keep_in(dir.path(), &ours()).unwrap();
        assert_eq!(kept_in(dir.path()), Some(ours()));
    }
}
