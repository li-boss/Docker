import re
import sys
from pathlib import Path

if len(sys.argv) != 2:
    raise SystemExit('Usage: python3 check_qemu.py logs/qemu.log')
text = Path(sys.argv[1]).read_text(errors='replace').replace('\r', '')
rows = re.findall(r'^([ABC]{10}) \[(\d)/5\]$', text, re.M)
expected = [(letter * 10, str(i)) for i in range(1, 6) for letter in 'ABC']
checks = [
    ('student ID', 'Student ID: 24301037' in text),
    ('three applications', '[kernel] num_app = 3' in text),
    ('context sizes', 'TrapContext = 272 bytes, TaskContext = 104 bytes' in text),
    ('15 rows in exact ABC round-robin order', rows == expected),
    ('three successful exits', re.findall(r'Application exited with code (-?\d+)', text) == ['0'] * 3),
    ('all applications completed', text.count('All applications completed!') == 1),
]
for i, address in enumerate(['80400000', '80420000', '80440000']):
    checks.append(('load address app_' + str(i), bool(re.search(r'app_' + str(i) + r' -> 0x' + address + r', size=[1-9]\d*', text))))
for letter in 'abc':
    checks.append(('completion marker ' + letter, text.count('Test write_' + letter + ' OK!') == 1))
failed = []
for title, passed in checks:
    print(('PASS ' if passed else 'FAIL ') + title)
    if not passed:
        failed.append(title)
if failed:
    raise SystemExit(1)
print('PASS all log checks. Keep your actual terminal screenshots as evidence.')
