# Overview of the source: BASELINE (b52a95c; rust-code-analysis, plus the house marks)

26 files, 617 named functions, 31 of them in the tests (`#[cfg(test)]` modules, holding 642 lines).

- lines: 12,292 (code 9,837, comments 1,582)
- functions 617, closures 537
- cyclomatic 2,844, cognitive 1,005
- marks: [adhoc] 0, [domain] 0, [junction] 0 (0 at file level, the rest placed in functions)

## Worst offenders: functions (top 15, tests apart)

Score = cognitive × (1 + [adhoc] + ½·[domain]): tangle weighted by debt. A heuristic to point at where folding pays most, not a measure of quality.

| function | where | lines | cyclomatic | cognitive | args | exits | adhoc | domain | junction | score |
|---|---|---|---|---|---|---|---|---|---|---|
| `dispatch` | main.rs:193 | 279 | 102 | 61 | 1 | 18 |  |  |  | 61 |
| `assemble` | device/5800/compile.rs:94 | 181 | 51 | 42 | 1 | 1 |  |  |  | 42 |
| `check` | window.rs:553 | 122 | 27 | 30 | 1 | 2 |  |  |  | 30 |
| `meaning` | arrow.rs:652 | 101 | 41 | 22 | 3 | 17 |  |  |  | 22 |
| `tokens` | atom.rs:194 | 79 | 43 | 22 | 1 | 5 |  |  |  | 22 |
| `parse` | expr.rs:86 | 65 | 26 | 21 | 1 | 6 |  |  |  | 21 |
| `edges` | laws.rs:242 | 97 | 25 | 20 | 0 | 1 |  |  |  | 20 |
| `search` | solve.rs:235 | 97 | 20 | 20 | 4 | 1 |  |  |  | 20 |
| `window_event` | window.rs:461 | 51 | 23 | 18 | 4 | 5 |  |  |  | 18 |
| `moved` | walk.rs:176 | 67 | 25 | 17 | 6 | 1 |  |  |  | 17 |
| `value` | writer.rs:250 | 31 | 15 | 16 | 2 | 1 |  |  |  | 16 |
| `check` | laws.rs:125 | 89 | 25 | 14 | 1 | 1 |  |  |  | 14 |
| `level` | poly.rs:230 | 47 | 23 | 14 | 1 | 3 |  |  |  | 14 |
| `picture` | picture.rs:32 | 87 | 25 | 13 | 5 | 3 |  |  |  | 13 |
| `parse` | maze.rs:608 | 79 | 38 | 12 | 1 | 4 |  |  |  | 12 |

## Worst offenders: files (top 15)

Score = cognitive × (1 + [adhoc] + ½·[domain]): tangle weighted by debt. A heuristic to point at where folding pays most, not a measure of quality.

| file | lines | code | of which tests | fns | closures | cyclomatic | worst cyc. | cognitive | worst cog. | adhoc | domain | junction | score |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| main.rs | 865 | 790 | 0 | 15 | 50 | 216 | 83 | 105 | 58 |  |  |  | 105 |
| arrow.rs | 752 | 591 | 0 | 30 | 32 | 211 | 37 | 101 | 22 |  |  |  | 101 |
| window.rs | 674 | 604 | 0 | 18 | 27 | 124 | 23 | 68 | 30 |  |  |  | 68 |
| number.rs | 533 | 419 | 46 | 40 | 9 | 138 | 14 | 65 | 10 |  |  |  | 65 |
| poly.rs | 496 | 391 | 95 | 37 | 18 | 149 | 19 | 60 | 14 |  |  |  | 60 |
| atom.rs | 514 | 426 | 28 | 26 | 20 | 173 | 33 | 57 | 21 |  |  |  | 57 |
| device/5800/compile.rs | 449 | 352 | 0 | 9 | 13 | 91 | 46 | 56 | 40 |  |  |  | 56 |
| maze.rs | 747 | 623 | 0 | 43 | 40 | 275 | 28 | 55 | 12 |  |  |  | 55 |
| laws.rs | 338 | 280 | 0 | 7 | 27 | 78 | 16 | 48 | 17 |  |  |  | 48 |
| represent.rs | 767 | 552 | 0 | 83 | 8 | 176 | 6 | 48 | 8 |  |  |  | 48 |
| solve.rs | 331 | 261 | 0 | 11 | 13 | 76 | 15 | 42 | 18 |  |  |  | 42 |
| walk.rs | 1,311 | 1,054 | 123 | 101 | 51 | 245 | 8 | 42 | 16 |  |  |  | 42 |
| expr.rs | 205 | 169 | 0 | 8 | 5 | 55 | 21 | 36 | 20 |  |  |  | 36 |
| space.rs | 417 | 332 | 102 | 22 | 52 | 96 | 9 | 35 | 22 |  |  |  | 35 |
| mazes.rs | 630 | 516 | 110 | 26 | 40 | 106 | 17 | 33 | 11 |  |  |  | 33 |

## Largest files (top 15 by lines)

| file | lines | code | of which tests | fns | closures | cyclomatic | worst cyc. | cognitive | worst cog. | adhoc | domain | junction |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| walk.rs | 1,311 | 1,054 | 123 | 101 | 51 | 245 | 8 | 42 | 16 |  |  |  |
| main.rs | 865 | 790 | 0 | 15 | 50 | 216 | 83 | 105 | 58 |  |  |  |
| represent.rs | 767 | 552 | 0 | 83 | 8 | 176 | 6 | 48 | 8 |  |  |  |
| arrow.rs | 752 | 591 | 0 | 30 | 32 | 211 | 37 | 101 | 22 |  |  |  |
| maze.rs | 747 | 623 | 0 | 43 | 40 | 275 | 28 | 55 | 12 |  |  |  |
| window.rs | 674 | 604 | 0 | 18 | 27 | 124 | 23 | 68 | 30 |  |  |  |
| mazes.rs | 630 | 516 | 110 | 26 | 40 | 106 | 17 | 33 | 11 |  |  |  |
| device/mod.rs | 571 | 406 | 0 | 38 | 17 | 144 | 12 | 32 | 3 |  |  |  |
| number.rs | 533 | 419 | 46 | 40 | 9 | 138 | 14 | 65 | 10 |  |  |  |
| atom.rs | 514 | 426 | 28 | 26 | 20 | 173 | 33 | 57 | 21 |  |  |  |
| poly.rs | 496 | 391 | 95 | 37 | 18 | 149 | 19 | 60 | 14 |  |  |  |
| device/5800/mod.rs | 492 | 353 | 0 | 5 | 2 | 56 | 18 | 7 | 4 |  |  |  |
| writer.rs | 475 | 364 | 117 | 42 | 23 | 104 | 15 | 25 | 16 |  |  |  |
| device/5800/compile.rs | 449 | 352 | 0 | 9 | 13 | 91 | 46 | 56 | 40 |  |  |  |
| device/3080/compile.rs | 418 | 355 | 0 | 8 | 23 | 57 | 13 | 16 | 7 |  |  |  |

## Most tangled functions, tests apart (top 15 by cognitive)

| function | where | lines | cyclomatic | cognitive | args | exits | adhoc | domain | junction |
|---|---|---|---|---|---|---|---|---|---|
| `dispatch` | main.rs:193 | 279 | 102 | 61 | 1 | 18 |  |  |  |
| `assemble` | device/5800/compile.rs:94 | 181 | 51 | 42 | 1 | 1 |  |  |  |
| `check` | window.rs:553 | 122 | 27 | 30 | 1 | 2 |  |  |  |
| `meaning` | arrow.rs:652 | 101 | 41 | 22 | 3 | 17 |  |  |  |
| `tokens` | atom.rs:194 | 79 | 43 | 22 | 1 | 5 |  |  |  |
| `parse` | expr.rs:86 | 65 | 26 | 21 | 1 | 6 |  |  |  |
| `edges` | laws.rs:242 | 97 | 25 | 20 | 0 | 1 |  |  |  |
| `search` | solve.rs:235 | 97 | 20 | 20 | 4 | 1 |  |  |  |
| `window_event` | window.rs:461 | 51 | 23 | 18 | 4 | 5 |  |  |  |
| `moved` | walk.rs:176 | 67 | 25 | 17 | 6 | 1 |  |  |  |
| `value` | writer.rs:250 | 31 | 15 | 16 | 2 | 1 |  |  |  |
| `check` | laws.rs:125 | 89 | 25 | 14 | 1 | 1 |  |  |  |
| `level` | poly.rs:230 | 47 | 23 | 14 | 1 | 3 |  |  |  |
| `picture` | picture.rs:32 | 87 | 25 | 13 | 5 | 3 |  |  |  |
| `parse` | maze.rs:608 | 79 | 38 | 12 | 1 | 4 |  |  |  |

## Largest tests (top 15 by lines)

| function | where | lines | cyclomatic | cognitive | args | exits | adhoc | domain | junction |
|---|---|---|---|---|---|---|---|---|---|
| `through_a_stretch_and_back` | space.rs:312 | 85 | 30 | 22 | 0 | 0 |  |  |  |
| `the_arrows_composed_are_the_walk` | walk.rs:1201 | 44 | 7 | 6 | 0 | 0 |  |  |  |
| `the_tangent_is_the_slope` | writer.rs:385 | 39 | 7 | 3 | 0 | 0 |  |  |  |
| `a_decimal_is_lowered_as_rust_reads_it` | number.rs:357 | 38 | 5 | 7 | 0 | 0 |  |  |  |
| `the_eye_goes_through_doors` | mazes.rs:564 | 35 | 5 | 0 | 0 | 0 |  |  |  |
| `chords_land_where_leaps_do` | walk.rs:1249 | 34 | 7 | 6 | 0 | 0 |  |  |  |
| `the_chain_rule_is_composition` | writer.rs:428 | 31 | 6 | 1 | 0 | 0 |  |  |  |
| `every_maze_is_walked_by_every_weaving` | mazes.rs:603 | 27 | 4 | 3 | 0 | 0 |  |  |  |
| `the_greatest_value_is_where_the_slope_is_nothing` | poly.rs:453 | 26 | 2 | 0 | 0 | 0 |  |  |  |
| `the_slope_keeps_its_rules` | poly.rs:424 | 25 | 5 | 8 | 0 | 0 |  |  |  |
| `weaving_is_associative` | walk.rs:1286 | 25 | 6 | 1 | 0 | 0 |  |  |  |
| `written_then_run_is_run` | writer.rs:356 | 25 | 7 | 3 | 0 | 0 |  |  |  |
| `a_chart_and_its_way_back` | chart.rs:200 | 21 | 2 | 1 | 0 | 0 |  |  |  |
| `through_a_door_and_back` | mazes.rs:525 | 20 | 6 | 7 | 0 | 0 |  |  |  |
| `corpus` | poly.rs:392 | 19 | 2 | 0 | 0 | 1 |  |  |  |

## Longest functions, tests apart (top 15 by lines)

| function | where | lines | cyclomatic | cognitive | args | exits | adhoc | domain | junction |
|---|---|---|---|---|---|---|---|---|---|
| `dispatch` | main.rs:193 | 279 | 102 | 61 | 1 | 18 |  |  |  |
| `assemble` | device/5800/compile.rs:94 | 181 | 51 | 42 | 1 | 1 |  |  |  |
| `capabilities` | device/3080/mod.rs:249 | 161 | 7 | 5 | 1 | 1 |  |  |  |
| `capabilities` | device/5800/mod.rs:359 | 133 | 7 | 4 | 1 | 1 |  |  |  |
| `check` | window.rs:553 | 122 | 27 | 30 | 1 | 2 |  |  |  |
| `meaning` | arrow.rs:652 | 101 | 41 | 22 | 3 | 17 |  |  |  |
| `edges` | laws.rs:242 | 97 | 25 | 20 | 0 | 1 |  |  |  |
| `search` | solve.rs:235 | 97 | 20 | 20 | 4 | 1 |  |  |  |
| `new` | device/3080/compile.rs:172 | 95 | 10 | 3 | 1 | 2 |  |  |  |
| `run` | device/3080/compile.rs:322 | 90 | 21 | 7 | 2 | 2 |  |  |  |
| `check` | laws.rs:125 | 89 | 25 | 14 | 1 | 1 |  |  |  |
| `picture` | picture.rs:32 | 87 | 25 | 13 | 5 | 3 |  |  |  |
| `tokens` | atom.rs:194 | 79 | 43 | 22 | 1 | 5 |  |  |  |
| `parse` | maze.rs:608 | 79 | 38 | 12 | 1 | 4 |  |  |  |
| `told` | mazes.rs:416 | 78 | 19 | 11 | 3 | 3 |  |  |  |

## Most arguments (top 15)

| function | where | lines | cyclomatic | cognitive | args | exits | adhoc | domain | junction |
|---|---|---|---|---|---|---|---|---|---|
| `vex` | device/5800/compile.rs:71 | 8 | 1 | 0 | 6 | 0 |  |  |  |
| `outcome` | main.rs:694 | 29 | 10 | 3 | 6 | 1 |  |  |  |
| `stretched` | maze.rs:461 | 54 | 24 | 3 | 6 | 3 |  |  |  |
| `moved` | walk.rs:176 | 67 | 25 | 17 | 6 | 1 |  |  |  |
| `new` | device/mod.rs:433 | 16 | 1 | 0 | 5 | 1 |  |  |  |
| `cut` | main.rs:476 | 26 | 10 | 2 | 5 | 1 |  |  |  |
| `picture` | picture.rs:32 | 87 | 25 | 13 | 5 | 3 |  |  |  |
| `between` | space.rs:134 | 34 | 5 | 1 | 5 | 1 |  |  |  |
| `look` | walk.rs:601 | 9 | 1 | 0 | 5 | 1 |  |  |  |
| `look` | walk.rs:645 | 10 | 1 | 0 | 5 | 1 |  |  |  |
| `look` | walk.rs:819 | 9 | 1 | 0 | 5 | 1 |  |  |  |
| `look` | walk.rs:878 | 13 | 2 | 0 | 5 | 1 |  |  |  |
| `look` | walk.rs:921 | 10 | 2 | 0 | 5 | 1 |  |  |  |
| `look` | walk.rs:952 | 11 | 1 | 0 | 5 | 1 |  |  |  |
| `frame` | window.rs:208 | 10 | 2 | 1 | 5 | 0 |  |  |  |

