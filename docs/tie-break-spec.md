# Canonical Scoring and Tie-Break Specification

`crates/pr-campaign/src/scoring.rs` and `crates/pr-math/src/hash.rs` define deterministic scoring and tie resolution across all 36 campaign stages and replays.

## Score Components

For completed runs (`world.completed == true`):
- `base_completion_pts`: `1000 + chapter * 250`
- `accuracy_pts`: `accuracy_millipct / 200` (up to `500` pts)
- `elegance_par_pts`: `600` if `shots_fired <= par_shots`, otherwise `max(0, 600 - (shots_fired - par_shots) * 150)`
- `speed_par_pts`: `500` if `elapsed_ticks <= par_ticks`, otherwise `max(0, 500 - (elapsed_ticks - par_ticks) * 2)`
- `collectible_pts`: `optional_collectibles * 450`
- `assist_penalty_pts`: `restarts * 75 + (250 if aim_assist_snap) + (250 if extended_window_assist)`

## Tie-Break Precedence (`compare_score_tie_keys`)

When ranking run `A` against run `B`, comparison halts at the first unequal field:
1. Higher `total_score` wins.
2. Higher `optional_collectibles` wins.
3. Fewer `shots_fired` wins.
4. Higher `accuracy_millipct` wins.
5. Fewer `elapsed_ticks` wins.
6. Fewer `restarts` wins.
7. Lexicographically smaller `trace_sha256` wins.
