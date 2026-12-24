"""El Minecraft de verdad en Blender: bloques, personajes, armaduras y objetos con los modelos y texturas del jar.

Los modelos de las entidades salen de `entity-models.json` (el que exporta horizon-prepare) y las texturas del
jar que cada uno tiene: ni unos ni otras van en el repositorio. 1 bloque = 1 unidad.
Coordenadas de bloque (x, y arriba, z sur) -> Blender (x, -z, y).
"""
import json, math, os, random, sys
import numpy as np
from PIL import Image
import bpy
from mathutils import Matrix, Vector

TEX = os.environ['MC_TEX']
MODELOS = os.environ['MC_MODELOS']
CACHE = os.environ.get('MC_CACHE', '/tmp/majestic-texturas'); os.makedirs(CACHE, exist_ok=True)

nombre, ancho, muestras, salida = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.render.engine = 'CYCLES'; c = sc.cycles
c.device = 'CPU'; c.samples = muestras; c.use_adaptive_sampling = True; c.adaptive_threshold = 0.02
c.use_denoising = True; c.denoiser = 'OPENIMAGEDENOISE'
c.max_bounces = 5; c.diffuse_bounces = 3; c.glossy_bounces = 3; c.transparent_max_bounces = 12; c.transmission_bounces = 4
c.caustics_reflective = c.caustics_refractive = False; c.sample_clamp_indirect = 4
sc.render.resolution_x, sc.render.resolution_y = ancho, ancho * 10 // 16
sc.view_settings.view_transform = 'Raw'
sc.render.image_settings.file_format = 'OPEN_EXR'; sc.render.image_settings.color_depth = '32'
w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True
fondo = w.node_tree.nodes['Background']; fondo.inputs[0].default_value = (0, 0, 0, 1)
rnd = random.Random(5)


def corto(n): return n.split(':')[-1]


# ---------------------------------------------------------------- texturas y materiales
BRILLO = {}      # textura -> fuerza de la luz que da
RUGOSO = {}      # textura -> rugosidad (lo normal, 0.75)
METAL = {}
TINTE = {}       # textura -> cuánto se oscurece
FRAME = {}       # textura animada -> fotograma
_mats, _alfa = {}, {}


def imagen(ruta):
    im = bpy.data.images.load(ruta, check_existing=True); return im


def preparada(t):
    """La textura en PNG RGBA, con un solo fotograma si es animada."""
    f = FRAME.get(t, 0); d = f'{CACHE}/{t.replace("/", "__")}-{f}.png'
    if not os.path.exists(d):
        im = Image.open(f'{TEX}/textures/{t}.png').convert('RGBA'); W, H = im.size
        if H > W and os.path.exists(f'{TEX}/textures/{t}.png.mcmeta') and t.startswith('block/'): im = im.crop((0, (f * W) % H, W, (f * W) % H + W))
        im.save(d)
    return d


def tiene_alfa(ruta):
    if ruta not in _alfa: _alfa[ruta] = Image.open(ruta).convert('RGBA').getchannel('A').getextrema()[0] < 255
    return _alfa[ruta]


def material(clave, ruta, tinte=(1, 1, 1), brillo=0.0, rugoso=0.75, metal=0.0, mascara=None, relieve=0.25, trans=0.0, espec=0.35, sangre=0.0):
    """Principled con la textura sin suavizar. `mascara`: otra imagen que dice qué píxeles dan luz (con su color)."""
    k = (clave, tinte, brillo, rugoso, metal, mascara)
    if k in _mats: return _mats[k]
    m = bpy.data.materials.new(clave); m.use_nodes = True; nt = m.node_tree; p = nt.nodes['Principled BSDF']; N, L = nt.nodes.new, nt.links.new
    t = N('ShaderNodeTexImage'); t.image = imagen(ruta); t.interpolation = 'Closest'; color = t.outputs[0]
    if tinte != (1, 1, 1):
        x = N('ShaderNodeMix'); x.data_type = 'RGBA'; x.blend_type = 'MULTIPLY'; x.inputs[0].default_value = 1
        L(color, x.inputs[6]); x.inputs[7].default_value = (*tinte, 1); color = x.outputs[2]
    L(color, p.inputs['Base Color'])
    p.inputs['Roughness'].default_value = rugoso; p.inputs['Metallic'].default_value = metal; p.inputs['Specular IOR Level'].default_value = espec
    if relieve:
        bw = N('ShaderNodeRGBToBW'); bu = N('ShaderNodeBump'); bu.inputs['Strength'].default_value = relieve; bu.inputs['Distance'].default_value = 0.03
        L(t.outputs[0], bw.inputs[0]); L(bw.outputs[0], bu.inputs['Height']); L(bu.outputs[0], p.inputs['Normal'])
    if brillo:
        if mascara:
            e = N('ShaderNodeTexImage'); e.image = imagen(mascara); e.interpolation = 'Closest'; L(e.outputs[0], p.inputs['Emission Color'])
        else: L(color, p.inputs['Emission Color'])
        p.inputs['Emission Strength'].default_value = brillo
    if tiene_alfa(ruta):
        L(t.outputs[1], p.inputs['Alpha'])
    _mats[k] = m; return m


# ---------------------------------------------------------------- bloques
_modelos = {}
DIRS = {'down': (0, -1, 0), 'up': (0, 1, 0), 'north': (0, 0, -1), 'south': (0, 0, 1), 'west': (-1, 0, 0), 'east': (1, 0, 0)}
CARA = {'down': ((0, 0, 1), (0, 0, 0), (1, 0, 0), (1, 0, 1)), 'up': ((0, 1, 0), (0, 1, 1), (1, 1, 1), (1, 1, 0)),
        'north': ((1, 1, 0), (1, 0, 0), (0, 0, 0), (0, 1, 0)), 'south': ((0, 1, 1), (0, 0, 1), (1, 0, 1), (1, 1, 1)),
        'west': ((0, 1, 0), (0, 0, 0), (0, 0, 1), (0, 1, 1)), 'east': ((1, 1, 1), (1, 0, 1), (1, 0, 0), (1, 1, 0))}


def modelo(n):
    n = corto(n)
    if n in _modelos: return _modelos[n]
    d = json.load(open(f'{TEX}/models/{n}.json')); t, el, disp = {}, None, {}
    if 'parent' in d and not d['parent'].endswith(('builtin/generated', 'builtin/entity')):
        pt, el, pd = modelo(d['parent']); t.update(pt); disp.update(pd)
    t.update({k: (v if isinstance(v, str) else v.get('sprite')) for k, v in d.get('textures', {}).items()}); disp.update(d.get('display', {}))
    _modelos[n] = (t, d.get('elements', el), disp); return _modelos[n]


def textura(t, r):
    for _ in range(9):
        if r.startswith('#'): r = t[r[1:]]
        elif corto(r) in t and '/' not in r: r = t[corto(r)]
        else: break
    return corto(r)


def uv_defecto(d, a, b):
    (x1, y1, z1), (x2, y2, z2) = a, b
    return {'down': (x1, 16 - z2, x2, 16 - z1), 'up': (x1, z1, x2, z2), 'north': (16 - x2, 16 - y2, 16 - x1, 16 - y1),
            'south': (x1, 16 - y2, x2, 16 - y1), 'west': (z1, 16 - y2, z2, 16 - y1), 'east': (16 - z2, 16 - y2, 16 - z1, 16 - y1)}[d]


def _rot(eje, g):
    return Matrix.Rotation(math.radians(g), 3, eje)


_caras = {}


def caras(n, rx=0, ry=0, uvlock=False):
    """Las caras del modelo `n` ya giradas: [(4 puntos 0..1, 4 uv 0..1, textura, dirección que tapa, tinte)]."""
    k = (n, rx, ry, uvlock)
    if k in _caras: return _caras[k]
    t, el, _ = modelo(n); out = []; R = _rot('Y', -ry) @ _rot('X', -rx); c5 = Vector((.5, .5, .5))
    for e in el or []:
        a, b = e['from'], e['to']; rot = e.get('rotation')
        for d, f in e['faces'].items():
            pts = [Vector([(b if v else a)[i] / 16 for i, v in enumerate(q)]) for q in CARA[d]]
            if rot and 'axis' in rot and rot['angle']:
                o = Vector(rot['origin']) / 16; M = _rot(rot['axis'].upper(), rot['angle']); s = 1 / math.cos(math.radians(rot['angle'])) if rot.get('rescale') else 1
                S = Vector([1 if x == rot['axis'] else s for x in 'xyz'])
                pts = [o + Vector([v * z for v, z in zip(M @ (q - o), S)]) for q in pts]
            u1, v1, u2, v2 = f.get('uv') or uv_defecto(d, a, b); us = [(u1, v1), (u1, v2), (u2, v2), (u2, v1)]; g = f.get('rotation', 0) // 90
            us = [us[(i + g) % 4] for i in range(4)]; pts = [c5 + R @ (q - c5) for q in pts]
            tapa = R @ Vector(DIRS[f['cullface']]) if f.get('cullface') else None; tapa = tuple(round(v) for v in tapa) if tapa else None
            if uvlock:
                nd = tuple(round(v) for v in R @ Vector(DIRS[d])); dd = [k_ for k_, v in DIRS.items() if v == nd][0]
                pr = {'down': lambda p: (p.x, 1 - p.z), 'up': lambda p: (p.x, p.z), 'north': lambda p: (1 - p.x, 1 - p.y), 'south': lambda p: (p.x, 1 - p.y), 'west': lambda p: (p.z, 1 - p.y), 'east': lambda p: (1 - p.z, 1 - p.y)}[dd]
                us = [(pr(q)[0] * 16, pr(q)[1] * 16) for q in pts]
            out.append((pts, [(u / 16, v / 16) for u, v in us], textura(t, f['texture']), tapa, f.get('tintindex')))
    _caras[k] = out; return out


def estado(b):
    """'lantern[hanging=true]' -> [(modelo, x, y, uvlock)] según el blockstate."""
    n, _, r = b.partition('['); pr = dict(p.split('=') for p in r.rstrip(']').split(',') if p); d = json.load(open(f'{TEX}/blockstates/{n}.json')); out = []

    def va(cond):
        if 'OR' in cond: return any(va(q) for q in cond['OR'])
        if 'AND' in cond: return all(va(q) for q in cond['AND'])
        return all(pr.get(k, 'false') in str(v).split('|') for k, v in cond.items())

    def pon(v):
        v = v[rnd.randrange(len(v))] if isinstance(v, list) else v; out.append((corto(v['model']), v.get('x', 0), v.get('y', 0), v.get('uvlock', False)))
    if 'variants' in d:
        for k, v in d['variants'].items():
            if all(pr.get(q.split('=')[0]) in (None, q.split('=')[1]) for q in k.split(',') if q): pon(v); break
    for m in d.get('multipart', []):
        if va(m.get('when', {})): pon(m['apply'])
    return out


NO_TAPA = ('glass', 'leaves', 'portal', 'ice', 'water', 'slime')
_lleno = {}


def lleno(b):
    n = b.partition('[')[0]
    if n not in _lleno:
        _lleno[n] = False
        if not any(q in n for q in NO_TAPA) and n != 'agua':
            e = modelo(estado(b)[0][0])[1] or []; _lleno[n] = any(list(x['from']) == [0, 0, 0] and list(x['to']) == [16, 16, 16] for x in e)
    return _lleno[n]


class Mundo:
    """Un montón de bloques en una sola malla, sin las caras que no se ven."""
    def __init__(s): s.b = {}

    def pon(s, x, y, z, b):
        if b: s.b[(x, y, z)] = b
        else: s.b.pop((x, y, z), None)

    def p(s, x, prof, alto, b):
        """Lo mismo en coordenadas de Blender: el bloque ocupa [x, x+1] × [prof, prof+1] × [alto, alto+1]."""
        s.pon(x, alto, -prof - 1, b)

    def caja(s, a, b, que, hueco=False):
        for x in range(a[0], b[0] + 1):
            for y in range(a[1], b[1] + 1):
                for z in range(a[2], b[2] + 1):
                    if hueco and a[0] < x < b[0] and a[1] < y < b[1] and a[2] < z < b[2]: continue
                    s.pon(x, y, z, que(x, y, z) if callable(que) else que)

    def malla(s, tintes=None, nombre='mundo'):
        tintes = tintes or {}; grupos = {}
        for (x, y, z), b in s.b.items():
            if b == 'agua': continue
            for m, rx, ry, ul in estado(b):
                for pts, uv, t, tapa, ti in caras(m, rx, ry, ul):
                    if tapa:
                        q = s.b.get((x + tapa[0], y + tapa[1], z + tapa[2]))
                        if q and (lleno(q) or (q == b and 'glass' in b)): continue
                    col = tintes.get(b.partition('[')[0], (1, 1, 1)) if ti is not None else (1, 1, 1)
                    grupos.setdefault((t, col), []).append(([(p.x + x, -(p.z + z), p.y + y) for p in pts], uv))
        for (t, col), fs in grupos.items():
            v = np.array([p for f, _ in fs for p in f], np.float32); n = len(fs); me = bpy.data.meshes.new(t)
            me.from_pydata(v.tolist(), [], [tuple(range(i * 4, i * 4 + 4)) for i in range(n)])
            ul = me.uv_layers.new(); ul.data.foreach_set('uv', np.array([(u, 1 - vv) for _, q in fs for u, vv in q], np.float32).ravel())
            me.materials.append(material(t, preparada(t), TINTE.get(t, col), BRILLO.get(t, 0), RUGOSO.get(t, .75), METAL.get(t, 0)))
            sc.collection.objects.link(bpy.data.objects.new(nombre + t, me))


# ---------------------------------------------------------------- personajes
_ent = json.load(open(MODELOS))


def _mat_pose(p, giro=(0, 0, 0)):
    x, y, z, rx, ry, rz, sx, sy, sz = p
    return (Matrix.Translation((x / 16, y / 16, z / 16)) @ Matrix.Rotation(rz + giro[2], 4, 'Z') @ Matrix.Rotation(ry + giro[1], 4, 'Y')
            @ Matrix.Rotation(rx + giro[0], 4, 'X') @ Matrix.Diagonal((sx, sy, sz, 1)))


A_BLENDER = Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, -1, 0, 1.501), (0, 0, 0, 1)))


def _mundo(loc, giro, escala=1.0):
    return Matrix.Translation(loc) @ Matrix.Rotation(math.radians(giro), 4, 'Z') @ Matrix.Scale(escala, 4) @ A_BLENDER


def entidad(capa, ruta, loc, giro=0, pose=None, escala=1.0, mascara=None, brillo=0.0, quita=(), solo=None, **mk):
    """Una capa de un modelo del juego con su textura. giro 0 = mira hacia -Y (la cámara). Devuelve las matrices de cada parte."""
    pose = pose or {}; W = _mundo(loc, giro, escala); vs, us, ms = [], [], {}

    def baja(n, d, M):
        M = M @ _mat_pose(d['pose'], pose.get(n, (0, 0, 0))) if n not in pose or len(pose[n]) == 3 else M @ _mat_pose([d['pose'][i] + pose[n][3 + i] for i in range(3)] + d['pose'][3:], pose[n][:3])
        ms[n] = W @ M
        if n not in quita and (solo is None or n in solo):
            for q in d['polygons']:
                for x, y, z, u, v in q: vs.append(tuple(W @ M @ Vector((x / 16, y / 16, z / 16)))); us.append((u, 1 - v))
        for h, e in d['children'].items(): baja(h, e, M)
    baja('root', _ent['minecraft:' + capa], Matrix())
    me = bpy.data.meshes.new(capa); me.from_pydata(vs, [], [tuple(range(i, i + 4)) for i in range(0, len(vs), 4)])
    me.uv_layers.new().data.foreach_set('uv', np.array(us, np.float32).ravel())
    mk.setdefault('rugoso', .7); mk.setdefault('relieve', .12)
    me.materials.append(material(os.path.basename(ruta), ruta, mascara=mascara, brillo=brillo, **mk)); sc.collection.objects.link(bpy.data.objects.new(capa, me)); return ms


def tex_entidad(t): return preparada('entity/' + t)


def con_trim(metal, patron=None, trim=None, piernas=False):
    """La armadura con su trim, en una sola textura, y otra con solo el trim para que brille."""
    d = 'humanoid_leggings' if piernas else 'humanoid'; k = f'{CACHE}/arm-{metal}-{patron}-{trim}-{d}'
    if not os.path.exists(k + '.png') or not os.path.exists(k + '-luz.png'):
        im = Image.open(f'{TEX}/textures/entity/equipment/{d}/{metal}.png').convert('RGBA'); luz = Image.new('RGBA', im.size, (0, 0, 0, 255))
        if patron:
            a = np.array(Image.open(f'{TEX}/textures/trims/entity/{d}/{patron}.png').convert('RGBA'))
            base = np.array(Image.open(f'{TEX}/textures/palettes/trim_base.png').convert('RGBA'))[0, :, :3].astype(int); pal = np.array(Image.open(f'{TEX}/textures/palettes/trim/{trim}.png').convert('RGBA'))[0]
            i = np.abs(a[..., None, :3].astype(int) - base[None, None]).sum(-1).argmin(-1); q = pal[i]; q[..., 3] = a[..., 3]; q = Image.fromarray(q.astype(np.uint8), 'RGBA')
            im = im.resize(q.size, Image.NEAREST) if im.size != q.size else im; luz = luz.resize(q.size); im.alpha_composite(q); luz.alpha_composite(q)
        im.save(k + '.png'); luz.save(k + '-luz.png')
    return k + '.png', k + '-luz.png'


PIEZAS_ARM = ('helmet', 'chestplate', 'leggings', 'boots')


def armadura(quien, metal, loc, giro, pose=None, patron=None, trim=None, brillo=2.0, piezas=PIEZAS_ARM, escala=1.0, **mk):
    mk.setdefault('rugoso', .3); mk.setdefault('metal', .75); mk.setdefault('espec', .6)
    for p in piezas:
        a, l = con_trim(metal, patron, trim, p == 'leggings')
        entidad(f'{quien}#{p}', a, loc, giro, pose, escala, mascara=l if patron else None, brillo=brillo if patron else 0, **mk)


def objeto(item, M, brillo=0.0, **mk):
    """Un objeto plano del juego con su grosor de un píxel, colocado con la matriz M (0..1 en cada eje)."""
    r = preparada('item/' + item); a = np.array(Image.open(r).convert('RGBA'))[..., 3] > 25; n = a.shape[0]; vs, us, z1, z2 = [], [], 7.5 / 16, 8.5 / 16

    def cara(p, u): vs.extend(tuple(M @ Vector(q)) for q in p); us.extend(u)
    for j in range(n):
        for i in range(n):
            if not a[j, i]: continue
            x1, x2, y2, y1 = i / n, (i + 1) / n, 1 - j / n, 1 - (j + 1) / n; u = [((i + .5) / n, 1 - (j + .5) / n)] * 4
            cara(((x1, y1, z2), (x2, y1, z2), (x2, y2, z2), (x1, y2, z2)), u); cara(((x2, y1, z1), (x1, y1, z1), (x1, y2, z1), (x2, y2, z1)), u)
            v = lambda jj, ii: 0 <= jj < n and 0 <= ii < n and a[jj, ii]
            if not v(j - 1, i): cara(((x1, y2, z2), (x2, y2, z2), (x2, y2, z1), (x1, y2, z1)), u)
            if not v(j + 1, i): cara(((x1, y1, z1), (x2, y1, z1), (x2, y1, z2), (x1, y1, z2)), u)
            if not v(j, i - 1): cara(((x1, y1, z1), (x1, y1, z2), (x1, y2, z2), (x1, y2, z1)), u)
            if not v(j, i + 1): cara(((x2, y1, z2), (x2, y1, z1), (x2, y2, z1), (x2, y2, z2)), u)
    me = bpy.data.meshes.new(item); me.from_pydata(vs, [], [tuple(range(k, k + 4)) for k in range(0, len(vs), 4)]); me.uv_layers.new().data.foreach_set('uv', np.array(us, np.float32).ravel())
    mk.setdefault('rugoso', .25); mk.setdefault('metal', .4); mk.setdefault('relieve', 0)
    me.materials.append(material('i' + item, r, brillo=brillo, **mk)); sc.collection.objects.link(bpy.data.objects.new(item, me))


def en_mano(ms, item, mano='right', brillo=0.0, **mk):
    """El objeto en la mano, con la misma cuenta que ItemInHandLayer y el «display» del modelo."""
    d = modelo('item/' + item)[2]; q = d.get(f'thirdperson_{mano}hand') or d['thirdperson_righthand']; iz = -1 if mano == 'left' else 1
    r, t, s = q.get('rotation', (0, 0, 0)), q.get('translation', (0, 0, 0)), q.get('scale', (1, 1, 1)); rad = math.radians
    if mano == 'left' and f'thirdperson_{mano}hand' not in d: r = (r[0], -r[1], -r[2]); t = (-t[0], t[1], t[2])
    M = ms[f'{mano}_arm'] @ Matrix.Rotation(rad(-90), 4, 'X') @ Matrix.Rotation(rad(180), 4, 'Y') @ Matrix.Translation((iz / 16, .125, -.625))
    M = M @ Matrix.Translation([v / 16 for v in t]) @ Matrix.Rotation(rad(r[0]), 4, 'X') @ Matrix.Rotation(rad(r[1]), 4, 'Y') @ Matrix.Rotation(rad(r[2]), 4, 'Z') @ Matrix.Diagonal((*s, 1)) @ Matrix.Translation((-.5, -.5, -.5))
    objeto(item, M, brillo, **mk)


STEVE = 'player/wide/steve'


def jugador(loc, giro=0, pose=None, skin=STEVE, arm=None, item=None, izq=None, **kw):
    """El jugador a su tamaño de verdad (0,9375 bloques por cada 16 píxeles). arm = (metal, patrón, trim)."""
    e = .9375; ms = entidad('player#main', tex_entidad(skin), loc, giro, pose, e)
    if arm:
        arm = (arm + (None, None))[:3]; armadura('player', arm[0], loc, giro, pose, arm[1], arm[2], escala=e, **kw)
    if item: en_mano(ms, item, 'right')
    if izq: en_mano(ms, izq, 'left')
    return ms


# ---------------------------------------------------------------- luces, partículas, cámara y render
def luz(loc, color, fuerza, radio=.15):
    l = bpy.data.lights.new('p', 'POINT'); l.energy = fuerza; l.color = color; l.shadow_soft_size = radio; o = bpy.data.objects.new('p', l); sc.collection.objects.link(o); o.location = loc; o.visible_camera = o.visible_glossy = o.visible_transmission = False; return o


def area(loc, mira, tam, fuerza, color, tam_y=None, reflejo=False):
    l = bpy.data.lights.new('l', 'AREA'); l.energy = fuerza; l.color = color; l.size = tam
    if tam_y: l.shape = 'RECTANGLE'; l.size_y = tam_y
    o = bpy.data.objects.new('l', l); sc.collection.objects.link(o); o.location = loc; o.rotation_euler = (Vector(mira) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler(); o.visible_camera = False; o.visible_glossy = reflejo; return o


def sol(mira, fuerza, color, ang=1.5):
    l = bpy.data.lights.new('s', 'SUN'); l.energy = fuerza; l.color = color; l.angle = math.radians(ang); o = bpy.data.objects.new('s', l); sc.collection.objects.link(o); o.rotation_euler = Vector(mira).to_track_quat('-Z', 'Y').to_euler(); return o


def camara(loc, mira, lente=35, foco=None, f=2.8, dx=0., dy=0.):
    k = bpy.data.cameras.new('c'); k.lens = lente; k.shift_x, k.shift_y = dx, dy; k.clip_end = 600; o = bpy.data.objects.new('c', k); sc.collection.objects.link(o); o.location = loc
    o.rotation_euler = (Vector(mira) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler(); sc.camera = o
    if foco: k.dof.use_dof = True; k.dof.focus_distance = foco; k.dof.aperture_fstop = f
    bpy.context.view_layer.update(); return o


def particula(t, loc, tam, color, brillo):
    """Una partícula del juego: su dibujo, siempre de cara a la cámara."""
    R = sc.camera.matrix_world.to_3x3(); X, Y = R @ Vector((tam / 2, 0, 0)), R @ Vector((0, tam / 2, 0)); p = Vector(loc)
    me = bpy.data.meshes.new('pa'); me.from_pydata([p - X - Y, p + X - Y, p + X + Y, p - X + Y], [], [(0, 1, 2, 3)]); me.uv_layers.new().data.foreach_set('uv', (0, 0, 1, 0, 1, 1, 0, 1))
    me.materials.append(material('particle/' + t, preparada('particle/' + t), color, brillo, relieve=0)); o = bpy.data.objects.new('pa', me); sc.collection.objects.link(o); o.visible_shadow = False; o.visible_diffuse = False


def agua(x1, z1, x2, z2, y, color=(.02, .03, .12), rugoso=.03):
    """La superficie del agua del juego: a 14/16 del bloque, con reflejo y su dibujo de olas."""
    me = bpy.data.meshes.new('agua'); me.from_pydata([(x1, -z1, y), (x1, -z2, y), (x2, -z2, y), (x2, -z1, y)], [], [(0, 1, 2, 3)]); me.uv_layers.new().data.foreach_set('uv', (0, 0, 0, z2 - z1, x2 - x1, z2 - z1, x2 - x1, 0))
    m = bpy.data.materials.new('agua'); m.use_nodes = True; nt = m.node_tree; p = nt.nodes['Principled BSDF']; t = nt.nodes.new('ShaderNodeTexImage'); t.image = imagen(preparada('block/water_still')); t.interpolation = 'Closest'
    p.inputs['Base Color'].default_value = (*color, 1); p.inputs['Roughness'].default_value = rugoso; p.inputs['IOR'].default_value = 1.5; p.inputs['Specular IOR Level'].default_value = .9
    b = nt.nodes.new('ShaderNodeBump'); b.inputs['Strength'].default_value = .10; b.inputs['Distance'].default_value = .05; bw = nt.nodes.new('ShaderNodeRGBToBW'); nt.links.new(t.outputs[0], bw.inputs[0]); nt.links.new(bw.outputs[0], b.inputs['Height']); nt.links.new(b.outputs[0], p.inputs['Normal'])
    p.inputs['Alpha'].default_value = .86; me.materials.append(m); sc.collection.objects.link(bpy.data.objects.new('agua', me))


def leer(ruta):
    im = bpy.data.images.load(ruta); im.colorspace_settings.name = 'Non-Color'; W, H = im.size; px = np.empty(W * H * 4, np.float32); im.pixels.foreach_get(px); return px.reshape(H, W, 4)[::-1, :, :3].astype(np.float32)


def render(cerca, lejos):
    """La escena en color y, aparte, lo lejos que está cada punto (0..1) para la bruma."""
    import time; t = time.time(); sc.render.filepath = salida.replace('.npy', '.exr'); bpy.ops.render.render(write_still=True); np.save(salida, leer(sc.render.filepath).astype(np.float16))
    for m in list(bpy.data.materials):
        if not m.node_tree: continue
        nt = m.node_tree; N, L = nt.nodes.new, nt.links.new; out = [n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL'][0]; p = nt.nodes.get('Principled BSDF'); al = p.inputs['Alpha'].links[0].from_socket if p and p.inputs['Alpha'].links else None
        cd, mr, em = N('ShaderNodeCameraData'), N('ShaderNodeMapRange'), N('ShaderNodeEmission'); mr.inputs[1].default_value, mr.inputs[2].default_value = cerca, lejos; L(cd.outputs['View Distance'], mr.inputs[0]); L(mr.outputs[0], em.inputs[0]); s = em.outputs[0]
        if al: x, tr = N('ShaderNodeMixShader'), N('ShaderNodeBsdfTransparent'); L(al, x.inputs[0]); L(tr.outputs[0], x.inputs[1]); L(s, x.inputs[2]); s = x.outputs[0]
        L(s, out.inputs[0])
    c.samples = 8; c.use_denoising = False; c.max_bounces = 0; c.use_adaptive_sampling = False
    nt = w.node_tree; nt.nodes.clear(); b = N_ = nt.nodes.new('ShaderNodeBackground'); b.inputs[0].default_value = (1, 1, 1, 1); o = nt.nodes.new('ShaderNodeOutputWorld'); nt.links.new(b.outputs[0], o.inputs[0])
    for x in sc.objects:
        if x.type == 'LIGHT' or x.name.startswith('pa'): x.hide_render = True
    sc.render.filepath = salida.replace('.npy', '-niebla.exr'); bpy.ops.render.render(write_still=True); np.save(salida.replace('.npy', '-niebla.npy'), leer(sc.render.filepath)[..., 0].astype(np.float16)); print('hecho', nombre, round(time.time() - t), 's')


def donde(**cosas):
    from bpy_extras.object_utils import world_to_camera_view as ver
    for k, v in cosas.items(): q = ver(sc, sc.camera, Vector(v)); print(f'  {k}: x {q.x:.2f} y {1 - q.y:.2f} lejos {q.z:.1f}')
