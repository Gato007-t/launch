#!/bin/bash
# Pide la clave de los datos: crea una identidad age de un solo uso, deja su parte pública en la rama
# llave-<ejecución>-<intento>-<trabajo> y espera (hasta 25 min) a que llegue ahí la clave cifrada para ella.
# Uso: llave.sh <trabajo>   (con TOKEN en el entorno). Deja KEY en GITHUB_ENV.
set -euo pipefail
n=$1
k="$RUNNER_TEMP/k"; mkdir -p "$k"; cd "$k"
age-keygen -o eph.txt 2> /dev/null
age-keygen -y eph.txt > pub.txt
rama="llave-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT-$n"
url="https://x-access-token:$TOKEN@github.com/$GITHUB_REPOSITORY"
mkdir r && cd r
git init -q && git checkout -q -b "$rama" && cp ../pub.txt . && git add pub.txt
git -c user.name=github-actions -c user.email=github-actions@users.noreply.github.com commit -qm "$rama"
for i in 1 2 3 4; do git push -q "$url" "$rama" && break; sleep 10; done
for i in $(seq 1 150); do
  if git fetch -q "$url" "$rama" 2> /dev/null && git cat-file -e FETCH_HEAD:clave.age 2> /dev/null; then
    git show FETCH_HEAD:clave.age > ../clave.age
    break
  fi
  sleep 10
done
[ -s ../clave.age ] || { echo "no llegó la clave"; exit 1; }
age -d -i ../eph.txt -o ../K.txt ../clave.age
chmod 600 ../K.txt
git push -q "$url" --delete "$rama" || true
echo "KEY=$k/K.txt" >> "$GITHUB_ENV"
echo "clave: bien"
