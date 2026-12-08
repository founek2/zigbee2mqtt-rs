#!/usr/bin/env python3
"""Talk to a running zigbee2mqtt(-rs) instance over its frontend WebSocket (`/api`).

Standard library only. The instance is given by --url or $Z2M_URL (http://host:port, ws://host:port
or with /api); a frontend auth token by --token or $Z2M_TOKEN.

  z2m.py devices [QUERY]                      list devices (filter by name / IEEE / model / vendor)
  z2m.py device NAME [--exposes]              one device: info, endpoints, binds, reportings, state
  z2m.py state NAME                           the device's published state
  z2m.py snapshot [-o FILE]                   every retained topic sent on connect, as JSON
  z2m.py watch [-t TEXT]... [-s SECONDS]      live messages (bridge/logging included)
  z2m.py send TOPIC JSON [-t TEXT]... [-s N]  publish (e.g. '<device>/set'), then watch
  z2m.py request NAME [JSON] [-s N]           bridge/request/NAME, print the matching response

The WebSocket carries topics without the base topic ('bridge/devices', '<friendly name>',
'<friendly name>/availability'). bridge/logging carries the lines at advanced.log_level and above;
debug lines (each received Zigbee frame) only with advanced.log_debug_to_mqtt_frontend: true,
otherwise they are only in the container log.
"""

import argparse
import base64
import json
import os
import socket
import struct
import sys
import time
import urllib.parse

QUIET = 1.0  # seconds without a message that end the burst of retained topics after connecting


class Socket:
    """A minimal WebSocket client: text frames, ping / close handling, no extensions."""

    def __init__(self, url, token=None, timeout=QUIET):
        u = urllib.parse.urlparse(url if "://" in url else "ws://" + url)
        host, port = u.hostname, u.port or (443 if u.scheme in ("https", "wss") else 80)
        if u.scheme in ("https", "wss"):
            sys.exit("TLS (https / wss) is not supported by this helper")
        path = u.path.rstrip("/")
        if not path.endswith("/api"):
            path += "/api"
        if token:
            path += "?" + urllib.parse.urlencode({"token": token})
        self.sock = socket.create_connection((host, port), timeout=10)
        key = base64.b64encode(os.urandom(16)).decode()
        self.sock.sendall(
            (
                f"GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUpgrade: websocket\r\n"
                f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
            ).encode()
        )
        head = b""
        while b"\r\n\r\n" not in head:
            chunk = self.sock.recv(4096)
            if not chunk:
                sys.exit("connection closed during the WebSocket handshake")
            head += chunk
        head, self.buf = head.split(b"\r\n\r\n", 1)
        status = head.split(b"\r\n", 1)[0].decode(errors="replace")
        if " 101 " not in status:
            sys.exit(f"WebSocket handshake failed: {status} (wrong URL or missing --token?)")
        self.sock.settimeout(timeout)

    def _read(self, n):
        while len(self.buf) < n:
            chunk = self.sock.recv(65536)
            if not chunk:
                raise EOFError
            self.buf += chunk
        out, self.buf = self.buf[:n], self.buf[n:]
        return out

    def _frame(self, opcode, payload):
        mask = os.urandom(4)
        n = len(payload)
        if n < 126:
            head = struct.pack("!BB", 0x80 | opcode, 0x80 | n)
        elif n < 65536:
            head = struct.pack("!BBH", 0x80 | opcode, 0xFE, n)
        else:
            head = struct.pack("!BBQ", 0x80 | opcode, 0xFF, n)
        self.sock.sendall(head + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(payload)))

    def send(self, topic, payload):
        self._frame(0x1, json.dumps({"topic": topic, "payload": payload}).encode())

    def recv(self):
        """The next message as (topic, payload); None on timeout, EOFError when closed."""
        data = b""
        while True:
            try:
                b0, b1 = self._read(2)
            except socket.timeout:
                if data:
                    continue
                return None
            n = b1 & 0x7F
            if n == 126:
                n = struct.unpack("!H", self._read(2))[0]
            elif n == 127:
                n = struct.unpack("!Q", self._read(8))[0]
            payload = self._read(n)
            opcode = b0 & 0x0F
            if opcode == 0x8:
                raise EOFError
            if opcode == 0x9:
                self._frame(0xA, payload)
                continue
            if opcode in (0x1, 0x0):
                data += payload
                if b0 & 0x80:
                    msg = json.loads(data)
                    return msg.get("topic"), msg.get("payload")


def connect(args):
    url = args.url or os.environ.get("Z2M_URL")
    if not url:
        sys.exit("no instance: pass --url http://host:port or set Z2M_URL (ask the user for it)")
    return Socket(url, args.token or os.environ.get("Z2M_TOKEN"))


def snapshot(ws):
    """The retained topics the server sends right after connecting."""
    out = {}
    while True:
        msg = ws.recv()
        if msg is None:
            return out
        out[msg[0]] = msg[1]


def stamp():
    return time.strftime("%H:%M:%S")


def show(topic, payload, limit=None):
    text = json.dumps(payload, ensure_ascii=False)
    if limit and len(text) > limit:
        text = text[:limit] + f"... ({len(text)} chars)"
    print(f"{stamp()} {topic} {text}", flush=True)


def find_device(snap, name):
    devices = snap.get("bridge/devices") or []
    for d in devices:
        if name in (d.get("friendly_name"), d.get("ieee_address")):
            return d
    low = name.lower()
    matches = [d for d in devices if low in d.get("friendly_name", "").lower()]
    if len(matches) == 1:
        return matches[0]
    names = ", ".join(repr(d["friendly_name"]) for d in matches) or "none"
    sys.exit(f"device {name!r} not found exactly (partial matches: {names})")


def cmd_devices(args):
    snap = snapshot(connect(args))
    q = (args.query or "").lower()
    rows = []
    for d in snap.get("bridge/devices") or []:
        df = d.get("definition") or {}
        fields = [
            d.get("friendly_name", ""),
            d.get("ieee_address", ""),
            d.get("type", ""),
            df.get("model") or d.get("model_id") or "",
            df.get("vendor") or d.get("manufacturer") or "",
            d.get("manufacturer") or "",
            d.get("software_build_id") or "",
            d.get("interview_state") or "",
            (snap.get(f"{d.get('friendly_name')}/availability") or {}).get("state", ""),
        ]
        if q and not any(q in str(f).lower() for f in fields):
            continue
        rows.append(fields)
    head = ["name", "ieee", "type", "model", "vendor", "manufacturer", "firmware", "interview", "availability"]
    widths = [max(len(str(r[i])) for r in rows + [head]) for i in range(len(head))]
    for r in [head] + rows:
        print("  ".join(str(c).ljust(w) for c, w in zip(r, widths)))


def cmd_device(args):
    snap = snapshot(connect(args))
    d = dict(find_device(snap, args.name))
    name = d["friendly_name"]
    df = d.pop("definition", None) or {}
    endpoints = d.pop("endpoints", {}) or {}
    print("== info")
    print(json.dumps(d, indent=1, ensure_ascii=False))
    print("== definition")
    print(json.dumps({k: df.get(k) for k in ("model", "vendor", "description", "supports_ota", "source")}, ensure_ascii=False))
    exposes = df.get("exposes") or []
    if args.exposes:
        print(json.dumps(exposes, indent=1, ensure_ascii=False))
    else:
        print("exposes:", ", ".join(e.get("name") or e.get("type", "?") for e in exposes))
    print("options:", ", ".join(o.get("name", "?") for o in df.get("options") or []))
    print("== endpoints")
    for ep, v in endpoints.items():
        c = v.get("clusters", {})
        print(f"{ep}: in {c.get('input')} out {c.get('output')}")
        for b in v.get("bindings") or []:
            print(f"   bind {b.get('cluster')} -> {json.dumps(b.get('target'))}")
        for r in v.get("configured_reportings") or []:
            print(
                f"   report {r.get('cluster')}/{r.get('attribute')} "
                f"min {r.get('minimum_report_interval')} max {r.get('maximum_report_interval')} "
                f"change {r.get('reportable_change')}"
            )
        for s in v.get("scenes") or []:
            print(f"   scene {json.dumps(s)}")
    print("== state")
    print(json.dumps(snap.get(name), ensure_ascii=False))
    print("== availability")
    print(json.dumps(snap.get(f"{name}/availability"), ensure_ascii=False))


def cmd_state(args):
    snap = snapshot(connect(args))
    d = find_device(snap, args.name)
    print(json.dumps(snap.get(d["friendly_name"]), indent=1, ensure_ascii=False))


def cmd_snapshot(args):
    snap = snapshot(connect(args))
    text = json.dumps(snap, indent=1, ensure_ascii=False)
    if args.output:
        with open(args.output, "w") as f:
            f.write(text)
        print(f"{len(snap)} topics written to {args.output}")
    else:
        print(text)


def logged(topic, payload, texts):
    if topic != "bridge/logging" or not isinstance(payload, dict):
        return False
    return payload.get("level") != "debug" or any(t in payload.get("message", "") for t in texts)


def watch(ws, texts, seconds, limit, until=None):
    """Prints live messages whose topic contains one of `texts` (all when empty). bridge/logging
    is printed too, its debug lines only when their message contains one of `texts`."""
    end = time.time() + seconds
    while time.time() < end:
        try:
            msg = ws.recv()
        except EOFError:
            print(f"{stamp()} connection closed")
            return
        if msg is None:
            continue
        topic, payload = msg
        if not texts or any(t in topic for t in texts) or logged(topic, payload, texts):
            show(topic, payload, limit)
        if until and until(topic, payload):
            return


def cmd_watch(args):
    ws = connect(args)
    snapshot(ws)
    print(f"{stamp()} watching for {args.seconds:g} s", flush=True)
    watch(ws, args.topic, args.seconds, args.limit)


def parse_json(text):
    if text is None:
        return ""
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return text  # a bare string payload, e.g. a device name


def cmd_send(args):
    ws = connect(args)
    snapshot(ws)
    payload = parse_json(args.payload)
    ws.send(args.topic, payload)
    show("SENT " + args.topic, payload)
    watch(ws, args.topic_filter or [args.topic.rsplit("/", 1)[0]], args.seconds, args.limit)


def cmd_request(args):
    ws = connect(args)
    snapshot(ws)
    name = args.name.removeprefix("bridge/request/")
    payload = parse_json(args.payload) if args.payload is not None else {}
    transaction = f"debug-{os.getpid()}-{int(time.time())}"
    if isinstance(payload, dict):
        payload = {**payload, "transaction": transaction}
    ws.send(f"bridge/request/{name}", payload)
    show(f"SENT bridge/request/{name}", payload)
    response = f"bridge/response/{name}"

    def done(topic, p):
        if topic != response:
            return False
        return not isinstance(payload, dict) or (isinstance(p, dict) and p.get("transaction") == transaction)

    watch(ws, [response], args.seconds, args.limit, until=done)


def main():
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--url", default=argparse.SUPPRESS, help="instance, e.g. http://192.168.1.10:8080 (default $Z2M_URL)")
    common.add_argument("--token", default=argparse.SUPPRESS, help="frontend auth token (default $Z2M_TOKEN)")
    common.add_argument("--limit", type=int, default=argparse.SUPPRESS, help="truncate printed payloads (default 2000, 0: never)")
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, parents=[common]
    )
    sub = ap.add_subparsers(dest="command", required=True)

    p = sub.add_parser(parents=[common], name="devices", help="list devices")
    p.add_argument("query", nargs="?")
    p.set_defaults(func=cmd_devices)

    p = sub.add_parser(parents=[common], name="device", help="one device in detail")
    p.add_argument("name", help="friendly name, IEEE address or a unique part of the name")
    p.add_argument("--exposes", action="store_true", help="print the exposes in full")
    p.set_defaults(func=cmd_device)

    p = sub.add_parser(parents=[common], name="state", help="published state of a device")
    p.add_argument("name")
    p.set_defaults(func=cmd_state)

    p = sub.add_parser(parents=[common], name="snapshot", help="all retained topics as JSON")
    p.add_argument("-o", "--output")
    p.set_defaults(func=cmd_snapshot)

    p = sub.add_parser(parents=[common], name="watch", help="live messages")
    p.add_argument("-t", "--topic", action="append", default=[], help="topic substring, or text of a debug log line (repeatable)")
    p.add_argument("-s", "--seconds", type=float, default=60)
    p.set_defaults(func=cmd_watch)

    p = sub.add_parser(parents=[common], name="send", help="publish to a topic, then watch")
    p.add_argument("topic", help="e.g. '<device>/set', '<device>/get', '<group>/set'")
    p.add_argument("payload", help="JSON (or a bare string)")
    p.add_argument("-t", "--topic-filter", action="append", default=[], help="topics to watch afterwards")
    p.add_argument("-s", "--seconds", type=float, default=15)
    p.set_defaults(func=cmd_send)

    p = sub.add_parser(parents=[common], name="request", help="bridge/request/<name> and its response")
    p.add_argument("name", help="e.g. health_check, device/interview, device/configure")
    p.add_argument("payload", nargs="?", help="JSON payload")
    p.add_argument("-s", "--seconds", type=float, default=30)
    p.set_defaults(func=cmd_request)

    args = ap.parse_args()
    args.url = getattr(args, "url", None)
    args.token = getattr(args, "token", None)
    args.limit = getattr(args, "limit", 2000) or None
    try:
        args.func(args)
    except (ConnectionError, OSError) as e:
        sys.exit(f"connection failed: {e}")
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
