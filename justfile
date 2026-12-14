# pgtop workspace. `just all` is what CI runs; a check that fails in CI fails
# here with the same recipe.

default: check

# Everything this host can build and test (what CI runs)
all: check

# file sizes, crate boundaries and code rules, fmt check, clippy (warnings are errors), tests
check: file-size check-architecture fmt clippy test

# Fail on a tracked .rs file over 500 lines (docs/code-conventions.md).
# Files already over when the check arrived are exempt at their size that
# day: they may shrink, not grow, and come off the list in the change that
# splits them. The generated crates/queries is clorinde's, not ours.
file-size:
    #!/usr/bin/env bash
    set -euo pipefail
    exempt='
    apps/tui/src/app.rs 971
    apps/tui/src/ui.rs 1641
    '
    git ls-files -- '*.rs' ':!:crates/queries/**' |
        while IFS= read -r f; do printf '%s %s\n' "$(wc -l < "$f" | tr -d ' ')" "$f"; done |
        EXEMPT="$exempt" awk '
            BEGIN {
                n = split(ENVIRON["EXEMPT"], rows, "\n")
                for (i = 1; i <= n; i++) if (split(rows[i], kv, " ") == 2) cap[kv[1]] = kv[2]
            }
            {
                lines = $1; path = $2; limit = 500
                if (path in cap) {
                    seen[path] = 1
                    if (lines <= limit) { printf "%s: %d lines, under the %d limit now: remove it from the file-size exempt list\n", path, lines, limit; bad = 1 }
                    else if (lines > cap[path]) { printf "%s: grew from %d to %d lines; exempt files may only shrink (split it)\n", path, cap[path], lines; bad = 1 }
                } else if (lines > limit) { printf "%s: %d lines, over the %d limit; split it (docs/code-conventions.md)\n", path, lines, limit; bad = 1 }
            }
            END {
                for (p in cap) if (!(p in seen)) { printf "%s: on the file-size exempt list but not tracked; remove it\n", p; bad = 1 }
                if (bad) exit 1
                print "file sizes ok"
            }'

# crates/queries is generated: formatting it would only make it differ from
# what clorinde writes (`just check-queries`).
fmt:
    cargo fmt -p pgtop -p pgtop-core -- --check

fmt-fix:
    cargo fmt -p pgtop -p pgtop-core

clippy:
    cargo clippy --locked --workspace --all-targets -- -D warnings

test:
    cargo test --locked --workspace

# Crate boundaries and code rules (docs/architecture.md). Each failure says
# which documented rule it enforces.
# - Dependencies: every workspace member has a deny.toml of crates its own
#   tree must not contain (UI crates in core, any workspace crate in the
#   generated queries crate, direct database or keyring crates in the TUI).
#   Checked with `cargo deny check bans` on that member's manifest, so the
#   graph is that crate's tree, not the workspace's.
# - SQL: the TUI runs none; queries live in queries/*.sql and run through
#   pgtop-core.
# - Lint suppressions: no #[allow(...)] or #[expect(...)] but the listed
#   exceptions (docs/code-conventions.md). The generated crate is clorinde's.
check-architecture:
    #!/usr/bin/env bash
    set -uo pipefail
    rc=0
    fail() { echo "check-architecture: $*" >&2; rc=1; }

    # Dependencies, per member. cargo-deny runs offline, from the locked
    # dependencies fetched here (a no-op once they're cached).
    cargo fetch --locked --quiet || { fail "cargo fetch failed: can't check dependencies"; exit 1; }
    while read -r dir; do
        if [ ! -f "$dir/deny.toml" ]; then
            fail "$dir has no deny.toml: every workspace member states the crates it must not depend on (docs/architecture.md)"
            continue
        fi
        if out=$(cargo deny --manifest-path "$dir/Cargo.toml" --offline --log-level error \
            --config "$dir/deny.toml" check bans 2>&1); then
            echo "dependencies ok: $dir"
        else
            echo "$out" >&2
            if grep -qE 'banned|wrapper' <<< "$out"; then
                fail "$dir: a dependency breaks a rule in $dir/deny.toml (above: the rule, and the path that pulled it in)"
            else
                fail "$dir: cargo deny couldn't check the dependencies (above)"
            fi
        fi
    done < <(cargo metadata --no-deps --format-version 1 --locked |
        jq -r --arg root "$PWD/" '.packages[].manifest_path | ltrimstr($root) | rtrimstr("/Cargo.toml")')

    # The TUI runs no SQL of its own.
    hits=$(git ls-files 'apps/*.rs' | xargs grep -nE '\.(query|query_one|query_opt|execute|batch_execute|simple_query|prepare)\(' || true)
    [ -z "$hits" ] || fail "the TUI runs no SQL: queries live in queries/*.sql and run through pgtop-core (docs/architecture.md):"$'\n'"$hits"

    # Lint suppressions: each attribute, joined if it spans lines, must be
    # one of these (path, lint, why). New ones need agreement first.
    exceptions='
    '
    files=$(git ls-files '*.rs' ':!:crates/queries/**')
    while IFS=$'\t' read -r where attr; do
        path=${where%%:*}
        ok=""
        while read -r epath elint _; do
            [ -n "$epath" ] || continue
            [ "$path" = "$epath" ] && [[ $attr == *"($elint"* || $attr == *" $elint"* ]] && ok=1
        done <<< "$exceptions"
        [ -n "$ok" ] || fail "$where: $attr: no #[allow] or #[expect] without discussion (docs/code-conventions.md); fix the warning, or agree an exception and list it in this recipe"
    done < <(awk '
        FNR == 1 { open = 0 }
        !open && /#!?\[(cfg_attr\(.*)?(allow|expect)\(/ { open = 1; at = FILENAME ":" FNR; text = "" }
        open { line = $0; gsub(/^[ \t]+|[ \t]+$/, "", line); text = text (text == "" ? "" : " ") line
               if ($0 ~ /\)\]/) { print at "\t" text; open = 0 } }
    ' $files)

    [ $rc = 0 ] && echo "architecture ok: dependency rules for every member, no SQL in the TUI, lint suppressions"
    exit $rc

# Dependency advisories (RustSec), licenses, bans and sources, per
# deny.toml. Fetches the advisory database, so it isn't part of `check`;
# the Security workflow runs it on push, PRs and weekly.
check-security:
    cargo deny --locked check

# The Postgres clorinde generates against: the oldest supported major, by
# digest, so codegen doesn't move under us.
codegen_image := "docker.io/library/postgres:17.12@sha256:97fb53376be3e4fb1a8a61421daa69dcc3bf2fa39bda3259f5245f9a455af1a9"

# Regenerate crates/queries from queries/*.sql (needs Docker). Commit the
# result. clorinde replaces the whole directory, so the crate's deny.toml
# (ours, not generated) is put back afterwards.
queries:
    #!/usr/bin/env bash
    set -euo pipefail
    keep=$(mktemp)
    trap 'rm -f "$keep"' EXIT
    cp crates/queries/deny.toml "$keep"
    clorinde schema schema.sql --container-image "{{codegen_image}}"
    cp "$keep" crates/queries/deny.toml
    echo "regenerated crates/queries: commit it with the queries/*.sql change"

# crates/queries is what clorinde makes from queries/*.sql, byte for byte
# (needs Docker). The generated crate is committed so a query change shows in
# its PR as Rust; this fails when someone edits one without the other.
check-queries:
    #!/usr/bin/env bash
    set -euo pipefail
    dir=$(mktemp -d)
    trap 'rm -rf "$dir"' EXIT
    clorinde schema schema.sql --container-image "{{codegen_image}}" -d "$dir/queries"
    if ! diff -r -x deny.toml "$dir/queries" crates/queries; then
        echo "crates/queries differs from what clorinde generates from queries/*.sql (above): run \`just queries\` and commit the result" >&2
        exit 1
    fi
    echo "crates/queries matches queries/*.sql"

# A local Postgres to point a remote at (docker-compose.yml).
db-up:
    docker compose up -d

db-down:
    docker compose down

# Run the TUI: just run monitor <remote>
run *args:
    cargo run -p pgtop -- {{args}}

# A flamegraph of the TUI (cargo-flamegraph): just flamegraph monitor <remote>
flamegraph *args:
    CARGO_PROFILE_RELEASE_DEBUG=true RUSTFLAGS="-C force-frame-pointers=yes" \
        cargo flamegraph -p pgtop --bin pgtop -- {{args}}

# Is REF on master with every required check passed? (what release.yml asks first; needs gh)
release-gate ref:
    dist/release-gate.sh {{ref}}
