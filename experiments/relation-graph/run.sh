#!/usr/bin/env sh
# Times `cargo check` of the mirrored Taskboard model graph with different relation kinds removed.
set -eu
cd "$(dirname "$0")"
export RUSTC_WRAPPER="" CARGO_TERM_COLOR=never
cargo check -q
measure() {
  python3 mirror.py "$@" > /dev/null
  cargo clean -q -p relexp
  start=$(python3 -c 'import time; print(time.time())')
  cargo check -q
  end=$(python3 -c 'import time; print(time.time())')
  python3 -c "print(f'$*: {$end - $start:.2f}s')"
}
measure none
measure belongs_to_only
measure no_has_many
measure no_belongs_to_many
for one in Label.tasks Organization.members Project.members Task.labels; do measure full "$one"; done
measure full Label.tasks,Task.labels
measure full Organization.members,Project.members
measure full Label.tasks,Project.members
measure full Label.tasks,Task.labels,Project.members
measure full
leaf() {
  python3 leaf.py "$@" > /dev/null
  cargo clean -q -p relexp
  start=$(python3 -c 'import time; print(time.time())')
  cargo check -q
  end=$(python3 -c 'import time; print(time.time())')
  python3 -c "print(f'leaf $*: {$end - $start:.2f}s')"
}
for n in 1 2 4 8; do leaf "$n" outside; done
for n in 1 2 4 8; do leaf "$n" back; done
python3 mirror.py full > /dev/null
