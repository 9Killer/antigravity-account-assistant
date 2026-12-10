import importlib.util
import subprocess
import sys
import os
import hashlib
import json
from contextlib import contextmanager, ExitStack
from pathlib import Path
import sqlite3
import tempfile
import time
import uuid

source = Path(__file__).resolve().parent/'src/engine.py'
sys.path.insert(0, str(source.parent))
spec = importlib.util.spec_from_file_location('engine', source)
engine = importlib.util.module_from_spec(spec)
spec.loader.exec_module(engine)

with tempfile.TemporaryDirectory() as temp:
    base = Path(temp).resolve()
    engine.ROOT = base/'private'
    engine.ROOT.mkdir()
    engine.AGY = base/'fake-agy'
    project = base/'workspace'
    project.mkdir()
    a,b = str(uuid.uuid4()),str(uuid.uuid4())
    previous = str(uuid.uuid4())
    cli_path = Path('.gemini/antigravity-cli')
    shared = engine.ROOT/'conversations'
    shared.mkdir()
    (shared/(previous+'.db')).touch()
    for account in (a,b):
        cli = engine.ROOT/'profiles'/account/cli_path
        (cli/'cache').mkdir(parents=True)
        (cli/'conversations').symlink_to(shared,target_is_directory=True)
        engine.save(cli/'cache/last_conversations.json',{str(project):previous})
    engine.save(engine.ROOT/'projects.json',{str(project):previous})

    engine.AGY.write_text('''#!/usr/bin/python3
from pathlib import Path
import sys, sqlite3, json, time, uuid, os, subprocess
project = Path.cwd()
cli = Path.home()/'.gemini/antigravity-cli'
account = Path.home().name
name = os.environ.get('TEST_WINDOW','single')
args = sys.argv[1:]
cid = args[args.index('--conversation')+1] if '--conversation' in args else str(uuid.uuid4())
if '--settings' in args:
    (project/('override-'+name)).write_text(args[args.index('--settings')+1])
with sqlite3.connect(cli/'conversations'/(cid+'.db')) as db:
    db.execute('create table if not exists turns (account text)')
    db.execute('insert into turns values (?)',(account,))
index = cli/'cache/last_conversations.json'
index.write_text(json.dumps({str(project):cid}))
command = json.loads((cli/'settings.json').read_text())['statusLine']['command']
subprocess.run(command, shell=True, input=json.dumps({'conversation_id':cid}), text=True,check=True)
(project/('ready-'+name)).write_text(cid)
for _ in range(400):
    if (project/('exit-'+name)).exists():
        break
    time.sleep(.025)
else:
    sys.exit(1)
''')
    engine.AGY.chmod(0o700)

    runner = base/'runner.py'
    runner.write_text(f"""from pathlib import Path
import sys
sys.path.insert(0, {str(source.parent)!r})
import engine
engine.ROOT = Path({str(engine.ROOT)!r})
engine.AGY = Path({str(engine.AGY)!r})
raise SystemExit(engine.main(['terminal', *sys.argv[1:]]))
""")

    @contextmanager
    def window(account, name, args=()):
        ready, leave = project/('ready-'+name), project/('exit-'+name)
        ready.unlink(missing_ok=True)
        leave.unlink(missing_ok=True)
        engine.save(engine.ROOT/'selected.json',account)
        process = subprocess.Popen([sys.executable,'-B',str(runner),*args],cwd=project,
                                   env=dict(os.environ,TEST_WINDOW=name,HOME=str(base/'primary-home')))
        try:
            deadline = time.monotonic()+5
            while not ready.exists() and process.poll() is None and time.monotonic()<deadline:
                time.sleep(.025)
            assert ready.exists(), f'{name} did not start (exit {process.returncode})'
            yield ready.read_text()
        finally:
            leave.touch()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
            assert process.returncode == 0, (name, process.returncode)

    def latest(account):
        return engine.conversation(engine.ROOT/'profiles'/account,str(project))

    with window(a,"first"):
        engine.save(engine.ROOT/"selected.json",b)
    a_id = latest(a)
    assert a_id and a_id != previous
    assert latest(b) is None
    with window(b,"second"): pass
    b_id = latest(b)
    assert b_id and b_id not in (a_id,previous)
    with window(a,"continue",["-c"]): pass
    assert latest(a) == a_id
    assert latest(b) == b_id
    for account,cid,count in ((a,a_id,2),(b,b_id,1)):
        home = engine.ROOT/'profiles'/account
        assert not (home/cli_path/'conversations').is_symlink()
        with sqlite3.connect(engine.owned_database(home,cid)) as db:
            assert db.execute('select account from turns').fetchall() == [(account,)]*count
        assert len(list((engine.ROOT/'backups'/account).rglob('*.db'))) == count
    try:
        engine.worker('chat',b,str(project),a_id)
    except ValueError:
        pass
    else:
        raise AssertionError('Explicitly resuming another account’s session should fail')
    assert (shared/(previous+'.db')).exists()
    assert not list(engine.ROOT.glob('*.active.json'))
    def backups(account, cid):
        return list((engine.ROOT/'backups'/account).glob('*/'+cid+'/*.db'))

    # The first terminal exits while the second owns the native last-used index.
    with ExitStack() as active:
        first = ExitStack()
        active.enter_context(first)
        one = first.enter_context(window(a,'one'))
        two = active.enter_context(window(a,'two'))
        assert len({one,two,a_id,b_id}) == 4
        assert latest(a) == two
        first.close()
        assert len(backups(a,one)) == 1 and not backups(a,two)
    assert len(backups(a,two)) == 1

    # The legacy directory lock held by an unmodified 4.5 process must not
    # stop new workers, and the second account still gets its own DB namespace.
    legacy = hashlib.sha256(str(project).encode()).hexdigest()+'.session.lock'
    with engine.lock(legacy,False), window(a,'resume-one',['--conversation',one]) as x:
        with window(a,'resume-two',['-r',two]) as y, window(b,'other',['--continue']) as z:
            assert (x,y,z) == (one,two,b_id)
            assert len(list(engine.ROOT.glob('chat-*/worker.active.json'))) == 3
    assert not list(engine.ROOT.glob('chat-*'))
    assert len(backups(a,one)) == len(backups(a,two)) == len(backups(b,b_id)) == 2
    print('PASS: same-directory new and resumed chats overlap, legacy worker coexists, account histories and backups stay separate.')

    # Exercise the terminal entry point with a real primary/secondary layout in the fixture.
    engine.save(engine.ROOT/'keychain-account.json', a)
    primary_settings = base/'primary-home'/cli_path/'settings.json'
    primary_settings.parent.mkdir(parents=True)
    secondary_settings = engine.ROOT/'profiles'/b/cli_path/'settings.json'
    local = engine.read(secondary_settings,{})
    local.update(permissions={'local':'ask'}, trustedWorkspaces=['secondary-only'])
    engine.save(secondary_settings,local)
    source_settings = dict(model='first-model', altScreenMode='on', permissions={'primary':'allow'},
                           trustedWorkspaces=['primary-only'], statusLine={'command':'/usr/bin/true'})
    engine.save(primary_settings,source_settings)
    config = base/'primary-home'/'.gemini/config'
    config.mkdir()
    (config/'AGENTS.md').write_text('Shared instructions')
    (config/'skills').mkdir()
    (config/'memory').mkdir()
    def assert_shared():
        actual = engine.read(secondary_settings,{})
        assert 'statusline.py' in actual.pop('statusLine')['command']
        assert actual == {k:v for k,v in source_settings.items() if k != 'statusLine'}
    with window(b,'preferences') as cid:
        assert latest(b) == cid
        assert_shared()
        profile = secondary_settings.parents[1]/'config'
        assert (profile/'AGENTS.md').resolve() == config/'AGENTS.md'
        assert (profile/'skills').resolve() == config/'skills'
        assert not (profile/'memory').exists()
    source_settings.update(model='second-model',altScreenMode='off')
    engine.save(primary_settings,source_settings)
    with window(b,'latest-preferences',['-c']) as resumed:
        assert resumed == cid
        assert_shared()
    with window(b,'explicit-model',['--model','manual']):
        assert not (project/'override-explicit-model').exists()
    with window(b,'explicit-settings',['--settings','{"model":"manual"}']):
        assert engine.read(project/'override-explicit-settings',{}) == dict(model='manual')
    assert engine.read(primary_settings,{}) == source_settings
    print('PASS: new and resumed sessions pick up shared settings, permissions and resources; explicit options and account-local history survive.')

    # The user's configuration remains discoverable with no keychain mapping.
    (engine.ROOT/'keychain-account.json').unlink()
    source_settings.update(model='unmapped-model')
    engine.save(primary_settings,source_settings)
    with window(b,'unmapped-config'):
        assert_shared()
        assert (profile/'AGENTS.md').resolve() == config/'AGENTS.md'
    primary_settings.unlink()
    with window(b,'missing-user-settings'):
        assert engine.read(secondary_settings,{})['model'] == 'unmapped-model'
    print('PASS: user configuration works without an account mapping and missing files preserve profile settings.')
