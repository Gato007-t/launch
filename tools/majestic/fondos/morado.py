"""El tema de Majestic sobre los modelos del juego: todo gris y tres luces (R violeta, G índigo, B blanca fría).

Quita el color de las texturas y deja solo su dibujo; `tinte.py` pone el morado. Los bloques enteros son cubos
limpios, con el canto redondeado y una rendija entre ellos, en lugar de la textura plana del juego.
"""
import mc
from mc import *
import bmesh
from mathutils import noise

A, B, N = (1, 0, 0), (0, 1, 0), (0, 0, 1)
GRIS = {}      # bloque -> cuánto refleja (lo normal, .05)
RUG = {}       # bloque -> rugosidad (lo normal, .45)
DIBUJO = {}    # bloque -> cuánto se nota su textura (0 liso, 1 entera)
LUZ = {}       # textura -> (fuerza, color claro, desde qué claridad)
w.node_tree.nodes['Background'].inputs[0].default_value = (0, 0, .004, 1)
_m, _media = {}, {}


def media(ruta):
    if ruta not in _media:
        a = np.array(Image.open(ruta).convert('RGBA')).astype(float) / 255; l = (a[..., :3] ** 2.2) @ [.2126, .7152, .0722]; v = a[..., 3] > .1; l = l[v] if v.any() else l.ravel(); _media[ruta] = (float(l.mean()), float(np.percentile(l, 4)), float(np.percentile(l, 98)))
    return _media[ruta]


def mat(clave, ruta, base=.05, dibujo=1., rugoso=.45, metal=0., barniz=.25, luz_=0., mascara=None, claro=.5, relieve=.1, techo=.42, tono=A, fondo_=.06):
    """Gris con el dibujo de la textura. luz_: cuánto brilla (o solo lo que diga `mascara`), del violeta al blanco."""
    k = (clave, ruta, base, dibujo, rugoso, metal, barniz, luz_, mascara, claro, tono, fondo_)
    if k in _m: return _m[k]
    m = bpy.data.materials.new(clave); m.use_nodes = True; nt = m.node_tree; p = nt.nodes['Principled BSDF']; X, L = nt.nodes.new, nt.links.new
    def mates(op, a, b):
        n = X('ShaderNodeMath'); n.operation = op
        for i, v in enumerate((a, b)): (L(v, n.inputs[i]) if hasattr(v, 'node') else setattr(n.inputs[i], 'default_value', v))
        return n.outputs[0]
    p.inputs['Roughness'].default_value = rugoso; p.inputs['Metallic'].default_value = metal; p.inputs['Coat Weight'].default_value = barniz; p.inputs['Coat Roughness'].default_value = .12
    if ruta:
        t = X('ShaderNodeTexImage'); t.image = imagen(ruta); t.interpolation = 'Closest'; bw = X('ShaderNodeRGBToBW'); L(t.outputs[0], bw.inputs[0]); v = bw.outputs[0]; md = max(media(ruta)[0], .004)
        f = mates('ADD', mates('MULTIPLY', v, dibujo / md), 1 - dibujo); g = mates('MINIMUM', mates('MULTIPLY', f, base), techo); co = X('ShaderNodeCombineColor'); [L(g, co.inputs[i]) for i in range(3)]; L(co.outputs[0], p.inputs['Base Color'])
        if relieve: bu = X('ShaderNodeBump'); bu.inputs['Strength'].default_value = relieve; bu.inputs['Distance'].default_value = .03; L(v, bu.inputs['Height']); L(bu.outputs[0], p.inputs['Normal'])
        if tiene_alfa(ruta): L(t.outputs[1], p.inputs['Alpha'])
        if luz_:
            if mascara: e = X('ShaderNodeTexImage'); e.image = imagen(mascara); e.interpolation = 'Closest'; b2 = X('ShaderNodeRGBToBW'); L(e.outputs[0], b2.inputs[0]); v = b2.outputs[0]; _, lo, hi = 0, .004, media(mascara)[2]
            else: _, lo, hi = media(ruta)
            mr = X('ShaderNodeMapRange'); mr.inputs[1].default_value, mr.inputs[2].default_value, mr.inputs[3].default_value, mr.inputs[4].default_value = lo, max(hi, lo + .01), .0, 1; L(v, mr.inputs[0])
            r = X('ShaderNodeValToRGB'); e = r.color_ramp.elements; e[0].color = (*[c_ * fondo_ for c_ in tono], 1) if not mascara else (0, 0, 0, 1); e[1].color = (*[c_ * 1.0 + (0, 0, claro)[i] for i, c_ in enumerate(tono)], 1); x = e.new(.5); x.color = (*[c_ * max(.42, fondo_ * 1.5) for c_ in tono], 1); L(mr.outputs[0], r.inputs[0]); L(r.outputs[0], p.inputs['Emission Color']); p.inputs['Emission Strength'].default_value = luz_
    else:
        p.inputs['Base Color'].default_value = (base, base, base, 1)
        if luz_: p.inputs['Emission Color'].default_value = (*tono, 1); p.inputs['Emission Strength'].default_value = luz_
    _m[k] = m; return m


def _de_mc(clave, ruta, tinte=(1, 1, 1), brillo=0., rugoso=.7, metal=0., mascara=None, relieve=.1, trans=0., espec=.35, sangre=0., base=None, claro=.5, tono=A, **_):
    """Lo que pide mc.py (personajes, armaduras, objetos, partículas), en gris."""
    return mat(clave, ruta, base if base is not None else max(.022, min(.15, media(ruta)[0] * .75)), 1., max(.32, rugoso * .75), metal * .5, .3, brillo, mascara, claro, relieve, tono=tono)


mc.material = _de_mc

_cubo = {}


def cubo(lado, arriba, holgura=.03, canto=.045):
    """El bloque limpio: canto redondeado, con las texturas del juego en su sitio."""
    k = (lado, arriba, holgura, canto)
    if k not in _cubo:
        bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1 - holgura); bmesh.ops.bevel(bm, geom=list(bm.edges), offset=canto, segments=2, affect='EDGES', profile=.5); ul = bm.loops.layers.uv.new()
        for f in bm.faces:
            n = f.normal; e = max(range(3), key=lambda i: abs(n[i])); f.material_index = 1 if e == 2 else 0
            for l in f.loops:
                c_ = l.vert.co; u, v = ((c_.y, c_.z), (c_.x, c_.z), (c_.x, c_.y))[e]; l[ul].uv = (u + .5, v + .5)
        me = bpy.data.meshes.new('cubo'); bm.to_mesh(me); bm.free(); me.materials.append(lado); me.materials.append(arriba); _cubo[k] = me
    return _cubo[k]


class Bloques(Mundo):
    def arma(s, holgura=.03, canto=.045, vaiven=.0):
        """Los bloques enteros, como cubos limpios; lo demás (escalones, hojas, cristales…), con su modelo."""
        otros = {}; n = 0
        for (x, y, z), b in s.b.items():
            q = b.partition('[')[0]
            if not lleno(b) or q in LUZ: otros[(x, y, z)] = b; continue
            if all((v := s.b.get((x + d[0], y + d[1], z + d[2]))) and lleno(v) for d in DIRS.values()): continue
            fs = caras(*estado(b)[0]); t = {tuple(f[3] or ()): f[2] for f in fs}; ar, la = t.get((0, 1, 0)), t.get((0, 0, 1)) or t.get((1, 0, 0)); ar = ar or la
            g, r, d = GRIS.get(q, .05), RUG.get(q, .45), DIBUJO.get(q, .35); mk = lambda t_: mat(q, preparada(t_), g, d, r, 0, .35 if r < .3 else .1)
            o = bpy.data.objects.new('b', cubo(mk(la), mk(ar), holgura, canto)); sc.collection.objects.link(o); j = random.Random(hash((x, y, z))); o.location = (x + .5 + vaiven * j.uniform(-1, 1), -z - .5 + vaiven * j.uniform(-1, 1), y + .5 + vaiven * j.uniform(-1, 1)); n += 1
        grupos = {}
        for (x, y, z), b in otros.items():
            q = b.partition('[')[0]
            for m_, rx, ry, ul in estado(b):
                for pts, uv, t, tapa, _ in caras(m_, rx, ry, ul):
                    if tapa:
                        v = s.b.get((x + tapa[0], y + tapa[1], z + tapa[2]))
                        if v and (lleno(v) or (v == b and 'glass' in b)): continue
                    grupos.setdefault((q, t), []).append(([(p.x + x, -(p.z + z), p.y + y) for p in pts], uv))
        for (q, t), fs in grupos.items():
            v = [p for f, _ in fs for p in f]; me = bpy.data.meshes.new(t); me.from_pydata(v, [], [tuple(range(i, i + 4)) for i in range(0, len(v), 4)]); me.uv_layers.new().data.foreach_set('uv', np.array([(u, 1 - vv) for _, z_ in fs for u, vv in z_], np.float32).ravel())
            f, cl = LUZ.get(t, LUZ.get(q, (0, .5))); me.materials.append(mat(q, preparada(t), GRIS.get(q, .06), DIBUJO.get(q, .6), RUG.get(q, .5), luz_=f, claro=cl)); sc.collection.objects.link(bpy.data.objects.new(q, me))
        return n


def liso(base, rugoso=.4, metal=0., barniz=.25, luz_=0., tono=A): return mat(f'liso{base}{rugoso}{luz_}{tono}', None, base, 0, rugoso, metal, barniz, luz_, tono=tono)


def pon(me, loc, rot=(0, 0, 0), esc=(1, 1, 1)):
    o = bpy.data.objects.new(me.name, me); sc.collection.objects.link(o); o.location, o.rotation_euler, o.scale = loc, rot, esc; return o


def muro(y, x0, x1, alto, base=.05, paso=2., sale=.7, rugoso=.62, z0=.6, semilla=7):
    """El muro de bloques grandes y lisos de la casa."""
    r = random.Random(semilla); q = cubo(liso(base, rugoso), liso(base, rugoso), .03, .02)
    for i in range(int(x0 / paso), int(x1 / paso) + 1):
        for j in range(int(alto / paso) + 1): pon(q, (i * paso, y + .5 * paso + sale * r.random(), j * paso + z0), esc=(paso, paso, paso))


def suelo(x0, x1, y0, y1, base=.035, rugoso=.17, amp=.05, z=0., barniz=.8, quita=lambda x, y: False):
    r = random.Random(3); m_ = liso(base, rugoso, 0, barniz); q = cubo(m_, m_, .022, .018)
    for x in range(x0, x1):
        for y in range(y0, y1):
            if not quita(x, y): pon(q, (x + .5, y + .5, z - .5 + amp * (.55 * noise.noise(Vector((x * .37, y * .41, 3.1))) + .5 * r.random() - .5)))


def polvo(n, caja, brillo=5, tam=(.03, .08), semilla=9, tono=A, claro=.6):
    r = random.Random(semilla)
    for _ in range(n): t = f'generic_{r.randrange(2, 8)}'; sprite(t, [r.uniform(a, b) for a, b in caja], r.uniform(*tam), brillo, tono, claro)


def sprite(t, loc, tam, brillo, tono=A, claro=.6, carpeta='particle/'):
    R = sc.camera.matrix_world.to_3x3(); X, Y = R @ Vector((tam / 2, 0, 0)), R @ Vector((0, tam / 2, 0)); p = Vector(loc); me = bpy.data.meshes.new('pa'); me.from_pydata([p - X - Y, p + X - Y, p + X + Y, p - X + Y], [], [(0, 1, 2, 3)]); me.uv_layers.new().data.foreach_set('uv', (0, 0, 1, 0, 1, 1, 0, 1))
    k = ('pa' + t, brillo, tono, claro)
    if k not in _m:
        m = bpy.data.materials.new('pa'); m.use_nodes = True; nt = m.node_tree; q = nt.nodes['Principled BSDF']; i = nt.nodes.new('ShaderNodeTexImage'); i.image = imagen(preparada(carpeta + t)); i.interpolation = 'Closest'; nt.links.new(i.outputs[1], q.inputs['Alpha']); q.inputs['Base Color'].default_value = (0, 0, 0, 1); q.inputs['Emission Color'].default_value = (*[c_ + (0, 0, claro)[j] for j, c_ in enumerate(tono)], 1); q.inputs['Emission Strength'].default_value = brillo; _m[k] = m
    me.materials.append(_m[k]); o = bpy.data.objects.new('pa', me); sc.collection.objects.link(o); o.visible_shadow = o.visible_diffuse = False


def farol(x, y, z, cadena=0, fuerza=60):
    """El farol del juego con luz violeta."""
    m = Bloques(); m.p(x, y, z, f'lantern[hanging={"true" if cadena else "false"},waterlogged=false]')
    for k in range(cadena): m.p(x, y, z + 1 + k, 'iron_chain[axis=y,waterlogged=false]')
    m.arma(); luz((x + .5, y + .5, z + .3), (.75, .1, .5), fuerza, .02)


LUZ.update({'block/lantern': (7, 1.2), 'lantern': (7, 1.2)})
