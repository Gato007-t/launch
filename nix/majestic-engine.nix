# The server build of the game (`majestic-client --no-default-features`): the game without sound,
# controllers or Majestic's online extras, so it links neither ALSA nor udev. majestic-server runs it
# headless as `majestic-engine` (docs/hosting.md, packaging/server/Dockerfile).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "majestic-engine";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=majestic-client"
    "--bin=majestic-client"
  ];
  buildNoDefaultFeatures = true;

  nativeBuildInputs = [ pkg-config ];

  # The game's tests read the prepared vanilla files in .local/, which a build never has.
  doCheck = false;

  postInstall = ''
    mv $out/bin/majestic-client $out/bin/majestic-engine
  '';

  meta = {
    description = "Majestic's headless game engine, run by majestic-server";
    homepage = "https://github.com/Gato007-t/launch";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "majestic-engine";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
