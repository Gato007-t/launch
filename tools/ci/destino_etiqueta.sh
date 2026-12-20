#!/usr/bin/env bash
# El commit al que apuntar la etiqueta de una Release que se publica desde main: el compilado ($GITHUB_SHA), salvo
# que main haya cambiado algún workflow desde él. GitHub no deja al token de Actions crear (ni mover) una etiqueta en
# un commit cuyos workflows no son los de main («HTTP 403: Resource not accessible by integration», 20 dic 2026: se
# subió a main un cambio de un workflow mientras se compilaba el launcher, y su Release se quedó borrada). Entonces
# la etiqueta va a main; las notas de cada Release dicen el commit que se compiló.
#   destino=$(bash tools/ci/destino_etiqueta.sh)      (con GH_TOKEN, GITHUB_REPOSITORY y GITHUB_SHA)
set -euo pipefail
main=$(gh api "repos/$GITHUB_REPOSITORY/commits/main" --jq .sha)
if [[ "$main" != "$GITHUB_SHA" ]] && gh api "repos/$GITHUB_REPOSITORY/compare/$GITHUB_SHA...$main" \
    --jq '.files[]?.filename' | grep -q '^\.github/workflows/'; then
  echo "::warning::main cambió algún workflow desde ${GITHUB_SHA:0:7}: la etiqueta va a ${main:0:7}" >&2
  echo "$main"
else
  echo "$GITHUB_SHA"
fi
