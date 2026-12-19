//! Signed downloads (docs/security.md): a game or launcher archive is installed only when its
//! SHA-256 matches the release's SHA256SUMS and that list is signed by one of the keys built in
//! from crates/majestic-release-sign/release-keys.txt. A release from before signing installs only
//! with the SHA-256 pinned for it in legacy-releases.txt (a rollback). Anything else is refused
//! with a message saying why.

use crate::backend::REPO;
use majestic_release_sign::{Channel, PublicKey, SIGNATURE, SIGNATURE_V2, SUMS};

/// Where a release's attached file downloads from (GitHub's fixed address for it).
pub fn asset_url(tag: &str, name: &str) -> String {
    asset_url_in(REPO, tag, name)
}

/// [`asset_url`] in `repo`.
fn asset_url_in(repo: &str, tag: &str, name: &str) -> String {
    // Metadata supplies path components, never URL syntax or another repository.
    let component = |text: &str| -> String {
        text.bytes()
            .map(|b| match b {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'@' | b'+' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    };
    format!(
        "https://github.com/{repo}/releases/download/{}/{}",
        component(tag),
        component(name)
    )
}

/// The signed SHA-256 of `asset` in release `tag`, fetching its SHA256SUMS and SHA256SUMS.sig
/// with `fetch` (None: the release has no such file), or why the download must be refused. A
/// release from before signing gets its pinned SHA-256, whatever files it carries now.
pub fn digest(
    tag: &str,
    asset: &str,
    keys: &[PublicKey],
    fetch: impl Fn(&str) -> Result<Option<Vec<u8>>, String>,
) -> Result<String, String> {
    digest_in(REPO, tag, asset, keys, fetch)
}

/// [`digest`] for a release of `repo`.
fn digest_in(
    repo: &str,
    tag: &str,
    asset: &str,
    keys: &[PublicKey],
    fetch: impl Fn(&str) -> Result<Option<Vec<u8>>, String>,
) -> Result<String, String> {
    if let Some(hex) = majestic_release_sign::legacy_digest_for(repo, tag, asset) {
        return Ok(hex.to_owned());
    }
    let sums = fetch(&asset_url_in(repo, tag, SUMS))?;
    // Majestic Edition's own releases, until its repository has a signing key.
    if majestic_release_sign::unsigned_sums_for(repo) {
        if Channel::of(tag).is_some() || majestic_release_sign::is_sdk(tag) {
            return Err(format!("{tag} is not a game release."));
        }
        return majestic_release_sign::sums_digest(tag, asset, sums.as_deref());
    }
    let signature = fetch(&asset_url_in(repo, tag, SIGNATURE))?
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    majestic_release_sign::signed_digest(tag, asset, sums.as_deref(), signature.as_deref(), keys)
}

/// The version the title of the build published under `tag` names, on `tag`'s channel only
/// ([`build_digest`]): a snapshot's title under a Nightly's tag is None, and the reverse.
pub fn title_version(tag: &str, title: &str) -> Option<String> {
    majestic_release_sign::build_title_version(Channel::of(tag)?, title)
}

/// The signed SHA-256 of `asset` in the Nightly or snapshot published under `tag` (`nightly`, a
/// dated `nightly-<date>`, or `snapshot-<date>-<commit>`) that installs as `version`
/// (`<channel>-<date>-<commit>`, parsed strictly from its title by
/// `majestic_release_sign::build_title_version`): its SHA256SUMS.v2.sig must sign the checksums for
/// exactly that version, so an older Nightly can't be served as a newer one, nor a snapshot as a
/// Nightly. The channel's SHA256SUMS.sig is for launchers from before and is not read.
///
/// The channel checked is the one `tag` is on ([`Channel::of`]): the launcher's choice, never the
/// release's title. `tag` is a Nightly's tag the release list kept (`is_nightly` only) or the
/// snapshot tag a developer named (`release_selection::snapshot`).
pub fn build_digest(
    tag: &str,
    version: &str,
    asset: &str,
    keys: &[PublicKey],
    fetch: impl Fn(&str) -> Result<Option<Vec<u8>>, String>,
) -> Result<String, String> {
    build_digest_in(REPO, tag, version, asset, keys, fetch)
}

/// [`build_digest`] for a build of `repo`.
fn build_digest_in(
    repo: &str,
    tag: &str,
    version: &str,
    asset: &str,
    keys: &[PublicKey],
    fetch: impl Fn(&str) -> Result<Option<Vec<u8>>, String>,
) -> Result<String, String> {
    let channel = Channel::of(tag).ok_or_else(|| format!("{tag} is not a Majestic release."))?;
    let sums = fetch(&asset_url_in(repo, tag, SUMS))?;
    // Majestic Edition's own Nightly, until its repository has a signing key: its version must
    // still name its date and commit on the channel asked for, as a signed one's must.
    if majestic_release_sign::unsigned_sums_for(repo) {
        if Channel::of(version) != Some(channel)
            || !majestic_release_sign::is_build(channel, version)
        {
            return Err(format!(
                "{version:?} doesn't name a build's date and commit, so it can't be checked: not installed."
            ));
        }
        return majestic_release_sign::sums_digest(version, asset, sums.as_deref());
    }
    let signature = fetch(&asset_url_in(repo, tag, SIGNATURE_V2))?
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    majestic_release_sign::build_digest(
        channel,
        version,
        asset,
        sums.as_deref(),
        signature.as_deref(),
        keys,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The signature checks are Majestic's, tested against its repository.
    const UPSTREAM: &str = "legacy-upstream/game";
    use majestic_release_sign::{sha256_hex, sums_file, SigningKey};

    #[test]
    fn metadata_cannot_escape_the_fork_download_path() {
        assert_eq!(asset_url_in(UPSTREAM, "v1/../../other?x#y", "a%b.zip"),
            "https://github.com/legacy-upstream/game/releases/download/v1%2F..%2F..%2Fother%3Fx%23y/a%25b.zip");
    }

    #[test]
    fn upstream_retains_its_release_key() {
        // With no key in release-keys.txt every release after the pinned ones would be refused:
        // this fails until the release environment's public key is listed (docs/security.md).
        assert!(
            !majestic_release_sign::trusted_keys().is_empty(),
            "crates/majestic-release-sign/release-keys.txt lists no key"
        );
    }

    #[test]
    fn an_upstream_legacy_archive_offered_under_a_fork_tag_is_refused() {
        let tampered =
            |_: &str| -> Result<Option<Vec<u8>>, String> { Ok(Some(b"anything".to_vec())) };
        assert!(majestic_release_sign::legacy_digest_for(
            "legacy-upstream/game",
            "v2026.10.12",
            "majestic-linux-x86_64.tar.gz"
        )
        .is_some());
        assert!(majestic_release_sign::legacy_digest_for(
            "someone/majestic-fork",
            "v2026.10.12",
            "majestic-linux-x86_64.tar.gz"
        )
        .is_none());
        assert!(majestic_release_sign::legacy_digest_for(
            "unknown/majestic",
            "v2026.10.12",
            "majestic-linux-x86_64.tar.gz"
        )
        .is_none());
        // Upstream's pinned digest wins over anything fetched.
        assert_eq!(
            digest_in(
                UPSTREAM,
                "v2026.10.12",
                "majestic-linux-x86_64.tar.gz",
                &[],
                tampered
            ),
            Ok("81fba8b54900ddc1c56f7cb5d235b67f4f762647d68be02d26068e98bd7ad4e0".to_owned())
        );
    }

    #[test]
    fn only_archives_signed_by_a_built_in_key_install() {
        let (key, _) = SigningKey::generate().unwrap();
        let sums = sums_file(&[("majestic.zip".into(), sha256_hex(b"game"))]);
        let signature = key.sign("v2099.01.01", sums.as_bytes());
        // GitHub as it answers for a signed release (any tag: the files are what a replay would serve).
        let signed = |url: &str| -> Result<Option<Vec<u8>>, String> {
            assert!(url.starts_with("https://github.com/legacy-upstream/game/releases/download/"));
            Ok(Some(
                if url.ends_with(".sig") {
                    signature.clone()
                } else {
                    sums.clone()
                }
                .into_bytes(),
            ))
        };
        let keys = [key.public()];
        assert_eq!(
            digest_in(UPSTREAM, "v2099.01.01", "majestic.zip", &keys, signed),
            Ok(sha256_hex(b"game"))
        );
        // Signed for another tag, by another key, or not listing the archive: refused.
        assert!(digest_in(UPSTREAM, "v2099.01.02", "majestic.zip", &keys, signed).is_err());
        let (other, _) = SigningKey::generate().unwrap();
        assert!(digest_in(
            UPSTREAM,
            "v2099.01.01",
            "majestic.zip",
            &[other.public()],
            signed
        )
        .is_err());
        assert!(digest_in(UPSTREAM, "v2099.01.01", "other.zip", &keys, signed).is_err());
        // No checksums (a release from before signing): refused, saying so.
        let unsigned = |_: &str| -> Result<Option<Vec<u8>>, String> { Ok(None) };
        let refused =
            digest_in(UPSTREAM, "v2099.01.01", "majestic.zip", &keys, unsigned).unwrap_err();
        assert!(refused.contains("not signed"), "{refused}");
        // Checksums that can't be fetched are an error too, never a pass.
        let offline = |_: &str| -> Result<Option<Vec<u8>>, String> { Err("No connection".into()) };
        assert!(digest_in(UPSTREAM, "v2099.01.01", "majestic.zip", &keys, offline).is_err());
    }

    /// The release channel never installs what was signed for a Nightly, whatever tag it is served
    /// under; a Nightly installs only with its own version's signature (SHA256SUMS.v2.sig), never the
    /// channel's, another Nightly's or a release's.
    #[test]
    fn the_release_channel_refuses_nightly_signatures() {
        const VERSION: &str = "nightly-2026-10-28-0c02067";
        let (key, _) = SigningKey::generate().unwrap();
        let keys = [key.public()];
        let sums = sums_file(&[("majestic.zip".into(), sha256_hex(b"game"))]);
        // Serves SHA256SUMS, SHA256SUMS.sig signed for `channel` and SHA256SUMS.v2.sig for `v2`.
        let serving = |channel: &'static str, v2: &'static str| {
            let (one, two) = (
                key.sign(channel, sums.as_bytes()),
                key.sign(v2, sums.as_bytes()),
            );
            let sums = sums.clone();
            move |url: &str| -> Result<Option<Vec<u8>>, String> {
                Ok(Some(
                    if url.ends_with(SIGNATURE_V2) {
                        two.clone()
                    } else if url.ends_with(SIGNATURE) {
                        one.clone()
                    } else {
                        sums.clone()
                    }
                    .into_bytes(),
                ))
            }
        };
        let nightly = serving(majestic_release_sign::NIGHTLY, VERSION);
        assert_eq!(
            build_digest_in(
                UPSTREAM,
                "nightly",
                VERSION,
                "majestic.zip",
                &keys,
                &nightly
            ),
            Ok(sha256_hex(b"game"))
        );
        // Another version than the one signed (an older Nightly served as tonight's, or the reverse).
        assert!(build_digest_in(
            UPSTREAM,
            "nightly",
            "nightly-2026-10-29-1111111",
            "majestic.zip",
            &keys,
            &nightly
        )
        .is_err());
        for tag in ["v0.2.81", "nightly", "nightly-2026-10-27"] {
            assert!(
                digest_in(UPSTREAM, tag, "majestic.zip", &keys, &nightly).is_err(),
                "{tag}"
            );
        }
        // Only the channel's signature (a Nightly from before v2): refused by a current launcher.
        let old = |url: &str| -> Result<Option<Vec<u8>>, String> {
            if url.ends_with(SIGNATURE_V2) {
                Ok(None)
            } else {
                nightly(url)
            }
        };
        let refused =
            build_digest_in(UPSTREAM, "nightly", VERSION, "majestic.zip", &keys, old).unwrap_err();
        assert!(refused.contains("SHA256SUMS.v2.sig"), "{refused}");
        let release = serving("v0.2.81", "v0.2.81");
        assert!(digest_in(UPSTREAM, "v0.2.81", "majestic.zip", &keys, &release).is_ok());
        assert!(build_digest_in(
            UPSTREAM,
            "nightly",
            VERSION,
            "majestic.zip",
            &keys,
            &release
        )
        .is_err());
        // A snapshot installs with its own version's signature; it never passes for a Nightly, nor a
        // Nightly for it, nor a snapshot for a release.
        const SNAPSHOT: &str = "snapshot-2026-10-28-0c02067";
        let snapshot = serving(majestic_release_sign::SNAPSHOT, SNAPSHOT);
        assert_eq!(
            build_digest_in(
                UPSTREAM,
                SNAPSHOT,
                SNAPSHOT,
                "majestic.zip",
                &keys,
                &snapshot
            ),
            Ok(sha256_hex(b"game"))
        );
        assert!(build_digest_in(
            UPSTREAM,
            "nightly",
            VERSION,
            "majestic.zip",
            &keys,
            &snapshot
        )
        .is_err());
        assert!(build_digest_in(
            UPSTREAM,
            SNAPSHOT,
            SNAPSHOT,
            "majestic.zip",
            &keys,
            &nightly
        )
        .is_err());
        // A genuine snapshot served under the Nightly's tag: its title is no Nightly's, and its
        // version is refused on the Nightly channel before its (valid) signature is read.
        assert_eq!(
            title_version("nightly", "Snapshot 2026-10-28 · 0c02067"),
            None
        );
        assert_eq!(
            title_version(SNAPSHOT, "Nightly 2026-10-28 · 0c02067"),
            None
        );
        assert_eq!(
            title_version(SNAPSHOT, "Snapshot 2026-10-28 · 0c02067").as_deref(),
            Some(SNAPSHOT)
        );
        assert!(build_digest_in(
            UPSTREAM,
            "nightly",
            SNAPSHOT,
            "majestic.zip",
            &keys,
            &snapshot
        )
        .is_err());
        assert!(
            build_digest_in(UPSTREAM, SNAPSHOT, VERSION, "majestic.zip", &keys, &nightly).is_err()
        );
        for tag in [SNAPSHOT, "snapshot"] {
            assert!(
                digest_in(UPSTREAM, tag, "majestic.zip", &keys, &snapshot).is_err(),
                "{tag}"
            );
        }
    }

    /// Majestic Edition's Nightly, while its repository has no key: its SHA256SUMS alone, from its
    /// own repository, for a version that names its date and commit on the Nightly channel.
    #[test]
    fn majestic_nightlies_install_by_their_sums_until_it_has_a_key() {
        assert_eq!(REPO, majestic_release_sign::MAJESTIC);
        if !majestic_release_sign::unsigned_sums_for(REPO) {
            return;
        }
        const VERSION: &str = "nightly-2026-12-01-739e522";
        const ZIP: &str = "majestic-windows-x64.zip";
        let sums = sums_file(&[(ZIP.into(), sha256_hex(b"game"))]);
        let served = |url: &str| -> Result<Option<Vec<u8>>, String> {
            assert!(
                url.starts_with("https://github.com/Gato007-t/launch/releases/download/nightly/"),
                "{url}"
            );
            Ok(url
                .ends_with("/SHA256SUMS")
                .then(|| sums.clone().into_bytes()))
        };
        assert_eq!(
            build_digest("nightly", VERSION, ZIP, &[], served),
            Ok(sha256_hex(b"game"))
        );
        // A version without its commit, another channel's, an archive not listed, no list.
        assert!(build_digest("nightly", "nightly-2026-12-01", ZIP, &[], served).is_err());
        assert!(build_digest("nightly", "snapshot-2026-12-01-739e522", ZIP, &[], served).is_err());
        assert!(build_digest(
            "nightly",
            VERSION,
            "majestic-linux-x86_64.tar.gz",
            &[],
            served
        )
        .is_err());
        let none = |_: &str| -> Result<Option<Vec<u8>>, String> { Ok(None) };
        assert!(build_digest("nightly", VERSION, ZIP, &[], none).is_err());
        // A Nightly's list never installs as a release.
        assert!(digest("nightly", ZIP, &[], served).is_err());
    }
}
