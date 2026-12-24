"""Convierte los tres canales de luz de un fondo en una paleta: tinte.py <fondo.npy> <paleta> <salida>."""
import sys, numpy as np, cv2
def lin(h): c = np.array([int(h[i:i+2], 16) / 255 for i in (0, 2, 4)]); return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
PAL = {  # acento, segundo acento, luz neutra, negro de fondo
    'violeta': ('9d1bff', '3a16ff', 'b9a6ff', '07040d'), 'oro': ('ffab1f', 'c2440a', 'ffe3b8', '0a0705'),
    'hielo': ('16c4ff', '1440ff', 'b8dcff', '03080f'), 'brasa': ('ff3b12', 'c20038', 'ffc4b0', '0d0405'),
    'esmeralda': ('12e58a', '008f8a', 'b8ffe2', '030b08'), 'plata': ('eef0ff', '8f97b5', 'ffffff', '08080a')}
def tinte(x, pal, exp=1.0, bloom=0.35):
    a, b, n, k = (lin(c) for c in PAL[pal])
    # Igual de luminoso en todas las paletas.
    Y = np.array([.2126, .7152, .0722])
    a, b, n = (c / max(c @ Y, 1e-4) ** 0.62 * t for c, t in ((a, .42), (b, .36), (n, .5)))
    y = x[..., :1] * a + x[..., 1:2] * b + x[..., 2:3] * n
    y = np.maximum(y, 0) * exp
    s = x.shape[1] / 1280
    luz = np.minimum(y, 6).astype(np.float32); H, W = luz.shape[:2]; g = 0
    for r, d, p in ((6, 1, .45), (26, 4, .32), (90, 12, .23)):  # los halos anchos, sobre una copia reducida
        q = cv2.resize(luz, (W // d, H // d), interpolation=cv2.INTER_AREA) if d > 1 else luz
        g = g + cv2.resize(cv2.GaussianBlur(q, (0, 0), r * s / d), (W, H), interpolation=cv2.INTER_CUBIC) * p
    y = y * (1 - bloom * .5) + g * bloom
    m = y.max(-1, keepdims=True)  # lo muy brillante se va a blanco, como en una cámara
    y = y + np.maximum(m - 1.1, 0) * .16
    y = y * (1 + y / 9) / (1 + y)
    y = y * 1.12 + k * .9
    y = np.clip(y, 0, 1)
    return np.where(y <= .0031308, y * 12.92, 1.055 * y ** (1 / 2.4) - .055)
if __name__ == '__main__':
    x = np.load(sys.argv[1]); y = tinte(x, sys.argv[2])
    r = np.random.default_rng(1).normal(0, .0035, y.shape[:2])[..., None]
    cv2.imwrite(sys.argv[3], (np.clip(y + r, 0, 1)[..., ::-1] * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 92])
