"""La M original, con más color en la letra: letra.py emblema <ancho> <muestras> <salida.npy>"""
import sys, re
import numpy as np
src = open(__file__.replace('letra.py', 'escenas.py')).read(); exec(compile(src[:src.index("{'mundo0'")], 'escenas.py', 'exec'))


def reflejo(cx):
    """Un cartel que solo existe en el reflejo del metal: pinta el degradado de la letra, de violeta a azul, con sus brillos."""
    H, W = 96, 144; v, u = np.mgrid[0:H, 0:W].astype(np.float32); u, v = u / (W - 1), v / (H - 1)  # v = 0 abajo
    paso = lambda x, a, b: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1)); mancha = lambda x, y, rx, ry: np.exp(-(((u - x) / rx) ** 2 + ((v - y) / ry) ** 2))
    q = paso(u, .40, .72); luz = .05 + .34 * paso(v, .12, .95) ** 1.3
    a = luz * (1 - q) * 1.5 + .85 * mancha(.0, .62, .20, .55) + .20 * mancha(.50, .30, .16, .22); b = luz * q * 1.9 + 1.0 * mancha(1.0, .40, .24, .50) + .16 * mancha(.62, .34, .14, .18); n = .06 * mancha(.0, .95, .12, .25) + 0 * u
    im = bpy.data.images.new('reflejo', W, H, alpha=False, float_buffer=True); im.colorspace_settings.name = 'Non-Color'; p = np.ones((H, W, 4), np.float32); p[..., 0], p[..., 1], p[..., 2] = a, b, n; im.pixels.foreach_set(p.ravel()); im.update()
    m = bpy.data.materials.new('reflejo'); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); t, e, o = (nt.nodes.new('ShaderNode' + k) for k in ('TexImage', 'Emission', 'OutputMaterial')); t.image = im; e.inputs[1].default_value = FUERZA; nt.links.new(t.outputs[0], e.inputs[0]); nt.links.new(e.outputs[0], o.inputs[0])
    y = -4.6; x0, x1, z0, z1 = -.5, 7.6, .0, 5.9; me = bpy.data.meshes.new('reflejo'); me.from_pydata([(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)], [], [(0, 1, 2, 3)]); me.uv_layers.new().data.foreach_set('uv', (0, 0, 1, 0, 1, 1, 0, 1)); me.materials.append(m)
    c = bpy.data.objects.new('reflejo', me); sc.collection.objects.link(c); c.visible_camera = c.visible_diffuse = c.visible_shadow = c.visible_transmission = False; return c


FUERZA = 1.05


def emblema():
    metal = mat('metal', 0.52, 1.0, 0.25); piedra = mat('piedra', 0.04, 0.0, 0.20, coat=0.7); pared = mat('pared', 0.05, 0.0, 0.62)
    neon = mat('neon', 0, emit=A, power=26); neon2 = mat('neon2', 0, emit=B, power=30); esc, cx, cz = 5.05, 2.5, 2.42
    for k, p in enumerate(PIEZAS):
        y = (0.0, 0.34, 0.12)[k]; pts = m_pts(p, esc); obj('m', poli(pts, 0.8, 0.05), metal, (cx, y, cz), (math.pi / 2, 0, 0))
        n = len(pts); s = 1 if sum(pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1] for i in range(n)) > 0 else -1; q = []
        for i in range(n):  # el neón, metido hacia dentro: solo se ve su resplandor en el muro
            a, b, c = (Vector((*pts[(i + j) % n], 0)) for j in (-1, 0, 1)); d, e = (b - a).normalized(), (c - b).normalized(); f = 0.17 / max(.35, 1 + d.dot(e)) * s; q.append((b.x - (d.y + e.y) * f, b.y + (d.x + e.x) * f))
        obj('n', tubo(q, 0.045), (neon, neon2, neon)[k], (cx, y + 0.46, cz), (math.pi / 2, 0, 0))
    suelo_bloques(34, 20, piedra, 0.0, 1.0, 0.05, 1.0, -7.0); me = cubo_mesh('muro', (1.94, 1, 1.94), 0.04); me.materials.append(pared)
    for i in range(-9, 12):
        for j in range(0, 7): obj('p', me, None, (i * 2.0, 5.2 + 0.7 * rnd.random(), j * 2.0 + 0.6))
    reflejo(cx)
    area((cx - 0.6, 3.6, 2.6), (cx, 9, 2.8), 4.0, 470, A, brillo=False); area((cx + 2.6, 3.4, 3.4), (cx + 3.4, 9, 3.2), 3.0, 330, B, brillo=False)
    area((cx - 3.6, -4.58, 4.6), (cx - 0.6, 0, 2.4), 2.4, 330, A); area((cx + 5.5, -4.2, 3.6), (cx + 1.4, 0, 2.2), 2.6, 420, B); area((cx + 0.5, -3.5, 7.5), (cx, 0, 2.2), 3.0, 420, N)
    camara((0, -10.6, 2.1), (0, 0, 2.1), 35, 10.2, 2.0, dy=0.01)


emblema()
render()
