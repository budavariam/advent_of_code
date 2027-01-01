# 2026

Rust 2024 with a Cargo workspace.

The root package `aoc2026` holds shared helpers (`src/lib.rs`). Every puzzle
part is its own workspace member crate in `${day}_${part}/` (package name
`d${day}_${part}`) with `src/main.rs`, `src/main_tests.rs`, and a local
`input.txt`. All crates share one `Cargo.lock` and `target/`.

`./init.sh` creates the crate and registers it in the root `Cargo.toml`
`members` list (between the `# members:begin` / `# members:end` markers).

| Operation                                 | Command                          |
| ----------------------------------------- | -------------------------------- |
| **Initialize part 1**                     | `make init DAY=${day}_1`         |
| **Initialize part 2**                     | `make init DAY=${day}_2`         |
| **Edit** in nvim tabs                     | `make edit DAY=${day}_${part}`   |
| **Run** latest solution                   | `make run`                       |
| **Run** selected solution                 | `make run DAY=${day}_${part}`    |
| **Run** selected solution in release mode | `make run DAY=${day}_${part} PROD=1` |
| **Test** latest solution                  | `make test`                      |
| **Test** selected solution                | `make test DAY=${day}_${part}`   |
| **Test** selected examples                | `make test DAY=${day}_${part} EX=1-3` |
| **Format** / **lint** / **check** a day   | `make fmt DAY=${day}_${part}` (same for `lint`, `validate`) |
| **Format** / **lint** / **check** the year | `make fmt` / `make lint` / `make validate` |
| **Auto-fix** lint / validate findings      | add `FIX=1`, e.g. `make validate FIX=1` |
| **Clean build output** (whole year)       | `make cleanup`                   |
| **List targets**                          | `make` / `make help`             |

The targets wrap `./init.sh`, `./start.sh`, `./test.sh` and `./cleanup.sh`.

* `${day}`: number from `01` to `25` (or actual latest). Padded to 2 decimal places.
* `${part}`: `1` or `2` depending on what part do you want to check.
* `EX`: example selection for `make test`: `2`, `1-3`, or `1,4-5` (default: all).

Part 2 is copied from part 1 when it exists, with the package renamed.

Examples:

```sh
make init DAY=02_1
make init DAY=02_2
make test DAY=02_1
make test DAY=02_1 EX=1,3-4
make run DAY=02_2 PROD=1
```
