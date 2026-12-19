# majestic-prepare: builds the game files Majestic reads from the player's own Minecraft 26.3 and the
# server jar they downloaded themselves. Nothing of Mojang's is fetched or packaged here.
#
# It works in a "root": research-lock.json (the pinned jars' hashes), the exporters' Java sources it
# compiles against those jars, and a writable .local/ for its scratch files. The store is read-only, so
# the package keeps that root in share/majestic/prepare and bin/majestic-prepare (majestic-prepare.sh)
# copies it somewhere writable unless --root is given. The exporters need a JDK of the pinned Java
# version (25): the default JAVA_HOME.
{
  lib,
  stdenv,
  rustPlatform,
  callPackage,
  coreutils,
  jdk25_headless,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "majestic-prepare";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=majestic-prepare"
    "--bin=majestic-prepare"
  ];

  doCheck = false;

  postInstall = ''
    root=$out/share/majestic/prepare
    install -Dm444 research-lock.json -t $root
    install -Dm444 crates/majestic-prepare/src/exporters.rs -t $root/crates/majestic-prepare/src
    mkdir -p $root/mods/majestic/src/test
    cp -r mods/majestic/src/test/java $root/mods/majestic/src/test/

    mkdir -p $out/libexec
    mv $out/bin/majestic-prepare $out/libexec/majestic-prepare
    substitute ${./majestic-prepare.sh} $out/bin/majestic-prepare \
      --subst-var out \
      --subst-var-by shell ${stdenv.shell} \
      --subst-var-by coreutils ${coreutils} \
      --subst-var-by java ${jdk25_headless}
    chmod +x $out/bin/majestic-prepare
  '';

  passthru.java = jdk25_headless;

  meta = {
    description = "Prepare Majestic's game files from your own copy of Minecraft: Java Edition 26.3";
    homepage = "https://github.com/Gato007-t/launch";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "majestic-prepare";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
