#!/usr/bin/env python3
"""La marca de Majestic sobre el código de Horizon: lo que ve el jugador dice «Majestic».

Majestic es Horizon (https://github.com/horizon-rust/horizon) con nuestras mejoras. Los nombres
internos (crates `horizon-*`, el módulo `horizon` de los mods wasm, `horizon-mod.toml`, las claves
de idioma `horizon.*`, las variables `HORIZON_*`) se quedan como los de Horizon: así los mods de la
comunidad enlazan con nuestro juego y cada sincronización con Horizon es una fusión de git normal
(LEEME.md, «Al día con Horizon»).

Esta pasada cambia, de forma determinista y repetible:
- En los literales de cadena de Rust (crates/, launcher/, xtask/): la palabra «Horizon» y
  «HORIZON» sueltas por «Majestic» y «MAJESTIC». Las minúsculas (rutas, espacios de nombres,
  nombres de archivo) y los identificadores (`Horizon_x`, `HORIZON_HOME`) no se tocan.
- En los idiomas (crates/horizon-client/assets/horizon/lang y launcher/lang): igual en claves y
  valores (las claves que son el texto inglés siguen siendo las del literal de Rust ya cambiado).
- En los .desktop de Linux: los nombres visibles.
- Copia los archivos de marca de `tools/majestic/marca/` sobre los de Horizon (iconos, la «M»).

No toca comentarios ni documentación técnica, ni lo protegido (PROTEGER): el mod Distant Horizons,
«horizonte» en otros idiomas, la cabecera `X-Horizon`, los créditos de la licencia de Horizon y lo
que habla con los servidores o el registro de Horizon.

Uso: marca.py <raíz> [--informe ARCHIVO] [--comprobar]
  --comprobar: no escribe; sale con 1 si algo cambiaría (para CI y para la sincronización).
"""
import json
import os
import re
import shutil
import subprocess
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
SUPERPUESTOS = os.path.join(AQUI, "marca")

# Directorios de Rust a los que se aplica.
RUST_RAICES = ("crates/", "launcher/", "xtask/")
# Nunca: código de terceros, esta herramienta, pruebas de compatibilidad con Horizon (fixtures).
EXCLUIR = ("third_party/", "tools/majestic/", "tests/fixtures/")

# Archivos de Rust cuyas cadenas son de Horizon a propósito (créditos de su licencia MIT, su
# repositorio, sus servicios de la comunidad): se dejan enteros.
RUST_INTACTOS = {
    "crates/horizon-release-sign/src/lib.rs",
    "crates/horizon-release-sign/src/main.rs",
    "crates/horizon-release-sign/src/dist.rs",
    "crates/horizon-release-sign/src/dist_store.rs",
    "crates/horizon-release-sign/src/native_build.rs",
}

# Literales enteros que no cambian (comparados con lo que mandan Horizon o los mods).
LITERALES_INTACTOS = {
    "X-Horizon",
}

# Los mismos, solo en un archivo: el autor «Horizon» de los mods oficiales del registro de la
# comunidad (browser/horizon.rs, `official`) es un dato del índice, no un texto del launcher.
LITERALES_INTACTOS_EN = {
    "launcher/src/browser/horizon.rs": {"Horizon"},
    "launcher/src/browser/horizon/tests.rs": {"Horizon"},
}

# Literales que una prueba escribe en minúsculas para probar que se comparan sin mayúsculas: se
# cambian a mano, porque «horizon» en minúsculas casi siempre es un nombre interno.
LITERALES_CAMBIADOS_EN = {
    "launcher/src/new_instance.rs": {"my horizon": "my majestic"},
    "launcher/src/installer.rs": {"C:\\Games\\horizon launcher": "C:\\Games\\majestic launcher"},
}

# Textos que el juego imprime (literales de Rust ya con la marca) y que una herramienta de Python
# busca en su salida: cambian con ellos, o la prueba del SDK (`prebuilt_game.py start`) no los
# encuentra. Cada uno, entre sus comillas, tal cual.
PY_LITERALES = {
    "tools/prebuilt_game.py": {
        '"Horizon is started from its launcher"': '"Majestic is started from its launcher"',
        "\"Horizon's prepared game files are missing\"": "\"Majestic's prepared game files are missing\"",
    },
}

PROTEGER = [
    re.compile(r"[Dd]istant[ _-]?[Hh]orizons?"),
    re.compile(r"horizont", re.I),
    re.compile(r"X-Horizon"),
    re.compile(r"Horizon contributors"),  # el aviso de copyright de la licencia MIT de Horizon
    re.compile(r"horizon-rust[/\w.-]*"),  # su organización de GitHub y sus repos
    re.compile(r"Horizon (?:project|upstream)"),
    re.compile(r"Horizon(?: Launcher)?\.(?:app|AppImage)"),  # paquetes de macOS y Linux de Horizon
    re.compile(r"based on Horizon|basado en Horizon|de Horizon \(el proyecto original\)"),
    # nombres internos escritos con mayúsculas en pruebas (el programa, sus tareas, la dirección
    # vieja de su servidor): prueban que se reconocen igual, así que no son la marca
    re.compile(r"Horizon-Launcher[\w.-]*\.exe", re.I),
    re.compile(r"Horizon-Server-x"),
    re.compile(r"Horizon\.Bunchy7s", re.I),
]


def marcar(texto):
    """`texto` con la marca: «Horizon» → «Majestic», «HORIZON» → «MAJESTIC», palabras sueltas."""
    if "orizon" not in texto and "ORIZON" not in texto:
        return texto
    apartados = []

    def apartar(m):
        apartados.append(m.group(0))
        return f"\x00{len(apartados) - 1}\x00"

    for p in PROTEGER:
        texto = p.sub(apartar, texto)
    # Suelta también tras un escape de salto o tabulación (`"\n\tHorizon Version"`): la letra del
    # escape no es parte de la palabra.
    texto = re.sub(r"(?:(?<![\w-])|(?<=\\[ntr]))Horizon(?![\w])", "Majestic", texto)
    texto = re.sub(r"(?:(?<![\w-])|(?<=\\[ntr]))HORIZON(?![\w])", "MAJESTIC", texto)
    return re.sub(r"\x00(\d+)\x00", lambda m: apartados[int(m.group(1))], texto)


# --- Rust: solo los literales de cadena ---------------------------------------------------------

def literales_rust(fuente):
    """Las cadenas de `fuente` como (inicio, fin, prefijo) del contenido entre comillas."""
    i, n = 0, len(fuente)
    while i < n:
        c = fuente[i]
        if fuente.startswith("//", i):
            j = fuente.find("\n", i)
            i = n if j < 0 else j + 1
            continue
        if fuente.startswith("/*", i):
            nivel, i = 1, i + 2
            while i < n and nivel:
                if fuente.startswith("/*", i):
                    nivel, i = nivel + 1, i + 2
                elif fuente.startswith("*/", i):
                    nivel, i = nivel - 1, i + 2
                else:
                    i += 1
            continue
        if c == "'":
            # Un carácter ('x', '\n', '\u{1F600}', '\'') o una vida ('a).
            if i + 1 < n and fuente[i + 1] == "\\":
                j = fuente.find("'", i + 3)
                i = n if j < 0 else j + 1
                continue
            if i + 2 < n and fuente[i + 2] == "'":
                i += 3
                continue
            i += 1
            continue
        m = re.compile(r'(b|c)?r(#*)"').match(fuente, i) if c in "bcr" else None
        if m and (i == 0 or not (fuente[i - 1].isalnum() or fuente[i - 1] == "_")):
            cierre = '"' + m.group(2)
            ini = m.end()
            fin = fuente.find(cierre, ini)
            fin = n if fin < 0 else fin
            yield ini, fin, (m.group(1) or "") + "r"
            i = fin + len(cierre)
            continue
        if c in "bc" and i + 1 < n and fuente[i + 1] == '"' and (
            i == 0 or not (fuente[i - 1].isalnum() or fuente[i - 1] == "_")
        ):
            prefijo, i = c, i + 1
            c = '"'
        else:
            prefijo = ""
        if c == '"':
            ini = i + 1
            j = ini
            while j < n and fuente[j] != '"':
                j += 2 if fuente[j] == "\\" else 1
            yield ini, j, prefijo
            i = j + 1
            continue
        if c.isalpha() or c == "_":
            # Un identificador entero (también r#tipo), para no leer su r o su b como prefijo.
            m = re.compile(r"r#[A-Za-z_]\w*|[A-Za-z_]\w*").match(fuente, i)
            i = m.end()
            continue
        i += 1


def marcar_rust(fuente, cambios, ruta):
    partes, ultimo = [], 0
    for ini, fin, prefijo in literales_rust(fuente):
        if prefijo.startswith("b"):
            continue  # bytes: siempre datos (formatos de archivo, módulos wasm de prueba)
        viejo = fuente[ini:fin]
        if viejo in LITERALES_INTACTOS or viejo in LITERALES_INTACTOS_EN.get(ruta, ()):
            continue
        nuevo = LITERALES_CAMBIADOS_EN.get(ruta, {}).get(viejo) or marcar(viejo)
        if nuevo != viejo:
            partes.append(fuente[ultimo:ini])
            partes.append(nuevo)
            ultimo = fin
            linea = fuente.count("\n", 0, ini) + 1
            cambios.append(f"{ruta}:{linea}: {viejo!r} -> {nuevo!r}")
    if not partes:
        return fuente
    partes.append(fuente[ultimo:])
    return "".join(partes)


# --- Idiomas ------------------------------------------------------------------------------------

def marcar_idioma(texto, cambios, ruta):
    """Claves y valores de un JSON de idioma, conservando el orden y el formato de cada línea."""
    def cadena(m):
        viejo = json.loads(m.group(0))
        nuevo = marcar(viejo)
        if nuevo == viejo:
            return m.group(0)
        cambios.append(f"{ruta}: {viejo!r} -> {nuevo!r}")
        return json.dumps(nuevo, ensure_ascii="\\u" in m.group(0))
    return re.sub(r'"(?:[^"\\]|\\.)*"', cadena, texto)


def es_idioma(ruta):
    return bool(re.match(r"(crates/horizon-client/assets/horizon/lang|launcher/lang)/[^/]+\.json$", ruta))


def marcar_desktop(texto, cambios, ruta):
    def linea(m):
        nuevo = m.group(1) + marcar(m.group(2))
        if nuevo != m.group(0):
            cambios.append(f"{ruta}: {m.group(0)!r} -> {nuevo!r}")
        return nuevo
    return re.sub(r"(?m)^((?:Name|GenericName|Comment)(?:\[[^\]]+\])?=)(.*)$", linea, texto)


def marcar_python(texto, cambios, ruta):
    for viejo, nuevo in PY_LITERALES[ruta].items():
        if viejo in texto:
            cambios.append(f"{ruta}: {viejo} -> {nuevo}")
            texto = texto.replace(viejo, nuevo)
    return texto


def archivos(raiz):
    salida = subprocess.run(["git", "-C", raiz, "ls-files", "-z"], capture_output=True, check=True)
    return [a for a in salida.stdout.decode().split("\0") if a]


def main():
    args = sys.argv[1:]
    raiz = args[0]
    informe = args[args.index("--informe") + 1] if "--informe" in args else None
    comprobar = "--comprobar" in args
    cambios, tocados = [], []
    for ruta in archivos(raiz):
        if ruta.startswith(EXCLUIR):
            continue
        p = os.path.join(raiz, ruta)
        if os.path.islink(p) or not os.path.isfile(p):
            continue
        if ruta.endswith(".rs") and ruta.startswith(RUST_RAICES) and ruta not in RUST_INTACTOS:
            f = marcar_rust
        elif es_idioma(ruta):
            f = marcar_idioma
        elif ruta.startswith("packaging/linux/") and ruta.endswith(".desktop"):
            f = marcar_desktop
        elif ruta in PY_LITERALES:
            f = marcar_python
        else:
            continue
        texto = open(p, encoding="utf-8").read()
        nuevo = f(texto, cambios, ruta)
        if nuevo != texto:
            tocados.append(ruta)
            if not comprobar:
                open(p, "w", encoding="utf-8").write(nuevo)
    # Los archivos de marca (iconos, la «M»), copiados sobre los de Horizon con su mismo nombre.
    for base, _, nombres in os.walk(SUPERPUESTOS):
        for nombre in nombres:
            origen = os.path.join(base, nombre)
            ruta = os.path.relpath(origen, SUPERPUESTOS)
            destino = os.path.join(raiz, ruta)
            if not os.path.exists(destino) or open(origen, "rb").read() != open(destino, "rb").read():
                tocados.append(ruta)
                cambios.append(f"{ruta}: archivo de marca")
                if not comprobar:
                    os.makedirs(os.path.dirname(destino), exist_ok=True)
                    shutil.copyfile(origen, destino)
    if informe:
        with open(informe, "w", encoding="utf-8") as f:
            f.write("\n".join(cambios) + "\n")
    print(f"marca: {len(tocados)} archivos {'por cambiar' if comprobar else 'cambiados'}, {len(cambios)} textos")
    if comprobar and tocados:
        sys.exit(1)


if __name__ == "__main__":
    main()
