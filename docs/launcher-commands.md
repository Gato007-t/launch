# Launcher commands

<!-- Generated from launcher/src/cli.rs by cli_tools::markdown(); a test fails when this file is out of date. Update it with: MAJESTIC_WRITE_DOCS=1 cargo test --manifest-path launcher/Cargo.toml the_launcher_reference -->

Every command of `majestic-launcher`, and the tool `majestic-launcher mcp` offers for it. A tool's arguments are the command's, in snake_case. A tool runs the command with `--json` and returns what it printed. The tools that change the player's things for good need `confirm: true`. The tools that send something or reach other people say "only when the player asks". The game's own tools, `game_*`, are in [majestic-ctl-commands.md](majestic-ctl-commands.md). For unsigned developer installations only, `MAJESTIC_LAUNCHER_DEVELOPER_OFFLINE=1` enables account-free Play. Only the exact value `1` enables it. The installed base must have persisted developer provenance, and the selected game must advertise `--developer-single-player` through `--launch-api`; older games must be rebuilt and reinstalled. Signed releases, Nightlies and their native descendants keep the account check. This mode supplies no session, blocks normal external connections and LAN hosting, and preserves managed launch leases, instance settings and unsigned labels. It is not a sandbox for native mods. If the game says a folder isn't registered by the launcher, start it with Play from the same launcher data directory, with the intended instance and installed version (`majestic-launcher play --instance <instance> --version <tag>`).

With No AI on, `mcp` and `agent-config` are hidden and refuse; every other command stays. See [agent-control.md](agent-control.md#no-ai).

## `majestic-launcher completions`

Write a shell completion script to stdout.

    majestic-launcher completions <SHELL>

- `SHELL` (bash, elvish, fish, powershell, zsh)

MCP: none: the player's switch.

## `majestic-launcher versions`

List Majestic releases, or the installed versions.

    majestic-launcher versions

- `--installed`: Only the versions installed here (no network)

MCP: `versions`.

## `majestic-launcher install`

Download and install a release (a tag such as v2026.10.13, or "latest").

    majestic-launcher install <TAG>

- `TAG`

MCP: `install`.

## `majestic-launcher developer-install`

Install a local unsigned developer build from a trusted checkout.

    majestic-launcher developer-install --program <PROGRAM> --trust-unsigned <CHECKOUT>

- `CHECKOUT`: The trusted clean Majestic checkout to package
- `--program`: The real majestic-client executable built from that committed checkout
- `--trust-unsigned`: Allow executing this checkout's build code and unsigned game with your rights

Example: majestic-launcher developer-install CHECKOUT --program CHECKOUT/target/debug/majestic-client --trust-unsigned
This executes the checkout's build code and an unsigned game with your rights. Trust both before continuing.

MCP: none: the player's switch.

## `majestic-launcher remove`

Remove an installed version.

    majestic-launcher remove <TAG>

- `TAG`

MCP: `remove`, needs `confirm: true`.

## `majestic-launcher import-build`

Install a game program you have, such as a majestic-client built on your fork's Actions, as its own version on an installed base's game files, and select it. A local unsigned developer base is allowed only when explicitly selected or named with --version. Nothing signed it: it runs with your rights, and updates never replace it.

    majestic-launcher import-build <PATH>

- `PATH`: The program (majestic-client, majestic-client.exe on Windows), or a zip holding it
- `--version`: The installed base whose game files it plays with (default: the selected usable base, else the newest release or Nightly; developer bases need explicit selection)
- `--trust-unsigned`: You picked this build yourself and trust it with full access to this computer

The program must match this computer's executable format and carry the exact `majestic-game-executable;`
identity signature embedded by ordinary and launcher-generated games. It carries no mod API level or build id,
and is not a signature of authenticity. Unmarked programs are refused.

MCP: none: the player's switch.

## `majestic-launcher prepare`

Prepare a version's resources from your own Minecraft install, or from Mojang.

    majestic-launcher prepare

- `--minecraft`: The game folder of the official launcher, Prism Launcher, MultiMC, the Modrinth App, ATLauncher or GDLauncher (default: the launcher's, then every launcher's default)
- `--download`: Download Minecraft from Mojang for the signed-in account that owns it, instead of using an install
- `--version`: The installed version (default: the selected one)

MCP: `prepare`.

## `majestic-launcher play`

Start the client (needs a signed-in Microsoft account that owns Minecraft: Java Edition).

    majestic-launcher play

- `--allow-jar-downloads`: Allow missing original Java asset/data jars to be downloaded from Modrinth
- `--version`: Installed version to play (default: instance version)
- `--instance`: The instance to play (its name or id; default: the selected one). A Java instance starts its Minecraft: Java Edition, downloaded with its Java the first time
- `--world`: Open or create this world (a folder under saves) at once
- `--creative`: Creative mode for a new world
- `--join`: Join a friend's world with its invite code
- `--server`: Join this server at once: an address, or a server of the list by name or position
- `--arg`: An extra argument for the game, passed through as-is (repeatable), for example --server-thread
- `--account`: Play this launch as this signed-in account (its name or UUID), without changing the one `account select` picked: several games can play as several accounts at once

MCP: `play`, then the `game_*` tools.

## `majestic-launcher server`

Run a dedicated server here; type commands into its console.

    majestic-launcher server

- `--allow-jar-downloads`: Allow missing original Java asset/data jars to be downloaded from Modrinth
- `--dir`: The server's folder (default: the one the launcher uses)
- `--version`
- `--accept-eula`: Agree to the Minecraft EULA (https://aka.ms/MinecraftEULA)

MCP: `server`, `server_command`, `server_log`, `server_stop`.

## `majestic-launcher storage`

Show disposable storage by category as JSON. Builds must be idle.

    majestic-launcher storage

- `--clear`: Request cleanup of build-files, prebuilt-games, spare-game-builds, rust-compiler, other-caches or all rows; game-accessible caches refuse cleanup without enforceable lifetime exclusion

MCP: `storage`.

## `majestic-launcher native-lock`

Generate the registry-only Cargo.lock for one native mod, without executing mod code.

    majestic-launcher native-lock <FOLDER>

- `FOLDER`
- `--update-lock`: Explicitly replace an existing lock with newly resolved registry pins

MCP: `native_lock`.

## `majestic-launcher native-build`

Native mods (docs/modding/src/how-to/native-mods.md): compile flat Rust mod projects against the instance's exact Majestic source revision with the launcher's own Rust, as the version the instance then plays. Not sandboxed: the mods' code runs with your rights.

    majestic-launcher native-build [FOLDER]

- `--sync-internals`: Discover internal uses through compiler diagnostics. Prints resolved declarations as JSON for cargo majestic-mod internals sync; never installs or selects a game
- `--catalog`
- `--catalog-output`: Copy discovery catalogs into this caller-owned empty directory
- `FOLDER`: A mod folder (majestic-mod.toml with [native], Cargo.toml and src/), or a folder of them (default: the native mods installed and turned on in the instance). Server exports also read wasm internals declarations from .hmod packages directly in this folder
- `--server-output`: Export mode: build a standalone dedicated-server engine into this folder instead of an instance's build. Needs a mod FOLDER; no instance is read or changed, and no launcher config is written
- `--allow-jar-downloads`: Allow exact-hash jar downloads into the local cache for the server export; jar bytes are never included in the exported folder
- `--instance`: The instance whose installed native mods to build, and which then plays the build (default: the selected one)
- `--version`: The installed version whose game files the build reuses, and whose commit it builds on when no mod pins one (default: the one the instance plays, so a rebuild stays on its Majestic)
- `--update`: Move to the newest installed release or Nightly instead of the Majestic the instance plays (rebuilds the mods for that pinned SDK)
- `--trust-native-code`: Allow native code for this install (remembered; revoke in Settings, Storage)
- `--profile` (optimized): Native mods use the pinned SDK's optimized compilation settings. The game is never rebuilt by a mod build
- `--back-up-worlds`: When a mod this build can't use was saved into the instance's worlds, back those worlds up (into the game folder's backups/) and build without it. Without this the build stops and names the worlds, leaving the instance as it is

MCP: none: the player's switch.

## `majestic-launcher notes`

Show a release's patch notes (default: the newest).

    majestic-launcher notes [TAG]

- `TAG`

MCP: `notes`.

## `majestic-launcher links`

Show the website, roadmap and documentation links.

    majestic-launcher links

MCP: `links`.

## `majestic-launcher account list`

The signed-in accounts and which one plays.

    majestic-launcher account list

MCP: `account_list`.

## `majestic-launcher account sign-in`

Sign in with a Microsoft account in your browser (device code). Play needs one that owns Minecraft: Java Edition.

    majestic-launcher account sign-in

- `--for`: Sign this account (name or UUID) in again: another Microsoft account is refused and who plays stays the same

MCP: `account_sign_in`.

## `majestic-launcher account refresh`

Renew an account's session now, even when its access token is still fresh.

    majestic-launcher account refresh <WHO>

- `WHO`

MCP: `account_refresh`.

## `majestic-launcher account session`

Renew an account's session for a game already running: prints the read-once session file it hands over (`--json`: {"session_file"} or {"authentication"} when it can't).

    majestic-launcher account session <WHO>

- `WHO`

MCP: none: the game's own session handoff.

## `majestic-launcher account sign-out`

Sign out: the account's tokens leave the keychain (and the secrets file, where it kept them).

    majestic-launcher account sign-out <WHO>

- `WHO`: Its name or UUID

MCP: `account_sign_out`, needs `confirm: true`.

## `majestic-launcher account select`

Play as this account.

    majestic-launcher account select <WHO>

- `WHO`

MCP: `account_select`.

## `majestic-launcher settings`

Show the launcher's settings, or set one (the Settings page): selected-version TAG, game-architecture auto|x64|arm64, minecraft-dir PATH, server-dir PATH ("default" resets a folder), install-new-versions on|off, prune-old-versions on|off (delete old versions after an install, keeping the selected one, the ones instances use and the newest few), keep-versions N (how many of the newest to keep; "default" is 2), opening-animation on|off, proxy http://host:port|socks5://host:port ("default" removes it), while-playing stay|minimize|hide (what the window does while the game runs), language system|en|fr|ru|de|zh|es|uk|pl (the window's language; system follows the computer's), accent violet|blue|teal|green|amber|red|pink|#rrggbb|DEGREES (a named accent, any colour, or any hue), background PATH (a picture behind Home; "default" shows Majestic's landscape), cache-limit-gib N (managed cache limit in GiB: 10, 25 (default), 50, 100; 0 disables automatic cleanup).

    majestic-launcher settings [KEY] [VALUE]

- `KEY` (selected-version, minecraft-dir, server-dir, install-new-versions, prune-old-versions, keep-versions, opening-animation, game-architecture, proxy, while-playing, language, accent, background, cache-limit-gib)
- `VALUE`: The new value (with KEY)

MCP: `settings`.

## `majestic-launcher game-args`

Show or set the extra arguments the game starts with (for example --server-thread); quotes group a word with spaces in it.

    majestic-launcher game-args [ARGS]

- `ARGS`: Omit to show the current arguments

MCP: `game_args`.

## `majestic-launcher share-log`

Upload an instance's latest.log to mclo.gs (a paste service for Minecraft logs) and print its link, for a bug report: only when the player asks. The home folder, the user name and the account names are taken out first; the link expires after 90 days unread.

    majestic-launcher share-log

- `--instance`: The instance (default: the selected one)

MCP: `share_log`, only when the player asks.

## `majestic-launcher unshare-log`

Delete a log shared with share-log: the "<id>:<token>" it printed.

    majestic-launcher unshare-log <SHARED>

- `SHARED`

MCP: `unshare_log`, needs `confirm: true`.

## `majestic-launcher logs`

Print the end of the game's log (logs/latest.log in the game folder), or its newest crash report.

    majestic-launcher logs

- `--lines`: How many lines of latest.log
- `--crash`: The newest crash report instead

MCP: `logs`.

## `majestic-launcher update`

Look for a newer Majestic release and launcher, and install them.

    majestic-launcher update

- `--check`: Only report what is available

MCP: `update`.

## `majestic-launcher desktop-entry`

Linux: put Majestic in the applications menu (an entry and the icon, under $XDG_DATA_HOME), or take it out with --remove.

    majestic-launcher desktop-entry

- `--remove`: Remove the entry and the icon, and stop adding them back

MCP: `desktop_entry`.

## `majestic-launcher bug-report`

Write a bug report to a file you attach to the issue by hand; nothing is sent (docs/telemetry.md).

    majestic-launcher bug-report <TEXT>

- `TEXT`
- `--log`: Add the end of the game's log (names and worlds hidden, without chat)

MCP: `bug_report`.

## `majestic-launcher data status`

What is allowed, the install ID and how many items wait (the default).

    majestic-launcher data status

MCP: `data_status`.

## `majestic-launcher data allow`

Turn kinds on: performance, crashes, bugs, benchmarks, or all.

    majestic-launcher data allow <KINDS>...

- `KINDS`

MCP: `data_allow`, only when the player asks.

## `majestic-launcher data deny`

Turn kinds off: performance, crashes, bugs, benchmarks, or all.

    majestic-launcher data deny <KINDS>...

- `KINDS`

MCP: `data_deny`.

## `majestic-launcher data show`

Print exactly what would be sent.

    majestic-launcher data show

MCP: `data_show`.

## `majestic-launcher data delete`

Delete everything sent from here, and what waits, and take a new install ID.

    majestic-launcher data delete

MCP: `data_delete`, needs `confirm: true`.

## `majestic-launcher data send`

Send what is waiting now.

    majestic-launcher data send

MCP: `data_send`, only when the player asks.

## `majestic-launcher data bug`

Send a bug report you write; it is printed first, as it would leave.

    majestic-launcher data bug <TEXT>

- `TEXT`
- `--log`: Add the end of the game's log (scrubbed, without chat)
- `--yes`: Send without asking

MCP: `data_bug`, only when the player asks.

## `majestic-launcher data benchmark`

Upload a benchmark report (docs/benchmark-report.md); it is printed first.

    majestic-launcher data benchmark <FILE>

- `FILE`
- `--yes`

MCP: `data_benchmark`, only when the player asks.

## `majestic-launcher instance list`

The instances, each with its game folder (* = the one Play starts).

    majestic-launcher instance list

MCP: `instance_list`.

## `majestic-launcher instance create`

Make an instance: empty but for your options and name, or a copy of another one's worlds, options and packs.

    majestic-launcher instance create <NAME>

- `NAME`
- `--copy`: The instance to copy (its name or id)
- `--minecraft`: Make a Minecraft: Java Edition instance of this version (1.21.4, latest or latest-snapshot) instead of a Majestic one
- `--loader`: With this mod loader: fabric, quilt, forge or neoforge
- `--loader-version`: The loader's version (default: its newest stable one)

MCP: `instance_create`.

## `majestic-launcher instance versions`

The versions of Minecraft: Java Edition a Java instance can play, the newest first.

    majestic-launcher instance versions

- `--snapshots`: Snapshots too
- `--old`: Old betas and alphas too

MCP: `instance_versions`.

## `majestic-launcher instance java`

A Java instance's Java: its own Java home or the automatic pick, memory and JVM arguments.

    majestic-launcher instance java <INSTANCE>

- `INSTANCE`
- `--home`: A Java home to run it on
- `--auto`: Go back to the Java the version needs, picked or downloaded by the launcher
- `--memory`: The most memory the game may use, in MiB
- `--args`: Extra JVM arguments (one string; "" clears them)
- `--window`: The game window's size, as 1280x720; "default" goes back to the game's own

MCP: `instance_java`.

## `majestic-launcher instance loader`

A Java instance's mod loader: fabric, quilt, forge or neoforge, or none. --list shows its versions.

    majestic-launcher instance loader <INSTANCE> <LOADER>

- `INSTANCE`
- `LOADER`
- `--version`: The loader's version (default: its newest stable one)
- `--list`: List the loader's versions for the instance's Minecraft instead

MCP: `instance_loader`.

## `majestic-launcher instance rename`

Rename an instance (its folder stays).

    majestic-launcher instance rename <INSTANCE> <NAME>

- `INSTANCE`
- `NAME`

MCP: `instance_rename`.

## `majestic-launcher instance delete`

Delete an instance: its folder (worlds, options, packs) goes to the Trash, where you can get it back. Majestic's own instance stays.

    majestic-launcher instance delete <INSTANCE>

- `INSTANCE`

MCP: `instance_delete`.

## `majestic-launcher instance icon`

Set an instance's icon: a block or item name from your prepared files (grass_block), a colour (#3fa7d6), or none.

    majestic-launcher instance icon <INSTANCE> <ICON>

- `INSTANCE`
- `ICON`

MCP: `instance_icon`.

## `majestic-launcher instance group`

Put an instance in a sidebar group, or take it out with no group.

    majestic-launcher instance group <INSTANCE> [GROUP]

- `INSTANCE`
- `GROUP`

MCP: `instance_group`.

## `majestic-launcher instance select`

Make Play start this instance.

    majestic-launcher instance select <INSTANCE>

- `INSTANCE`

MCP: `instance_select`.

## `majestic-launcher instance version`

Keep an instance on one installed Majestic version, or "latest" to follow updates again.

    majestic-launcher instance version <INSTANCE> <VERSION>

- `INSTANCE`
- `VERSION`

MCP: `instance_version`.

## `majestic-launcher instance export`

Export an instance (or a port) to share: its settings, packs, Majestic mods and the worlds named, as a .mrpack (resource packs from Modrinth listed by download) or a zip. Never logs, screenshots or account data; worlds go without their per-player files.

    majestic-launcher instance export [INSTANCE]

- `INSTANCE`: The instance (default: the selected one)
- `--format` (mrpack, zip)
- `--world`: A world to put in it (its name or folder); repeat for more
- `--out`: Where to write it (default: "<name>.mrpack" in the current folder)

MCP: `instance_export`.

## `majestic-launcher instance launch`

Show or set what runs around an instance's game: a shell command before it (the game starts only if it succeeds), a wrapper it runs through (`nice -n 5`), environment variables ("NAME=value NAME2=value") and a shell command after it exits. An empty value clears one. The game and the commands also get INST_NAME, INST_ID, INST_DIR, INST_MC_DIR and, for a Java instance, INST_JAVA. On Linux, also GameMode, MangoHud and the dedicated graphics card, when the computer has them.

    majestic-launcher instance launch <INSTANCE>

- `INSTANCE`
- `--pre-launch`
- `--wrapper`
- `--post-exit`
- `--env`
- `--gamemode`: Linux: run it through GameMode (gamemoderun), on or off
- `--mangohud`: Linux: MangoHud's overlay, on or off
- `--dedicated-gpu`: Linux: the dedicated graphics card (DRI_PRIME, or NVIDIA's offload), on or off

MCP: `instance_launch`, needs `confirm: true`.

## `majestic-launcher instance shortcut`

Put a shortcut on the desktop that plays an instance (`play --instance`): a .desktop file (also in the applications menu) on Linux, an app on macOS, a .lnk on Windows.

    majestic-launcher instance shortcut [INSTANCE]

- `INSTANCE`: The instance (default: the selected one)
- `--remove`: Move the instance's shortcuts to the trash instead

MCP: `instance_shortcut`.

## `majestic-launcher instance import`

Import what a file is, as dropping it on the window does: a shared instance (a .mrpack without mod loaders, such as `instance export` writes, or a game folder zip) becomes a new instance; a Java modpack goes to the Modpacks import; a resource or shader pack into the instance (default: the selected one).

    majestic-launcher instance import <FILE>

- `FILE`
- `--instance`: The instance a pack goes into
- `--java`: A .mrpack becomes a Minecraft: Java Edition instance with its Minecraft version, mod loader, mods and overrides, instead of a Majestic instance or a Modpacks import

MCP: `instance_import`.

## `majestic-launcher instance others`

List the instances other launchers keep (Prism Launcher, MultiMC, the official launcher, the CurseForge app, the Modrinth App), read without changing anything there.

    majestic-launcher instance others

- `--folder`: Look in this folder instead: a launcher's folder, a folder of instances (its instances/, the CurseForge app's Instances) or one instance

MCP: `instance_others`.

## `majestic-launcher instance copy-from`

Copy another launcher's instance into a new Java instance: its Minecraft version and its game folder (worlds, mods, packs, options); the other launcher's copy stays as it is.

    majestic-launcher instance copy-from <NAME>

- `NAME`: Its name, as `instance others` lists it
- `--folder`: Look in this folder instead: a launcher's folder, a folder of instances (its instances/, the CurseForge app's Instances) or one instance
- `--as`: The new instance's name (default: the same)
- `--minecraft`: The Minecraft version it plays, when its launcher doesn't say (the CurseForge app, the Modrinth App)

MCP: `instance_copy_from`.

## `majestic-launcher worlds list`

The worlds: name, mode, version, last played and size (the default).

    majestic-launcher worlds list

- `--instance`: The instance (default: the selected one)

MCP: `worlds_list`.

## `majestic-launcher worlds backup`

Zip a world into the instance's backups/ folder, as the game's Make Backup does.

    majestic-launcher worlds backup <WORLD>

- `WORLD`: Its folder or name
- `--instance`

MCP: `worlds_backup`.

## `majestic-launcher worlds copy`

Copy a world beside it, as "<name> (1)".

    majestic-launcher worlds copy <WORLD>

- `WORLD`
- `--instance`

MCP: `worlds_copy`.

## `majestic-launcher worlds delete`

Move a world to the system's trash.

    majestic-launcher worlds delete <WORLD>

- `WORLD`
- `--instance`

MCP: `worlds_delete`, needs `confirm: true`.

## `majestic-launcher worlds datapack-list`

A world's data packs, and which are on.

    majestic-launcher worlds datapack-list <WORLD>

- `WORLD`
- `--instance`

MCP: `worlds_datapack_list`.

## `majestic-launcher worlds datapack-add`

Copy a data pack zip into a world (the game turns it on when the world opens).

    majestic-launcher worlds datapack-add <WORLD> <FILE>

- `WORLD`
- `FILE`
- `--instance`

MCP: `worlds_datapack_add`.

## `majestic-launcher worlds datapack-remove`

Move a world's data pack to the system's trash.

    majestic-launcher worlds datapack-remove <WORLD> <PACK>

- `WORLD`
- `PACK`: Its file name, with or without .zip
- `--instance`

MCP: `worlds_datapack_remove`, needs `confirm: true`.

## `majestic-launcher packs list`

The resource and shader packs, and which are on (the default).

    majestic-launcher packs list

- `--kind` (resource, shader): Only this kind
- `--instance`: The instance (default: the selected one)

MCP: `packs_list`.

## `majestic-launcher packs add`

Copy a pack file in: a resource pack .zip, a shader pack .zip or a .hshader.

    majestic-launcher packs add <FILE>

- `FILE`
- `--instance`

MCP: `packs_add`.

## `majestic-launcher packs on`

Turn a pack on (a resource pack goes on top; a shader pack replaces the one that was on).

    majestic-launcher packs on <PACK>

- `PACK`: Its file name or title
- `--kind` (resource, shader)
- `--instance`

MCP: `packs_on`.

## `majestic-launcher packs off`

Turn a pack off.

    majestic-launcher packs off <PACK>

- `PACK`
- `--kind` (resource, shader)
- `--instance`

MCP: `packs_off`.

## `majestic-launcher packs remove`

Turn a pack off and move it to the system's trash.

    majestic-launcher packs remove <PACK>

- `PACK`
- `--kind` (resource, shader)
- `--instance`

MCP: `packs_remove`, needs `confirm: true`.

## `majestic-launcher java list`

The Java runtimes Majestic downloaded from Mojang and the ones installed on this computer.

    majestic-launcher java list

MCP: `java_list`.

## `majestic-launcher java install`

Download Mojang's Java runtime: a major (8, 16, 17, 21, 25) or a component name from a version's JSON (java-runtime-delta).

    majestic-launcher java install <JAVA>

- `JAVA`

MCP: `java_install`.

## `majestic-launcher screenshots list`

The screenshots, the newest first, with their files (the default).

    majestic-launcher screenshots list

- `--instance`: The instance (default: the selected one)

MCP: `screenshots_list`.

## `majestic-launcher screenshots delete`

Move a screenshot to the system's trash.

    majestic-launcher screenshots delete <SCREENSHOT>

- `SCREENSHOT`: Its file name, with or without .png
- `--instance`

MCP: `screenshots_delete`, needs `confirm: true`.

## `majestic-launcher multiplayer list`

The servers of the game's Multiplayer screen (the default).

    majestic-launcher multiplayer list

- `--instance`: The instance (default: the selected one)

MCP: `multiplayer_list`.

## `majestic-launcher multiplayer add`

Add a server to the list.

    majestic-launcher multiplayer add <ADDRESS>

- `ADDRESS`: Its address, as in the game's Add Server (host or host:port)
- `--name`: Its name in the list (default: Minecraft Server)
- `--instance`

MCP: `multiplayer_add`.

## `majestic-launcher multiplayer remove`

Remove a server from the list: its position from 1, name or address.

    majestic-launcher multiplayer remove <SERVER>

- `SERVER`
- `--instance`

MCP: `multiplayer_remove`, needs `confirm: true`.

## `majestic-launcher modpack list`

The imported packs and their coverage (the default).

    majestic-launcher modpack list

MCP: `modpack_list`.

## `majestic-launcher modpack import`

Import a .mrpack, a CurseForge zip or an instance folder, and write its coverage report.

    majestic-launcher modpack import <PATH>

- `PATH`

MCP: `modpack_import`.

## `majestic-launcher modpack port`

Get the jars of what this computer can port and carry them over.

    majestic-launcher modpack port <PACK>

- `PACK`: The pack's folder name, as list shows it
- `--from`: A folder with your own jars (an installed instance, a downloads folder)
- `--version`: The installed version the ports are for (default: the selected one)

MCP: `modpack_port`.

## `majestic-launcher modpack play`

Play a ported pack as its own profile.

    majestic-launcher modpack play <PACK>

- `PACK`
- `--allow-jar-downloads`: Allow missing original Java asset/data jars to be downloaded from Modrinth
- `--version`

MCP: `modpack_play`.

## `majestic-launcher modpack remove`

Remove an imported pack: its jars, ports and the profile's saves.

    majestic-launcher modpack remove <PACK>

- `PACK`

MCP: `modpack_remove`, needs `confirm: true`.

## `majestic-launcher mods list`

What the browser installed in an instance (the default).

    majestic-launcher mods list

- `--instance`: The instance (default: the selected one)

MCP: `mods_list`.

## `majestic-launcher mods search`

Search for packs Majestic loads, or for what a Java instance runs (made for its Minecraft version and loader).

    majestic-launcher mods search [TEXT]...

- `TEXT`
- `--kind` (mod, resource, modpack, shader, datapack)
- `--everything`: Also what was made for other versions or runs only partly, each marked
- `--source` (modrinth, curseforge, majestic)
- `--instance`: The instance (default: the selected one)

MCP: `mods_search`.

## `majestic-launcher mods check`

Say how well a Java mod runs in Majestic: its jar is downloaded (checksum checked), carried over and read; the answer is kept.

    majestic-launcher mods check <PROJECT>

- `PROJECT`
- `--everything`: Allow a version made for another Minecraft version (1.21 and later)
- `--source` (modrinth, curseforge, majestic)

MCP: `mods_check`.

## `majestic-launcher mods install`

Install a pack and what it needs into an instance, by its id or slug (checksums checked); a Java mod is ported into majestic-mods and turned on (a Java instance gets the jar made for its version and loader in mods/); a modpack is imported as an instance of its own; a data pack goes into the world `--world` names.

    majestic-launcher mods install <PROJECT>

- `PROJECT`
- `--world`: Install the project's data pack into this world of the instance (its name or folder)
- `--instance`: The instance (default: the selected one)
- `--everything`: Allow a version made for another Minecraft version
- `--source` (modrinth, curseforge, majestic)

MCP: `mods_install`.

## `majestic-launcher mods update`

Update what the browser installed (or one pack).

    majestic-launcher mods update [PROJECT]

- `PROJECT`
- `--check`: Only say what is newer
- `--instance`: The instance (default: the selected one)

MCP: `mods_update`.

## `majestic-launcher mods add-github`

Install a native mod from a GitHub link (docs/modding/src/how-to/native-mods.md, "Install from GitHub"): https://github.com/OWNER/REPO (its latest release, else its default branch), .../releases/tag/TAG, .../tree/REF or .../commit/SHA. Resolved to an exact release file or commit, checked like a registry mod. NOT reviewed by the Majestic registry.

    majestic-launcher mods add-github <URL>

- `URL`
- `--mod`: The mod to install when the link holds several
- `--all`: Install every mod the link holds
- `--instance`: The instance (default: the selected one)
- `--trust-native-code`: Allow native code for this install (remembered; revoke in Settings, Storage)

MCP: none: the player's switch.

## `majestic-launcher mods update-github`

Look for newer versions of the native mods installed from GitHub (the latest release, or the default branch's head for a mod installed from a commit), and install them.

    majestic-launcher mods update-github [ID]

- `ID`: One mod (default: all of them)
- `--check`: Only say what is newer
- `--instance`: The instance (default: the selected one)
- `--trust-native-code`: Allow native code for this install (remembered; revoke in Settings, Storage)

MCP: none: the player's switch.

## `majestic-launcher mods remove`

Remove a pack the browser installed.

    majestic-launcher mods remove <PROJECT>

- `PROJECT`
- `--instance`: The instance (default: the selected one)

MCP: `mods_remove`, needs `confirm: true`.

## `majestic-launcher mods enable`

Turn on a mod the browser installed (majestic-mods.txt; the game's Mods screen has no switch; in a Java instance, its file loses `.disabled`).

    majestic-launcher mods enable <PROJECT>

- `PROJECT`
- `--instance`: The instance (default: the selected one)

MCP: `mods_enable`.

## `majestic-launcher mods disable`

Turn off a mod the browser installed; it stays installed (in a Java instance, as `<file>.disabled`).

    majestic-launcher mods disable <PROJECT>

- `PROJECT`
- `--instance`: The instance (default: the selected one)

MCP: `mods_disable`.

## `majestic-launcher rust status`

Whether it is installed, its version and whether this computer can link with it.

    majestic-launcher rust status

MCP: `rust_status`.

## `majestic-launcher rust install`

Download the pinned toolchain from static.rust-lang.org (once), checked by SHA-256.

    majestic-launcher rust install

MCP: `rust_install`.

## `majestic-launcher rust remove`

Delete the toolchain and the native builds' Cargo home.

    majestic-launcher rust remove

MCP: `rust_remove`.

## `majestic-launcher servers list`

The servers, their folder and whether they run.

    majestic-launcher servers list

MCP: `servers_list`.

## `majestic-launcher servers create`

Create a server; with no options it is a new world, survival, normal, 10 players, friends only.

    majestic-launcher servers create

- `--name`
- `--seed`: The new world's seed (default: random)
- `--copy-world`: Start from a copy of this world folder (one of your saves)
- `--mode` (survival, creative, adventure, spectator)
- `--difficulty` (peaceful, easy, normal, hard)
- `--max-players`
- `--open`: Let anyone in (no whitelist)
- `--offline`: Do not check players' Minecraft accounts (offline mode: anyone can use any name)
- `--player`: Who may join (repeatable); the first becomes an operator
- `--version`: The installed version whose programs and game files servers use, if none are set up yet
- `--accept-eula`: Agree to the Minecraft EULA (https://aka.ms/MinecraftEULA)

MCP: `servers_create`, only when the player asks.

## `majestic-launcher servers set-up`

Copy an installed, prepared version's programs and game files for the servers (again).

    majestic-launcher servers set-up

- `--version`

MCP: `servers_set_up`.

## `majestic-launcher servers run`

Run a majestic-server command on a server, for example: servers run "My server" -- status.

    majestic-launcher servers run <SERVER> -- <ARGS>...

- `SERVER`: The server's name or folder
- `ARGS`

MCP: `servers_run`.

## `majestic-launcher servers forget`

Take a server off the list (its folder stays).

    majestic-launcher servers forget <SERVER>

- `SERVER`

MCP: `servers_forget`, needs `confirm: true`.

## `majestic-launcher mcp`

Serve the Model Context Protocol on stdin and stdout, for AI agents (refused while No AI is on).

    majestic-launcher mcp

MCP: none: this command is the MCP server.

## `majestic-launcher agent-config`

How to connect an AI agent (Claude Code, Codex, Cursor, any MCP client) to `mcp`: the config to paste and the command that adds it (refused while No AI is on).

    majestic-launcher agent-config

- `--client` (claude-code, codex, cursor, generic): Only this client
- `--test`: Start the MCP server as a client would and say whether it answered

MCP: none: it prints how to connect a client to `mcp`.

## `majestic-launcher no-ai`

Show or set No AI: on hides and turns off every AI feature (the companion, agent control, majestic-ctl and both MCP servers); off, the default, makes them available.

    majestic-launcher no-ai [STATE]

- `STATE` (on, off): Omit to show the current state

MCP: none: the player's switch.

## `majestic-launcher benchmark`

Measure the launcher: starts (the first is the cold one), page switching, idle CPU and memory, the release list fetch; writes a benchmark report to benchmarks/ in its data folder.

    majestic-launcher benchmark

- `--repeats`: How many times to start it

MCP: `benchmark`.
