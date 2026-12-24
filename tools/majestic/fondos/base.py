"""Lo común de los fondos en 3D de Majestic Launcher: materiales, luces, cámara y render.

Uso de cada guion: <guion>.py <escena> <ancho> <muestras> <salida.npy>
Materiales sin color y tres grupos de luz en los canales: R = acento principal, G = acento secundario,
B = luz neutra. tinte.py los convierte en cualquier paleta.
"""
import math, random, sys
import bpy, numpy as np
from mathutils import Vector, noise

nombre, ancho, muestras, salida = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
A, B, N = (1, 0, 0), (0, 1, 0), (0, 0, 1)
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.render.engine = 'CYCLES'
sc.cycles.device = 'CPU'
sc.cycles.samples = muestras
sc.cycles.use_denoising = True
sc.cycles.denoiser = 'OPENIMAGEDENOISE'
sc.cycles.max_bounces = 8
sc.cycles.caustics_reflective = sc.cycles.caustics_refractive = False
sc.render.resolution_x, sc.render.resolution_y = ancho, ancho * 10 // 16
sc.view_settings.view_transform = 'Raw'
sc.render.image_settings.file_format = 'OPEN_EXR'
sc.render.image_settings.color_depth = '32'
w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True
w.node_tree.nodes['Background'].inputs[0].default_value = (0.0, 0.0, 0.004, 1)
rnd = random.Random(7)


def mat(name, base=0.05, metal=0.0, rough=0.4, emit=None, power=0, trans=0.0, ior=1.45, coat=0.0):
    m = bpy.data.materials.new(name); m.use_nodes = True
    p = m.node_tree.nodes['Principled BSDF']
    p.inputs['Base Color'].default_value = (base, base, base, 1)
    p.inputs['Metallic'].default_value = metal
    p.inputs['Roughness'].default_value = rough
    p.inputs['Transmission Weight'].default_value = trans
    p.inputs['IOR'].default_value = ior
    p.inputs['Coat Weight'].default_value = coat
    if emit:
        p.inputs['Emission Color'].default_value = (*emit, 1)
        p.inputs['Emission Strength'].default_value = power
    return m


def obj(name, mesh, m, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), bevel=0.0):
    o = bpy.data.objects.new(name, mesh); sc.collection.objects.link(o)
    o.location, o.rotation_euler, o.scale = loc, rot, scale
    if m and not mesh.materials: mesh.materials.append(m)
    if bevel:
        b = o.modifiers.new('b', 'BEVEL'); b.width = bevel; b.segments = 2
    return o


def cubo_mesh(name='cubo', s=(1, 1, 1), bevel=0.04):
    import bmesh
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts: v.co = Vector((v.co.x * s[0], v.co.y * s[1], v.co.z * s[2]))
    if bevel: bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=2, affect='EDGES', profile=0.5)
    me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free(); return me


def poli(pts, prof, bevel=0.0, name='poli'):
    """Un polígono plano (x, z) con grosor `prof` hacia el fondo (+y)."""
    c = bpy.data.curves.new(name, 'CURVE'); c.dimensions = '2D'; c.fill_mode = 'BOTH'
    s = c.splines.new('POLY'); s.points.add(len(pts) - 1)
    for p, (x, z) in zip(s.points, pts): p.co = (x, z, 0, 1)
    s.use_cyclic_u = True; c.extrude = prof / 2; c.bevel_depth = bevel; c.bevel_resolution = 1
    return c


def tubo(pts, r, name='tubo'):
    c = bpy.data.curves.new(name, 'CURVE'); c.dimensions = '3D'
    s = c.splines.new('POLY'); s.points.add(len(pts) - 1)
    for p, (x, z) in zip(s.points, pts): p.co = (x, z, 0, 1)
    s.use_cyclic_u = True; c.bevel_depth = r; c.bevel_resolution = 2; return c


def area(loc, mira, size, power, color, size_y=None, visible=False, brillo=True):
    l = bpy.data.lights.new('l', 'AREA'); l.energy = power; l.color = color; l.size = size
    if size_y: l.shape = 'RECTANGLE'; l.size_y = size_y
    o = bpy.data.objects.new('l', l); sc.collection.objects.link(o); o.location = loc
    o.rotation_euler = (Vector(mira) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler()
    o.visible_camera = visible; o.visible_glossy = brillo; return o


def camara(loc, mira, lente=50, foco=None, f=2.8, dx=0.0, dy=0.0):
    c = bpy.data.cameras.new('c'); c.lens = lente; c.shift_x, c.shift_y = dx, dy
    o = bpy.data.objects.new('c', c); sc.collection.objects.link(o); o.location = loc
    o.rotation_euler = (Vector(mira) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler(); sc.camera = o
    if foco: c.dof.use_dof = True; c.dof.focus_distance = foco; c.dof.aperture_fstop = f
    return o


ANCHO_M = 255.0
PIEZAS = [
    [(1, 0), (1, 156), (39, 128), (39, 59), (127, 117), (161, 95)],
    [(256, 0), (132, 71), (166, 92), (217, 59), (218, 128), (255, 156)],
    [(57, 91), (57, 117), (127, 164), (199, 117), (199, 91), (127, 137)],
]


def m_pts(pieza, esc):
    return [((x - 128) / ANCHO_M * esc, (82 - y) / ANCHO_M * esc) for x, y in pieza]


def suelo_bloques(nx, ny, m, z=0.0, paso=1.0, amp=0.08, x0=0.0, y0=0.0, hueco=0.03):
    me = cubo_mesh('suelo', (paso - hueco, paso - hueco, 1), 0.025); me.materials.append(m)
    for i in range(nx):
        for j in range(ny):
            h = amp * noise.noise(Vector((i * 0.37, j * 0.41, 3.1))) + amp * 0.6 * rnd.random()
            obj('s', me, None, (x0 + (i - nx / 2) * paso, y0 + j * paso, z - 0.5 + h))


def render():
    """Escribe <salida>.exr y su copia en numpy (alto, ancho, 3 canales de luz)."""
    sc.render.filepath = salida.replace('.npy', '.exr')
    bpy.ops.render.render(write_still=True)
    x = leer(sc.render.filepath)
    np.save(salida, x)
    print('hecho', nombre, x.shape[1], x.shape[0])


def leer(ruta):
    im = bpy.data.images.load(ruta); im.colorspace_settings.name = 'Non-Color'
    W, H = im.size; px = np.empty(W * H * 4, np.float32); im.pixels.foreach_get(px)
    return px.reshape(H, W, 4)[::-1, :, :3].astype(np.float32)
