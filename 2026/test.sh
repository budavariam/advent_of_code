#!/bin/bash
set -euo pipefail

# Usage: ./test.sh [folder]
# $1: folder name like 01_1 (optional; defaults to latest day crate)
# $2: example selection (optional; default all), e.g. 3, 1-3, 1,4-5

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

filters=()
if [[ -n "${2:-}" ]]; then
  IFS=',' read -ra parts <<< "$2"
  for part in "${parts[@]}"; do
    if [[ "$part" =~ ^([0-9]+)-([0-9]+)$ ]]; then
      lo=${BASH_REMATCH[1]}; hi=${BASH_REMATCH[2]}
    elif [[ "$part" =~ ^[0-9]+$ ]]; then
      lo=$part; hi=$part
    else
      echo "Bad example selection '${part}' (use 3, 1-3, 1,4-5)" >&2
      exit 2
    fi
    for ((i = lo; i <= hi; i++)); do filters+=("main_tests::example_${i}"); done
  done
fi

echo "Test from '${folder}' ${2:+(examples: $2) }..."
(cd "$script_dir" && cargo test -p "d${folder}" -- --nocapture ${filters[@]+"${filters[@]}"} ${filters[@]+--exact})
