# Los fondos de Majestic Launcher

Las cinco escenas que aprobó el dueño (24 dic 2026), hechas por código con Blender. Todo es gris y la luz
va en tres canales (violeta, índigo y blanca fría): el morado de la casa lo pone después `tinte.py`, así que
se cambia de color sin volver a hacer el render.

| Escena | En el launcher | Script |
| --- | --- | --- |
| El portal del Nether | `portal` | `moradas.py portal` |
| La M | `emblema` | `letra.py emblema` |
| La pelea con los mobs | `pelea` | `moradas.py combate` |
| El salón de armaduras | `salon` | `moradas.py armaduras` |
| Cristales | `cristales` | `escenas.py cristal` |

`portal`, `pelea` y `salon` usan los modelos y las texturas del propio Minecraft (son de Mojang) para que sean
fieles al juego. **No están en el repositorio y no se suben**: cada uno los saca del juego que compró. `MC_TEX`
es la carpeta `assets/minecraft` del jar del cliente y `MC_MODELOS`, el `entity-models.json` que escribe la
preparación del juego. La M y los cristales son originales del todo.

```bash
python3 -m venv venv && venv/bin/pip install bpy numpy opencv-python-headless pillow
mkdir -p salida
export MC_TEX=.../assets/minecraft MC_MODELOS=.../entity-models.json
venv/bin/python moradas.py combate 2560 160 salida/combate.npy   # unos 12 minutos con 4 núcleos
venv/bin/python letra.py emblema 2560 200 salida/emblema.npy
venv/bin/python escenas.py cristal 2560 200 salida/cristal.npy
venv/bin/python exportar.py salida                               # las deja en launcher/assets/majestic/img
```

- `mc.py`: el Minecraft de verdad en Blender (bloques, mobs, armaduras con sus adornos, objetos).
- `morado.py`: el tema de Majestic sobre esos modelos. `base.py`: lo mismo para las escenas sin modelos.
- `tema.py` y `tinte.py`: el color, los halos y la niebla.

Lo que pidió el dueño para ellas: tema morado (nada de colores reales), fiel al juego, los ojos de los mobs
brillando, un solo enderman, casco en la pelea, sin lunas grandes ni cristales en la M. Ninguna escena se
cambia ni se añade sin que él la vea antes.

Para añadir una: su función en `moradas.py`, su fila en `exportar.py`, en `tema::FONDOS` y en `recursos.rs`.
