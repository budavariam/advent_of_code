#!/bin/bash
set -euo pipefail

# Usage: ./test.sh [folder]
# $1: folder name like 01_1 (optional; defaults to latest day crate)

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

if [[ -z "${1:-}" ]]; then
  usedir=$(find "$script_dir" -mindepth 1 -maxdepth 1 -type d -name '[[:digit:]][[:digit:]]_[12]' | sort | tail -1)
  folder=$(basename "$usedir")
else
  folder="$1"
  usedir="${script_dir}/${folder}"
fi

if [[ ! -d "$usedir" ]]; then
  echo "Folder not found: ${usedir}" >&2
  exit 1
fi

echo "Test from '${folder}' ..."
(cd "$script_dir" && cargo test -p "d${folder}" -- --nocapture)
