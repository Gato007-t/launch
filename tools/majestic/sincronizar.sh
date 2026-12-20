#!/usr/bin/env bash
# Pone Majestic al día con Horizon (lo explica tools/majestic/LEEME.md).
#
#   tools/majestic/sincronizar.sh [commit o rama de Horizon]     (por defecto, su main)
#
# 1. Trae el código de Horizon (HORIZON_URL, por defecto https://github.com/horizon-rust/horizon).
# 2. Le quita lo que solo es de Horizon (sus workflows, su gobierno, sus operaciones) y le pone la marca con
#    marca.py de esta rama: lo que ve el jugador dice Majestic; los nombres internos siguen siendo los de Horizon.
# 3. Lo guarda como la nueva «instantánea con marca», hija de la última que la rama actual ya tiene
#    («Horizon <commit> con la marca de Majestic»).
# 4. La fusiona en la rama actual. Como la base y lo nuevo llevan la misma marca, los conflictos que quedan son solo
#    los sitios donde Horizon y Majestic cambiaron lo mismo: se resuelven a mano, se compila, se prueba y se publica
#    como siempre (con GitHub Actions).
set -euo pipefail

raiz=$(git rev-parse --show-toplevel)
cd "$raiz"
url=${HORIZON_URL:-https://github.com/horizon-rust/horizon}
que=${1:-main}

if [[ -n $(git status --porcelain) ]]; then
  echo "Hay cambios sin guardar: guárdalos (commit) o descártalos antes de sincronizar." >&2
  exit 1
fi

anterior=$(git log -1 --format=%H --grep='^Horizon [0-9a-f]\{12\} con la marca de Majestic$' HEAD)
if [[ -z $anterior ]]; then
  echo "No encuentro en la historia de esta rama la última instantánea («Horizon <commit> con la marca de Majestic»)." >&2
  exit 1
fi

echo "Trayendo $que de $url..."
git fetch --no-tags "$url" "$que"
horizon=$(git rev-parse FETCH_HEAD)
corto=${horizon:0:12}
fecha=$(git log -1 --format=%cd --date=format:%Y-%m-%d "$horizon")
echo "Horizon $corto ($fecha); la última instantánea fusionada: $(git log -1 --format=%s "$anterior")"

trabajo=$(mktemp -d)
limpiar() {
  git worktree remove --force "$trabajo" 2>/dev/null || true
  rm -rf "$trabajo"
}
trap limpiar EXIT
git worktree add --detach "$trabajo" "$horizon" > /dev/null
(
  cd "$trabajo"
  # Lo que solo es del proyecto Horizon: publicaría en sus servidores o habla de su organización.
  git rm -r -q --ignore-unmatch .github .gitlab GOVERNANCE.md ROADMAP.md crowdin.yml ops roadmap
)
python3 "$raiz/tools/majestic/marca.py" "$trabajo"
git -C "$trabajo" add -A
arbol=$(git -C "$trabajo" write-tree)
instantanea=$(git commit-tree "$arbol" -p "$anterior" -m "Horizon $corto con la marca de Majestic

El código de Horizon (horizon-rust/horizon $corto, $fecha) con lo que ve el jugador cambiado a Majestic por
tools/majestic/marca.py, sin los workflows ni los documentos de gobierno de Horizon.")
echo "Instantánea con marca: $instantanea"

if git merge --no-ff --no-edit -m "Majestic al día con Horizon ($corto, $fecha)" "$instantanea"; then
  echo "Fusionado sin conflictos."
else
  echo
  echo "Quedan conflictos: son sitios donde Horizon y Majestic cambiaron lo mismo. Resuélvelos (tools/majestic/LEEME.md"
  echo "dice dónde suele haberlos), luego: git add -A && git commit --no-edit"
  exit 1
fi
echo
echo "Ahora: python3 tools/majestic/marca.py . --comprobar (0 por cambiar), cargo check --workspace --tests,"
echo "cd launcher && cargo check --tests, las pruebas, y a publicar con GitHub Actions."
