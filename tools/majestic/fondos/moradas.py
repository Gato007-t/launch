"""Las escenas de Majestic en su tema morado: moradas.py <escena> <ancho> <muestras> <salida.npy>"""
import morado
from morado import *
from morado import noise


def remolino(ancho, alto, semilla=5):
    """El dibujo del portal con la cuenta del propio juego (dos remolinos cruzados), a 16 píxeles por bloque y sin repetirse como un azulejo."""
    W_, H_ = ancho * 16, alto * 16; r = random.Random(semilla); y, x = np.mgrid[0:H_, 0:W_].astype(float) + .5; f = np.zeros((H_, W_)); pw = np.zeros((H_, W_)) + 1e-6
    centros = []
    for _ in range(4000):
        q = (r.uniform(3, W_ - 3), r.uniform(3, H_ - 3))
        if all(math.hypot(q[0] - a, q[1] - b) > 15 for a, b, *_ in centros): centros.append((*q, r.uniform(12, 19), r.choice((-1, 1)), r.uniform(0, 6.28)))
    for cx, cy, R, s, fase in centros:
        dx, dy = (x - cx) / R, (y - cy) / R; d = np.sqrt(dx * dx + dy * dy); v = ((np.sin(np.arctan2(dy, dx) * s + fase - d * 9.5) + 1) / 2) ** 1.6 / (d * d * .8 + 1) * 1.15; p = np.exp(-d * d * 3); f += v * p; pw += p
    f = f / pw + (np.random.default_rng(3).random((H_, W_)) - .5) * .16; f = np.clip(f, 0, 1)
    nube = np.array([[noise.fractal(Vector((i / 21., j / 21., 4.2)), 1., 2., 3) for i in range(W_)] for j in range(H_)]); nube = np.clip(.5 + nube * .95, 0, 1); f = np.clip(f * (.30 + 1.0 * nube) + .20 * (nube - .35), 0, 1)
    borde = np.minimum(np.minimum(x, W_ - x), np.minimum(y, H_ - y)); f = np.clip(f + np.clip(1 - borde / 7, 0, 1) * .22, 0, 1); f = np.round(f * 12) / 12
    im = bpy.data.images.new('remolino', W_, H_, alpha=False, float_buffer=True); im.colorspace_settings.name = 'Non-Color'; px = np.ones((H_, W_, 4), np.float32); px[..., 0] = .13 + 1.45 * f ** 1.25; px[..., 1] = .10 + .06 * f; px[..., 2] = .75 * f ** 2.6; im.pixels.foreach_set(px[::-1].ravel()); im.update(); return im


def portal():
    """El portal del Nether: marco de obsidiana, remolino del juego y Steve a contraluz."""
    X, P, AN, AL = 2, 5, 4, 5; cx = X + 1 + AN / 2; m = Bloques()
    GRIS.update(obsidian=.105, crying_obsidian=.09, polished_deepslate=.075, blackstone=.075); RUG.update(obsidian=.30, crying_obsidian=.3, polished_deepslate=.34, blackstone=.42); DIBUJO.update(obsidian=.20, crying_obsidian=.35, polished_deepslate=.10, blackstone=.18)
    Z = 1  # el portal se apoya en el rellano, a un bloque del suelo
    for x in range(X, X + AN + 2):
        for h in range(AL + 2):
            if x in (X, X + AN + 1) or h in (0, AL + 1): m.p(x, P, Z + h - 1, 'obsidian')
    m.arma(holgura=.03, canto=.05, vaiven=.02)
    # el remolino, por detrás del canto del marco
    mt = bpy.data.materials.new('remolino'); mt.use_nodes = True; nt = mt.node_tree; p = nt.nodes['Principled BSDF']; t = nt.nodes.new('ShaderNodeTexImage'); t.image = remolino(AN, AL); t.interpolation = 'Closest'; nt.links.new(t.outputs[0], p.inputs['Emission Color']); p.inputs['Emission Strength'].default_value = 1.25; p.inputs['Base Color'].default_value = (.01, .01, .01, 1); p.inputs['Roughness'].default_value = .6
    me = bpy.data.meshes.new('remolino'); me.from_pydata([(X + 1, P + .5, Z), (X + 1 + AN, P + .5, Z), (X + 1 + AN, P + .5, Z + AL), (X + 1, P + .5, Z + AL)], [], [(0, 1, 2, 3)]); me.uv_layers.new().data.foreach_set('uv', (0, 0, 1, 0, 1, 1, 0, 1)); me.materials.append(mt); pon(me, (0, 0, 0))
    # escalinata limpia de medio bloque, como las losas del juego
    esc = liso(.075, .34, 0, .3)
    for k, (d, sal) in enumerate(((2.6, 1.5), (1.3, .6))):
        for i in range(int(AN + 2 + 2 * sal + .5)):
            q = bpy.data.meshes.get('losa') or _losa(esc); pon(q, (cx - (AN + 2 + 2 * sal) / 2 + i + .5, P - d + 1.3, .25 + .5 * k), esc=(1, 1, 1))
    for x in range(X - 1, X + AN + 3):
        for y in (P, P + 1): pon(cubo(esc, esc, .03, .03), (x + .5, y + .5, -.02 if X <= x <= X + AN + 1 and y == P else .48))
    # bloques sueltos alrededor del marco, y los que se van volando
    r = random.Random(8); bl = [cubo(mat(n, preparada('block/' + n), GRIS[n], DIBUJO[n], RUG[n], 0, .25, **({'luz_': .55, 'claro': .15, 'fondo_': 0} if n == 'crying_obsidian' else {})), mat(n, preparada('block/' + n), GRIS[n], DIBUJO[n], RUG[n], 0, .25, **({'luz_': .55, 'claro': .15, 'fondo_': 0} if n == 'crying_obsidian' else {})), .03, .05) for n in ('obsidian', 'blackstone', 'obsidian', 'blackstone')]
    for i in range(-3, AN + 5):
        for j in range(-1, AL + 5):
            fu = max(-i, i - AN - 1, 0) if not 0 <= i <= AN + 1 else 0; ar = max(j - AL - 1, 0) if j > AL + 1 else 0
            if j < 1 or (fu == 0 and ar == 0): continue
            d = max(fu, ar)
            if r.random() < (.36, .36, .62, .82, .9)[min(d, 4)]: continue
            w_ = max(0, d - .6); pon(r.choice(bl), (X + i + .5 + w_ * .34 * r.uniform(-1, 1), P + .7 + r.uniform(-.25, .35) - w_ * r.uniform(0, 1.0), Z + j - .5 + w_ * .3 * r.uniform(-1, 1)), tuple(w_ * .26 * r.uniform(-1, 1) for _ in range(3)))
    for _ in range(46):
        a, d = r.uniform(.15, math.pi - .1), r.uniform(4.6, 9.5); x, z = cx + math.cos(a) * d, 3.4 + math.sin(a) * d * .8 - r.uniform(0, 2.6); e = r.uniform(.10, .46)
        if z > .8 and not (X - .4 < x < X + AN + 2.4 and z < Z + AL + 1.6): pon(r.choice(bl), (x, P + r.uniform(-3, 1.4), z), [r.uniform(0, 3) for _ in range(3)], (e, e, e))
    suelo(-20, 26, -10, 16, base=.035, rugoso=.13, amp=.045)
    sx, sy, sz = cx - .75, P - .62, 1.0
    ms = entidad('player#main', tex_entidad(STEVE), (sx, sy, sz), 128, {'right_arm': (-.50, 0, .10), 'left_arm': (.18, 0, -.06), 'right_leg': (.20, 0, 0), 'left_leg': (-.20, 0, 0), 'head': (-.16, .35, 0)}, .9375, base=.05); en_mano(ms, 'diamond_sword', brillo=2.2, claro=.7)
    area((cx, P + .2, Z + AL / 2), (cx, -10, .4), AN - .3, 760, A, AL - .3, reflejo=True); area((cx + 9, -3, 8), (cx + 1, 5, 4), 5, 1700, B, reflejo=True); area((-8, -2, 7), (cx - 4, 6, 4), 5, 1500, B, reflejo=True); area((1, -9, 9), (3, 5, 4), 7, 900, N, reflejo=True)
    area((sx - 2.4, sy - 3.2, 2.8), (sx, sy, 1.9), .9, 42, (.15, .6, .4)); area((sx + 2.4, sy + .1, 2.6), (sx, sy, 1.9), .5, 90, (1, .2, .1))
    camara((.35, -10.4, 1.35), (.35, 2, 1.35), 34, 14.4, 6, dy=.082); q = random.Random(3)
    for _ in range(34): u = q.random() ** 1.8; sprite(f'generic_{q.randrange(3, 8)}', (cx + q.gauss(0, 1.5), P - .3 - u * 4.6, max(1.2, 3.6 + q.gauss(0, 1.4) - u * 1.2)), q.uniform(.04, .085), 4)
    render(12, 44)


def _losa(mt):
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1); bmesh.ops.scale(bm, vec=(.985, 1.3, .5), verts=bm.verts); bmesh.ops.bevel(bm, geom=list(bm.edges), offset=.03, segments=2, affect='EDGES', profile=.5); me = bpy.data.meshes.new('losa'); bm.to_mesh(me); bm.free(); me.materials.append(mt); return me


OJOS = {'zombie/zombie': [(x, 4) for x in (1, 2, 5, 6)], 'zombie/husk': [(x, 4) for x in (1, 2, 5, 6)], 'skeleton/skeleton': [(x, 4) for x in (1, 2, 5, 6)], 'creeper/creeper': [(x, y) for x in (1, 2, 5, 6) for y in (2, 3)]}


def ojos(t):
    """Una máscara con solo los píxeles de los ojos de ese mob, en su sitio de la textura."""
    r = f'{mc.CACHE}/ojos-{t.replace("/", "-")}.png'; im = Image.new('RGBA', Image.open(tex_entidad(t)).size, (0, 0, 0, 255))
    for x, y in OJOS[t]: im.putpixel((8 + x, 8 + y), (255, 255, 255, 255))
    im.save(r); return r


def mob(capa, t, loc, giro, pose=None, escala=1., base=.13, ojo=13, **k):
    ms = entidad(capa, tex_entidad(t), loc, giro, pose, escala, mascara=ojos(t), brillo=ojo, base=base, claro=.55, **k)
    c_ = ms['head'] @ Vector((0, -4 / 16, -.42)); luz(tuple(c_), A, 3, .02); return ms


def combate():
    """Steve contra los mobs, de noche: ellos de frente, saliendo de la bruma con los ojos encendidos."""
    r = random.Random(5); m = Bloques(); GRIS.update(dark_oak_log=.05, dark_oak_leaves=.05); DIBUJO.update(dark_oak_log=.5, dark_oak_leaves=.6); RUG.update(dark_oak_leaves=.6)
    # troncos como siluetas contra la bruma, y las copas por arriba
    for x, p, g in ((-11, 7, 1), (-5, 13, 1), (11, 6, 1), (12, 11, 1), (2, 18, 1), (7, 14, 1), (-11, 11, 1), (-7, 19, 1), (11, 19, 1), (4, 24, 1), (-2, 26, 1), (17, 17, 1), (-15, 18, 1), (8, 28, 1)):
        al = r.randrange(7, 10)
        for a in range(g + 1):
            for b in range(g + 1):
                for h in range(al): m.p(x + a, p + b, h, 'dark_oak_log[axis=y]')
        for dx in range(-3, 5):
            for dp in range(-3, 5):
                for dh in range(3):
                    d = max(abs(dx - .5), abs(dp - .5)) + dh * .8
                    if d < 3.2 or (d < 3.9 and r.random() < .5): m.b.setdefault((x + dx, al - 1 + dh, -(p + dp) - 1), 'dark_oak_leaves')
    m.arma()
    # el suelo: bloques limpios; plano donde se pelea y en terrazas hacia los lados y el fondo
    mt = liso(.026, .20, 0, .7); q = cubo(mt, mt, .03, .035)
    for x in range(-22, 28):
        for y in range(-8, 34):
            lej = max(0, (abs(x - 3) - 8.5) / 4, (y - 9) / 9); z = math.floor(max(0, lej * 1.1 + .9 * noise.noise(Vector((x * .19, y * .19, 1.7))) * min(1, lej * 2))); pon(q, (x + .5, y + .5, z - .5 + .03 * r.uniform(-1, 1)))
            if z: pon(q, (x + .5, y + .5, z - 1.5))
    # Steve, en pleno salto, a punto de dar el golpe
    H = (3.35, .35, .42); G = -58; po = {'right_arm': (-2.05, -.15, .12), 'left_arm': (.50, 0, -.45), 'right_leg': (-.70, 0, .04), 'left_leg': (.80, 0, -.04), 'head': (.10, -.10, 0)}
    e = .9375; ms = entidad('player#main', tex_entidad(STEVE), H, G, po, e, base=.17)
    for pz in ('helmet', 'chestplate', 'leggings', 'boots'):
        a, l = con_trim('netherite', 'coast', 'amethyst', pz == 'leggings'); entidad(f'player#{pz}', a, H, G, po, e, mascara=l, brillo=1.6, rugoso=.3, metal=.6, base=.075, claro=.35)
    en_mano(ms, 'diamond_sword', brillo=2.8, claro=.8); pu = ms['right_arm'] @ Vector((0, .75, -.75)); luz(tuple(pu), (.9, .1, .4), 40, .02)
    zb = {'right_arm': (-1.50, -.06, .05), 'left_arm': (-1.36, .08, -.05), 'right_leg': (.45, 0, 0), 'left_leg': (-.45, 0, 0), 'head': (.05, 0, 0)}; cr = {'right_hind_leg': (.4, 0, 0), 'left_front_leg': (.4, 0, 0), 'left_hind_leg': (-.4, 0, 0), 'right_front_leg': (-.4, 0, 0)}; ar = {'right_arm': (-1.57, -.1, 0), 'left_arm': (-1.57, .5, 0)}; bow = lambda q: en_mano(q, 'bow', rugoso=.6, metal=0, base=.12)
    mob('zombie#main', 'zombie/zombie', (1.35, 1.25, 0), 40, {**zb, 'head': (-.14, -.1, -.06)}, base=.16); mob('creeper#main', 'creeper/creeper', (-1.15, 2.7, 0), 26, cr, base=.18); bow(mob('skeleton#main', 'skeleton/skeleton', (-2.6, 4.2, 0), 34, ar, base=.2))
    mob('zombie#main', 'zombie/husk', (4.75, 6.2, 0), -12, zb, 1.0625, base=.17); mob('creeper#main', 'creeper/creeper', (5.75, 2.6, 0), -34, cr, base=.18); bow(mob('skeleton#main', 'skeleton/skeleton', (6.6, 5.4, 0), -30, ar, base=.2))
    sp = {'head': (-.22, 0, 0), 'right_front_leg': (0, 0, .45), 'left_front_leg': (0, 0, -.45)}; L_ = (-.55, .75, 0); entidad('spider#main', tex_entidad('spider/spider'), L_, 34, sp, base=.13); entidad('spider#main', tex_entidad('spider/spider_eyes'), L_, 34, sp, 1.004, brillo=12, claro=.5); luz((L_[0] + .72, L_[1] - .98, .75), A, 5, .02)
    for loc, g in (((2.75, 5.2, 0), 2),):
        a = {'right_arm': (.05, 0, .06), 'left_arm': (-.05, 0, -.06)}; entidad('enderman#main', tex_entidad('enderman/enderman'), loc, g, a, base=.05); entidad('enderman#main', tex_entidad('enderman/enderman_eyes'), loc, g, a, 1.003, brillo=16, claro=.6)
    for x, y, t, g in ((.2, 9.5, 'zombie', 6), (3.0, 10.4, 'zombie', -4), (5.4, 10, 'husk', -14), (-2.2, 10.5, 'husk', 12), (-4.6, 12.5, 'zombie', 14), (-5.0, 6.8, 'husk', 24), (1.4, 14.5, 'husk', 0), (9.8, 12, 'zombie', -24)): mob('zombie#main', 'zombie/' + t, (x, y, 0), g, zb, base=.14)
    # contraluz fuerte por detrás, índigo por los lados y, de frente, violeta suave para leer las caras
    area((2.2, 12, 6.5), (2.0, 1, .8), 5, 3000, A); area((-6, 4.0, 4.6), (.2, .8, 1), 2.4, 900, B); area((10, 3, 4.6), (3.6, 1, 1), 2.4, 1100, B); area((1.6, -6.4, 4.6), (1.0, 2.4, 1.2), 2.2, 620, (.42, .28, .34)); area((-5, -4, 5), (-2, 4, 1.2), 2, 330, (.35, .6, .15)); area((1.3, -3.2, 2.6), (3.2, .3, 1.7), .8, 80, (.35, .15, .55)); area((2.6, -2.2, 2.4), (1.35, 1.2, 1.2), .7, 70, (.40, .15, .50)); area((-.2, -3, 2.2), (-.5, .8, .5), .7, 46, (.45, .2, .4))
    camara((1.3, -5.7, 1.15), (1.3, 6, 1.5), 30, 6.6, 6, dy=.035); pa = random.Random(4)
    for x0, y0 in ((2.75, 5.2),):
        for _ in range(16): sprite(f'generic_{pa.randrange(3, 8)}', (x0 + pa.gauss(0, .6), y0 + pa.gauss(0, .5) - .3, pa.uniform(.2, 3.1)), .08, 5)
    render(8, 42)


CONJUNTOS = [('netherite', 'ward'), ('diamond', 'flow'), ('gold', 'silence'), ('iron', 'spire'), ('netherite', 'bolt'), ('diamond', 'eye'), ('netherite', 'wayfinder'), ('netherite', 'rib'), ('iron', 'vex'), ('netherite', 'host')]


def armaduras():
    """El salón de las armaduras: cada una con su molde (trim) encendido, y el suelo como un espejo."""
    m = Bloques(); L, W = 19, 5; GRIS.update(chiseled_deepslate=.050, polished_deepslate=.030, deepslate_bricks=.028); DIBUJO.update(chiseled_deepslate=.8, deepslate_bricks=.25, polished_deepslate=.15); RUG.update(chiseled_deepslate=.3)
    for p in range(-8, L + 1):
        for s in (-1, 1):
            t = p % 3
            for h in range(0, 9):
                if t == 0: m.p(s * W, p, h, 'chiseled_deepslate' if h in (0, 6) else 'polished_deepslate')
                if not (t in (1, 2) and 3 <= h <= 7): m.p(s * (W + 1), p, h, 'polished_deepslate')
            if t == 0:
                for k, h in ((W - 1, 8), (W - 2, 9), (W - 3, 10)): m.p(s * k, p, h, 'polished_deepslate'); m.p(s * k, p, h + 1, 'polished_deepslate')
                m.p(s * W, p, 9, 'polished_deepslate')
            if t == 1: m.p(s * 4, p, 0, 'chiseled_deepslate')
        if p % 3 == 0: [m.p(x, p, 11, 'polished_deepslate') for x in (-1, 0, 1)]
        for x in range(-W - 1, W + 2): m.p(x, p, 12, 'deepslate_bricks')
    for x in range(-W - 1, W + 2):
        for h in range(0, 12):
            if not (abs(x) <= 2 and 2 <= h <= 8 and not (abs(x) == 2 and h == 8)): m.p(x, L, h, 'polished_deepslate')
    for x in range(-3, 4):
        for p in range(L - 5, L): m.p(x, p, 0, 'polished_deepslate')
        m.p(x, L - 6, 0, 'polished_deepslate_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]')
    m.p(0, L - 3, 1, 'chiseled_deepslate'); m.arma(vaiven=.008); suelo(-W, W + 1, -9, L - 5, amp=.03, rugoso=.13)
    # las ventanas: luz violeta lisa detrás de los huecos
    q = random.Random(2)
    def vidriera(o, ux, n, fz, tono):  # un cristal por bloque, con su rendija
        for i in range(n):
            for h in range(2, 9):
                a_ = o + ux * (i + .04) + Vector((0, 0, h + .04)); u = ux * .92; v = Vector((0, 0, .92)); me = bpy.data.meshes.new('v'); me.from_pydata([a_, a_ + u, a_ + u + v, a_ + v], [], [(0, 1, 2, 3)]); me.materials.append(liso(.02, .3, luz_=round(fz * (.55 + .09 * h) * q.choice((.75, .9, 1, 1.15)), 2), tono=tono)); pon(me, (0, 0, 0))
    vidriera(Vector((-2, L + .5, 0)), Vector((1, 0, 0)), 5, .85, (1, 0, .10))
    for s_ in (-1, 1): vidriera(Vector((s_ * (W + 1.5) + .5, -8, 0)), Vector((0, 1, 0)), L + 8, .5, (.6, .5, 0))
    for z in (4, 7): farol(0, z * 3 - 9, 6, 5, 90)
    k = 0; quita = ('right_arm', 'left_arm'); so = tex_entidad('armorstand/armorstand')
    for p in range(0, L - 6):
        if p % 3 != 1: continue
        for s in (1, -1):
            a = CONJUNTOS[k % len(CONJUNTOS)]; k += 1; loc = (s * 4 + .5, p + .5, 1); g = 58 if s < 0 else -58; entidad('armor_stand#main', so, loc, g, quita=quita); armadura('armor_stand', a[0], loc, g, None, a[1], 'amethyst', brillo=2.1, base={'netherite': .085, 'diamond': .26, 'iron': .34, 'gold': .22}[a[0]], tono=A if k % 4 in (1, 2) else (.35, 1, 0), claro=.55)
            area((s * 1.6 + .5, p - 1.6, 4.6), (loc[0], loc[1], 2), .7, 170, (.45, .16, .34), reflejo=True); luz((s * 5.0 + .5, p + .5, 3.8), A if s > 0 else B, 70, .02)
    loc = (.5, L - 2.5, 2); entidad('armor_stand#main', so, loc, 0, quita=quita); armadura('armor_stand', 'netherite', loc, 0, None, 'spire', 'amethyst', brillo=5, base=.05, claro=.8)
    area((.5, L + .8, 6), (.5, 0, 1), 4.6, 900, A, 6); area((.5, L - 7, 7), (.5, L - 2.5, 3), 1, 240, N); area((-3, -7, 7), (2, 4, 1), 4, 200, B)
    camara((-.55, -3.9, 1.7), (2.0, 8, 1.95), 27, 8.0, 9, dy=.05); polvo(36, ((-4, 5), (0, 16), (.5, 7)), 4, (.02, .05)); render(9, 44)


if __name__ == '__main__': globals()[nombre]()
