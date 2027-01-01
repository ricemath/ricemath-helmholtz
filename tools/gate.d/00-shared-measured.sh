step "shared number snapshot: unchanged files and checker self-test"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
