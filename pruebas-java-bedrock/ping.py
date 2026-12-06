#!/usr/bin/env python3
"""Pings del servidor de pruebas, sin entrar a jugar.

  python3 ping.py java 127.0.0.1 25565      -> lo que enseña la lista de servidores de Java (versión, jugadores, MOTD)
  python3 ping.py bedrock 127.0.0.1 19132   -> lo que contesta Geyser a un cliente de Bedrock (RakNet «unconnected ping»)

Escribe una línea JSON con lo que contestó y sale con 0 si contestó, 1 si no.
"""
import json
import os
import socket
import struct
import sys
import time


def varint(n):
    out = b""
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out += bytes([b | 0x80])
        else:
            return out + bytes([b])


def read_varint(sock):
    n = shift = 0
    while True:
        b = sock.recv(1)
        if not b:
            raise EOFError("cerrado")
        n |= (b[0] & 0x7F) << shift
        if not b[0] & 0x80:
            return n
        shift += 7


def recv_exact(sock, n):
    data = b""
    while len(data) < n:
        chunk = sock.recv(n - len(data))
        if not chunk:
            raise EOFError("cerrado")
        data += chunk
    return data


def java(host, port):
    with socket.create_connection((host, port), timeout=10) as s:
        h = host.encode()
        # handshake: protocolo -1 (solo estado), dirección, puerto, siguiente estado 1 (status)
        hs = varint(0) + varint(-1 & 0xFFFFFFFF) + varint(len(h)) + h + struct.pack(">H", port) + varint(1)
        s.sendall(varint(len(hs)) + hs)
        s.sendall(varint(1) + varint(0))
        read_varint(s)  # largo del paquete
        read_varint(s)  # id
        n = read_varint(s)
        status = json.loads(recv_exact(s, n).decode("utf-8"))
    desc = status.get("description")
    if isinstance(desc, dict):
        desc = desc.get("text", "") + "".join(x.get("text", "") for x in desc.get("extra", []) if isinstance(x, dict))
    return {"version": status.get("version", {}).get("name"), "protocolo": status.get("version", {}).get("protocol"),
            "jugadores": status.get("players", {}).get("online"), "maximo": status.get("players", {}).get("max"), "motd": desc}


MAGIC = bytes.fromhex("00ffff00fefefefefdfdfdfd12345678")


def bedrock(host, port):
    ping = b"\x01" + struct.pack(">q", int(time.time() * 1000)) + MAGIC + struct.pack(">q", int.from_bytes(os.urandom(8), "big") >> 1)
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
        s.settimeout(5)
        for _ in range(5):
            s.sendto(ping, (host, port))
            try:
                data, _ = s.recvfrom(2048)
            except socket.timeout:
                continue
            if data[:1] == b"\x1c":
                # 0x1c, tiempo (8), guid del servidor (8), magic (16), largo (2), «MCPE;motd;protocolo;versión;jugadores;máximo;…»
                n = struct.unpack(">H", data[33:35])[0]
                parts = data[35:35 + n].decode("utf-8", "replace").split(";")
                return {"edicion": parts[0], "motd": parts[1] if len(parts) > 1 else "", "protocolo": parts[2] if len(parts) > 2 else "",
                        "version": parts[3] if len(parts) > 3 else "", "jugadores": parts[4] if len(parts) > 4 else "",
                        "maximo": parts[5] if len(parts) > 5 else ""}
    raise TimeoutError("Geyser no contestó al ping de Bedrock")


def main():
    kind, host, port = sys.argv[1], sys.argv[2], int(sys.argv[3])
    try:
        r = java(host, port) if kind == "java" else bedrock(host, port)
        print(json.dumps({"ok": True, **r}, ensure_ascii=False))
        return 0
    except Exception as e:  # noqa: BLE001 - es un informe
        print(json.dumps({"ok": False, "error": f"{type(e).__name__}: {e}"}, ensure_ascii=False))
        return 1


if __name__ == "__main__":
    sys.exit(main())
