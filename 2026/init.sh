#!/bin/bash
set -euo pipefail

# Usage:
#   ./init.sh <day> [part]
# Example:
#   ./init.sh 2 1   # creates ./02_1 crate and registers it in the workspace
#   ./init.sh 2 2   # creates ./02_2 (copies from ./02_1 if it exists)

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <day> [part]" >&2
  exit 2
fi

day_raw="$1"
part="${2:-1}"

if ! [[ "$day_raw" =~ ^[0-9]+$ ]]; then
  echo "Day must be a number (got: '$day_raw')." >&2
  exit 2
fi

if ! [[ "$part" =~ ^[0-9]+$ ]] || [[ "$part" != "1" && "$part" != "2" ]]; then
  echo "Part must be 1 or 2 (got: '$part')." >&2
  exit 2
fi

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
day=$(printf "%02d" "$((10#$day_raw))")
folder="${day}_${part}"
crate="d${folder}"
target_dir="${script_dir}/${folder}"

# Rebuild the workspace members list from the existing day folders.
sync_members() {
  local manifest="${script_dir}/Cargo.toml"
  local list tmp
  list=$(mktemp)
  tmp=$(mktemp)
  find "$script_dir" -mindepth 1 -maxdepth 1 -type d -name '[[:digit:]][[:digit:]]_[12]' -exec basename {} \; | sort > "$list"
  awk -v list="$list" '
    /# members:begin/ { print; while ((getline m < list) > 0) printf "    \"%s\",\n", m; skip = 1; next }
    /# members:end/ { skip = 0 }
    !skip { print }
  ' "$manifest" > "$tmp"
  rm -f "$list"
  mv "$tmp" "$manifest"
}

if [[ -d "$target_dir" ]]; then
  echo "Folder already exists: ${target_dir}" >&2
  exit 1
fi

first_part_dir="${script_dir}/${day}_1"
if [[ "$part" == "2" && -d "$first_part_dir" ]]; then
  echo "Creating ${target_dir} by copying from ${first_part_dir} ..."
  cp -R "$first_part_dir" "$target_dir"
  sed -i '' "s/^name = \"d${day}_1\"$/name = \"${crate}\"/" "${target_dir}/Cargo.toml"
  sync_members
  echo "Done: ${target_dir}"
  exit 0
fi

echo "Creating new Rust crate: ${target_dir} ..."
mkdir -p "${target_dir}/src"

cat > "${target_dir}/Cargo.toml" <<EOF
[package]
name = "${crate}"
version.workspace = true
edition.workspace = true

[dependencies]
aoc2026.workspace = true
itertools.workspace = true
EOF

cat > "${target_dir}/input.txt" <<'EOF'
EOF

cat > "${target_dir}/src/main.rs" <<'EOF'
fn solution(input: &str) -> String {
    let mut result = 0;

    for _line in input.lines() {
        result += 1;
    }

    result.to_string()
}

fn main() {
    let input = aoc2026::read_input(env!("CARGO_MANIFEST_DIR"));
    let answer = solution(&input);

    println!("Answer: {}", answer);
}

#[cfg(test)]
mod main_tests;
EOF

cat > "${target_dir}/src/main_tests.rs" <<'EOF'
use super::*;

macro_rules! gen_tests {
    ($($name:ident: $input:expr => $expected:expr,)+) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(solution($input), $expected);
            }
        )+
    };
}

gen_tests! {
    example_1: "" => "0",
}
EOF

sync_members
echo "Done: ${target_dir}"
