import re
import subprocess
from pathlib import Path

BASE_ADDRESS = 0x80400000
STEP = 0x20000
linker = Path('src/linker.ld')
original = linker.read_text()
apps = sorted(Path('src/bin').glob('*.rs'))
assert 0 < len(apps) <= 4, 'Expected 1..=4 applications'
try:
    for app_id, app in enumerate(apps):
        address = BASE_ADDRESS + STEP * app_id
        text, count = re.subn(r'BASE_ADDRESS\s*=\s*0x[0-9a-fA-F]+\s*;',
                             f'BASE_ADDRESS = {address:#x};', original)
        assert count == 1, 'Expected one BASE_ADDRESS in linker.ld'
        linker.write_text(text)
        # Cargo must relink after the external linker script changes.
        # A timestamp update of this app also makes this explicit to Cargo.
        app.touch()
        subprocess.run(['cargo', 'build', '--bin', app.stem, '--release'], check=True)
        print(f'[build.py] application {app.stem} start with address {address:#x}', flush=True)
finally:
    linker.write_text(original)
