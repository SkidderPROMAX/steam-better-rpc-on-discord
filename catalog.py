"""Explicit adapter selection. Catalogue entries never imply detailed support."""
import json
from pathlib import Path

ADAPTERS = {
    'steam': ('Steam · basic activity', ('game', 'timer')),
    'cs2_gsi': ('CS2 GSI · details when configured', ('game', 'timer', 'map', 'mode', 'score', 'stats')),
}


class Catalog:
    def __init__(self, path=None):
        path = Path(path) if path else Path(__file__).with_name('games.json')
        content = json.loads(path.read_text(encoding='utf-8'))
        if content.get('version') != 1:
            raise ValueError('Unknown catalog version.')
        self.games = {}
        for game in content['games']:
            app_id = game['app_id']
            if not isinstance(app_id, str) or not app_id.isdigit() or app_id in self.games:
                raise ValueError('Invalid or duplicate App ID.')
            if game['adapter'] not in ADAPTERS or not isinstance(game['name'], str) or not game['name'].strip():
                raise ValueError('Invalid name or adapter.')
            self.games[app_id] = dict(game)

    def describe(self, app_id, detected_name=''):
        entry = self.games.get(str(app_id))
        if entry:
            result = dict(entry)
            if detected_name and detected_name != f'Steam App {app_id}':
                result['name'] = detected_name
            return result
        return {'app_id': str(app_id), 'name': detected_name or f'Steam App {app_id}', 'adapter': 'steam'}

    def entries(self, discovered):
        """Merge any number of discovered games with built-in adapters."""
        result = {key: dict(value) for key, value in self.games.items()}
        for app_id, name in discovered.items():
            if str(app_id).isdigit():
                result[str(app_id)] = self.describe(str(app_id), name)
        return result

    def resolve(self, app_id, detected_name, gsi=None):
        entry = self.describe(app_id, detected_name)
        if entry['adapter'] == 'cs2_gsi' and gsi:
            return dict(gsi)
        return {'game': entry['name']}

    def diagnosis(self, app_id, detected_name, has_gsi=False):
        entry = self.describe(app_id, detected_name)
        label = ADAPTERS[entry['adapter']][0]
        if entry['adapter'] == 'cs2_gsi':
            label = 'CS2 GSI received' if has_gsi else 'Waiting for CS2 GSI · basic activity'
        return f"{entry['name']} · App ID {app_id} · {label}"
