"""Connect one assistant login sheet to its dedicated CLI subprocess."""
import os
import re
import selectors
import subprocess
import sys
import time
import uuid
from urllib.parse import urlsplit

from engine import AGY, ROOT, account_env, lock


def authorize(account, source, open_browser):
    account = str(uuid.UUID(account))
    with lock('login-' + account + '.session.lock', False):
        _, env = account_env(account)
        with subprocess.Popen([AGY, 'acp', '--login'], cwd=ROOT, env=env,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT) as cli:
            try:
                pending = b''
                code = b''
                opened = submitted = False
                deadline = time.monotonic() + 600
                with selectors.DefaultSelector() as events:
                    events.register(cli.stdout, selectors.EVENT_READ)
                    events.register(source, selectors.EVENT_READ)
                    while time.monotonic() < deadline:
                        for event, _ in events.select(1):
                            stream = event.fileobj
                            data = os.read(stream.fileno(), 4096)
                            if stream is source:
                                if not data:
                                    return False
                                if submitted:
                                    continue
                                code += data
                                if len(code) > 2048:
                                    return False
                            elif not data:
                                return submitted and cli.wait(timeout=5) == 0
                            elif not opened:
                                pending += data
                                if len(pending) > 65536:
                                    return False
                                lines = pending.split(b'\n')
                                pending = lines.pop()
                                for line in lines:
                                    url = line.strip().decode(errors='replace')
                                    if url.startswith('https://') and urlsplit(url).netloc == 'accounts.google.com':
                                        open_browser(url)
                                        opened = True
                                        break
                            if opened and not submitted and b'\n' in code:
                                if not re.fullmatch(rb'[A-Za-z0-9/_.~-]{8,2048}\n', code):
                                    return False
                                cli.stdin.write(code)
                                cli.stdin.flush()
                                submitted = True
                                code = b''
                return False
            finally:
                if cli.poll() is None:
                    cli.kill()


def open_browser(url):
    subprocess.run(['/usr/bin/open', url], check=True, stdout=subprocess.DEVNULL,
                   stderr=subprocess.DEVNULL)


if __name__ == '__main__':
    try:
        account = str(uuid.UUID(sys.argv[1]))
        if not authorize(account, sys.stdin.buffer, open_browser):
            sys.exit(1)
        for directory in ('identities', 'usage'):
            (ROOT / directory / (account + '.json')).unlink(missing_ok=True)
    except Exception:
        sys.exit(1)
