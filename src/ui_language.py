"""Resolve assistant-owned terminal messages without touching CLI account data."""
import os
import re
import subprocess
from functools import lru_cache


def _default(domain, key):
    try:
        p = subprocess.run(['/usr/bin/defaults', 'read', domain, key], capture_output=True,
                           text=True, timeout=2)
        return p.stdout.strip() if p.returncode == 0 else ''
    except (OSError, subprocess.SubprocessError):
        return ''


@lru_cache(maxsize=1)
def language():
    choice = os.environ.get('AGYDESK_LANGUAGE') or _default('local.agydesk.launcher', 'AgyDeskLanguage')
    if choice in ('zh', 'en'):
        return choice
    pref = _default('local.agydesk.launcher', 'AppleLanguages') or _default('-g', 'AppleLanguages')
    first = re.search(r'[A-Za-z]+', pref)
    return 'zh' if first and first.group().lower() == 'zh' else 'en'


def localized(zh, en):
    return zh if language() == 'zh' else en
