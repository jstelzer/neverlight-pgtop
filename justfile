# neverlight-pgtop workspace. `just all` is what CI runs; a check that fails in CI fails
# here with the same recipe.

default: check

# Everything this host can build and test (what CI runs)
all: check

# file sizes, crate boundaries and code rules, fmt check, clippy (warnings are errors), tests
check: file-size check-architecture fmt clippy test

# Fail on a tracked .rs file over 500 lines (docs/code-conventions.md).
# Files already over when the check arrived are exempt at their size that
# day: they may shrink, not grow, and come off the list in the change that
# splits them. The generated crates/queries is cornucopia's, not ours.
file-size:
    #!/usr/bin/env bash
    set -euo pipefail
    git ls-files -- '*.rs' ':!:crates/queries/**' |
        while IFS= read -r f; do printf '%s %s\n' "$(wc -l < "$f" | tr -d ' ')" "$f"; done |
        awk '
            $1 > 500 { printf "%s: %d lines, over the 500 limit; split it (docs/code-conventions.md)\n", $2, $1; bad = 1 }
            END { if (bad) exit 1; print "file sizes ok" }'

# crates/queries is generated: formatting it would only make it differ from
# what cornucopia writes (`just check-queries`).
fmt:
    cargo fmt -p neverlight-pgtop -p neverlight-pgtop-core -- --check

fmt-fix:
    cargo fmt -p neverlight-pgtop -p neverlight-pgtop-core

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
#   neverlight-pgtop-core.
# - Lint suppressions: no #[allow(...)] or #[expect(...)] but the listed
#   exceptions (docs/code-conventions.md). The generated crate is cornucopia's.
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
    [ -z "$hits" ] || fail "the TUI runs no SQL: queries live in queries/*.sql and run through neverlight-pgtop-core (docs/architecture.md):"$'\n'"$hits"

    # Hunter's rules are pure: rows in, findings out, no I/O (#80). The
    # checks that run their queries are hunt/mod.rs's.
    hits=$(grep -rnE '\basync\b|\.await|DbClient|Session|tokio|std::(fs|net|process|io)' crates/core/src/hunt/rules/ || true)
    [ -z "$hits" ] || fail "crates/core/src/hunt/rules/ does no I/O: each rule takes rows and returns findings (docs/architecture.md):"$'\n'"$hits"
    # The postgres image keeps its data in an anonymous volume: a container
    # removed without -v leaves it behind, ~100 MB a test run.
    hits=$(grep -nE 'docker rm [-"$]' justfile | grep -vE 'docker rm( -f)? -v ' || true)
    [ -z "$hits" ] || fail "justfile: docker rm without -v leaks the container's volumes:"$'\n'"$hits"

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

    [ $rc = 0 ] && echo "architecture ok: dependency rules for every member, no SQL in the TUI, pure hunt rules, containers removed with their volumes, lint suppressions"
    exit $rc

# Dependency advisories (RustSec), licenses, bans and sources, per
# deny.toml. Fetches the advisory database, so it isn't part of `check`;
# the Security workflow runs it on push, PRs and weekly.
check-security:
    cargo deny --locked check

# The Postgres cornucopia generates against: the oldest supported major, by
# digest, so codegen doesn't move under us.
codegen_image := "docker.io/library/postgres:17.12@sha256:97fb53376be3e4fb1a8a61421daa69dcc3bf2fa39bda3259f5245f9a455af1a9"

# Run cornucopia on queries/*.sql against schema.sql into DEST, on a server
# this starts and waits for (#46). cornucopia's own `schema` mode connects as
# soon as its container answers, which can be the image's init server just
# before it shuts down: "Connection reset by peer". That server listens only
# on the socket, so pg_isready over TCP inside the container means the real
# one is up; then `cornucopia fresh` loads the schema into a new database.
_codegen dest:
    #!/usr/bin/env bash
    set -euo pipefail
    name="neverlight-pgtop-codegen-$$"
    password=neverlight-pgtop-codegen  # the port is bound to 127.0.0.1 only
    trap 'docker rm -f -v "$name" >/dev/null 2>&1 || true' EXIT
    docker run -d --name "$name" -e POSTGRES_PASSWORD="$password" -p 127.0.0.1::5432 \
        "{{codegen_image}}" >/dev/null
    for _ in $(seq 60); do
        docker exec "$name" pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && break
        sleep 1
    done
    docker exec "$name" pg_isready -q -h 127.0.0.1 -U postgres ||
        { echo "codegen: Postgres didn't come up" >&2; docker logs "$name" >&2; exit 1; }
    port=$(docker port "$name" 5432/tcp | head -1 | sed 's/.*://')
    cornucopia fresh schema.sql -u "postgresql://postgres:$password@127.0.0.1:$port" -d "{{dest}}"

# Regenerate crates/queries from queries/*.sql (needs Docker). Commit the
# result. cornucopia replaces the whole directory, so the crate's deny.toml
# (ours, not generated) is put back afterwards.
queries:
    #!/usr/bin/env bash
    set -euo pipefail
    keep=$(mktemp)
    trap 'rm -f "$keep"' EXIT
    cp crates/queries/deny.toml "$keep"
    just _codegen crates/queries
    cp "$keep" crates/queries/deny.toml
    echo "regenerated crates/queries: commit it with the queries/*.sql change"

# crates/queries is what cornucopia makes from queries/*.sql, byte for byte
# (needs Docker). The generated crate is committed so a query change shows in
# its PR as Rust; this fails when someone edits one without the other.
check-queries:
    #!/usr/bin/env bash
    set -euo pipefail
    dir=$(mktemp -d)
    trap 'rm -rf "$dir"' EXIT
    just _codegen "$dir/queries"
    if ! diff -r -x deny.toml "$dir/queries" crates/queries; then
        echo "crates/queries differs from what cornucopia generates from queries/*.sql (above): run \`just queries\` and commit the result" >&2
        exit 1
    fi
    echo "crates/queries matches queries/*.sql"

# Model-check specs/*.tla with TLC (needs Java: mise.toml). The scheduler's
# invariants (#35) are checked over every behaviour of a small model; a
# property TLC finds violated fails this with the counterexample. The
# tla2tools.jar is the v1.7.4 release, fetched once and checked by SHA-256.
tla_version := "1.7.4"
tla_sha256 := "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88"

check-specs:
    #!/usr/bin/env bash
    set -euo pipefail
    cache="${XDG_CACHE_HOME:-$HOME/.cache}/neverlight-pgtop"
    jar="$cache/tla2tools-{{tla_version}}.jar"
    if ! echo "{{tla_sha256}}  $jar" | shasum -a 256 -c --status 2>/dev/null; then
        mkdir -p "$cache"
        curl -fsSL -o "$jar.part" \
            "https://github.com/tlaplus/tlaplus/releases/download/v{{tla_version}}/tla2tools.jar"
        echo "{{tla_sha256}}  $jar.part" | shasum -a 256 -c --status ||
            { echo "check-specs: tla2tools.jar doesn't match its pinned SHA-256" >&2; rm -f "$jar.part"; exit 1; }
        mv "$jar.part" "$jar"
    fi
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    for cfg in specs/*.cfg; do
        spec="${cfg%.cfg}.tla"
        echo "TLC: $spec ($cfg)"
        out="$work/$(basename "$cfg").out"
        if ! (cd specs && java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -workers auto \
                -metadir "$work/states" -config "$(basename "$cfg")" "$(basename "$spec")") >"$out" 2>&1 ||
           ! grep -q "Model checking completed. No error has been found." "$out"; then
            cat "$out" >&2
            echo "check-specs: TLC found a violation in $spec (above)" >&2
            exit 1
        fi
        grep -E "distinct states found|Finished in" "$out"
    done

# Live tests (crates/core/tests/live/) on a throwaway Postgres: just test-live 17|18|19
# The server runs TLS with a certificate for localhost from a CA made for
# the run, so verify-full is tested both ways. Images are pinned by digest,
# like cornucopia's. It's set up to have the conditions the health queries
# look for: pg_stat_statements preloaded and created, an archive_command that
# always fails, and a streaming standby (sharing the primary's network, so
# 127.0.0.1 replication is trusted) whose replay is held back an hour.
# One test at a time: the health tests create server-wide conditions (xmin
# holders, frozen tables) that another test's would mask.
test-live pg:
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{pg}}" in
    17) image=docker.io/library/postgres:17.12@sha256:97fb53376be3e4fb1a8a61421daa69dcc3bf2fa39bda3259f5245f9a455af1a9 ;;
    18) image=docker.io/library/postgres:18.7@sha256:64c8b0d31e4ab6ea665e8426ea406a94bf52de3c05b3a4a8bf713704eefa9328 ;;
    19) image=docker.io/library/postgres:19.0@sha256:4ea94de574c17f0372722806c949757050fbb1cd7648410fe45d6bba275cc00e ;;
    *) echo "test-live: Postgres 17, 18 or 19, not {{pg}}" >&2; exit 2 ;;
    esac
    name="neverlight-pgtop-live-{{pg}}-$$"
    work=$(mktemp -d)
    standby=neverlight-pgtop-live-standby
    trap 'docker rm -f -v "$name" "$name-standby" "$name-bouncer" >/dev/null 2>&1; rm -rf "$work"' EXIT
    docker run -d --name "$name" -e POSTGRES_PASSWORD=neverlight-pgtop-live -p 127.0.0.1::5432 -p 127.0.0.1::6432 \
        --entrypoint sh "$image" -c '
            set -e
            d=/etc/neverlight-pgtop-tls; mkdir -p $d; cd $d
            openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 1 \
                -subj /CN=neverlight-pgtop-live-ca -keyout ca.key -out ca.crt 2>/dev/null
            openssl req -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
                -subj /CN=localhost -keyout server.key -out server.csr 2>/dev/null
            printf "subjectAltName=DNS:localhost\nextendedKeyUsage=serverAuth\n" > ext
            openssl x509 -req -in server.csr -CA ca.crt -CAkey ca.key -CAcreateserial \
                -days 1 -extfile ext -out server.crt 2>/dev/null
            chown postgres server.key server.crt; chmod 600 server.key
            exec docker-entrypoint.sh postgres -c ssl=on -c max_prepared_transactions=10 \
                -c shared_preload_libraries=pg_stat_statements \
                -c archive_mode=on -c archive_command=false \
                -c ssl_cert_file=$d/server.crt -c ssl_key_file=$d/server.key' >/dev/null
    for _ in $(seq 60); do
        docker exec "$name" pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && break
        sleep 1
    done
    docker exec "$name" pg_isready -q -h 127.0.0.1 -U postgres ||
        { docker logs "$name" >&2; echo "test-live: Postgres {{pg}} didn't start" >&2; exit 1; }
    docker exec "$name" psql -q -U postgres -c 'CREATE EXTENSION pg_stat_statements'
    docker run -d --name "$name-standby" --network "container:$name" --user postgres \
        --entrypoint sh "$image" -c "
            pg_basebackup -h 127.0.0.1 -p 5432 -U postgres -D /tmp/standby -X stream -R &&
            exec postgres -D /tmp/standby -p 5433 -c recovery_min_apply_delay=1h -c max_prepared_transactions=10 \
                -c 'primary_conninfo=host=127.0.0.1 port=5432 user=postgres application_name=$standby'" >/dev/null
    for _ in $(seq 60); do
        [ "$(docker exec "$name" psql -U postgres -Atc \
            "SELECT count(*) FROM pg_stat_replication WHERE application_name = '$standby' AND state = 'streaming'")" = 1 ] && break
        sleep 1
    done
    [ "$(docker exec "$name" psql -U postgres -Atc "SELECT count(*) FROM pg_stat_replication WHERE state = 'streaming'")" = 1 ] ||
        { docker logs "$name-standby" >&2; echo "test-live: the standby didn't start streaming" >&2; exit 1; }
    # pgbouncer in front of the primary on 6432: like RDS Proxy, it refuses
    # startup options, so it's where limits_via's SET fallback is tested (#64).
    docker run -d --name "$name-bouncer" --network "container:$name" \
        -e DB_HOST=127.0.0.1 -e DB_USER=postgres -e DB_PASSWORD=neverlight-pgtop-live \
        -e AUTH_TYPE=scram-sha-256 -e LISTEN_PORT=6432 \
        docker.io/edoburu/pgbouncer:v1.26.1-p1@sha256:9a5a4be613e56b8f6aebe3af91bab83b730108832fa902b82e4c3ff534842680 >/dev/null
    for _ in $(seq 30); do
        docker exec "$name" pg_isready -q -h 127.0.0.1 -p 6432 -U postgres 2>/dev/null && break
        sleep 1
    done
    docker exec "$name" pg_isready -q -h 127.0.0.1 -p 6432 -U postgres ||
        { docker logs "$name-bouncer" >&2; echo "test-live: pgbouncer didn't start" >&2; exit 1; }
    docker cp -q "$name:/etc/neverlight-pgtop-tls/ca.crt" "$work/ca.crt"
    NEVERLIGHT_PGTOP_LIVE_PORT=$(docker port "$name" 5432/tcp | head -1 | sed 's/.*://') \
    NEVERLIGHT_PGTOP_LIVE_BOUNCER_PORT=$(docker port "$name" 6432/tcp | head -1 | sed 's/.*://') \
    NEVERLIGHT_PGTOP_LIVE_PASSWORD=neverlight-pgtop-live NEVERLIGHT_PGTOP_LIVE_CA="$work/ca.crt" NEVERLIGHT_PGTOP_LIVE_VERSION={{pg}} NEVERLIGHT_PGTOP_LIVE_STANDBY=$standby \
        cargo test --locked -p neverlight-pgtop-core --test live -- --ignored --test-threads=1

# A static Linux release binary for `arch` (arm64 or x86_64), from any host:
# zig (mise) compiles aws-lc-sys's C and links against musl. Checks the
# result is a static executable for that architecture.
build-linux arch:
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{arch}}" in
    arm64 | aarch64) target=aarch64-unknown-linux-musl; want='ARM aarch64' ;;
    x86_64 | amd64) target=x86_64-unknown-linux-musl; want='x86-64' ;;
    *) echo "build-linux: arm64 or x86_64, not {{arch}}" >&2; exit 2 ;;
    esac
    rustup target add "$target" >/dev/null
    CARGO_PROFILE_RELEASE_STRIP=symbols cargo zigbuild --release --locked -p neverlight-pgtop --target "$target"
    bin="target/$target/release/neverlight-pgtop"
    kind=$(file -b "$bin")
    case "$kind" in
    *"$want"*"statically linked"* | *"$want"*"static-pie linked"*) ;;
    *) echo "build-linux: $bin isn't a static $want executable: $kind" >&2; exit 1 ;;
    esac
    echo "$bin: $kind"

# A local Postgres to point a remote at (docker-compose.yml).
db-up:
    docker compose up -d

db-down:
    docker compose down

# Run the TUI: just run monitor <remote>
run *args:
    cargo run -p neverlight-pgtop -- {{args}}

# A flamegraph of the TUI (cargo-flamegraph): just flamegraph monitor <remote>
flamegraph *args:
    CARGO_PROFILE_RELEASE_DEBUG=true RUSTFLAGS="-C force-frame-pointers=yes" \
        cargo flamegraph -p neverlight-pgtop --bin neverlight-pgtop -- {{args}}

# Is REF on main with every required check passed? (what release.yml asks first; needs gh)
release-gate ref:
    dist/release-gate.sh {{ref}}
