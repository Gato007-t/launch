/// The release assets of each system Majestic ships for: (OS, architecture, the game, the launcher).
/// game-build.yml builds the game's, nightly-build.yml signs and publishes them, and launcher.yml
/// builds the launcher's (`platform_assets_are_published`).
pub const PLATFORMS: [(&str, &str, &str, &str); 5] = [
    (
        "linux",
        "x86_64",
        "majestic-linux-x86_64.tar.gz",
        "majestic-launcher-linux-x86_64.tar.gz",
    ),
    (
        "macos",
        "aarch64",
        "majestic-macos-arm64.zip",
        "majestic-launcher-macos-arm64.zip",
    ),
    // Intel Macs (arismoko/majestic#1161).
    (
        "macos",
        "x86_64",
        "majestic-macos-x64.zip",
        "majestic-launcher-macos-x64.zip",
    ),
    (
        "windows",
        "x86_64",
        "majestic-windows-x64.zip",
        "majestic-launcher-windows-x64.zip",
    ),
    (
        "windows",
        "aarch64",
        "majestic-windows-arm64.zip",
        "majestic-launcher-windows-arm64.zip",
    ),
];
