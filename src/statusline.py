"""Keep only provider-reported plan/quota; never log the incoming session payload."""
import re
import json
import math
import os
from pathlib import Path
import sys
import tempfile
import time
import uuid


def number(value):
    return type(value) in (int, float) and math.isfinite(value)


def collect(data):
    plan = data.get('plan_tier')
    plan = plan[:80] if isinstance(plan, str) else ''
    rows = []
    quotas = data.get('quota')
    for key, bucket in (quotas.items() if isinstance(quotas, dict) else ()):
        if not isinstance(bucket, dict):
            continue
        if bucket.get('disabled') is True:
            rows.append(dict(name=key[:100], availability='disabled'))
            continue
        fraction = bucket.get('remaining_fraction')
        amount = bucket.get('remaining_amount')
        if number(fraction) and 0 <= fraction <= 1:
            value = f'{fraction * 100:.0f}%'
        elif number(amount):
            value = f'{amount:g}'
        else:
            continue
        rows.append(dict(name=key[:100], remaining=value, reset=str(bucket.get('reset_time') or '')[:45]))
    return dict(plan=plan, rows=rows, updated=time.time())


def capture(path, data):
    # The callback inherits the private run directory of its terminal. Retain
    # only the conversation ID for backup; the shared last-used index can change.
    run = os.environ.get('AGY_DESK_CHAT_RUN', '')
    if re.fullmatch(r'chat-[a-zA-Z0-9_-]+', run):
        for field in ('conversation_id', 'session_id'):
            try:
                cid = str(uuid.UUID(str(data.get(field, ''))))
            except ValueError:
                continue
            try:
                (path.parent.parent/run/(cid+'.seen')).touch()
            except FileNotFoundError:
                pass  # The terminal already exited.
            break
    email = data.get('email')
    if isinstance(email, str) and len(email) <= 254 and re.fullmatch(r'[^@\s\x00-\x1f]+@[^@\s\x00-\x1f]+\.[^@\s\x00-\x1f]+', email):
        identity = path.parent.parent/'identities'/path.name
        identity.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(mode='w', dir=identity.parent, delete=False) as f:
            json.dump({'email':email, 'checked':time.time()}, f)
        os.replace(f.name, identity)
    record = collect(data)
    if not (record['plan'] or record['rows']):
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode='w', dir=path.parent, delete=False) as f:
        json.dump(record, f)
    os.replace(f.name, path)


if __name__ == '__main__':
    os.umask(0o077)
    payload = json.load(sys.stdin)
    capture(Path(sys.argv[1]), payload)
    model = payload.get('model') or {}
    if len(sys.argv)>2 and sys.argv[2]:
        import subprocess
        result = subprocess.run(['/bin/sh','-c',sys.argv[2]],input=json.dumps(payload).encode())
        sys.exit(result.returncode)
    print(' · '.join(x for x in (model.get('display_name'),payload.get('plan_tier')) if isinstance(x,str)))
