# The game (majestic-client, with sound, controllers and Majestic's extras) and majestic-ctl, the tool
# that drives it (docs/agent-control.md). Start it with `majestic-client --resources DIR`, DIR being
# what majestic-prepare wrote.
{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  callPackage,
  alsa-lib,
  udev,
  vulkan-loader,
  wayland,
  libxkbcommon,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  version,
}:
let
  # wgpu and winit open these with dlopen, so the linker never records them.
  dlopened = [
    vulkan-loader
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];
in
rustPlatform.buildRustPackage {
  pname = "majestic-client";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=majestic-client"
    "--bin=majestic-client"
    "--package=majestic-client-lib"
    "--bin=majestic-ctl"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    alsa-lib
    udev
  ];

  doCheck = false;

  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopened} $out/bin/majestic-client
  '';

  meta = {
    description = "Majestic, Minecraft: Java Edition 26.3 rewritten in Rust, and majestic-ctl";
    homepage = "https://github.com/Gato007-t/launch";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "majestic-client";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
