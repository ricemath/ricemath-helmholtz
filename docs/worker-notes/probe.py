import subprocess


def g(root):
    """Doc."""
    return subprocess.run(
        ["ruff", "check", "--config", "tools/lint/ruff.toml", "tools"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
