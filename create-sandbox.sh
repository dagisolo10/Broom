
#!/bin/bash

set -e

ROOT="${1:-./broom-sandbox}"

if [ -e "$ROOT" ]; then
    echo "Directory already exists: $ROOT"
    exit 1
fi

FILE_COUNT=0
FOLDER_COUNT=0
ARTIFACT_COUNT=0

mkdir -p "$ROOT"
((FOLDER_COUNT += 1))

create_files() {
    local dir="$1"
    local count=$(( RANDOM % 4 + 2 ))

    for ((i = 1; i <= count; i++)); do
        local size=$(( RANDOM % 91 + 10 ))

        fallocate -l "${size}M" "$dir/file-$i.bin"
        ((FILE_COUNT += 1))
    done
}

create_artifact() {
    local dir="$1"

    mkdir -p "$dir"
    ((FOLDER_COUNT += 1))
    ((ARTIFACT_COUNT += 1))

    create_files "$dir"
}

create_project() {
    local dir="$1"

    mkdir -p "$dir"
    ((FOLDER_COUNT += 1))

    local depth=$(( RANDOM % 4 + 1 ))
    local current="$dir"

    for ((i = 1; i <= depth; i++)); do
        current="$current/level-$i"
        mkdir -p "$current"
        ((FOLDER_COUNT += 1))

        if (( RANDOM % 2 == 0 )); then
            create_artifact "$current/target"
        fi

        if (( RANDOM % 2 == 0 )); then
            create_artifact "$current/node_modules"
        fi
    done

    create_artifact "$dir/target"
    create_artifact "$dir/node_modules"
}

for i in {1..5}; do
    create_project "$ROOT/project-$i"
done

echo
echo "Sandbox created: $ROOT"
echo "-----------------------------"
echo "Projects:          5"
echo "Total folders:     $FOLDER_COUNT"
echo "Artifact folders:  $ARTIFACT_COUNT"
echo "Files:             $FILE_COUNT"
echo "-----------------------------"

du -sh "$ROOT"
