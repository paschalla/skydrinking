#!/usr/bin/env python3
"""
skydrinking-chat — Tiny zero-dependency SQLite cabin shoutbox backend.
Bound to loopback (127.0.0.1:47196 on aw), routed via cloudflared-proj at
/skydrinking-chat/* and called exclusively by Cloudflare Pages /api/chat
with a shared X-Chat-Token secret.
"""

from __future__ import annotations

import hmac
import json
import os
import re
import sqlite3
import sys
import tempfile
import threading
import time
from collections import defaultdict, deque
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOM_RE = re.compile(r"^[A-Z0-9]{2,10}$")
CTRL_RE = re.compile(r"[\x00-\x1f\x7f]+")

MAX_BODY_BYTES = 2048
MAX_NICK_LEN = 20
MAX_TEXT_LEN = 240
MAX_MESSAGES_PER_ROOM = 150
RATE_WINDOW_SEC = 60.0
RATE_MAX_POSTS = 20


def clean_room(raw: str | None) -> str | None:
    if not isinstance(raw, str):
        return None
    room = raw.strip().upper()
    return room if ROOM_RE.match(room) else None


def clean_text(raw: str | None, max_len: int) -> str | None:
    if not isinstance(raw, str):
        return None
    cleaned = CTRL_RE.sub(" ", raw).strip()
    cleaned = re.sub(r"\s+", " ", cleaned)
    if not cleaned or len(cleaned) > max_len:
        return None
    return cleaned


class ShoutboxStore:
    def __init__(self, db_path: Path):
        db_path.parent.mkdir(parents=True, exist_ok=True)
        self.db_path = db_path
        self._lock = threading.Lock()
        self._rate: dict[str, deque[float]] = defaultdict(deque)
        self._conn = sqlite3.connect(str(db_path), check_same_thread=False)
        self._conn.row_factory = sqlite3.Row
        with self._lock:
            self._conn.execute("PRAGMA journal_mode=WAL;")
            self._conn.execute("PRAGMA busy_timeout=5000;")
            self._conn.execute("PRAGMA synchronous=NORMAL;")
            self._conn.execute(
                """
                CREATE TABLE IF NOT EXISTS messages (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    room TEXT NOT NULL,
                    nick TEXT NOT NULL,
                    text TEXT NOT NULL,
                    ts_ms INTEGER NOT NULL
                )
                """
            )
            self._conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_messages_room_id ON messages(room, id DESC)"
            )
            self._conn.commit()

    def check_rate(self, client_key: str, now: float | None = None) -> bool:
        t = time.monotonic() if now is None else now
        with self._lock:
            q = self._rate[client_key]
            cutoff = t - RATE_WINDOW_SEC
            while q and q[0] < cutoff:
                q.popleft()
            if len(q) >= RATE_MAX_POSTS:
                return False
            q.append(t)
            # Keep memory bounded if many unique hashes pass through
            if len(self._rate) > 4096:
                stale = [k for k, dq in self._rate.items() if not dq or dq[-1] < cutoff]
                for k in stale:
                    del self._rate[k]
            return True

    def list_messages(self, room: str, limit: int = 60, after_id: int = 0) -> list[dict]:
        limit = max(1, min(limit, 100))
        with self._lock:
            if after_id > 0:
                rows = self._conn.execute(
                    "SELECT id, nick, text, ts_ms FROM messages WHERE room = ? AND id > ? ORDER BY id ASC LIMIT ?",
                    (room, after_id, limit),
                ).fetchall()
            else:
                rows = self._conn.execute(
                    "SELECT id, nick, text, ts_ms FROM messages WHERE room = ? ORDER BY id DESC LIMIT ?",
                    (room, limit),
                ).fetchall()
                rows = list(reversed(rows))
        return [
            {"id": r["id"], "nick": r["nick"], "text": r["text"], "ts": r["ts_ms"]}
            for r in rows
        ]

    def add_message(self, room: str, nick: str, text: str) -> dict:
        ts_ms = int(time.time() * 1000)
        with self._lock:
            cur = self._conn.execute(
                "INSERT INTO messages (room, nick, text, ts_ms) VALUES (?, ?, ?, ?)",
                (room, nick, text, ts_ms),
            )
            msg_id = int(cur.lastrowid)
            self._conn.execute(
                """
                DELETE FROM messages
                WHERE room = ? AND id NOT IN (
                    SELECT id FROM messages WHERE room = ? ORDER BY id DESC LIMIT ?
                )
                """,
                (room, room, MAX_MESSAGES_PER_ROOM),
            )
            self._conn.commit()
        return {"id": msg_id, "nick": nick, "text": text, "ts": ts_ms}

    def stats(self) -> dict:
        with self._lock:
            rooms = self._conn.execute("SELECT COUNT(DISTINCT room) FROM messages").fetchone()[0]
            total = self._conn.execute("SELECT COUNT(*) FROM messages").fetchone()[0]
        return {"rooms": int(rooms), "messages": int(total)}

    def close(self) -> None:
        with self._lock:
            self._conn.close()


def load_token() -> str:
    env_tok = os.environ.get("CHAT_TOKEN", "").strip()
    if env_tok:
        return env_tok
    tok_path = Path(
        os.environ.get("CHAT_TOKEN_FILE", str(Path.home() / ".config/skydrinking-chat/token"))
    )
    if tok_path.is_file():
        return tok_path.read_text(encoding="utf-8").strip()
    return ""


def make_handler(store: ShoutboxStore, expected_token: str):
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, fmt: str, *args) -> None:
            # Keep journald logs clean and never log tokens/message bodies
            sys.stderr.write(f"[shoutbox] {self.address_string()} {fmt % args}\n")

        def _send_json(self, status: int, payload: dict) -> None:
            raw = json.dumps(payload, separators=(",", ":")).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.end_headers()
            self.wfile.write(raw)

        def _check_auth(self) -> bool:
            got = self.headers.get("X-Chat-Token", "")
            return bool(got) and hmac.compare_digest(got, expected_token)

        def _norm_path(self) -> str:
            path = urlparse(self.path).path.rstrip("/")
            if path.startswith("/skydrinking-chat"):
                path = path[len("/skydrinking-chat") :]
            return path or "/"

        def do_GET(self) -> None:
            path = self._norm_path()
            if path == "/health":
                self._send_json(200, {"ok": True, **store.stats()})
                return
            if path != "/messages":
                self._send_json(404, {"ok": False, "error": "Not found"})
                return
            if not self._check_auth():
                self._send_json(401, {"ok": False, "error": "Unauthorized"})
                return

            qs = parse_qs(urlparse(self.path).query)
            room = clean_room((qs.get("room") or [""])[0])
            if not room:
                self._send_json(400, {"ok": False, "error": "Invalid room code"})
                return
            try:
                limit = int((qs.get("limit") or ["60"])[0])
                after = int((qs.get("after") or ["0"])[0])
            except ValueError:
                self._send_json(400, {"ok": False, "error": "Invalid numeric query param"})
                return
            msgs = store.list_messages(room, limit=limit, after_id=max(0, after))
            self._send_json(200, {"ok": True, "room": room, "messages": msgs})

        def do_POST(self) -> None:
            path = self._norm_path()
            if path != "/messages":
                self._send_json(404, {"ok": False, "error": "Not found"})
                return
            if not self._check_auth():
                self._send_json(401, {"ok": False, "error": "Unauthorized"})
                return

            try:
                length = int(self.headers.get("Content-Length", "0"))
            except ValueError:
                self._send_json(400, {"ok": False, "error": "Invalid Content-Length"})
                return
            if length <= 0 or length > MAX_BODY_BYTES:
                self._send_json(413, {"ok": False, "error": "Payload too large or empty"})
                return

            raw = self.rfile.read(length)
            try:
                body = json.loads(raw.decode("utf-8"))
            except Exception:
                self._send_json(400, {"ok": False, "error": "Invalid JSON"})
                return
            if not isinstance(body, dict):
                self._send_json(400, {"ok": False, "error": "JSON object required"})
                return

            room = clean_room(body.get("room"))
            nick = clean_text(body.get("nick"), MAX_NICK_LEN)
            text = clean_text(body.get("text"), MAX_TEXT_LEN)
            if not room:
                self._send_json(400, {"ok": False, "error": "Room must be 2-10 letters/numbers"})
                return
            if not nick:
                self._send_json(400, {"ok": False, "error": f"Nickname must be 1-{MAX_NICK_LEN} chars"})
                return
            if not text:
                self._send_json(400, {"ok": False, "error": f"Message must be 1-{MAX_TEXT_LEN} chars"})
                return

            client_key = (self.headers.get("X-Client-Hash") or self.client_address[0])[:64]
            if not store.check_rate(f"{room}:{client_key}"):
                self._send_json(429, {"ok": False, "error": "Easy turbo—wait a few seconds before sending more"})
                return

            msg = store.add_message(room, nick, text)
            self._send_json(201, {"ok": True, "room": room, "message": msg})

    return Handler


def run_self_test() -> None:
    assert clean_room("ual1017") == "UAL1017"
    assert clean_room("../bad") is None
    assert clean_text("  hello\nworld\x00! ", 20) == "hello world !"
    assert clean_text("x" * 25, 20) is None
    with tempfile.TemporaryDirectory() as td:
        store = ShoutboxStore(Path(td) / "test.db")
        for i in range(MAX_MESSAGES_PER_ROOM + 5):
            store.add_message("UAL1017", "Andy", f"msg {i}")
        listed = store.list_messages("UAL1017", limit=100)
        assert len(listed) == 100
        assert listed[-1]["text"] == f"msg {MAX_MESSAGES_PER_ROOM + 4}"
        assert store.stats()["messages"] == MAX_MESSAGES_PER_ROOM
        for _ in range(RATE_MAX_POSTS):
            assert store.check_rate("k", now=100.0) is True
        assert store.check_rate("k", now=100.5) is False
        assert store.check_rate("k", now=161.0) is True
        store.close()
    print("shoutbox self-test: PASS")


def main() -> None:
    if "--self-test" in sys.argv:
        run_self_test()
        return

    token = load_token()
    if len(token) < 16:
        sys.stderr.write("ERROR: CHAT_TOKEN / CHAT_TOKEN_FILE missing or too short (<16 chars)\n")
        sys.exit(1)

    bind = os.environ.get("CHAT_BIND", "127.0.0.1")
    port = int(os.environ.get("CHAT_PORT", "47196"))
    db_path = Path(
        os.environ.get("CHAT_DB", str(Path.home() / ".local/state/skydrinking-chat/chat.db"))
    )

    store = ShoutboxStore(db_path)
    srv = ThreadingHTTPServer((bind, port), make_handler(store, token))
    sys.stderr.write(f"[shoutbox] listening on http://{bind}:{port} db={db_path}\n")
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        srv.server_close()
        store.close()


if __name__ == "__main__":
    main()
