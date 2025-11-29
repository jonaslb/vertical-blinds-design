use wasm_bindgen::prelude::*;
use yew::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    // Trunk calls this automatically; spin up the Yew app into the root div.
    yew::Renderer::<App>::new().render();
}

#[derive(Clone, Copy, PartialEq)]
struct Palette {
    name: &'static str,
    value: &'static str,
}

#[function_component(App)]
fn app() -> Html {
    let width = use_state(|| 220u32);
    let drop = use_state(|| 240u32);
    let tilt = use_state(|| 12u32);
    let palette = use_state(|| 0usize);

    let palettes = [
        Palette { name: "Drift", value: "#b0d7ff" },
        Palette { name: "Mist", value: "#9be4d7" },
        Palette { name: "Ivory", value: "#f7e7c5" },
        Palette { name: "Char", value: "#5d6c7b" },
        Palette { name: "Shadow", value: "#1f2933" },
        Palette { name: "Quartz", value: "#d4c4ff" },
        Palette { name: "Clay", value: "#d8b69f" },
        Palette { name: "Moon", value: "#c6d4e4" },
        Palette { name: "Leaf", value: "#bde4b6" },
        Palette { name: "Night", value: "#0f141d" },
    ];

    let selected_palette = palettes
        .get(*palette)
        .copied()
        .unwrap_or(palettes[0]);

    let slat_count = ((*width as f32 / 70.0).round() as usize).clamp(3, 12);
    let slat_height_pct = ((*drop as f32 / 300.0) * 100.0).clamp(35.0, 110.0);

    let on_width = {
        let width = width.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(value) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(parsed) = value.value().parse::<u32>() {
                    width.set(parsed);
                }
            }
        })
    };

    let on_drop = {
        let drop = drop.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(value) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(parsed) = value.value().parse::<u32>() {
                    drop.set(parsed);
                }
            }
        })
    };

    let on_tilt = {
        let tilt = tilt.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(value) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(parsed) = value.value().parse::<u32>() {
                    tilt.set(parsed);
                }
            }
        })
    };

    let on_palette = {
        let palette = palette.clone();
        Callback::from(move |index: usize| palette.set(index))
    };

    html! {
        <main class="shell">
            <header>
                <div>
                    <h1>{"Vertical Blind Lab"}</h1>
                    <div class="pill">{"Minimal Rust SPA · Trunk + Yew"}</div>
                </div>
                <div class="pill">{"Runtime only — static output ready for nginx"}</div>
            </header>

            <section class="panel">
                <h2>{"Geometry"}</h2>
                <div class="controls">
                    <div class="field">
                        <label>
                            <span>{"Panel width (cm)"}</span>
                            <span class="value">{format!("{} cm", *width)}</span>
                        </label>
                        <input type="range" min="120" max="360" step="10" value={width.to_string()} oninput={on_width}/>
                    </div>

                    <div class="field">
                        <label>
                            <span>{"Drop (cm)"}</span>
                            <span class="value">{format!("{} cm", *drop)}</span>
                        </label>
                        <input type="range" min="140" max="320" step="10" value={drop.to_string()} oninput={on_drop}/>
                    </div>

                    <div class="field">
                        <label>
                            <span>{"Tilt (°)"}</span>
                            <span class="value">{format!("{}°", *tilt)}</span>
                        </label>
                        <input type="range" min="0" max="45" step="1" value={tilt.to_string()} oninput={on_tilt}/>
                    </div>
                </div>
            </section>

            <section class="panel">
                <h2>{"Palette"}</h2>
                <div class="colors">
                    { for palettes.iter().enumerate().map(|(idx, item)| {
                        let is_selected = idx == *palette;
                        let value = item.value;
                        let name = item.name;
                        let on_palette = on_palette.clone();
                        let class = classes!("swatch", if is_selected { "selected" } else { "" });
                        html! {
                            <button
                                type="button"
                                class={class}
                                style={format!("background: {}", value)}
                                title={name}
                                onclick={Callback::from(move |_| on_palette.emit(idx))}
                            />
                        }
                    })}
                </div>
            </section>

            <section class="panel preview">
                <div class="metrics">
                    <div class="metric">
                        <span>{"Slats"}</span>
                        <strong>{slat_count}</strong>
                    </div>
                    <div class="metric">
                        <span>{"Stack width"}</span>
                        <strong>{format!("{} cm", ((*width as f32 / slat_count as f32) * 0.85).round())}</strong>
                    </div>
                    <div class="metric">
                        <span>{"Light bleed"}</span>
                        <strong class={if *tilt > 25 { "value danger" } else { "value" }}>
                            {format!("{:.1}%", (*tilt as f32 / 45.0) * 100.0)}
                        </strong>
                    </div>
                </div>

                <div class="canvas">
                    <div class="blind">
                        { for (0..slat_count).map(|index| {
                            let bias = (index as f32 / slat_count as f32 - 0.5) * 1.8;
                            let lean = (*tilt as f32 * 0.55) + bias * 3.0;
                            let light = ((*tilt as f32 / 45.0) * 0.22) + 0.12;
                            let color_overlay = format!(
                                "linear-gradient(180deg, rgba(0,0,0,{:.2}), rgba(0,0,0,{:.2})), {}",
                                0.15 + light,
                                0.35 + light,
                                selected_palette.value
                            );
                            let transform = format!("transform: skewY({:.2}deg); height: {:.2}%;", lean, slat_height_pct);
                            let style = format!("background: {}; {}", color_overlay, transform);

                            html! {
                                <div class="slat" style={style}></div>
                            }
                        })}
                    </div>
                </div>
            </section>
        </main>
    }
}
