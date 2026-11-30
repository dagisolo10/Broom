
#!/bin/bash

set -e

ROOT="${1:-./broom-sandbox}"

if [ -e "$ROOT" ]; then
    echo "Directory already exists: $ROOT"
    exit 1
fi

mkdir -p "$ROOT"

create_files() {
    local dir="$1"
    local count=$(( RANDOM % 4 + 2 ))

    for ((i = 1; i <= count; i++)); do
        # local size=$(( RANDOM % 10 + 1 )) # For 1–10 MB,
        local size=$(( RANDOM % 91 + 10 )) # For 10–100 MB,
        # local size=$(( RANDOM % 451 + 50 )) # For 50–500 MB:

        fallocate -l "${size}M" "$dir/file-$i.bin"
    done
}

create_artifact() {
    local dir="$1"
    mkdir -p "$dir"
    create_files "$dir"
}

create_project() {
    local dir="$1"

    mkdir -p "$dir"

    # Randomly nested directories
    local depth=$(( RANDOM % 4 + 1 ))
    local current="$dir"

    for ((i = 1; i <= depth; i++)); do
        current="$current/level-$i"
        mkdir -p "$current"

        # Ordinary files
        create_files "$current"

        # Randomly place artifacts
        if (( RANDOM % 2 == 0 )); then
            create_artifact "$current/target"
        fi

        if (( RANDOM % 2 == 0 )); then
            create_artifact "$current/node_modules"
        fi
    done

    # Guarantee at least one of each artifact per project
    create_artifact "$dir/target"
    create_artifact "$dir/node_modules"
}

for i in {1..5}; do
    create_project "$ROOT/project-$i"
done

echo "Sandbox created: $ROOT"
du -sh "$ROOT"
