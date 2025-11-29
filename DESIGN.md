# Vertical Blind Designer — Calculation & UI Spec

This document captures the rules and targets for the vertical-blind spacing calculator and its UI representation.

## Inputs (all mm unless noted)
- `L_slider`: Track travel length (usable slide distance of the carrier truck).
- `W`: Visible slat width (projected width of one blind).
- `N_blinds`: Count of blinds.
- `L_sep`: Target maximum separation between adjacent blinds during extension.
- `L_min`: Minimum separation between blinds when bunched (per-spec tight stack).
- Tolerance: optional slack allowance for the final gap (e.g. `tol_gap_mm`), default small (e.g. 3–5 mm).

## Mechanics Model
1) Starting state: All blinds stacked at one end with separation `L_min`.
2) Extension: The leading blind moves away from the stack up to `L_sep`; only then does it pull the next blind. This repeats.
3) Termination cases:
   - Too many blinds: Not all blinds can be pulled out before the leader reaches the end of `L_slider`; some remain at `L_min` near the start.
   - Too few blinds: The leader cannot reach `L_slider` because the last blind is fixed; remaining distance shows as an oversized trailing gap.
   - Ideal: The second-to-last blind is nearly `L_sep` away from the last blind (within tolerance), meaning the system fills the track with uniform-ish separations.

## Calculations to Report
- `effective_spacing`: The uniform spacing needed to distribute `N_blinds` over `L_slider` ignoring `W` overhang, used as a target: `effective_spacing = L_slider / (N_blinds - 1)`.
- `max_reachable_position`: Position of the leading blind when the pull sequence ends given `L_sep` and `L_min`.
- `trailing_gap`: Distance from the last blind to the track end in the fully extended attempt (positive if the leader falls short, negative if blinds would overrun).
- `stack_overflow`: Count of blinds that remain stuck in the stack at `L_min` when `L_slider` is reached.
- `last_gap`: Actual gap between the last two blinds in the final state (compare to `L_sep` and tolerance).
- `overhang`: Since blinds are attached at their center, the slat extends beyond `L_slider` by `W/2` at both ends; note this in the visualization scale.

Suggested algorithm (deterministic, no physics):
```
positions = [0]  # last blind fixed at 0
for i in 1..N_blinds-1:
  candidate = positions[i-1] + L_sep
  # Distance leader can travel before hitting track end:
  remaining = L_slider - candidate
  if remaining < 0:
    # Leader would exceed track; stop extension.
    break
  positions.push(candidate)
# If we stopped early, append remaining blinds at stack start with L_min.
while len(positions) < N_blinds:
  positions.append(positions[-1] + L_min)
# Derive metrics from positions:
leader_pos = positions[-1]
trailing_gap = L_slider - leader_pos
last_gap = positions[-1] - positions[-2] if N_blinds > 1 else L_slider
stack_overflow = max(0, N_blinds - len(set(positions)))  # blinds that never left stack
overhang_each_side = W / 2
```
Adjust as needed so the final sequence mirrors the pull-and-release rule: each blind only starts moving once the leader reaches `L_sep` from it; if `L_sep` is unattainable before track end, the chain stops.

## UI Representation
- Controls: text/number inputs for `L_slider`, `W`, `N_blinds`, `L_sep`, `L_min`, optional tolerance.
- Display:
  - Calculated metrics listed above.
  - Status messages for “too many blinds” or “too few blinds”, citing `stack_overflow` or `trailing_gap`.
  - A horizontal striped bar showing blinds across the `L_slider` length:
    - Each stripe = one blind; position is its center; width = `W`.
    - Overhang beyond `L_slider` shown with fade/opacity to indicate extends past track.
    - Gaps drawn proportionally; the last gap highlighted if off by more than tolerance.
- Edge cases:
  - `N_blinds < 2`: skip pair-based metrics; show single-blind span and overhang.
  - Invalid/zero inputs: guard and show friendly inline error.

## Implementation Notes
- Keep math in Rust; no JS helpers.
- Use plain inputs (mm) with minimal formatting.
- Keep the visual horizontally scrollable on narrow screens; add a simple scale/legend if space allows.
