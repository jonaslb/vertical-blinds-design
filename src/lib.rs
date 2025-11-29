use wasm_bindgen::prelude::*;
use yew::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    // Trunk calls this automatically; spin up the Yew app into the root div.
    yew::Renderer::<App>::new().render();
}

#[derive(Debug, Clone)]
struct Inputs {
    l_slider: f64,
    w: f64,
    n_blinds: usize,
    l_sep: f64,
    l_min: f64,
    tol_gap: f64,
}

#[derive(Debug, Clone)]
struct Calculation {
    effective_spacing: f64,
    positions: Vec<f64>,
    trailing_gap: f64,
    last_gap: Option<f64>,
    stack_overflow: usize,
    overhang_each_side: f64,
    leader_pos: f64,
    imperfect_gap: Option<f64>,
}

fn parse_number(input: &str) -> Option<f64> {
    input
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| *v >= 0.0)
}

fn parse_inputs(
    l_slider: &str,
    w: &str,
    n_blinds: &str,
    l_sep: &str,
    l_min: &str,
    tol_gap: &str,
) -> Result<Inputs, Vec<String>> {
    let mut errors = Vec::new();

    let l_slider_parsed = parse_number(l_slider);
    if l_slider_parsed.is_none() {
        errors.push("Track length (L_slider) must be a positive number.".into());
    }

    let w_parsed = parse_number(w);
    if w_parsed.is_none() {
        errors.push("Slat width (W) must be a positive number.".into());
    }

    let n_blinds_parsed = n_blinds.trim().parse::<usize>().ok().filter(|n| *n > 0);
    if n_blinds_parsed.is_none() {
        errors.push("N_blinds must be an integer > 0.".into());
    }

    let l_sep_parsed = parse_number(l_sep);
    if l_sep_parsed.is_none() {
        errors.push("Max separation (L_sep) must be a positive number.".into());
    }

    let l_min_parsed = parse_number(l_min);
    if l_min_parsed.is_none() {
        errors.push("Min separation (L_min) must be a positive number.".into());
    }

    let tol_gap = parse_number(tol_gap).unwrap_or(4.0);

    if !errors.is_empty() {
        return Err(errors);
    }

    let l_slider = l_slider_parsed.unwrap();
    let w = w_parsed.unwrap();
    let n_blinds = n_blinds_parsed.unwrap_or(1);
    let l_sep = l_sep_parsed.unwrap();
    let l_min = l_min_parsed.unwrap();

    if l_slider <= 0.0 {
        errors.push("Track length (L_slider) must be > 0.".into());
    }
    if w <= 0.0 {
        errors.push("Slat width (W) must be > 0.".into());
    }
    if l_sep <= 0.0 {
        errors.push("Max separation (L_sep) must be > 0.".into());
    }
    if l_min <= 0.0 {
        errors.push("Min separation (L_min) must be > 0.".into());
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(Inputs {
        l_slider,
        w,
        n_blinds,
        l_sep,
        l_min,
        tol_gap,
    })
}

fn compute_layout(inputs: &Inputs) -> Calculation {
    let mut pulled_positions = vec![0.0]; // last blind fixed at origin
    let mut imperfect_gap = None;

    for _ in 1..inputs.n_blinds {
        let leader_target = pulled_positions.last().unwrap() + inputs.l_sep;
        if leader_target < inputs.l_slider {
            pulled_positions.push(leader_target);
        } else {
            // Cannot reach full L_sep; pull this blind to the end to remove trailing gap.
            let prev = *pulled_positions.last().unwrap();
            let gap = (inputs.l_slider - prev).max(0.0);
            pulled_positions.push(inputs.l_slider);
            imperfect_gap = Some(gap);
            break;
        }
    }

    let pulled_count = pulled_positions.len();
    let mut positions = pulled_positions.clone();

    if pulled_count < inputs.n_blinds {
        // Remaining blinds stay near start at L_min separation.
        for j in 1..=(inputs.n_blinds - pulled_count) {
            positions.push(j as f64 * inputs.l_min);
        }
    }

    positions.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let leader_pos = *pulled_positions.last().unwrap_or(&0.0);
    let trailing_gap = inputs.l_slider - leader_pos;
    let last_gap = if pulled_count > 1 {
        pulled_positions
            .get(pulled_count - 1)
            .and_then(|last| pulled_positions.get(pulled_count - 2).map(|prev| last - prev))
    } else {
        None
    };

    let effective_spacing = if inputs.n_blinds > 1 {
        inputs.l_slider / (inputs.n_blinds as f64 - 1.0)
    } else {
        inputs.l_slider
    };

    let stack_overflow = inputs.n_blinds.saturating_sub(pulled_count);

    Calculation {
        effective_spacing,
        positions,
        trailing_gap,
        last_gap,
        stack_overflow,
        overhang_each_side: inputs.w / 2.0,
        leader_pos,
        imperfect_gap,
    }
}

fn format_mm(value: f64) -> String {
    format!("{:.1} mm", value)
}

fn status_labels(inputs: &Inputs, calc: &Calculation) -> (String, String) {
    let too_many = calc.stack_overflow > 0;
    let too_few = calc.trailing_gap > inputs.tol_gap;
    let last_gap = calc.last_gap.unwrap_or(inputs.l_slider);
    let gap_delta = (last_gap - inputs.l_sep).abs();
    let ideal = !too_many && !too_few && gap_delta <= inputs.tol_gap && calc.trailing_gap.abs() <= inputs.tol_gap;
    let imperfect_note = calc
        .imperfect_gap
        .map(|g| format!("Imperfect last gap {:.1} mm vs L_sep {:.1} mm. ", g, inputs.l_sep))
        .unwrap_or_default();

    let headline = if ideal {
        "Ideal fill".into()
    } else if too_many {
        "Too many blinds for this track".into()
    } else if too_few {
        "Too few blinds to reach the end".into()
    } else {
        "Uneven gap at the end".into()
    };

    let detail = if ideal {
        format!(
            "Last gap is within ±{:.1} mm of target; trailing gap {:.1} mm.",
            inputs.tol_gap, calc.trailing_gap
        )
    } else if too_many {
        format!(
            "{}{} blinds remain bunched near start; leader stops at {:.1} mm of {:.1} mm.",
            imperfect_note,
            calc.stack_overflow,
            calc.leader_pos,
            inputs.l_slider
        )
    } else if too_few {
        format!(
            "Leader falls short by {:.1} mm; consider increasing N_blinds or L_sep.",
            calc.trailing_gap
        )
    } else {
        format!(
            "Last gap off by {:.1} mm vs target (L_sep = {:.1} mm).",
            gap_delta, inputs.l_sep
        )
    };

    (headline, detail)
}

#[function_component(App)]
fn app() -> Html {
    let l_slider = use_state(|| "1800".to_string());
    let w = use_state(|| "127".to_string());
    let n_blinds = use_state(|| "12".to_string());
    let l_sep = use_state(|| "150".to_string());
    let l_min = use_state(|| "12".to_string());
    let tol_gap = use_state(|| "4".to_string());

    let parsed_inputs = parse_inputs(
        &l_slider,
        &w,
        &n_blinds,
        &l_sep,
        &l_min,
        &tol_gap,
    );
    let calc = parsed_inputs.as_ref().ok().map(compute_layout);

    let (headline, detail) = match (&parsed_inputs, &calc) {
        (Ok(inputs), Some(calc)) => status_labels(inputs, calc),
        _ => ("Awaiting valid inputs".into(), "Enter all values to see the layout.".into()),
    };

    let input_field = |label: &str,
                       suffix: &str,
                       state: UseStateHandle<String>,
                       note: &str|
     -> Html {
        let onchange = {
            let state = state.clone();
            Callback::from(move |e: InputEvent| {
                if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                    state.set(input.value());
                }
            })
        };
        html! {
            <div class="field">
                <label>
                    <span>{label}</span>
                    <span class="value">{format!("{} {}", (*state).clone(), suffix)}</span>
                </label>
                <input type="number" inputmode="decimal" value={(*state).clone()} oninput={onchange} />
                <div class="hint">{note}</div>
            </div>
        }
    };

    let scale_len = if let Ok(inputs) = &parsed_inputs {
        inputs.l_slider.max(1.0)
    } else {
        1.0
    };

    html! {
        <main class="shell">
            <header>
                <div>
                    <h1>{"Vertical Blind Lab"}</h1>
                    <div class="pill">{"Rust + Yew · Deterministic spacing model"}</div>
                </div>
                <div class="pill">{"All values in mm · Static build ready for nginx"}</div>
            </header>

            <section class="panel">
                <h2>{"Inputs"}</h2>
                <div class="inputs-grid">
                    { input_field("L_slider", "mm", l_slider.clone(), "Track travel length") }
                    { input_field("W", "mm", w.clone(), "Visible slat width") }
                    { input_field("N_blinds", "count", n_blinds.clone(), "Number of blinds") }
                    { input_field("L_sep", "mm", l_sep.clone(), "Target max separation") }
                    { input_field("L_min", "mm", l_min.clone(), "Minimum stack separation") }
                    { input_field("Tolerance", "mm", tol_gap.clone(), "Allowed final gap error") }
                </div>
                if let Err(errs) = &parsed_inputs {
                    <div class="errors">
                        { for errs.iter().map(|e| html! { <div class="error">{e}</div> }) }
                    </div>
                }
            </section>

            <section class="panel">
                <h2>{"Status"}</h2>
                <div class="status">
                    <div class="status-headline">{headline}</div>
                    <div class="status-detail">{detail}</div>
                </div>

                if let (Ok(inputs), Some(calc)) = (&parsed_inputs, &calc) {
                    <div class="metrics">
                        <div class="metric">
                            <span>{"Effective spacing"}</span>
                            <strong>{format_mm(calc.effective_spacing)}</strong>
                        </div>
                        <div class="metric">
                            <span>{"Trailing gap"}</span>
                            <strong>{format_mm(calc.trailing_gap)}</strong>
                        </div>
                        <div class="metric">
                            <span>{"Last gap"}</span>
                            <strong>{calc.last_gap.map_or("–".into(), |g| format_mm(g))}</strong>
                        </div>
                        <div class="metric">
                            <span>{"Imperfect gap"}</span>
                            <strong>{calc.imperfect_gap.map_or("–".into(), |g| format_mm(g))}</strong>
                        </div>
                        <div class="metric">
                            <span>{"Stacked blinds"}</span>
                            <strong>{calc.stack_overflow}</strong>
                        </div>
                        <div class="metric">
                            <span>{"Overhang each side"}</span>
                            <strong>{format_mm(calc.overhang_each_side)}</strong>
                        </div>
                        <div class="metric">
                            <span>{"Leader position"}</span>
                            <strong>{format_mm(calc.leader_pos)}</strong>
                        </div>
                    </div>

                    <div class="bar">
                        <div class="track">
                            <div class="legend">
                                <span>{"0"}</span>
                                <span>{format!("{} mm", inputs.l_slider)}</span>
                            </div>
                            { for calc.positions.iter().enumerate().map(|(idx, pos)| {
                                let left_pct = ((*pos - inputs.w / 2.0) / scale_len * 100.0).max(-50.0).min(110.0);
                                let width_pct = (inputs.w / scale_len * 100.0).min(120.0);
                                let label = format!("Blind {} @ {:.1} mm", idx + 1, pos);
                                html! {
                                    <div class="stripe" style={format!("left: {:.2}%; width: {:.2}%;", left_pct, width_pct)} title={label}></div>
                                }
                            })}
                        </div>
                        <div class="legend-note">
                            {"Stripes show slat extent (centered). Overhang beyond track is visible when stripes spill outside 0–100%."}
                        </div>
                    </div>
                }
            </section>
        </main>
    }
}
