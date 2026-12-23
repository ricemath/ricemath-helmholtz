#!/usr/bin/env bash
# Java workflow helpers; the project gate uses only the installed JDK.
set -euo pipefail
case "${1:-}" in
  setup)
    python3 - <<'PY'
import os
from pathlib import Path
import platform
import tarfile
import urllib.request
import zipfile

system = {'Linux': 'linux', 'Darwin': 'mac', 'Windows': 'windows'}[platform.system()]
arch = {'AMD64': 'x64', 'x86_64': 'x64', 'arm64': 'aarch64', 'aarch64': 'aarch64'}[platform.machine()]
root = Path(os.environ['RUNNER_TEMP']) / 'helmholtz-jdk'
root.mkdir(exist_ok=True)
archive = root / ('jdk.zip' if system == 'windows' else 'jdk.tar.gz')
url = f'https://api.adoptium.net/v3/binary/latest/25/ga/{system}/{arch}/jdk/hotspot/normal/eclipse'
with urllib.request.urlopen(url, timeout=120) as response:
    archive.write_bytes(response.read())
if system == 'windows':
    with zipfile.ZipFile(archive) as source:
        source.extractall(root)
else:
    with tarfile.open(archive) as source:
        source.extractall(root, filter='data')
home = next(path for path in root.iterdir() if path.is_dir())
if system == 'mac':
    home = home / 'Contents' / 'Home'
with open(os.environ['GITHUB_ENV'], 'a') as output:
    output.write(f'JAVA_HOME={home}\n')
with open(os.environ['GITHUB_PATH'], 'a') as output:
    output.write(f'{home / "bin"}\n')
PY
    ;;
  replay)
    mkdir -p target/java-tests
    javac --release 22 -Xlint:all -Werror -cp "$2" -d target/java-tests java/src/test/java/*.java
    cargo run --offline --locked -j 2 --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/java-tests/fixture_results.tsv
    java --enable-native-access=ALL-UNNAMED -cp target/java-tests JarTest "$2" target/java-tests/fixture_results.tsv
    ;;
  *) echo 'usage: bash java/ci.sh setup | replay JAR' >&2; exit 1 ;;
esac
