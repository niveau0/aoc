# aoc
Advent of code, https://adventofcode.com/

Puzzle inputs are not stored in plaintext. Each day folder contains an
`inputs.tar.age` with all its inputs, encrypted with [age](https://age-encryption.org)
for `key.pub`. The matching private key `key.age` is protected by a passphrase.
Running a day decrypts its inputs into `tmp/`, which is removed afterwards.

Requires [just](https://github.com/casey/just) and age.

```
just setup                   # enable git hook that blocks plaintext *.txt commits
just run 2025 10             # run with puzzle.txt
just test 2025 10            # run with test.txt
just test 2021 4 test.txt testnums.txt   # explicit files / extra args
just new 2025 11             # new day from tpl/
just seal 2025 11            # encrypt all *.txt of a day into inputs.tar.age
just unseal 2025 11          # decrypt inputs into the day folder (to add files, then seal)
just clean-plain             # remove plaintext *.txt of sealed days
```
