import json
import struct
import unittest
import urllib.request
import urllib.error
from unittest.mock import patch, MagicMock
from core import DEFAULTS, activity, cs2_data, parse_info


class CoreTests(unittest.TestCase):
    def test_privacy_switches(self):
        data = dict(game='Rust', map='Procedural', server='PRIVATE', population='10/100')
        settings = DEFAULTS.copy()
        rendered = activity(data, settings, 100)
        self.assertNotIn('PRIVATE', json.dumps(rendered))
        self.assertNotIn('10/100', json.dumps(rendered))
        settings.update(server=True, population=True, timer=False)
        rendered = activity(data, settings, 100)
        self.assertIn('PRIVATE', rendered['state'])
        self.assertNotIn('timestamps', rendered)
        settings['enabled'] = False
        self.assertIsNone(activity(data, settings, 100))

    def test_cs2_spectator_does_not_claim_player_stats(self):
        payload = {'provider': {'steamid': 'me'}, 'player': {'steamid': 'other', 'match_stats': {'kills': 3, 'deaths': 2, 'assists': 1}}, 'map': {'name': 'de_nuke', 'mode': 'competitive', 'team_ct': {'score': 4}, 'team_t': {'score': 7}}}
        data = cs2_data(payload)
        self.assertEqual(data['score'], 'CT 4 : 7 T')
        self.assertNotIn('stats', data)
        payload['player']['steamid'] = 'me'
        self.assertEqual(cs2_data(payload)['stats'], 'K/D/A 3/2/1')

    def test_rust_info(self):
        packet = b'\xff\xff\xff\xffI\x11' + b'Test\0Procedural Map\0rust\0Rust\0' + struct.pack('<HBBB', 252490 % 65536, 20, 100, 0)
        data = parse_info(packet)
        self.assertEqual(data['server'], 'Test')
        self.assertEqual(data['population'], '20/100 players (server)')
        with self.assertRaises(ValueError):
            parse_info(b'\xfe\xff\xff\xff')

    def test_presence_field_limit(self):
        self.assertLessEqual(len(activity({'game': 'a' * 300}, DEFAULTS, 0)['details']), 128)

    def test_catalog_dispatch_and_fallback(self):
        from catalog import Catalog
        catalog = Catalog()
        self.assertEqual(len(catalog.games), 30)
        self.assertEqual(catalog.resolve('322170', '')['game'], 'Geometry Dash')
        self.assertEqual(catalog.resolve('999999999', 'Unknown game'), {'game': 'Unknown game'})
        gsi = {'game': 'Counter-Strike 2', 'map': 'de_nuke'}
        self.assertEqual(catalog.resolve('730', '', gsi), gsi)
        self.assertNotIn('map', catalog.resolve('322170', '', gsi))
        self.assertNotIn('map', catalog.resolve('730', ''))
        self.assertIn('Waiting for', catalog.diagnosis('730', ''))

    def test_catalog_rejects_unsupported_adapter(self):
        from catalog import Catalog
        from tempfile import TemporaryDirectory
        from pathlib import Path
        with TemporaryDirectory() as folder:
            path = Path(folder) / 'games.json'
            path.write_text(json.dumps({'version': 1, 'games': [{'app_id': '1', 'name': 'Test', 'adapter': 'missing'}]}), encoding='utf-8')
            with self.assertRaises(ValueError):
                Catalog(path)

    def test_generic_steam_games(self):
        from steam import SteamDetector
        detector = SteamDetector()
        detector.names = {'4000': "Garry's Mod", '242760': 'The Forest'}
        import time
        detector.refreshed = time.monotonic()
        opened = MagicMock()
        opened.__enter__.return_value = opened
        with patch('steam.winreg.OpenKey', return_value=opened), patch('steam.winreg.QueryInfoKey', return_value=(2, 0, 0)), patch('steam.winreg.EnumKey', side_effect=['242760', '4000']), patch('steam.winreg.QueryValueEx', return_value=(1, 0)):
            self.assertEqual(detector.running(), [('4000', "Garry's Mod"), ('242760', 'The Forest')])

    def test_local_gsi_auth_and_ingestion(self):
        from app import Engine, PORT
        engine = Engine()
        engine.settings['source'] = 'CS2'
        engine.listen()
        self.assertIsNotNone(engine.server)
        try:
            request = urllib.request.Request(f'http://127.0.0.1:{PORT}', data=b'{"auth":{"token":"bad"}}', method='POST')
            with self.assertRaises(urllib.error.HTTPError) as error:
                urllib.request.urlopen(request, timeout=3)
            self.assertEqual(error.exception.code, 403)
            payload = {'auth': {'token': engine.token}, 'map': {'name': 'de_mirage'}}
            request = urllib.request.Request(f'http://127.0.0.1:{PORT}', data=json.dumps(payload).encode(), method='POST')
            with urllib.request.urlopen(request, timeout=3) as response:
                self.assertEqual(response.status, 204)
            self.assertEqual(engine.snapshot()[1]['map'], 'de_mirage')
        finally:
            engine.server.shutdown()
            engine.server.server_close()


if __name__ == '__main__':
    unittest.main()
