"""Read a status-line update from the real CLI without sending a model prompt."""
import errno
import fcntl
import json
import os
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from ui_language import localized
import pty
import re
import select
import signal
import struct
import termios
import time

from engine import AGY, ROOT, account_env, read


class LoginRequired(Exception):
    pass


def needs_login(output):
    clean = re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', output).lower()
    compact = b' '.join(clean.split())
    return (
        b'invalid_grant' in compact
        or b'token has been expired or revoked' in compact
        or b'paste the authorization code' in compact
        or b'open this link in a browser to log in with google' in compact
    )


def probe(account):
    home, env = account_env(account)
    cache = ROOT / 'usage' / (account + '.json')
    settings = read((ROOT/'profiles'/account)/'.gemini/antigravity-cli/settings.json', {})
    # Never initiate browser authorization from a background quota check.
    if account != read(ROOT/'keychain-account.json', None):
        if not (home/'.gemini/antigravity-cli/antigravity-oauth-token').exists():
            raise LoginRequired()
    else:
        env["HOME"] = str(Path.home())
        import subprocess
        if subprocess.run(['/usr/bin/security','find-generic-password','-a','antigravity','-s','gemini'],
                          stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode:
            raise LoginRequired()
    env.update(TERM='xterm-256color', COLORTERM='truecolor', BROWSER='/usr/bin/false')
    start = time.time()
    pid, fd = pty.fork()
    if not pid:
        fcntl.ioctl(0,termios.TIOCSWINSZ,struct.pack('HHHH',42,130,0,0))
        os.chdir(str(ROOT))
        os.execve(str(AGY),[str(AGY),'--settings',json.dumps({'statusLine':settings['statusLine']})],env)
    output = b''
    exited = False
    try:
        while time.time()-start < 22:
            latest = read(cache,{})
            identity = read(ROOT/'identities'/(account+'.json'), {})
            if identity.get('checked',0) >= start and latest.get('updated',0) >= start and latest.get('plan') and latest.get('rows'):
                return
            if select.select([fd],[],[],0.25)[0]:
                try:
                    block = os.read(fd,65536)
                except OSError as err:
                    if err.errno==errno.EIO: break
                    raise
                if not block: break
                output = (output + block)[-16384:]
                if needs_login(output):
                    raise LoginRequired()
                if b'\x1b[6n' in block: os.write(fd,b'\x1b[1;1R')
            if os.waitpid(pid,os.WNOHANG)[0]:
                exited=True
                break
        if read(ROOT/'identities'/(account+'.json'), {}).get('checked',0) >= start: return
        raise ValueError(localized('尚未取得最新套餐数据。可在所选账号的 agy 中输入 /usage 后查看。', "New plan data is unavailable. Check /usage in the selected account's CLI."))
    finally:
        try:
            if not exited:
                # Ask the native terminal UI to quit before closing its PTY.
                try:
                    os.write(fd,b'\x03\x03')
                except OSError as error:
                    if error.errno != errno.EIO: raise
                for sig, delay in [(None, 2.5),(signal.SIGTERM, 2.5),(signal.SIGKILL, 2)]:
                    if sig is not None:
                        try: os.kill(pid,sig)
                        except ProcessLookupError: pass
                    deadline = time.monotonic()+delay
                    while time.monotonic()<deadline:
                        if os.waitpid(pid,os.WNOHANG)[0]:
                            exited = True
                            break
                        if select.select([fd],[],[],.05)[0]:
                            try: os.read(fd,65536)
                            except OSError as error:
                                if error.errno != errno.EIO: raise
                            time.sleep(.01)
                    if exited: break
                if not exited: raise RuntimeError(localized('临时用量查询未能退出，请稍后重试。', 'The temporary usage check did not exit. Try again later.'))
        finally:
            os.close(fd)

if __name__=='__main__':
    try: probe(sys.argv[1]); print(localized('已检查登录状态。', 'Sign-in status checked.'))
    except LoginRequired: sys.exit(20)
    except Exception as exc: print(str(exc)); sys.exit(1)
