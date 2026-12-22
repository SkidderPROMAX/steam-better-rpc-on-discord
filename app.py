"""Steam Better RPC on Discord — Windows desktop application."""
import copy
import json
import os
from pathlib import Path
import secrets
import threading
import time
import tkinter as tk
from tkinter import ttk, filedialog, messagebox
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from core import DEFAULTS, activity, cs2_data, query_rust
from steam import SteamDetector
from catalog import Catalog, ADAPTERS
from metadata import NameResolver

HOME = Path(os.environ.get('LOCALAPPDATA', str(Path.home()))) / 'SteamBetterRPC'
PORT = 37931


class Engine:
    def __init__(self):
        HOME.mkdir(parents=True, exist_ok=True)
        self.settings = DEFAULTS.copy()
        try:
            saved = json.loads((HOME / 'settings.json').read_text('utf-8'))
            self.settings.update({k: v for k, v in saved.items() if k in DEFAULTS})
        except (OSError, ValueError, AttributeError):
            pass
        token_file = HOME / 'gsi-token'
        if not token_file.exists():
            token_file.write_text(secrets.token_hex(32), encoding='utf-8')
        self.token = token_file.read_text('utf-8').strip()
        self.lock = threading.Lock()
        self.data, self.received, self.started = None, 0, time.time()
        self.status = 'Configure a Discord Application ID.'
        self.stop = threading.Event()
        self.server = None
        self.gsi_data, self.gsi_received = None, 0
        self.catalog = Catalog()
        self.diagnostic = 'Waiting for Steam detection.'
        self.discovered = {}
        self.refresh_steam = threading.Event()

    def snapshot(self):
        with self.lock:
            return copy.deepcopy(self.settings), copy.deepcopy(self.data), self.started

    def receive(self, data):
        with self.lock:
            if not self.data or (self.data.get('game'), self.data.get('map')) != (data.get('game'), data.get('map')):
                self.started = time.time()
            self.data, self.received = data, time.monotonic()

    def listen(self):
        engine = self
        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass
            def do_POST(self):
                self.connection.settimeout(3)
                try:
                    length = int(self.headers.get('Content-Length', '0'))
                    if not 0 < length <= 262144:
                        self.send_error(413)
                        return
                    payload = json.loads(self.rfile.read(length))
                    if not isinstance(payload, dict) or not secrets.compare_digest(str(payload.get('auth', {}).get('token', '')), engine.token):
                        self.send_error(403)
                        return
                    data = cs2_data(payload)
                    with engine.lock:
                        engine.gsi_data, engine.gsi_received = data, time.monotonic()
                    if engine.snapshot()[0]['source'] == 'CS2':
                        engine.receive(data)
                    self.send_response(204)
                    self.end_headers()
                except (ValueError, TypeError, AttributeError, OSError):
                    self.send_error(400)
        try:
            self.server = ThreadingHTTPServer(('127.0.0.1', PORT), Handler)
        except OSError as error:
            self.status = f'GSI unavailable: {error}'
            return
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def run(self):
        from pypresence import Presence
        rpc, client_id, previous = None, None, object()
        next_query = 0
        detector = SteamDetector()
        resolver = NameResolver(HOME / 'game-names.json', self.stop)
        next_publish = 0
        while not self.stop.is_set():
            settings, data, started = self.snapshot()
            resolver.enabled = bool(settings['lookup'])
            with self.lock:
                if self.data and time.monotonic() - self.received > 40:
                    self.data = None
                    data = None
            try:
                if settings['source'] == 'Auto (Steam)':
                    if self.refresh_steam.is_set():
                        self.refresh_steam.clear()
                        detector.refresh()
                    games = detector.running()
                    discovered = resolver.names()
                    discovered.update(detector.names)
                    # Multiple games: deterministic choice, never claim foreground detection.
                    if games:
                        app_id, name = games[0]
                        if name == f'Steam App {app_id}':
                            known = self.catalog.games.get(app_id)
                            name = known['name'] if known else resolver.get(app_id) or name
                        discovered[app_id] = name
                        with self.lock:
                            gsi = copy.deepcopy(self.gsi_data) if time.monotonic() - self.gsi_received <= 40 else None
                        self.receive(self.catalog.resolve(app_id, name, gsi))
                        self.diagnostic = self.catalog.diagnosis(app_id, name, bool(gsi))
                        if len(games) > 1:
                            self.diagnostic += f' · {len(games)} running apps; lowest App ID selected'
                    else:
                        with self.lock:
                            self.data = None
                        self.diagnostic = 'Steam reports no running games.'
                    with self.lock:
                        self.discovered = discovered
                    settings, data, started = self.snapshot()
                elif settings['source'] == 'CS2':
                    self.diagnostic = 'CS2 · manual GSI source (expires after 40 s)'
                else:
                    self.diagnostic = 'Rust · manually monitored server; player connection not verified'
                if settings['source'] == 'Rust' and settings['enabled'] and time.monotonic() >= next_query:
                    next_query = time.monotonic() + 30
                    if settings['rust_host'].strip():
                        self.receive(query_rust(settings['rust_host'].strip(), settings['rust_port']))
                        settings, data, started = self.snapshot()
                with self.lock:
                    if self.data and time.monotonic() - self.received > 40:
                        self.data = None
                        data = None
                if settings['client_id'] != client_id:
                    if rpc:
                        rpc.close()
                    rpc, client_id, previous = None, settings['client_id'], object()
                if not client_id:
                    self.status = 'Discord Application ID required.'
                elif time.monotonic() < next_publish:
                    pass
                else:
                    next_publish = time.monotonic() + 5
                    if rpc is None:
                        connection = Presence(client_id)
                        try:
                            connection.connect()
                        except Exception:
                            connection.close()
                            raise
                        rpc, previous = connection, object()
                    current = activity(data, settings, started)
                    if current != previous:
                        rpc.update(**current) if current else rpc.clear()
                        previous = current
                    self.status = 'Discord connected · ' + ('activity published' if current else 'waiting for data')
            except Exception as error:
                self.status = f'Check connection: {str(error)[:150]}'
                if rpc:
                    try:
                        rpc.close()
                    except Exception:
                        pass
                rpc, previous = None, object()
            self.stop.wait(2)
        if rpc:
            try:
                rpc.clear()
                rpc.close()
            except Exception:
                pass


class App(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title('Steam Better RPC on Discord')
        self.geometry('960x860')
        self.configure(bg='#10141d')
        self.engine = Engine()
        self.vars = {}
        style = ttk.Style(self)
        style.theme_use('clam')
        style.configure('.', background='#10141d', foreground='#edf2fa', font=('Segoe UI', 10))
        style.configure('TCheckbutton', background='#10141d')
        style.configure('TButton', background='#324063', padding=9)
        style.configure('TEntry', fieldbackground='#202938', foreground='#edf2fa')
        outer = ttk.Frame(self, padding=28)
        outer.pack(fill='both', expand=True)
        ttk.Label(outer, text='STEAM BETTER RPC', font=('Segoe UI', 23, 'bold')).pack(anchor='w')
        ttk.Label(outer, text='Your game. Your details. Your choice.', foreground='#9caeca').pack(anchor='w', pady=(0, 20))
        for key, label in [('client_id', 'Discord Application ID'), ('rust_host', 'Rust: server address to monitor'), ('rust_port', 'Rust: UDP query port (not the game port)')]:
            row = ttk.Frame(outer)
            row.pack(fill='x', pady=4)
            ttk.Label(row, text=label, width=46).pack(side='left')
            self.vars[key] = tk.StringVar(value=self.engine.settings[key])
            ttk.Entry(row, textvariable=self.vars[key]).pack(side='right', fill='x', expand=True)
        row = ttk.Frame(outer)
        row.pack(fill='x', pady=12)
        ttk.Label(row, text='Active source', width=46).pack(side='left')
        self.vars['source'] = tk.StringVar(value=self.engine.settings['source'])
        ttk.Combobox(row, textvariable=self.vars['source'], values=['Auto (Steam)', 'CS2', 'Rust'], state='readonly').pack(side='right', fill='x', expand=True)
        checks = ttk.Frame(outer)
        checks.pack(fill='x', pady=8)
        labels = [('enabled', 'Publish to Discord'), ('map', 'Map'), ('mode', 'Game mode'), ('score', 'CS2 score'), ('stats', 'My CS2 K/D/A'), ('server', 'Rust server name'), ('population', 'Rust server population'), ('timer', 'Tracking duration'), ('lookup', 'Look up missing names on Steam')]
        for index, (key, label) in enumerate(labels):
            self.vars[key] = tk.BooleanVar(value=self.engine.settings[key])
            ttk.Checkbutton(checks, text=label, variable=self.vars[key]).grid(row=index // 2, column=index % 2, sticky='w', padx=(0, 50), pady=5)
        ttk.Label(outer, text='Auto: games reported as running by Steam. Details depend on the game.\nSolo / party: unavailable. Rust: manually monitored server.', foreground='#9caeca').pack(anchor='w', pady=12)
        buttons = ttk.Frame(outer)
        buttons.pack(fill='x')
        ttk.Button(buttons, text='Save settings', command=self.save).pack(side='left')
        ttk.Button(buttons, text='Install CS2 GSI...', command=self.install).pack(side='left', padx=10)
        ttk.Button(buttons, text='Game library', command=self.library).pack(side='left')
        self.diagnostic = ttk.Label(outer, text='', foreground='#9caeca', wraplength=880)
        self.diagnostic.pack(anchor='w', pady=(16, 0))
        ttk.Label(outer, text='LOCAL PREVIEW', foreground='#92a6ce').pack(anchor='w', pady=(22, 6))
        self.preview = ttk.Label(outer, text='Waiting for a game...', font=('Segoe UI', 12), wraplength=760)
        self.preview.pack(anchor='w')
        self.status = ttk.Label(outer, text='', foreground='#8ebda3', wraplength=760)
        self.status.pack(anchor='w', pady=14)
        self.engine.listen()
        self.worker = threading.Thread(target=self.engine.run, daemon=True)
        self.worker.start()
        self.protocol('WM_DELETE_WINDOW', self.close)
        self.tick()

    def save(self):
        settings = {k: v.get() for k, v in self.vars.items()}
        if settings['client_id'] and not (settings['client_id'].isdigit() and 16 <= len(settings['client_id']) <= 22):
            messagebox.showerror('Settings', 'Invalid Discord Application ID.')
            return
        try:
            if not 1 <= int(settings['rust_port']) <= 65535:
                raise ValueError()
        except ValueError:
            messagebox.showerror('Settings', 'Invalid query port.')
            return
        with self.engine.lock:
            if any(settings[k] != self.engine.settings[k] for k in ('source', 'rust_host', 'rust_port')):
                self.engine.data = None
            self.engine.settings = settings
        (HOME / 'settings.json').write_text(json.dumps(settings, indent=2), encoding='utf-8')

    def library(self):
        window = tk.Toplevel(self)
        window.title('RPC library · available integrations')
        window.geometry('870x580')
        panel = ttk.Frame(window, padding=18)
        panel.pack(fill='both', expand=True)
        count = ttk.Label(panel, text='', font=('Segoe UI', 12, 'bold'))
        count.pack(anchor='w')
        ttk.Label(panel, text='Automatic Steam library + known integrations. Basic fallback: name and duration.').pack(anchor='w', pady=8)
        ttk.Button(panel, text='Refresh installed games', command=self.engine.refresh_steam.set).pack(anchor='w')
        search = tk.StringVar()
        ttk.Entry(panel, textvariable=search).pack(fill='x', pady=8)
        table_frame = ttk.Frame(panel)
        table_frame.pack(fill='both', expand=True)
        table = ttk.Treeview(table_frame, columns=('game', 'id', 'adapter'), show='headings')
        for key, title, width in [('game', 'Game', 260), ('id', 'App ID', 90), ('adapter', 'Available information', 340)]:
            table.heading(key, text=title)
            table.column(key, width=width)
        scrollbar = ttk.Scrollbar(table_frame, orient='vertical', command=table.yview)
        table.configure(yscrollcommand=scrollbar.set)
        scrollbar.pack(side='right', fill='y')
        table.pack(fill='both', expand=True)
        last_render = None
        def refresh(*args):
            nonlocal last_render
            query = search.get().strip().casefold()
            with self.engine.lock:
                entries = self.engine.catalog.entries(self.engine.discovered)
            if last_render == (query, entries):
                return
            last_render = (query, entries)
            table.delete(*table.get_children())
            count.configure(text=f'{len(entries)} known games · automatic discovery beyond the bundled list')
            for entry in sorted(entries.values(), key=lambda e: e['name'].casefold()):
                if query in entry['name'].casefold() or query in entry['app_id']:
                    table.insert('', 'end', values=(entry['name'], entry['app_id'], ADAPTERS[entry['adapter']][0]))
        search.trace_add('write', refresh)
        refresh()
        def poll():
            refresh()
            window._catalog_poll = window.after(2000, poll)
        window._catalog_poll = window.after(2000, poll)
        def cancel_poll(event):
            if event.widget is window:
                window.after_cancel(window._catalog_poll)
        window.bind('<Destroy>', cancel_poll)

    def install(self):
        folder = filedialog.askdirectory(title='Select Counter-Strike Global Offensive/game/csgo/cfg')
        if not folder:
            return
        target = Path(folder) / 'gamestate_integration_steam_better_rpc.cfg'
        if target.exists() and not messagebox.askyesno('GSI', 'Replace the existing Steam Better RPC configuration?'):
            return
        target.write_text('"Steam Better RPC"\n{\n' + f' "uri" "http://127.0.0.1:{PORT}"\n "timeout" "5.0"\n "buffer" "1.0"\n "throttle" "1.0"\n "heartbeat" "10.0"\n "auth" {{ "token" "{self.engine.token}" }}\n' + ' "data" { "provider" "1" "map" "1" "round" "1" "player_id" "1" "player_match_stats" "1" }\n}\n', encoding='utf-8')
        messagebox.showinfo('GSI installed', 'Configuration saved. Restart CS2 to activate it.')

    def tick(self):
        settings, data, started = self.engine.snapshot()
        settings.update({k: v.get() for k, v in self.vars.items()})
        current = activity(data, settings, started)
        self.preview.configure(text=(current['details'] + '\n' + current.get('state', '')) if current else 'No activity published.')
        self.status.configure(text=self.engine.status)
        self.diagnostic.configure(text=self.engine.diagnostic)
        self.after(1000, self.tick)

    def close(self):
        self.engine.stop.set()
        if self.engine.server:
            self.engine.server.shutdown()
            self.engine.server.server_close()
        self.worker.join(timeout=3)
        self.destroy()


if __name__ == '__main__':
    App().mainloop()
