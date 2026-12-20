#!/usr/bin/env python3
"""Comprueba la carpeta de la Release `sdk-<commit>` de Majestic antes de publicarla, con el mismo código que Horizon
(`tools/prebuilt_game.py validate-release`), pero con las patas de compilación que tiene Majestic.

    python3 tools/majestic/validar_sdk.py DIST COMMIT

Horizon publica el SDK de cuatro patas (Linux, el servidor de Linux, Windows y macOS) y su comprobación exige las cuatro
(`SDK_LEGS` de `tools/ci/nightly.py`). Majestic Edition solo sale para Windows x64, así que su SDK es solo la pata de
Windows (x86_64-pc-windows-gnu, la que usa el Rust que el launcher baja al PC del jugador). Lo demás se comprueba igual:
que cada archivo es el que nombra sdk.json, que la compilación es la de este commit con el Rust fijado y que los
parches del registro son los del código fuente.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tools"))

import tools.ci.nightly as nightly  # noqa: E402

# Las patas de Majestic: solo Windows x64 (juego-windows.yml, el trabajo «sdk-windows»).
PATAS = (("x86_64-pc-windows-gnu", ""),)
nightly.SDK_LEGS = PATAS
nightly.SDK_ARCHIVES = tuple(f"{kind}-{target}{side}.tar.xz" for target, side in PATAS
                             for kind in ("runtime", "api", "engine")) + (
    "api-source.tar.xz", "build-data.tar.xz", "surface.json", "calls.json")

import prebuilt_game  # noqa: E402


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    prebuilt_game.validate_release(Path(sys.argv[1]).resolve(), sys.argv[2])


if __name__ == "__main__":
    main()
