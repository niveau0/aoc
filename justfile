set positional-arguments

root := justfile_directory()

# list recipes
default:
    @just --list

# one-time setup: enable the git hooks shipped with the repo
setup:
    git config core.hooksPath .githooks

# create the passphrase-protected key pair (key.age + key.pub)
init-key:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{root}}"
    if [ -e key.age ] || [ -e key.pub ]; then
        echo "key.age/key.pub already exist, refusing to overwrite" >&2
        exit 1
    fi
    identity=$(age-keygen 2>/dev/null)
    echo "$identity" | age-keygen -y > key.pub
    echo "$identity" | age -p -a -o key.age
    echo "created key.age and key.pub"

# run a day with input (default args: puzzle.txt)
run year day *args:
    #!/usr/bin/env bash
    set -euo pipefail
    shift 2
    [ $# -gt 0 ] || set -- puzzle.txt
    "{{root}}/.just/exec.sh" "{{year}}" "{{day}}" "$@"

# run a days tests
test year day *args:
    #!/usr/bin/env bash
    set -euo pipefail
    shift 2
    dir="{{root}}/{{year}}/{{day}}"
    if [ -e "$dir/Cargo.toml" ]; then
        cargo test --manifest-path "$dir/Cargo.toml" "$@"
    else
        echo "no Cargo.toml in $dir" >&2
        exit 1
    fi

# create a new day from tpl/
new year day:
    #!/usr/bin/env bash
    set -euo pipefail
    dir="{{root}}/{{year}}/{{day}}"
    if [ -e "$dir" ]; then echo "$dir already exists" >&2; exit 1; fi
    mkdir -p "$dir"
    cp -R "{{root}}/tpl/Cargo.toml" "{{root}}/tpl/Cargo.lock" "{{root}}/tpl/src" "$dir/"
    # portable in-place edit (BSD sed wants -i '', GNU sed does not)
    sed 's/^name = .*/name = "day{{day}}"/' "$dir/Cargo.toml" > "$dir/Cargo.toml.tmp"
    mv "$dir/Cargo.toml.tmp" "$dir/Cargo.toml"
    touch "$dir/puzzle.txt" "$dir/test.txt"
    echo "created $dir"

# encrypt all *.txt of a day into inputs.tar.age (replaces existing archive)
seal year day:
    #!/usr/bin/env bash
    set -euo pipefail
    dir="{{root}}/{{year}}/{{day}}"
    cd "$dir"
    files=(*.txt)
    if [ ! -e "${files[0]}" ]; then echo "no *.txt files in $dir" >&2; exit 1; fi
    COPYFILE_DISABLE=1 tar -cf - "${files[@]}" | age -R "{{root}}/key.pub" -o inputs.tar.age.new
    mv inputs.tar.age.new inputs.tar.age
    echo "sealed {{year}}/{{day}}: ${files[*]}"

# seal every day that has plaintext *.txt files
seal-all:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{root}}"
    for dir in 20*/*/; do
        dir=${dir%/}
        compgen -G "$dir/*.txt" > /dev/null || continue
        just seal "${dir%%/*}" "${dir##*/}"
    done

# decrypt the inputs of a day into its folder (to add/edit files, then `just seal`)
unseal year day:
    #!/usr/bin/env bash
    set -euo pipefail
    dir="{{root}}/{{year}}/{{day}}"
    age -d -i "{{root}}/key.age" "$dir/inputs.tar.age" | tar -C "$dir" -xf -
    ls "$dir"/*.txt

# remove plaintext *.txt files of all days that have an inputs.tar.age
clean-plain:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{root}}"
    for f in 20*/*/inputs.tar.age; do
        rm -f "$(dirname "$f")"/*.txt
    done
    rm -rf tmp
