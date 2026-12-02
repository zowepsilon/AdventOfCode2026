# Advent of Code 2026

This repo contains an esolang made for AoC 2026 and my solutions.

To run a program:
```sh
cargo run -- myprogram.aoc
```

To run a problem:
```
cat candy/01.input | cargo run -- candy/01.aoc
```

Values can be ints, strings, arrays or null.

Cheatsheet:
- `(a b c)` → `a b c`
- `[f x]` → `x f`
- `[x op y]` → `x y op`
- `[x0 op1 x1 ... opn xn]` → `x0 x1 op1 x2 op2 ... xn opn`
- comments: `⊦ this is a comment`
- set variable: `42 → x`
- function definition: `λ foo: e`
- push null: `!`
- push constants: `10`, `"abc"`
- push empty array: `∅`
- usual operations: `+`, `-`, `*`, `÷`, `^`, `%`,
- comparisons: `=`, `≤`, `<`, `≥`, `>`
- print (without newline): `💬`
- read all stdin (for piping): `👀`
- input: `👁️`
- split at: `"abc,def,ghi" "," 🔪` → `{"abc" "def" "ghi"}`
- split chars: `"abc" ! 🔪` → `{"a" "b" "c"}`
- array indexing: `{8 5 2} 1 @` → `5`
- array indexing: `{8 5 2} 1 8 @` → sets the array to `{8 8 2}`
- push into array: `{8 5 2} 3 ,` → `{8 5 2 3}`
- pop from array: `{8 5 2 3} ;` → `{8 5 2} 3`
- map: ``{1 2 3} `f |`` → `{1 f, 2 f, 3 f}`
- fold: ``{1 2 3} `f /`` → `(1 f) (2 f) (3 f)`
- range: `8 ι` → `{0 1 2 3 4 5 6 7}`
- drop: `"a" "b" 🕳️` → `"a"`
- clone: `7 ~` → `7 7`
- swap: `a b ↔️` → `b a`
- run quote: `` `f $ `` → runs `f`
- if: `b ? x : y` (can be chained)
- while: `#b e`
- string to int: `"12" 📊` → `12`
- to string: `17 🗒️`
- print whole stack (for debugging): `🤓`

Standard library:
- not: `1 ¬` → `0`
- not equal: `1 2 ≠` → 1
- array length: `{7 8 6 1} £` → `4`
- unpack pair: `{4 8} 🛒` → `8 4`
- println: `🗣️`
- pair: `[4∙2]` → `{4 2}`
