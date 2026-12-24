"""Los cinco fondos abstractos: escenas.py <escena> <ancho> <muestras> <salida.npy>"""
from base import *


def emblema():
    metal = mat('metal', 0.30, 1.0, 0.30)
    piedra = mat('piedra', 0.04, 0.0, 0.24, coat=0.6)
    pared = mat('pared', 0.05, 0.0, 0.62)
    neon = mat('neon', 0, emit=A, power=26)
    neon2 = mat('neon2', 0, emit=B, power=30)
    esc, cx, cz = 5.05, 2.5, 2.42
    for k, p in enumerate(PIEZAS):
        y = (0.0, 0.34, 0.12)[k]
        obj('m', poli(m_pts(p, esc), 0.8, 0.05), metal, (cx, y, cz), (math.pi / 2, 0, 0))
        obj('n', tubo(m_pts(p, esc), 0.045), (neon, neon2, neon)[k], (cx, y + 0.46, cz), (math.pi / 2, 0, 0))
    suelo_bloques(34, 20, piedra, 0.0, 1.0, 0.07, 1.0, -7.0)
    me = cubo_mesh('muro', (1.94, 1, 1.94), 0.04); me.materials.append(pared)
    for i in range(-9, 12):
        for j in range(0, 7):
            obj('p', me, None, (i * 2.0, 5.2 + 0.7 * rnd.random(), j * 2.0 + 0.6))
    area((cx - 0.6, 3.6, 2.6), (cx, 9, 2.8), 4.0, 620, A, brillo=False)
    area((cx + 2.6, 3.4, 3.4), (cx + 3.4, 9, 3.2), 3.0, 420, B, brillo=False)
    area((cx - 3.6, -4.6, 4.6), (cx - 0.6, 0, 2.4), 2.4, 330, A)
    area((cx + 5.5, -4.2, 3.6), (cx + 1.4, 0, 2.2), 2.6, 420, B)
    area((cx + 0.5, -3.5, 7.5), (cx, 0, 2.2), 3.0, 420, N)
    camara((0, -10.6, 2.1), (0, 0, 2.1), 35, 10.2, 2.0, dy=0.01)


def cubos():
    piedra = mat('cubo', 0.055, 0.0, 0.28, coat=0.5)
    luzA = mat('luzA', 0, emit=A, power=6); luzB = mat('luzB', 0, emit=B, power=7)
    me = cubo_mesh('c', (0.95, 0.95, 4), 0.05); me.materials.append(piedra)
    ml = {}
    for m in (luzA, luzB):
        q = cubo_mesh('l', (0.8, 0.8, 0.12), 0.02); q.materials.append(m); ml[m] = q
    for i in range(-24, 25):
        for j in range(-22, 27):
            d = math.hypot((i - 7) / 10, (j - 3) / 9)
            sube = max(0, 1.25 - d)
            h = (0.9 + 1.7 * sube) * noise.noise(Vector((i * 0.19, j * 0.19, 1.7))) + 0.5 * noise.noise(Vector((i * 0.7, j * 0.7, 9))) + sube * 0.7
            h = round(h * 3) / 3
            hondo = rnd.random() < 0.15 * max(0, 1.4 - d) and i > 0
            obj('c', me, None, (i, j, h - 2 - (0.75 if hondo else 0)))
            if hondo: obj('l', ml[luzA if rnd.random() < 0.7 else luzB], None, (i, j, h - 0.70))
    area((15, 12, 6), (6, 2, 0), 7, 3600, A, brillo=True)
    area((-6, 17, 4.0), (2, 5, 0), 6, 700, B)
    area((-4, -9, 13), (3, 2, 0), 9, 900, N)
    camara((-7.5, -15.5, 11.5), (1.6, 0.2, 0.2), 42, 19.5, 1.6)


def portal():
    piedra = mat('piedra', 0.075, 0.0, 0.40, coat=0.25)
    suelo = mat('suelo', 0.035, 0.0, 0.15, coat=0.8)
    negro = mat('negro', 0.010, 0.0, 0.7)
    luz = mat('luz', 0, emit=A, power=1)
    nt = luz.node_tree; p = nt.nodes['Principled BSDF']
    co = nt.nodes.new('ShaderNodeTexCoord')
    # Remolino de luz: ruido retorcido, más claro hacia el borde.
    no = nt.nodes.new('ShaderNodeTexNoise'); no.inputs['Scale'].default_value = 0.42; no.inputs['Detail'].default_value = 3; no.inputs['Distortion'].default_value = 2.2
    ra = nt.nodes.new('ShaderNodeMapRange'); ra.inputs[1].default_value, ra.inputs[2].default_value, ra.inputs[3].default_value, ra.inputs[4].default_value = 0.34, 0.74, 0.12, 3.4
    sn = nt.nodes.new('ShaderNodeVectorMath'); sn.operation = 'SNAP'; sn.inputs[1].default_value = (0.1875,) * 3
    nt.links.new(co.outputs['Object'], sn.inputs[0]); nt.links.new(sn.outputs[0], no.inputs['Vector']); nt.links.new(no.outputs[0], ra.inputs[0]); nt.links.new(ra.outputs[0], p.inputs['Emission Strength'])
    cx, y0 = 4.85, 6.0
    me = cubo_mesh('b', (0.97, 1.0, 0.97), 0.05); me.materials.append(piedra)
    R, r = 6, 3.0
    for i in range(-R, R + 1):
        for j in range(-1, 2 * R + 1):
            borde = max(abs(i), abs(j - 4.0))
            if borde < r + 0.5: continue
            if borde > r + 1.6 and rnd.random() < 0.62: continue
            dist = max(0, borde - r - 1.4)
            obj('b', me, None, (cx + i + dist * 0.35 * rnd.uniform(-1, 1), y0 + rnd.uniform(-0.35, 0.35) - dist * rnd.uniform(0, 1.4), j + 0.95 + dist * 0.35 * rnd.uniform(-1, 1)),
                tuple(dist * 0.3 * rnd.uniform(-1, 1) for _ in range(3)) if dist else (0, 0, 0))
    obj('luz', cubo_mesh('luz', (7.2, 0.05, 7.4), 0), luz, (cx, y0 + 0.35, 4.6))
    chico = cubo_mesh('chico', (1, 1, 1), 0.06); chico.materials.append(piedra)
    for _ in range(60):
        a, d = rnd.uniform(0, math.tau), rnd.uniform(5.6, 11.5)
        t = rnd.uniform(0.12, 0.5)
        x, z = cx + math.cos(a) * d, 4.8 + math.sin(a) * d
        if z > 0.9: obj('t', chico, None, (x, y0 + rnd.uniform(-3.5, 1.5), z), [rnd.uniform(0, 3) for _ in range(3)], (t, t, t))
    for k in range(3):
        obj('e', cubo_mesh('e', (10.4 - k * 1.1, 1.3, 0.32), 0.03), piedra, (cx, y0 - 3.4 + k * 0.95, 0.16 + 0.32 * k))
    obj('rellano', cubo_mesh('re', (8.2, 1.6, 0.32), 0.03), piedra, (cx, y0 - 0.7, 0.80))
    suelo_bloques(44, 26, suelo, 0.0, 1.0, 0.035, 1.0, -13.0, 0.015)
    # Una figura de bloques, de espaldas, a contraluz.
    fx, fy, fz, u = cx - 0.5, y0 - 1.0, 0.96, 0.083
    for (sx, sy, sz), (x, z), giro in (((8, 8, 8), (0, 28), 0), ((8, 4, 12), (0, 18), 0), ((4, 4, 12), (-6.3, 18), 0.08), ((4, 4, 12), (6.3, 18), -0.08), ((3.9, 4, 12), (-2.2, 6), 0.02), ((3.9, 4, 12), (2.2, 6), -0.02)):
        obj('f', cubo_mesh('f', (sx * u, sy * u, sz * u), 0.012), negro, (fx + x * u, fy, z * u + fz), (0, giro, 0))
    area((cx, y0 - 0.1, 4.6), (cx, -10, 0), 6.4, 900, A, 6.4)
    area((cx + 9, -3, 8), (cx + 1, 5, 4), 5, 1700, B)
    area((-8, -2, 7), (cx - 4, 6, 4), 5, 1500, B)
    area((1, -9, 9), (3, 5, 4), 7, 900, N)
    camara((0, -11.8, 1.7), (0, 2, 1.7), 30, dy=0.125)


def capas():
    papel = mat('papel', 0.22, 0.0, 0.5)
    tiraA = mat('tiraA', 0, emit=A, power=60); tiraB = mat('tiraB', 0, emit=B, power=70)
    n, paso, cx = 8, 1.5, 3.1
    for k in range(n):
        v = 5.2 - k * paso
        pts = [(-18, v + 18 * 0.62), (0, v), (18, v + 18 * 0.62), (18, -16), (-18, -16)]
        y = 5.0 - k * 0.75
        obj('p', poli(pts, 0.12, 0.03), papel, (cx, y, 0), (math.pi / 2, 0, 0))
        c = bpy.data.curves.new('t', 'CURVE'); c.dimensions = '3D'; q = c.splines.new('POLY'); q.points.add(2)
        largo = 5.5 + 2.2 * noise.noise(Vector((k * 1.7, 2, 0)))
        ini, fin = (-largo, largo * 0.25) if k % 2 else (-largo * 0.25, largo)
        for w_, x in zip(q.points, (ini, 0 if ini < 0 < fin else (ini + fin) / 2, fin)): w_.co = (x, v - 0.34 + abs(x) * 0.62, 0, 1)
        c.bevel_depth = 0.035
        obj('t', c, tiraB if k % 3 == 1 else tiraA, (cx, y + 0.30, 0), (math.pi / 2, 0, 0))
    obj('fondo', cubo_mesh('fondo', (50, 0.1, 34), 0), papel, (0, 5.6, 0))
    area((11, -6, 9), (4, 4, 2), 5, 230, N)
    camara((0, -13, 0), (0, 0, 0), 40)


def cristal():
    import bmesh
    vidrio = mat('vidrio', 0.86, 0.0, 0.09, trans=1.0, ior=1.45); pared = mat('pared', 0.05, 0.0, 0.62)
    piedra = mat('piedra', 0.03, 0.0, 0.26, coat=0.6)
    nucleo = mat('nucleo', 0, emit=A, power=1.5); nucleo2 = mat('nucleo2', 0, emit=B, power=2.0)
    def prisma(r, h, punta):
        bm = bmesh.new()
        base = [bm.verts.new((x * r, y * r, 0)) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        alto = [bm.verts.new((x * r, y * r, h)) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        p = bm.verts.new((0, 0, h + punta))
        bm.faces.new(base[::-1])
        for k in range(4):
            bm.faces.new((base[k], base[(k + 1) % 4], alto[(k + 1) % 4], alto[k])); bm.faces.new((alto[k], alto[(k + 1) % 4], p))
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=r * 0.07, segments=1, affect='EDGES')
        me = bpy.data.meshes.new('pr'); bm.to_mesh(me); bm.free(); return me
    cx, cy, e = 2.85, 2.0, 0.80
    grupo = [(0, 0, 0.62, 5.2, 0.04, -0.05, 0.4), (-1.35, 0.3, 0.46, 3.5, -0.24, 0.05, 0.2), (1.35, 0.25, 0.5, 3.9, 0.25, -0.02, 0.9), (-0.65, -1.15, 0.36, 2.2, -0.16, 0.3, 0.6), (0.85, -1.2, 0.4, 2.5, 0.18, 0.28, 0.1), (-2.35, -0.3, 0.3, 1.8, -0.42, 0.1, 0.5), (2.5, -0.35, 0.33, 2.1, 0.44, 0.12, 0.3), (0.1, -1.9, 0.24, 1.2, 0.02, 0.42, 0.8), (-1.6, -1.6, 0.2, 0.9, -0.3, 0.4, 0.2), (1.9, -1.7, 0.22, 1.0, 0.35, 0.4, 0.7)]
    for k, (x, y, r, h, ry, rx, rz) in enumerate(grupo):
        x, y, r, h = x * e, y * e, r * e, h * e
        obj('v', prisma(r, h, r * 1.9), vidrio, (cx + x, cy + y, -0.1), (rx, ry, rz))
        obj('n', prisma(r * 0.16, h * 0.8, r * 0.5), nucleo if k % 3 != 2 else nucleo2, (cx + x, cy + y, -0.05), (rx, ry, rz))
    suelo_bloques(34, 22, piedra, 0.0, 1.0, 0.16, 1.0, -7.0)
    me = cubo_mesh('muro', (1.94, 1, 1.94), 0.03); me.materials.append(pared)
    for i in range(-9, 12):
        for j in range(0, 7): obj('p', me, None, (i * 2.0, 8.5 + 0.7 * rnd.random(), j * 2.0 + 0.6))
    area((cx - 1.2, 6.2, 3.0), (cx, 0, 2.0), 3.4, 420, A, brillo=False)
    area((cx + 1.5, 7.2, 3.0), (cx, 12, 3.0), 4, 420, A, brillo=False)
    area((cx + 6, 0, 4), (cx, 2, 2), 3, 620, B)
    area((cx - 6, 3, 3), (cx, 2, 2), 3, 380, B, brillo=False)
    area((cx - 4, -6, 8), (cx, 2, 1.6), 4, 620, N, brillo=False)
    camara((0, -9.6, 2.0), (0, 2, 2.0), 34, 11.0, 2.4, dy=0.055)


def mundo(k):
    '''Maqueta de un mundo para las miniaturas: una isla de bloques.'''
    m = mat('m', 0.16, 0.0, 0.5); t = mat('t', 0.45, 0.0, 0.5); luz = mat('luz', 0, emit=A, power=5)
    a, b, c = (cubo_mesh('q', (0.98,) * 3, 0.05) for _ in range(3)); a.materials.append(m); b.materials.append(t); c.materials.append(luz)
    for i in range(-4, 5):
        for j in range(-4, 5):
            d = max(abs(i), abs(j))
            if k == 0: h = round(2.6 - 0.62 * math.hypot(i - 1, j - 1) + 1.1 * noise.noise(Vector((i * .5, j * .5, 2))))
            elif k == 1: h = 0 if d > 3 or d < 3 else (3 if abs(i) == 3 and abs(j) == 3 else 1 + (i + j) % 2)
            else: h = 0 if math.hypot(i, j) > 1.6 else 4 - abs(i) - abs(j)
            for z in range(-1, h + 1): obj('q', b if z == h else a, None, (i, j, z))
            if (k == 1 and d == 0) or (k == 2 and i in (-3, 3) and j in (-3, 3)) or (k == 0 and (i, j) in ((-3, -2), (-1, -4))): obj('l', c, None, (i, j, h + 1))
    area((-6, -9, 11), (0, 0, 0), 5, 1900, N); area((10, -2, 6), (0, 0, 1), 5, 1700, B); area((-9, 6, 5), (0, 0, 1), 5, 1500, A)
    w.node_tree.nodes['Background'].inputs[0].default_value = (0.02, 0.06, 0.0, 1)
    sc.render.resolution_y = ancho * 56 // 76
    camara((-9.5, -13, 9.5), (0, 0, 0.6), 52)


{'mundo0': lambda: mundo(0), 'mundo1': lambda: mundo(1), 'mundo2': lambda: mundo(2), 'emblema': emblema, 'cubos': cubos, 'portal': portal, 'capas': capas, 'cristal': cristal}[nombre]()
render()
