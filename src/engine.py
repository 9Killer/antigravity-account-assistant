"""Launch the native Antigravity CLI with the selected account and its own history."""
import contextlib
import fcntl
import hashlib
import json
import os
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from ui_language import localized
import shlex
import sqlite3
import subprocess
import tempfile
import time
import uuid

ROOT = Path.home() / 'Library/Application Support/AgyDesk'
# Keep the native binary distinct from the helper's terminal entry point.
AGY = next((p for p in (Path('/opt/homebrew/bin/agy'), Path('/usr/local/bin/agy'))
            if p.is_file() and os.access(p, os.X_OK)), Path('/opt/homebrew/bin/agy'))
GHOSTTY = Path('/Applications/Ghostty.app')
os.umask(0o077)


def read(path, fallback):
    try:
        return json.loads(path.read_text())
    except FileNotFoundError:
        return fallback


def save(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, mode='w', delete=False) as f:
        json.dump(data, f, ensure_ascii=False)
        f.flush()
        os.fsync(f.fileno())
    os.replace(f.name, path)


@contextlib.contextmanager
def lock(name, blocking=True):
    with (ROOT / name).open('a') as f:
        fcntl.flock(f, fcntl.LOCK_EX | (0 if blocking else fcntl.LOCK_NB))
        yield


def running(name='session.lock'):
    try:
        with lock(name, False):
            return False
    except BlockingIOError:
        return True


# These are user configuration entries. Other directories hold account state,
# including project data, memory, credentials and conversations.
SHARED_CONFIG = ('config.json', 'mcp_config.json', 'AGENTS.md', 'skills',
                 'plugins', 'mcp', 'sidecars', 'node_modules')


def share_config(source, home):
    target = home / '.gemini/config'
    if not source.is_dir() and not target.is_dir():
        return
    target.mkdir(parents=True, exist_ok=True)
    for name in SHARED_CONFIG:
        original, entry = source/name, target/name
        if entry.is_symlink() and os.readlink(entry) == str(original):
            if not original.exists():
                entry.unlink()
            continue
        if not original.exists():
            continue
        if entry.exists() or entry.is_symlink():
            backup = Path(tempfile.mkdtemp(prefix='config-', dir=home))
            entry.rename(backup/name)
        entry.symlink_to(original, target_is_directory=original.is_dir())


def account_env(account):
    account = str(uuid.UUID(account))
    home = ROOT / 'profiles' / account
    cli = home / '.gemini/antigravity-cli'
    cli.mkdir(parents=True, exist_ok=True)
    user_home = Path.home()
    # The mapping only selects the native account's credential and history backend.
    uses_keychain = account == read(ROOT/'keychain-account.json', None)
    session_home = user_home if uses_keychain else home
    conversation_folder(session_home)
    settings_path = cli / 'settings.json'
    command = ['/usr/bin/python3', str(Path(__file__).with_name('statusline.py').resolve()),
               str(ROOT/'usage'/(account+'.json'))]
    with lock('config-'+account+'.lock'):
        local_settings = read(settings_path, {})
        settings = local_settings.copy()
        if session_home != user_home:
            # Discover user configuration even when no account uses the keychain.
            try:
                shared = read(user_home/'.gemini/antigravity-cli/settings.json', None)
            except (OSError, ValueError):
                shared = None
            if isinstance(shared, dict):
                settings = shared.copy()
                status_line = settings.get('statusLine')
                if isinstance(status_line, dict) and isinstance(status_line.get('command'), str):
                    command.append(status_line['command'])
            share_config(user_home/'.gemini/config', session_home)
        settings['statusLine'] = {'type':'command','command':shlex.join(command)}
        if settings != local_settings:
            save(settings_path, settings)
    env = os.environ.copy()
    for key in list(env):
        if key.startswith(('GEMINI_', 'GOOGLE_', 'CLOUDSDK_', 'AGY_', 'ANTIGRAVITY_', 'XDG_')):
            del env[key]
    env['HOME'] = str(session_home)
    if not uses_keychain:
        env['AGY_CLI_FORCE_FILE_TOKEN_STORAGE'] = '1'
    env['PATH'] = '/opt/homebrew/bin:/usr/local/bin:' + env.get('PATH', '/usr/bin:/bin')
    return session_home, env


def session_args(account, args=()):
    primary = read(ROOT/'keychain-account.json', None)
    if not primary:
        return []
    source = Path.home()/'.gemini/antigravity-cli/settings.json'
    if account != primary:
        return []

    if args and args[0] not in ('-c','--continue','--conversation','--resume','-r'):
        return []
    original = read(source, {}).get('statusLine', {}).get('command', '')
    callback = shlex.join(['/usr/bin/python3', str(Path(__file__).with_name('statusline.py').resolve()),
                           str(ROOT/'usage'/(account+'.json')), original])
    return ['--settings',json.dumps({'statusLine':{'type':'command','command':callback}})]


def conversation_folder(home):
    folder = home/'.gemini/antigravity-cli/conversations'
    legacy = (ROOT/'conversations').resolve()
    with lock('conversation-layout.lock'):
        if folder.is_symlink():
            if folder.resolve() != legacy:
                raise ValueError(localized('会话目录指向了其他位置。', 'The conversation folder points to another location.'))
            # Detach the old shared folder without touching any of its files.
            folder.unlink()
        folder.mkdir(parents=True, exist_ok=True)
        if home == Path.home():
            for entry in folder.glob('*.db'):
                if entry.is_symlink() and entry.resolve().parent == legacy:
                    entry.unlink()
    return folder


def owned_database(home, cid):
    path = home/'.gemini/antigravity-cli/conversations'/(str(uuid.UUID(cid))+'.db')
    return path if not path.parent.is_symlink() and not path.is_symlink() and path.is_file() else None


def conversation(home, project):
    index = read(home / '.gemini/antigravity-cli/cache/last_conversations.json', {})
    value = index.get(project)
    return str(uuid.UUID(value)) if value and owned_database(home,value) else None


def snapshot(account, project, cid, source):
    folder = ROOT / 'backups' / account / hashlib.sha256(project.encode()).hexdigest() / cid
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=folder, delete=False, suffix='.partial') as temp:
        stage = Path(temp.name)
    try:
        with contextlib.closing(sqlite3.connect(source.as_uri()+'?mode=ro', uri=True)) as src:
            with contextlib.closing(sqlite3.connect(stage)) as dst:
                src.backup(dst)
                if dst.execute('PRAGMA quick_check').fetchone() != ('ok',):
                    raise ValueError(localized('会话备份完整性校验失败。', 'The conversation backup failed its integrity check.'))
        with lock('backup-retention.lock'):
            stage.rename(folder / (str(time.time_ns())+'.db'))
            for old in sorted(folder.glob('*.db'))[:-3]:
                old.unlink()
    finally:
        stage.unlink(missing_ok=True)


@contextlib.contextmanager
def active_worker(key, action, account, project):
    active = ROOT/(str(key)+'.active.json')
    with lock(str(key)+'.session.lock', False):
        with lock('control.lock'):
            save(active, dict(account=account, project=project, action=action))
        try:
            yield
        finally:
            with lock('control.lock'):
                active.unlink(missing_ok=True)


def worker(action, account, project, explicit=None, resume_latest=False):
    home, env = account_env(account)
    if action == 'login':
        with active_worker('login-'+account, action, account, project):
            result = subprocess.call([AGY, 'acp', '--login'], env=env, cwd=project)
            if result == 0:
                (ROOT/'identities'/(account+'.json')).unlink(missing_ok=True)
                (ROOT/'usage'/(account+'.json')).unlink(missing_ok=True)
                print(localized('授权成功。请在助手中点击「刷新」读取 Google 邮箱和额度。', 'Signed in. Choose Refresh in the assistant to load your email and quota.'), flush=True)
            return result

    # Native agy records the last conversation per directory. Only consult that
    # shared index for an explicit continue, never to identify an exiting window.
    cid = explicit or (conversation(home,project) if resume_latest else None)
    args = [AGY, *session_args(account)]
    if cid:
        cid = str(uuid.UUID(cid))
        if not owned_database(home,cid):
            raise ValueError(localized('当前账号的会话目录中找不到此会话。', 'This conversation was not found in the current account.'))
        args.extend(['--conversation',cid])

    with tempfile.TemporaryDirectory(prefix='chat-', dir=ROOT) as temp:
        run = Path(temp)
        env['AGY_DESK_CHAT_RUN'] = run.name
        with active_worker(Path(run.name)/'worker', action, account, project):
            code = subprocess.call(args, cwd=project, env=env)
            # A terminal can switch conversations using /resume while it is open.
            ids = {marker.stem for marker in run.glob('*.seen')}
            if cid:
                ids.add(cid)
            for current in sorted(ids):
                if source := owned_database(home,current):
                    snapshot(account,project,current,source)
            return code


def open_login(account):
    account = str(uuid.UUID(account))
    if running('login-'+account+'.session.lock'):
        raise ValueError(localized('此账号已有登录窗口。', 'A sign-in window is already open for this account.'))
    subprocess.run(['/usr/bin/open','-na',str(GHOSTTY),'--args',
                    '-e','/usr/bin/python3','-B',str(Path(__file__).resolve()),'worker','login',account,str(ROOT)],check=True)
    return localized('请在 Google 官方页面完成授权。', "Complete sign-in on Google's official page.")


def terminal(args):
    account = read(ROOT/'selected.json', None)
    if not account:
        os.execv(str(AGY), [str(AGY), *args])
    if not args or args in (['-c'], ['--continue']):
        return worker('chat',account,os.getcwd(),resume_latest=bool(args))
    if len(args)==2 and args[0] in ('--conversation','--resume','-r'):
        return worker('chat',account,os.getcwd(),str(uuid.UUID(args[1])))
    _, env = account_env(account)
    extra = session_args(account, args)
    os.execve(str(AGY), [str(AGY), *extra, *args], env)


def main(args):
    ROOT.mkdir(parents=True, exist_ok=True, mode=0o700)
    if args[0] == 'terminal':
        return terminal(args[1:])
    if args[0] == 'state':
        with lock('control.lock'):
            # Include workers launched before the upgrade until they exit.
            paths = [*ROOT.glob('*.active.json'), *ROOT.glob('chat-*/worker.active.json')]
            sessions = [read(path,{}) for path in paths
                        if running(path.relative_to(ROOT).as_posix().replace('.active.json','.session.lock'))]
            state = next((x for x in sessions if x.get('action')=='chat'),next(iter(sessions),{}))
            state['chatCount'] = sum(entry.get('action') == 'chat' for entry in sessions)
            if len(args) > 1:
                account = str(uuid.UUID(args[1]))
                state['identities'] = {p.stem:read(p,{}).get('email','') for p in (ROOT/'identities').glob('*.json')}
                state['usage'] = read(ROOT/'usage'/(account+'.json'), {})
            print(json.dumps(state))
    elif args[0] == 'probe':
        return subprocess.call(['/usr/bin/python3','-B',str(Path(__file__).with_name('probe.py')),str(uuid.UUID(args[1]))])
    elif args[0] == 'open':
        if args[1] != 'login': raise ValueError(localized('请在终端启动 agy。', 'Start agy in a terminal.'))
        print(open_login(args[2]))
    elif args[0] == 'worker':
        return worker(*args[1:])
    return 0


if __name__ == '__main__':
    try:
        result = main(sys.argv[1:])
        if result and sys.argv[1]=='worker' and sys.stdin.isatty():
            input(localized('agy 已退出。按回车关闭窗口。', 'agy exited. Press Return to close.'))
        sys.exit(result)
    except Exception as error:
        message = str(error) or type(error).__name__
        print(localized('Agy 账号助手：', 'AgyDesk: ')+message, file=sys.stderr, flush=True)
        if len(sys.argv)>1 and sys.argv[1]=='worker' and sys.stdin.isatty():
            input(localized('按回车关闭窗口。', 'Press Return to close.'))
        sys.exit(1)
