"""Local game adapters and privacy-aware presence formatting."""
import socket
import struct

DEFAULTS = dict(client_id='', enabled=True, map=True, mode=True, score=True,
                stats=False, server=False, population=False, timer=True,
                source='Auto (Steam)', rust_host='', rust_port='28017', lookup=True)


def activity(data, settings, started):
    if not settings['enabled'] or not data:
        return None
    details = [data['game']]
    state = []
    for key in ('map', 'mode'):
        if settings[key] and data.get(key):
            details.append(str(data[key]))
    for key in ('score', 'stats', 'server', 'population'):
        if settings[key] and data.get(key):
            state.append(str(data[key]))
    result = {'details': ' · '.join(details)[:128]}
    if state:
        result['state'] = ' · '.join(state)[:128]
    if settings['timer']:
        result['timestamps'] = {'start': int(started)}
    return result


def cs2_data(payload):
    m = payload.get('map', {})
    p = payload.get('player', {})
    provider = payload.get('provider', {})
    result = {'game': 'Counter-Strike 2'}
    if m:
        result.update(map=m.get('name'), mode=m.get('mode'))
        ct, t = m.get('team_ct', {}).get('score'), m.get('team_t', {}).get('score')
        if isinstance(ct, int) and isinstance(t, int):
            result['score'] = f'CT {ct} : {t} T'
    else:
        result['mode'] = 'Menu principal'
    # Spectator data must never be presented as the local player's K/D/A.
    stats = p.get('match_stats', {})
    if p.get('steamid') and p.get('steamid') == provider.get('steamid') and all(k in stats for k in ('kills', 'deaths', 'assists')):
        result['stats'] = f"K/D/A {stats['kills']}/{stats['deaths']}/{stats['assists']}"
    return result


def parse_info(packet):
    if not packet.startswith(b'\xff\xff\xff\xffI'):
        raise ValueError('Réponse A2S non prise en charge (fragmentée ou invalide).')
    pos = 6
    def string():
        nonlocal pos
        end = packet.index(b'\0', pos)
        value = packet[pos:end].decode('utf-8', errors='replace')
        pos = end + 1
        return value
    name, level, folder, game = [string() for _ in range(4)]
    app_id, players, maximum, bots = struct.unpack_from('<HBBB', packet, pos)
    if folder.lower() != 'rust' and app_id != 252490 % 65536:
        raise ValueError('Ce serveur ne déclare pas Rust.')
    return {'game': 'Rust · serveur suivi', 'server': name, 'map': level,
            'population': f'{players}/{maximum} joueurs (serveur)'}


def query_rust(host, port):
    request = b'\xff\xff\xff\xffTSource Engine Query\0'
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.settimeout(2)
        sock.connect((host, int(port)))
        sock.send(request)
        data = sock.recv(65535)
        if data.startswith(b'\xff\xff\xff\xffA') and len(data) == 9:
            sock.send(request + data[5:9])
            data = sock.recv(65535)
        return parse_info(data)
