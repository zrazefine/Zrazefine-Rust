"""Drive a fresh integrated world through horizon-ctl using the built Disabilities package."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import agent_control_e2e as control
import lab


def verify(driver):
    driver('wait_for', condition='loaded', timeout=400)
    driver('wait_ready', seconds=400)

    def command(line, expected):
        reply = driver('command', command=line)
        if expected not in json.dumps(reply.get('chat', []), ensure_ascii=False):
            raise AssertionError(f'/{line} expected {expected!r}, received {reply!r}')

    command('dis timer off', 'Timer off.')
    command('dis reset', 'Run reset.')
    command('dis give @a all', '30 active')
    command('disability list @a', 'Parkinson')
    command('dis remove @a all', '0 active')
    command('dis give @a short', '1 active')
    command('dis list @a', 'Short')
    command('attribute @p minecraft:scale get', '0.83')
    command('dis timer 0.05', 'Timer set')
    driver('wait', ticks=65)
    command('dis timer off', 'Timer off.')
    command('dis remove @a short', '1 active')
    command('dis reset', 'Run reset.')
    command('dis list @a', 'none')

    # Exercise each public ID independently, including duplicate grants and
    # removals. The all-mask test alone cannot catch an incorrect ID binding.
    ids = (
        'blind', 'color_blind', 'deaf', 'diabetes', 'schizophrenia', 'mute',
        'seizures', 'cancer', 'ocd', 'amputated_offhand', 'amputated_leg',
        'dyslexia', 'short', 'dementia', 'asthma', 'cerebral_palsy',
        'narcolepsy', 'parkinsons', 'pollen_allergy', 'insomnia', 'arthritis',
        'brittle_bones', 'adhd', 'tourettes', 'vertigo', 'prosopagnosia',
        'scoliosis', 'kleptomania', 'lactose_intolerance', 'anosognosia',
    )
    for condition in ids:
        command(f'dis give @a {condition}', '1 active')
        command(f'disability give @a {condition}', '1 active')
        command(f'dis remove @a {condition}', '0 active')
        command(f'disability remove @a {condition}', '0 active')
    command('dis list @a', 'none')

    # Check the resolved world registries and real HP, not only command announcements.
    driver('command', command='gamemode survival @a')
    driver('command', command='gamerule minecraft:natural_health_regeneration false')
    driver('wait', ticks=5)
    health = driver('state')['player']['health']
    assert health > 4, health
    driver('command', command='damage @p 2 disabilities:asthma')
    driver('wait', ticks=4)
    after = driver('state')['player']['health']
    assert after <= health - 2, f'Custom asthma damage: {health} -> {after}'
    driver('wait', ticks=20)
    driver('command', command='gamemode creative @a')
    driver('command', command='damage @p 1 disabilities:lactose')
    driver('wait', ticks=5)
    # Only lactose carries the original bypasses_invulnerability tag.
    final_health = driver('state')['player']['health']
    assert final_health < after, f'Lactose damage while creative: {after} -> {final_health}'



def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['bin-dir', 'resources', 'package', 'std']:
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    binaries = args.bin_dir.resolve()
    with tempfile.TemporaryDirectory() as temp:
        run = Path(temp)
        home = run / 'game'
        mods = home / 'horizon-mods'
        mods.mkdir(parents=True)
        shutil.copy(args.package, mods / 'disabilities.hmod')
        (home / 'horizon-mods.txt').write_text('mod.disabilities:true\n')
        # Mirror the iOS bundle's adjacent executable and shared Wasm std.
        for name in ['horizon-client', 'horizon-ctl']:
            shutil.copy2(binaries / name, run / name)
        shutil.copy(args.std, run / 'horizon-wasm-std.wasm')
        env = lab.game_env(HORIZON_HOME=home, HORIZON_LAUNCHER_HOME=run / 'launcher',
                           XDG_CONFIG_HOME=run / 'config', XDG_DATA_HOME=run / 'data')
        socket = run / 'control.sock'
        cmd = [run / 'horizon-client', '--resources', args.resources.resolve(),
               '--control-socket', socket, '--creative', '--world', 'DisabilitiesTest']
        with (run / 'game.log').open('w+') as log:
            game = subprocess.Popen(cmd, cwd=home, env=env, stdout=log, stderr=subprocess.STDOUT)
            try:
                deadline = time.monotonic() + 400
                while not socket.exists():
                    if game.poll() is not None or time.monotonic() > deadline:
                        raise RuntimeError('The game failed to open the control socket')
                    time.sleep(0.5)
                driver = control.Cli(run / 'horizon-ctl', socket, home, env)
                verify(driver)
            finally:
                game.terminate()
                try:
                    game.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    game.kill()
                    game.wait()
                log.seek(0)
                print(log.read()[-16000:])


if __name__ == '__main__':
    main()
