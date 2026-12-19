# majestic-server: server.toml, the CLI and the supervisor. It finds the game beside itself, so the
# engine is linked into the same bin/ (crates/majestic-server/src/engine.rs `program_in`).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  majestic-engine,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "majestic-server";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=majestic-server"
    "--bin=majestic-server"
  ];

  nativeBuildInputs = [ pkg-config ];

  doCheck = false;

  postInstall = ''
    ln -s ${lib.getExe majestic-engine} $out/bin/majestic-engine
  '';

  passthru.engine = majestic-engine;

  meta = {
    description = "Host a Minecraft: Java Edition 26.3 server with Majestic, the game rewritten in Rust";
    longDescription = ''
      Holds none of Mojang's files: the server reads the game files you prepare from your own copy of
      Minecraft 26.3 with majestic-prepare (docs/hosting.md).
    '';
    homepage = "https://github.com/Gato007-t/launch";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "majestic-server";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
