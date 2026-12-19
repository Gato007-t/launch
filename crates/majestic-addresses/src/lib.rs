//! Every built-in address of an outside service vanilla doesn't contact, in one place
//! (docs/layers.md#built-in-addresses). `tools/check_addresses.py` keeps new ones from going
//! anywhere else.
//!
//! Majestic runs no services of its own yet: the ones it has no server for (cosmetics,
//! telemetry, performance sharing, the shop, an official server) point at `.invalid` hosts, a
//! top-level domain reserved never to resolve (RFC 2606), so nothing is sent anywhere.
//!
//! This is a Majestic-layer crate: the engine and the platform never depend on it. Platform code
//! that talks to a service gets the address passed in from a Majestic crate.

/// Majestic's official survival server (SMP), offered once at the top of the server list by the
/// game and the launcher (`launcher/links.json` may name another) when [`HAS_OFFICIAL_SERVER`].
/// Majestic has none yet: `.invalid` is reserved (RFC 2606) and never resolves.
pub const OFFICIAL_SERVER: &str = "play.majestic.invalid";

/// Whether the game adds [`OFFICIAL_SERVER`] to the server list. Off until Majestic has one.
pub const HAS_OFFICIAL_SERVER: bool = false;

/// The official server's earlier addresses: the game and the launcher move a server list's
/// entries for them to [`OFFICIAL_SERVER`], once. A move appends the old address here (and to
/// `official_server_previous` in `launcher/links.json`).
pub const OFFICIAL_SERVER_PREVIOUS: &[&str] = &[];

/// Afri-Network, a partner server the game added once below the official server (#9299) until
/// the partnership ended: kept so the game can take back out the entry it added.
pub const WITHDRAWN_PARTNER_SERVER: &str = "afri-network.co.za";

/// [`OFFICIAL_SERVER`] with the port its SRV record gives, for askers that don't look SRV up
/// (the telemetry server's status checks).
pub const OFFICIAL_SERVER_STATUS: &str = "play.majestic.invalid:25565";

/// Majestic's home, where the launcher is downloaded (its GitHub repository and Releases): the
/// game started without its prepared files sends the player there.
pub const WEBSITE: &str = "https://github.com/Gato007-t/launch";

/// Minecraft's product links, offered by the official build's Mods screen.
pub const MINECRAFT_WEBSITE: &str = "https://minecraft.net";
pub const MINECRAFT_ISSUES: &str = "https://bugs.mojang.com";

/// Majestic's license and issue tracker, offered by the official build's Mods screen.
pub const LICENSE: &str = "https://github.com/Gato007-t/launch/blob/main/LICENSE";
pub const ISSUES: &str = "https://github.com/Gato007-t/launch/issues";

/// Modpack file hosts, including GitHub's release redirects and the loader's Maven repository.
/// The launcher and porting CLI pass this policy to the platform's checked downloader.
pub const MODPACK_DOWNLOAD_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "gitlab.com",
    "maven.neoforged.net",
];

/// The cosmetics service: cosmetics, emotes, "Show me as a Majestic player"
/// (`MAJESTIC_COSMETICS_API` overrides it).
pub const COSMETICS_API: &str = "https://cosmetics.majestic.invalid";

/// The telemetry ingest server (`crates/majestic-telemetry-server`): opt-in telemetry, the
/// "I'm playing" ping, benchmark uploads (`MAJESTIC_TELEMETRY_URL` overrides it).
pub const TELEMETRY: &str = "https://telemetry.majestic.invalid";

/// The performance viewer page a saved capture opens in (`MAJESTIC_PERF_VIEWER` overrides it).
pub const PERF_VIEWER: &str = "https://perf.majestic.invalid/perf";

/// The capture upload API behind Share (`MAJESTIC_PERF_CAPTURES` overrides it).
pub const PERF_CAPTURES: &str = "https://perf.majestic.invalid/api/perf/captures";

/// Public STUN servers for Play with Friends' NAT discovery: two independent operators, so one
/// outage doesn't break discovery (`MAJESTIC_STUN_SERVERS` overrides them).
pub const STUN_SERVERS: &[&str] = &["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// Play with Friends' troubleshooting page, shown to hosts nobody can reach.
pub const FRIENDS_HELP: &str =
    "https://github.com/Gato007-t/launch/blob/main/docs/play-with-friends.md#troubleshooting";

/// Majestic community invite used by launcher defaults.
pub const COMMUNITY_DISCORD: &str = "https://github.com/Gato007-t/launch";

/// The sponsoring hosting provider’s referral page.
pub const HOSTING_PARTNER: &str = "https://my.sculkhosting.com";

/// The official cosmetics shop.
pub const SHOP: &str = "https://shop.majestic.invalid/shop";

/// The official launcher installer's product home.
pub const LAUNCHER_ABOUT: &str = "https://github.com/Gato007-t/launch";

/// Cargo's canonical source identity for the crates.io registry.
pub const CARGO_CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// The pinned majestic-mixins archive the launcher downloads for `[[native.mixin]]` builds.
pub const MAJESTIC_MIXINS_SOURCE: &str =
    "https://codeload.github.com/Gato007-t/majestic-mixins/tar.gz";

/// Where the fork releases the prebuilt majestic-mixins tool; a release's tag and file follow.
pub const MIXINS_TOOL_RELEASES: &str = "https://github.com/Gato007-t/launch/releases/download";

/// Where the fork publishes each game build's mod SDK (`sdk-<build id>`) and the game releases
/// whose `sdk.json` names their build; a release's tag and file follow. `MAJESTIC_SDK_BASE`
/// overrides it.
pub const SDK_RELEASES: &str = "https://github.com/Gato007-t/launch/releases/download";

/// The fork's newest releases, which `cargo majestic-mod` reads to find the one SDK a short sha names.
pub const SDK_RELEASE_LIST: &str =
    "https://api.github.com/repos/Gato007-t/launch/releases?per_page=100";
