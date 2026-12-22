"""Bounded background lookup of missing Steam names, never executable adapters."""
import json
from pathlib import Path
import queue
import threading
import time
import urllib.request


def store_name(app_id):
    if not isinstance(app_id, str) or not app_id.isdigit():
        raise ValueError('App ID invalide')
    request = urllib.request.Request(
        f'https://store.steampowered.com/api/appdetails?appids={app_id}&filters=basic',
        headers={'User-Agent': 'SteamBetterRPC/0.3'})
    with urllib.request.urlopen(request, timeout=3) as response:
        raw = response.read(1048577)
    if len(raw) > 1048576:
        raise ValueError('Réponse Steam trop volumineuse')
    entry = json.loads(raw).get(app_id, {})
    if not entry.get('success'):
        return None
    name = entry.get('data', {}).get('name')
    if not isinstance(name, str) or not name.strip():
        return None
    return ''.join(char for char in name.strip() if char.isprintable())[:256] or None


class NameResolver:
    def __init__(self, path, stop):
        self.path = Path(path)
        self.stop = stop
        self.enabled = True
        self.lock = threading.Lock()
        self.cache, self.pending, self.retry = {}, set(), {}
        self.queue = queue.Queue(maxsize=16)
        try:
            saved = json.loads(self.path.read_text('utf-8'))
            if isinstance(saved, dict):
                for app_id, entry in list(saved.items())[:10000]:
                    if app_id.isdigit() and isinstance(entry, dict) and isinstance(entry.get('name'), str) and entry['name'].strip() and isinstance(entry.get('checked'), (float, int)):
                        self.cache[app_id] = entry
        except (OSError, ValueError):
            pass
        self.worker = threading.Thread(target=self.run, daemon=True)
        self.worker.start()

    def names(self):
        with self.lock:
            return {key: entry['name'] for key, entry in self.cache.items()}

    def get(self, app_id):
        if not isinstance(app_id, str) or not app_id.isdigit():
            return None
        now = time.time()
        with self.lock:
            entry = self.cache.get(app_id)
            fresh = entry and now - entry['checked'] < 30 * 86400
            if self.enabled and not fresh and app_id not in self.pending and now >= self.retry.get(app_id, 0):
                try:
                    self.queue.put_nowait(app_id)
                    self.pending.add(app_id)
                except queue.Full:
                    pass
            return entry['name'] if entry else None

    def fetch(self, app_id):
        try:
            name = store_name(app_id)
            with self.lock:
                if name:
                    self.cache[app_id] = {'name': name, 'checked': time.time()}
                self.retry[app_id] = time.time() + (86400 if not name else 0)
                saved = dict(self.cache)
            if name:
                try:
                    self.path.parent.mkdir(parents=True, exist_ok=True)
                    temporary = self.path.with_suffix('.tmp')
                    temporary.write_text(json.dumps(saved, ensure_ascii=False), encoding='utf-8')
                    temporary.replace(self.path)
                except OSError:
                    pass  # An unwritable cache must not break presence.
        except Exception:
            with self.lock:
                self.retry[app_id] = time.time() + 3600
        finally:
            with self.lock:
                self.pending.discard(app_id)

    def run(self):
        while not self.stop.is_set():
            try:
                app_id = self.queue.get(timeout=0.25)
            except queue.Empty:
                continue
            if self.enabled:
                self.fetch(app_id)
                self.stop.wait(3)
            else:
                with self.lock:
                    self.pending.discard(app_id)
