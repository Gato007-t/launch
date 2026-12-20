#!/usr/bin/env python3
"""Borra las versiones viejas del juego de las Releases de Majestic, con lo que va con cada una.

    python3 tools/majestic/podar_releases.py [--conservar N] [--seco]

Cada compilación de main publica (juego-windows.yml, «Publicar la Nightly»):
- la Release `nightly-<fecha>-<commit>` (el juego y el índice de su SDK) y la copia `nightly` (la que leen los
  launchers de antes);
- la Release `sdk-<commit completo>`: el SDK con el que el launcher compila los mods nativos en el PC del jugador;
- en la Release `objects`, el código fuente de esa versión, con el nombre de su SHA-256 y la etiqueta
  `horizon@<commit>` (los mods que cambian código del juego lo necesitan).

Se quedan las N versiones más nuevas (`nightly-<fecha>-<commit>`; 3 si no se dice), el SDK de cada una y su código
fuente; lo demás de esos tres tipos se borra. Nada más se toca: ni `nightly`, ni el launcher, ni otras Releases.
Con `--seco` solo dice lo que borraría. Usa `gh` con el GH_TOKEN del workflow (permiso contents: write).
"""
import argparse
import json
import os
import re
import subprocess
import sys

VERSIONADA = re.compile(r"^nightly-\d{4}-\d{2}-\d{2}-([0-9a-f]{7,40})$")
SDK = re.compile(r"^sdk-([0-9a-f]{40})$")
FUENTE = re.compile(r"^horizon@([0-9a-f]{40})$")
OBJETO = re.compile(r"^[0-9a-f]{64}$")


def gh(*args: str) -> str:
    return subprocess.run(["gh", *args], check=True, capture_output=True, text=True).stdout


def releases(repo: str) -> list[dict]:
    todas, pagina = [], 1
    while True:
        lote = json.loads(gh("api", f"repos/{repo}/releases?per_page=100&page={pagina}"))
        todas += lote
        if len(lote) < 100:
            return todas
        pagina += 1


def plan(todas: list[dict], conservar: int) -> tuple[list[dict], list[dict]]:
    """Las Releases y los archivos de `objects` que sobran: (releases, archivos)."""
    # Por cuándo salieron (`published_at`): el `created_at` de GitHub es la fecha del commit de la etiqueta, y la
    # etiqueta puede ir a otro commit (tools/ci/destino_etiqueta.sh).
    versionadas = sorted((r for r in todas if VERSIONADA.match(r["tag_name"])),
                         key=lambda r: r.get("published_at") or r["created_at"], reverse=True)
    quedan = versionadas[:conservar]
    cortos = [VERSIONADA.match(r["tag_name"]).group(1) for r in quedan]
    # El SDK de una versión que se queda es el de su commit (el corto del nombre de la versión).
    sdk_quedan = {SDK.match(r["tag_name"]).group(1) for r in todas
                  if SDK.match(r["tag_name"]) and any(SDK.match(r["tag_name"]).group(1).startswith(c) for c in cortos)}
    sobran = versionadas[conservar:] + [r for r in todas
                                        if SDK.match(r["tag_name"]) and SDK.match(r["tag_name"]).group(1) not in sdk_quedan]
    archivos = []
    for r in todas:
        if r["tag_name"] != "objects":
            continue
        for a in r.get("assets", []):
            fuente = FUENTE.match(a.get("label") or "")
            if OBJETO.match(a["name"]) and fuente and fuente.group(1) not in sdk_quedan:
                archivos.append(a)
    return sobran, archivos


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--conservar", type=int, default=3)
    p.add_argument("--seco", action="store_true")
    args = p.parse_args()
    if args.conservar < 1:
        sys.exit("--conservar tiene que ser 1 o más")
    repo = os.environ.get("GITHUB_REPOSITORY") or sys.exit("falta GITHUB_REPOSITORY")
    sobran, archivos = plan(releases(repo), args.conservar)
    for r in sobran:
        print(f"borrar la Release {r['tag_name']}")
        if not args.seco:
            gh("api", "-X", "DELETE", f"repos/{repo}/releases/{r['id']}")
            gh("api", "-X", "DELETE", f"repos/{repo}/git/refs/tags/{r['tag_name']}")
    for a in archivos:
        print(f"borrar de objects {a['name']} ({a['label']})")
        if not args.seco:
            gh("api", "-X", "DELETE", f"repos/{repo}/releases/assets/{a['id']}")
    print(f"podar: {len(sobran)} Releases y {len(archivos)} archivos de código fuente{' (en seco)' if args.seco else ''}")


if __name__ == "__main__":
    main()
