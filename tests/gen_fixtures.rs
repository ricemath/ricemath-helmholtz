//! Regression checks for fixture formatting without the optional oracle packages.

mod tool_present;
use tool_present::tool_present;

use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HARNESS: &str = r"
from __future__ import annotations
import ast
import math
import sys
from pathlib import Path
from types import SimpleNamespace

source = Path('tools/oracle/gen_fixtures.py').read_text()
tree = ast.parse(source)
functions = {'finish', '_format_rows', 'num', 'header'}
constants = {'VERSION', 'K_FLOOR', 'TINY', 'USELESS', 'COLUMNS'}
tree.body = [node for node in tree.body if
    isinstance(node, ast.ImportFrom) and node.module == '__future__' or
    isinstance(node, ast.FunctionDef) and node.name in functions or
    isinstance(node, (ast.Assign, ast.AugAssign)) and
    any(isinstance(target, ast.Name) and target.id in constants
        for target in (node.targets if isinstance(node, ast.Assign) else [node.target]))]
class GeneratorError(RuntimeError):
    pass
TYPES = {name: SimpleNamespace(eps=eps) for name, eps in
         [('f64', 2.0**-52), ('f32', 2.0**-23)]}
exec(compile(tree, '<generator>', 'exec'))
def row(**overrides):
    fields = dict(function='probe', args=[1], error=None, o=1.0, scale=1.0,
                  x=None, mono='-', group='-', out=0, mirror=lambda m: 1.0)
    fields.update(overrides)
    return SimpleNamespace(**fields)
";

/// Execute only the generator's formatting functions with standard-library inputs.
fn check_python(body: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", &format!("{HARNESS}\n{body}")])
        .current_dir(ROOT)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn generator_has_no_lint_baseline_or_diagnostics() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the generator, when the host lint driver checks it, then no exception is needed.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--generator"])
        .current_dir(ROOT)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn generator_lint_driver_preserves_failures() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given lint errors or launch failures, when the driver checks, then it rejects each one.
    check_python(
        r"
import runpy
from unittest.mock import patch
module = runpy.run_path('tools/lint/check_lints.py')
check = module['check_generator']
namespace = check.__globals__
root = Path.cwd()
with patch.dict(namespace, ruff_pairs=lambda root: {('tools/oracle/gen_fixtures.py', 'F821')}):
    assert check(root) == ['check_lints: tools/oracle/gen_fixtures.py: F821']
with patch.dict(namespace, ruff_pairs=lambda root: {('tools/other.py', 'F821')}):
    assert check(root) == []
def failed_launch(root):
    raise OSError(8, 'Exec format error')
with patch.dict(namespace, ruff_pairs=failed_launch):
    faults = check(root)
    assert len(faults) == 1 and 'Exec format error' in faults[0], faults
with patch.dict(namespace, ruff_pairs=lambda root: set()):
    with patch.object(namespace['tomllib'], 'loads', return_value={
        'lint': {'extend-per-file-ignores': {'tools/oracle/gen_fixtures.py': ['F821']}}}):
        assert check(root) == ['check_lints: generator must not have lint exceptions']
",
    );
}

#[test]
fn formatting_preserves_bounds_order_and_drop_counters() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given exact, noisy and rejected rows, when formatted, then bounds and counters agree.
    check_python(
        r"
for name, mirror in TYPES.items():
    stats = {}
    rows = [row(), row(o=0.0, scale=0.0, mirror=lambda m: 0.0, out=1),
            row(mirror=lambda m: 1.0 + 9 * m.eps),
            row(o=1e-300, scale=1e-300),
            row(o=1e-30, scale=1.0, out=2, mirror=lambda m: 1e-30),
            row(error='InvalidInput:t', mirror=None)]
    if name == 'f32':
        rows.append(row(mirror=lambda m: None))
    lines = finish(rows, name, stats)
    assert len(lines) == 4, lines
    fields = [line.split('\t') for line in lines]
    assert fields[0][9:13] == ['1.0', '1.0', '64', '-'], fields[0]
    assert fields[1][9:13] == ['0.0', '0.0', '16', '-'], fields[1]
    assert fields[2][9:13] == fields[0][9:13]
    assert fields[3][8:] == ['InvalidInput:t'] + ['-'] * 6
    assert stats['tiny ' + name] == 1
    assert stats['useless ' + name] == 1
    assert stats.get('dropped ' + name, 0) == (name == 'f32')
assert finish([], 'f64', {}) == []
",
    );
}

#[test]
fn invalid_mirrors_keep_their_error_messages() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given inconsistent mirrors, when measured, then each diagnostic remains exact.
    check_python(
        r"
cases = [(row(error='NoValue'), 'mirror gives a value on a NoValue row: probe [1]'),
         (row(mirror=None), 'f64 mirror gives no value: probe [1]'),
         (row(mirror=lambda m: math.inf), 'f64 mirror gives no value: probe [1]'),
         (row(scale=0), 'f64 mirror is not exact on a zero row: probe [1]')]
cases[-1][0].mirror = lambda m: 2.0
for value, message in cases:
    try:
        finish([value], 'f64', {})
    except GeneratorError as error:
        assert str(error) == message, str(error)
    else:
        raise AssertionError(message)
",
    );
}

#[test]
fn headers_match_committed_fixture_bytes() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given committed headers, when reformatted, then every character remains unchanged.
    check_python(
        r"
import re
for name, filename in [('f64', 'values.tsv'), ('f32', 'values_f32.tsv')]:
    lines = Path('tests/fixtures', filename).read_text().splitlines()
    expected = [line for line in lines if line.startswith('#')]
    metadata = expected[0].split('; ')
    date = metadata[1].removeprefix('date ')
    platform = SimpleNamespace(python_version=lambda: metadata[2].removeprefix('python '))
    mp = SimpleNamespace(__version__=metadata[3].removeprefix('mpmath '))
    np = SimpleNamespace(__version__=metadata[4].removeprefix('numpy '))
    scipy = SimpleNamespace(__version__=metadata[5].removeprefix('scipy '))
    stats = {}
    for counter in ('dropped', 'useless', 'tiny'):
        stats[counter + ' ' + name] = int(re.search(counter + r' (\d+)', expected[7])[1])
    stats['k ' + name] = {
        function + '/0': int(k) for function, k in
        (item.split() for item in expected[8].removeprefix('# k by function: ').split(', '))}
    actual = header(name, date, stats, len(lines) - len(expected) - 1)
    assert actual == expected + [lines[len(expected)]], actual
",
    );
}
