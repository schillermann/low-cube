#!/usr/bin/env bash
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel)"
cd "$repo_root"

run_all=0
dry_run=0
extra_args=()

while (($# > 0)); do
    case "$1" in
        --all)
            run_all=1
            shift
            ;;
        --dry-run)
            dry_run=1
            shift
            ;;
        --)
            shift
            extra_args+=("$@")
            break
            ;;
        *)
            extra_args+=("$1")
            shift
            ;;
    esac
done

run_tests() {
    local cmd=()
    if command -v cargo-nextest >/dev/null 2>&1; then
        cmd=(cargo nextest run --status-level fail --final-status-level fail --no-fail-fast "$@")
    else
        cmd=(cargo test -q "$@")
    fi

    if ((dry_run)); then
        printf '%s\n' "${cmd[*]}"
    else
        "${cmd[@]}"
    fi
}

if ((run_all)); then
    run_tests --workspace "${extra_args[@]}"
    exit 0
fi

changed_files="$(
    {
        git -c core.quotepath=false diff --name-only HEAD
        git -c core.quotepath=false ls-files --others --exclude-standard
    } | sort -u
)"

if [[ -z "$changed_files" ]]; then
    echo "test-changed: no Rust changes detected; skipping tests."
    exit 0
fi

selection="$(
    CHANGED_FILES="$changed_files" python3 - <<'PY'
import json
import os
import subprocess
import sys
from collections import deque
from pathlib import Path

GLOBAL_FILES = {
    "Cargo.toml",
    "Cargo.lock",
    ".cargo/config.toml",
    "rust-toolchain.toml",
}

changed = [line.strip() for line in os.environ.get("CHANGED_FILES", "").splitlines() if line.strip()]

for path in changed:
    if path in GLOBAL_FILES:
        print("ALL")
        sys.exit(0)

candidates = [
    path for path in changed
    if Path(path).suffix in {".rs", ".wgsl"} or Path(path).name == "Cargo.toml"
]
if not candidates:
    print("SKIP")
    sys.exit(0)

meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        text=True,
    )
)
root = Path(meta["workspace_root"]).resolve()
member_ids = set(meta["workspace_members"])

pkg_order = []
pkg_dirs = {}
for pkg in meta["packages"]:
    if pkg["id"] not in member_ids:
        continue
    name = pkg["name"]
    rel_dir = Path(pkg["manifest_path"]).resolve().parent.relative_to(root).as_posix()
    pkg_order.append(name)
    pkg_dirs[name] = rel_dir

rev_deps = {name: set() for name in pkg_order}
for pkg in meta["packages"]:
    if pkg["id"] not in member_ids:
        continue
    name = pkg["name"]
    for dep in pkg["dependencies"]:
        dep_name = dep["name"]
        if dep_name in rev_deps and dep.get("path"):
            rev_deps[dep_name].add(name)

direct = set()
for path in candidates:
    for name, rel_dir in pkg_dirs.items():
        if rel_dir == "." or path == rel_dir or path.startswith(rel_dir + "/"):
            direct.add(name)
            break

if not direct:
    print("SKIP")
    sys.exit(0)

affected = set(direct)
queue = deque(direct)
while queue:
    cur = queue.popleft()
    for parent in rev_deps.get(cur, ()):
        if parent not in affected:
            affected.add(parent)
            queue.append(parent)

ordered = [name for name in pkg_order if name in affected]
print("CRATES:" + ",".join(ordered))
PY
)"

case "$selection" in
    ALL)
        run_tests --workspace "${extra_args[@]}"
        ;;
    SKIP)
        echo "test-changed: no Rust changes detected; skipping tests."
        ;;
    CRATES:*)
        IFS=',' read -r -a crates <<< "${selection#CRATES:}"
        pkg_args=()
        for crate in "${crates[@]}"; do
            pkg_args+=(-p "$crate")
        done
        run_tests "${pkg_args[@]}" "${extra_args[@]}"
        ;;
    *)
        echo "test-changed: unexpected resolver output: $selection" >&2
        exit 1
        ;;
esac
