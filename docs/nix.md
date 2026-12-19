# Nix and NixOS

The repository is a flake (`flake.nix`, and the game's packages in `nix/`). It builds Majestic from source with nixpkgs'
`rustPlatform` and holds none of Mojang's files: the game files still come from `majestic-prepare` and your own
copy of Minecraft 26.3, as everywhere else ([hosting.md](hosting.md), step 2).

| Package | What | Systems |
|---|---|---|
| `majestic-server` | `majestic-server`, with `majestic-engine` (the game without sound or controllers) beside it | Linux, macOS (Apple Silicon) |
| `majestic-engine` | The server build of the game alone | Linux, macOS |
| `majestic-prepare` | `majestic-prepare`, with a JDK 25 for the exporters it compiles | Linux, macOS |
| `majestic-client` | The game and `majestic-ctl` | Linux, macOS |
| `majestic-launcher` | The launcher in an FHS environment (it builds native mods with Cargo) | Linux |

```sh
nix run github:Gato007-t/launch#majestic-server -- --version
nix profile install github:Gato007-t/launch#majestic-server
```

`overlays.default` adds them to `pkgs`; on Linux, `nix develop` gives the build environment of the workspace.

## Preparing the game files

`majestic-prepare` works in a writable folder (its pinned hashes, the exporters' sources, scratch files). The
Nix wrapper copies one to `$MAJESTIC_PREPARE_ROOT`, by default `~/.local/share/majestic-nix/prepare`, unless you
pass `--root`. Write the files where you want them with `--output`:

```sh
majestic-prepare --prepare --server-jar ~/Downloads/server.jar --output ~/majestic/26.3
```

## A server on NixOS: `services.majestic-server`

```nix
{
  inputs.majestic.url = "github:Gato007-t/launch";

  outputs = { nixpkgs, majestic, ... }: {
    nixosConfigurations.box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        majestic.nixosModules.majestic-server
        {
          services.majestic-server = {
            enable = true;
            eula = true;                      # you agree to https://aka.ms/MinecraftEULA
            openFirewall = true;              # port 25565 by default
            resources = "/srv/majestic/26.3";  # the folder majestic-prepare wrote, copied here
            init = { world = "survival"; players = [ "Alex" ]; op = "Alex"; };
            settings = { "world.difficulty" = "hard"; "server.max_players" = 10; };
          };
        }
      ];
    };
  };
}
```

- The server folder is `/var/lib/majestic-server` (`dataDir`), owned by the `majestic-server` user. The first
  start writes `server.toml` from `init`, as `majestic-server init` would. Every start then sets `port`,
  `resources` and `settings` with `majestic-server config set`, which checks them and keeps the rest of the
  file: the settings you don't name stay yours to edit.
- Give paths as strings, not Nix paths: a Nix path would copy the game files into the world-readable store.
- The service runs `majestic-server run` and stops it with SIGTERM, which saves the world first. Manage it as
  that user: `sudo -u majestic-server majestic-server --dir /var/lib/majestic-server status` (or `cmd`, `logs`,
  `backup`...).
- Nix decides the release: the update check is off (`MAJESTIC_NO_UPDATE_CHECK=1`) and `majestic-server update`
  refuses, since this isn't an install.sh install.
- The unit is hardened (read-only system, no home folders, no capabilities, its own `/tmp` and devices). A
  `resources` folder under `/home` isn't visible to it: keep it elsewhere, such as `/srv`.

### Preparing on the server

Instead of `resources`, `prepare` runs `majestic-prepare` before the server starts, from files you put on the
machine yourself: the 26.3 `server.jar` and a copy of the official launcher's game folder with 26.3 played
once (`versions/26.3`, `libraries`, `assets`), readable by the `majestic-server` user.

```nix
services.majestic-server.prepare = {
  enable = true;
  serverJar = "/srv/majestic/server.jar";
  minecraftDir = "/srv/majestic/minecraft";
};
```

It writes `/var/lib/majestic-server/game-files`, and runs again only when the `majestic-prepare` package or
those paths change. The `majestic-server-prepare` unit has no network at all: nothing is ever downloaded.
