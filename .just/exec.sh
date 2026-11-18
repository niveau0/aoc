#!/usr/bin/env bash
# usage: exec.sh <year> <day> <file> [args...]
# Runs the solution of a day inside a temporary directory under <root>/tmp
# that contains the inputs. If <file> exists in plaintext in the day folder
# (new day, not sealed yet), the plaintext inputs are used, otherwise
# inputs.tar.age is decrypted. The directory is removed afterwards.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
year=$1 day=$2
shift 2
dir="$root/$year/$day"

if [ ! -d "$dir" ]; then
    echo "no such day: $dir" >&2
    exit 1
fi

mkdir -p "$root/tmp"
workdir="$(mktemp -d "$root/tmp/$year-$day.XXXXXX")"
trap 'rm -rf "$workdir"' EXIT INT TERM

if [ -e "$dir/$1" ]; then
    cp "$dir"/*.txt "$workdir/"
elif [ -e "$dir/inputs.tar.age" ]; then
    age -d -i "$root/key.age" "$dir/inputs.tar.age" | tar -C "$workdir" -xf -
else
    echo "no input $1 and no inputs.tar.age in $dir" >&2
    exit 1
fi
cd "$workdir"

if [ -e "$dir/Cargo.toml" ]; then
    cargo run --release --manifest-path "$dir/Cargo.toml" -- "$@"
elif compgen -G "$dir/part*.sh" > /dev/null; then
    # bash solutions read ./puzzle.txt or take the file as $1
    [ "$1" = puzzle.txt ] || cp "$1" puzzle.txt
    shift
    for part in "$dir"/part*.sh; do
        echo "## $(basename "$part")"
        bash "$part" puzzle.txt "$@"
    done
else
    echo "don't know how to run $dir" >&2
    exit 1
fi
