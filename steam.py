"""Steam's local Running registry flag + installed app manifests (Windows).

No Web API key, account login, memory access, or directory-wide scans.
"""
import re
import time
from pathlib import Path
import winreg


class SteamDetector:
    def __init__(self):
        self.names = {}
        self.refreshed = -60

    def refresh(self):
        self.refreshed = time.monotonic()
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r'Software\Valve\Steam') as key:
                root = Path(winreg.QueryValueEx(key, 'SteamPath')[0])
            libraries = {root}
            names = {}
            vdf = root / 'steamapps' / 'libraryfolders.vdf'
            if vdf.exists():
                for path in re.findall(r'"path"\s*"([^"]+)"', vdf.read_text('utf-8', errors='replace')):
                    libraries.add(Path(path.replace('\\\\', '\\')))
            for library in libraries:
                for manifest in (library / 'steamapps').glob('appmanifest_*.acf'):
                    try:
                        text = manifest.read_text('utf-8', errors='replace')
                        app = re.search(r'"appid"\s*"(\d+)"', text)
                        name = re.search(r'"name"\s*"([^"]+)"', text)
                        if app and name:
                            names[app[1]] = name[1]
                    except OSError:
                        continue
            self.names = names
        except OSError:
            pass

    def running(self):
        if time.monotonic() - self.refreshed >= 60:
            self.refresh()
        result = []
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r'Software\Valve\Steam\Apps') as apps:
                for index in range(winreg.QueryInfoKey(apps)[0]):
                    app_id = winreg.EnumKey(apps, index)
                    try:
                        with winreg.OpenKey(apps, app_id) as app:
                            if winreg.QueryValueEx(app, 'Running')[0] == 1:
                                result.append((app_id, self.names.get(app_id, f'Steam App {app_id}')))
                    except OSError:
                        continue
        except OSError:
            pass
        return sorted(result, key=lambda x: int(x[0]) if x[0].isdigit() else 0)
