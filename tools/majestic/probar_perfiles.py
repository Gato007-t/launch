"""Comprueba que lo que pone el launcher llega al juego de verdad (AUDITORIA.md, C).

1. Escribe los perfiles: MAJESTIC_PRUEBA_PERFILES=<raiz> cargo test --release --lib escribe_los_perfiles -- --ignored
   (en launcher/). `todo-primero` y `todo-ultimo` llevan todos los ajustes cambiados.
2. probar_perfiles.py <raiz> <recursos> <juego> <horizon-ctl> [perfil...]

Abre el juego en la carpeta de cada perfil (el juego lee la carpeta desde la que se abre), le hace guardar y compara
clave por clave. Una marca en cada archivo dice si el juego lo ha vuelto a escribir: sin eso no se prueba nada.
"""
import json, os, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
raiz, R, game, ctl = map(os.path.abspath, sys.argv[1:5])
def igual(a,b):
    a,b=str(a).strip('"').lower(),str(b).strip('"').lower()
    try: return abs(float(a)-float(b))<1e-4
    except ValueError: return a==b
def uno(t):
    n,p=t; home=f"{raiz}/{p}"; sock=tempfile.mktemp(prefix="mj-",suffix=".sock",dir="/tmp"); d=f":{300+n}"
    x=subprocess.Popen(["Xvfb",d,"-screen","0","1280x720x24","-nolisten","tcp"],stdout=-3,stderr=-3); time.sleep(1)
    env=dict(os.environ,DISPLAY=d,HORIZON_HOME=home,HORIZON_NO_AUDIO="1",HORIZON_TELEMETRY_URL="off",WAYLAND_DISPLAY="",XDG_RUNTIME_DIR="/tmp")
    def c(*a,t=60):
        r=subprocess.run([ctl,"--socket",sock,*a],env=env,cwd=home,capture_output=True,text=True,timeout=t); return r.stdout or r.stderr
    F=[f for f in ("options.txt","horizon-graphics.txt","horizon-extras.txt") if os.path.exists(home+"/"+f)]
    for f in F: open(home+"/"+f,"a").write("zzMarca:1\n")
    try:
        l=c("launch","--game",game,"--resources",R,"--width","640","--height","360","--no-pause",t=150)
        o=c("options-get"); 
        try: o=json.loads(o)
        except ValueError: return p,["no contesta: "+l[-300:]+o[:300]]
        v={k["key"] if isinstance(k,dict) else k:(k["value"] if isinstance(k,dict) else w) for k,w in ([(k,None) for k in o["options"]] if isinstance(o.get("options"),list) else o.get("options",o).items())}
        v={k:(w.get("value") if isinstance(w,dict) else w) for k,w in v.items()}
        c("options-set","entityDistanceScaling","0.75"); c("options-get"); time.sleep(1); c("quit"); time.sleep(1)
        g=dict(l.strip().split(":",1) for l in open(home+"/horizon-graphics.txt") if ":" in l)
        op=dict(l.strip().split(":",1) for l in open(home+"/options.txt") if ":" in l)
        ex=dict(l.strip().split(":",1) for l in open(home+"/horizon-extras.txt") if ":" in l) if "horizon-extras.txt" in F else {}
        mal=[("sin reescribir",f) for f in F if "zzMarca" in open(home+"/"+f).read()]
        for k,q in json.load(open(f"{raiz}/{p}.json")).items():
            z,k2=k.split(".",1)
            if z=="g" and not igual(g.get(k2),q): mal.append((k,q,g.get(k2)))
            if z=="e" and not igual(ex.get(k2),q): mal.append((k,q,ex.get(k2)))
            if z=="o" and not (igual(op.get(k2),q) or igual(v.get(k2),q)): mal.append((k,q,op.get(k2),v.get(k2)))
        return p,mal
    finally:
        x.kill()
ps=sys.argv[5:] or sorted(f[:-5] for f in os.listdir(raiz) if f.endswith(".json"))
with ThreadPoolExecutor(2) as e:
    for p,m in e.map(uno,enumerate(ps)): print(p,"BIEN" if not m else m,flush=True)
