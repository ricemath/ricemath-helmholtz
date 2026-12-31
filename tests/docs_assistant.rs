//! Assistant catalog examples, search regression and installed package resource.
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

static LIBRARY: OnceLock<()> = OnceLock::new();

fn python(arguments: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    LIBRARY.get_or_init(|| {
        if !root
            .join("target/release/libricemath_helmholtz_capi.so")
            .is_file()
        {
            let status = Command::new("nice")
                .args([
                    "-n",
                    "10",
                    "cargo",
                    "build",
                    "--offline",
                    "--locked",
                    "-j",
                    "2",
                    "--release",
                    "-p",
                    "ricemath-helmholtz-capi",
                ])
                .current_dir(root)
                .status()
                .expect("build C library for assistant checks");
            assert!(status.success(), "C library build failed");
        }
    });
    let output = Command::new("python3")
        .args(arguments)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .current_dir(root)
        .output()
        .expect("run Python assistant check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_entry_and_wrong_example_are_rejected() {
    python(&[
        "tools/check_assistant.py",
        "pyrmathhelmholtz",
        "--self-test",
    ]);
}

#[test]
fn examples_and_questions_agree() {
    python(&["tools/check_assistant.py", "pyrmathhelmholtz"]);
}

#[test]
fn package_resource_matches_documentation() {
    python(&[
        "-c",
        "from importlib.resources import files; from pathlib import Path; \
         assert files('pyrmathhelmholtz').joinpath('assistant.json').read_bytes() == \
         Path('docs/assistant/functions.json').read_bytes()",
    ]);
}

#[test]
fn installed_wheel_resource_matches_documentation() {
    let Some(interpreter) = std::env::var_os("RICEMATH_ASSISTANT_WHEEL_PYTHON") else {
        // The gate provides its installed wheel after building it.
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(interpreter)
        .args([
            "-I",
            "-c",
            "from importlib.resources import files; from pathlib import Path; import sys; \
             assert files('pyrmathhelmholtz').joinpath('assistant.json').read_bytes() == \
             Path(sys.argv[1]).read_bytes()",
        ])
        .arg(root.join("docs/assistant/functions.json"))
        .env_remove("RICEMATH_HELMHOLTZ_LIB")
        .env_remove("PYTHONPATH")
        .current_dir(root.join("target"))
        .output()
        .expect("read installed wheel resource");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn output_names_match_example_record_fields() {
    python(&[
        "-c",
        r#"import json
from pathlib import Path
for entry in json.loads(Path('docs/assistant/functions.json').read_text())['functions']:
    names = [field['name'] for field in entry['outputs']]
    assert len(names) == len(set(names)), entry['function']
    pending = [('', entry['example']['result'])]
    leaves = set()
    while pending:
        prefix, value = pending.pop()
        if isinstance(value, dict):
            pending.extend((prefix + '.' + key if prefix else key, v) for key, v in value.items())
        else:
            leaves.add(prefix or 'result')
    assert set(names) == leaves, entry['function']
print('assistant: every output names an example field')
"#,
    ]);
}
