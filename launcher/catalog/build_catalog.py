#!/usr/bin/env python3
"""Generate catalog/catalog.json — the static release catalog the launcher reads
instead of the (retired) FPSMaster backend. See catalog/README.md.

Each --client / --launcher argument describes one file that has been (or will be)
published. Client JARs need identical bytes on Modrinth and CurseForge.
The SHA-1 is a lookup key; the launcher verifies downloads using SHA-256.
Keep legacy URLs in the catalog for older launchers.

  --client  PRODUCT[:GAME_VERSION]=LOCAL_FILE@URL      (PRODUCT: edge | nova)
  --edge-aot LOCAL_ZIP@URL                             (Forge-free AOT bundle attached to the edge entry)
  --launcher TARGET=LOCAL_FILE@URL                     (TARGET: windows-x86_64, macos-aarch64, ...)

Example:
  python3 build_catalog.py --revision 2 --edge-version 2.0.0 --nova-version 1.0.0 --launcher-version 1.0.0 \\
    --client edge=../dist/FPSMaster-Edge-2.0.0.jar@https://github.com/FPSMasterTeam/FPSMaster-Edge/releases/download/v2.0.0/FPSMaster-Edge-2.0.0.jar \\
    --client nova:1.21.11=../dist/fpsmaster-nova-1.21.11-1.0.0.jar@https://github.com/.../fpsmaster-nova-1.21.11-1.0.0.jar \\
    --recommended-nova 1.21.11
"""
import argparse, datetime, hashlib, json, os, sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

def digest(path, algorithm=hashlib.sha256):
    h = algorithm()
    with open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()

def split_spec(spec):
    key, _, rest = spec.partition('=')
    path, _, url = rest.partition('@')
    if not (key and path and url.startswith('https://')):
        sys.exit(f'bad spec (want KEY=FILE@https://URL): {spec}')
    if not os.path.isfile(path):
        sys.exit(f'file not found: {path}')
    return key, path, url

def refresh_mods(doc, directory):
    for entry in doc['clients']:
        name = Path(unquote(urlsplit(entry['downloadUrl']).path)).name
        path = directory / name
        if not name or not path.is_file():
            sys.exit(f'file not found: {path}')
        entry['fileSize'] = path.stat().st_size
        entry['checksum'] = digest(path)
        entry['platformSha1'] = digest(path, hashlib.sha1)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--revision', type=int, required=True, help='must be higher than the previous catalog')
    ap.add_argument('--mods-directory', type=Path, help='rehash only the preset JARs named by the bundled catalog')
    ap.add_argument('--edge-version', help='Edge version (required when an edge client is listed)')
    ap.add_argument('--nova-version', help='Nova version (required when a nova client is listed)')
    ap.add_argument('--launcher-version')
    ap.add_argument('--channel', default='release')
    ap.add_argument('--changelog', default='')
    ap.add_argument('--recommended-nova', help='game version marked as recommended')
    ap.add_argument('--client', action='append', default=[])
    ap.add_argument('--launcher', action='append', default=[])
    ap.add_argument('--edge-aot')
    ap.add_argument('--out', default=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'catalog.json'))
    a = ap.parse_args()

    if a.mods_directory:
        if any((a.client, a.launcher, a.edge_aot, a.edge_version, a.nova_version, a.launcher_version,
                a.changelog, a.recommended_nova, a.channel != 'release')):
            ap.error('--mods-directory preserves the existing catalog metadata')
        doc = json.loads(Path(__file__).with_name('catalog.json').read_text(encoding='utf-8'))
        if a.revision <= doc['revision']:
            ap.error('--revision must exceed the bundled revision')
        refresh_mods(doc, a.mods_directory)
        clients, launcher = doc['clients'], doc['launcher']
    else:
        clients, launcher = build_entries(ap, a)
    write_catalog(a, clients, launcher)


def build_entries(ap, a):
    clients = []
    for spec in a.client:
        key, path, url = split_spec(spec)
        product, _, game = key.partition(':')
        product = product.upper()
        if product not in ('EDGE', 'NOVA'):
            sys.exit(f'unknown product {product}')
        if product == 'NOVA' and not game:
            sys.exit('nova entries need a game version: nova:1.21.11=...')
        version = a.edge_version if product == 'EDGE' else a.nova_version
        if not version or not version.strip():
            ap.error(f'{product} needs --{product.lower()}-version')
        clients.append({
            'channel': a.channel,
            'versionType': product,
            'versionName': version.strip(),
            'gameVersion': game or None,
            'artifactSourceType': 'external_url',
            'downloadUrl': url,
            'fileSize': os.path.getsize(path),
            'checksum': digest(path),
            'platformSha1': digest(path, hashlib.sha1),
            'recommended': product == 'EDGE' or game == a.recommended_nova,
            'changelog': a.changelog or None,
        })

    if a.edge_aot:
        _, path, url = split_spec('aot=' + a.edge_aot)
        edge = [c for c in clients if c['versionType'] == 'EDGE']
        if not edge:
            sys.exit('--edge-aot needs an edge --client entry')
        edge[0].update({'aotDownloadUrl': url, 'aotFileSize': os.path.getsize(path), 'aotChecksum': digest(path)})

    launcher = []
    for spec in a.launcher:
        if not a.launcher_version:
            sys.exit('--launcher needs --launcher-version')
        target, path, url = split_spec(spec)
        launcher.append({
            'version': a.launcher_version,
            'target': target,
            'downloadUrl': url,
            'fileSize': os.path.getsize(path),
            'checksum': digest(path),
            'mandatory': False,
            'notes': a.changelog or None,
        })

    return clients, launcher


def write_catalog(a, clients, launcher):
    doc = {
        'schema': 1,
        'revision': a.revision,
        'generatedAt': datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat(),
        'clients': clients,
        'launcher': launcher,
    }
    with open(a.out, 'w') as f:
        json.dump(doc, f, indent=2, ensure_ascii=False)
        f.write('\n')
    print(f'wrote {a.out}: {len(clients)} client entries, {len(launcher)} launcher entries')

if __name__ == '__main__':
    main()
