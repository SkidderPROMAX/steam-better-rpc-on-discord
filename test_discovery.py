import io
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import threading
import time
import unittest
from unittest.mock import MagicMock, patch

from catalog import Catalog
from metadata import NameResolver, store_name
from steam import SteamDetector


class DiscoveryTests(unittest.TestCase):
    def test_hundreds_of_unlisted_games_keep_basic_presence(self):
        catalog = Catalog()
        discovered = {str(9000000 + i): f'New game {i}' for i in range(600)}
        entries = catalog.entries(discovered)
        self.assertEqual(len(entries), 630)
        self.assertEqual(entries['9000000']['adapter'], 'steam')
        self.assertEqual(catalog.resolve('9000000', discovered['9000000']), {'game': 'New game 0'})
        self.assertEqual(len(catalog.games), 30)

    def test_discovered_name_updates_without_losing_adapter(self):
        entry = Catalog().entries({'730': 'Counter-Strike local name'})['730']
        self.assertEqual(entry['adapter'], 'cs2_gsi')
        self.assertEqual(entry['name'], 'Counter-Strike local name')

    def test_multiple_steam_libraries_and_uninstall(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            main, extra = root / 'steam', root / 'other-library'
            for library in (main, extra):
                (library / 'steamapps').mkdir(parents=True)
            (main / 'steamapps/libraryfolders.vdf').write_text('"libraryfolders" { "1" { "path" "' + str(extra).replace('\\', '\\\\') + '" } }', encoding='utf-8')
            (main / 'steamapps/appmanifest_100.acf').write_text('"AppState" { "appid" "100" "name" "First" }', encoding='utf-8')
            second = extra / 'steamapps/appmanifest_200.acf'
            second.write_text('"AppState" { "appid" "200" "name" "Second" }', encoding='utf-8')
            opened = MagicMock()
            with patch('steam.winreg.OpenKey', return_value=opened), patch('steam.winreg.QueryValueEx', return_value=(str(main), 0)):
                detector = SteamDetector()
                detector.refresh()
                self.assertEqual(detector.names, {'100': 'First', '200': 'Second'})
                second.unlink()
                detector.refresh()
                self.assertEqual(detector.names, {'100': 'First'})

    def test_store_name_validation(self):
        raw = json.dumps({'123': {'success': True, 'data': {'name': ' Game\nname '}}}).encode()
        with patch('metadata.urllib.request.urlopen', return_value=io.BytesIO(raw)) as opened:
            self.assertEqual(store_name('123'), 'Gamename')
            self.assertEqual(opened.call_args.kwargs['timeout'], 3)
        with self.assertRaises(ValueError):
            store_name('not-an-id')
        with patch('metadata.urllib.request.urlopen', return_value=io.BytesIO(b'{"123":{"success":false}}')):
            self.assertIsNone(store_name('123'))

    def test_lookup_cache_offline_and_backoff(self):
        with TemporaryDirectory() as folder, patch('metadata.threading.Thread'):
            path = Path(folder) / 'names.json'
            resolver = NameResolver(path, threading.Event())
            resolver.get('123')
            resolver.get('123')
            self.assertEqual(resolver.queue.qsize(), 1)
            with patch('metadata.store_name', return_value='New Steam Game'):
                resolver.fetch('123')
            self.assertEqual(resolver.get('123'), 'New Steam Game')
            reloaded = NameResolver(path, threading.Event())
            reloaded.enabled = False
            self.assertEqual(reloaded.get('123'), 'New Steam Game')
            self.assertIsNone(reloaded.get('456'))
            self.assertTrue(reloaded.queue.empty())
            reloaded.enabled = True
            with patch('metadata.store_name', side_effect=OSError('offline')):
                reloaded.fetch('456')
            self.assertGreater(reloaded.retry['456'], time.time())
            self.assertIsNone(reloaded.get('456'))
            self.assertTrue(reloaded.queue.empty())


if __name__ == '__main__':
    unittest.main()
