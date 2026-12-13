use leptos::prelude::*;
mod stories;
pub use stories::STORIES;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Demo {
    label: ArcRwSignal<String>,
    max: ArcRwSignal<i32>,
    disabled: ArcRwSignal<bool>,
    _mount: Box<dyn std::any::Any>,
}
#[wasm_bindgen]
impl Demo {
    pub fn update(&self, label: String, max: i32, disabled: bool) {
        self.label.set(label);
        self.max.set(max);
        self.disabled.set(disabled);
    }
}
#[wasm_bindgen]
pub fn mount(root: web_sys::HtmlElement, name: String) -> Demo {
    let label = ArcRwSignal::new(String::new());
    let max = ArcRwSignal::new(10);
    let disabled = ArcRwSignal::new(false);
    let args = (label.clone(), max.clone(), disabled.clone());
    let handle = leptos::mount::mount_to(root, move || {
        let label: Signal<String> = Signal::from(args.0);
        let max: Signal<i32> = Signal::from(args.1);
        let disabled: Signal<bool> = Signal::from(args.2);
        let story = STORIES.iter().find(|s| s.name == name).unwrap();
        let example = stories::render(&name, label, max, disabled);
        let source = format!(
            "use leptos::prelude::*;\nuse ronda_ui::*;\nfn example(label: Signal<String>, max: Signal<i32>, disabled: Signal<bool>) -> impl IntoView {}",
            story.example
        );
        view! {<div class="ui-demo">{example}</div>
        <details class="ui-docs"><summary>"Usage and Rust example"</summary>
        <h2>"API"</h2><p>{story.api}</p><h2>"Accessibility"</h2><p>{story.accessibility}</p><pre><code>{source}</code></pre></details>}
    });
    Demo {
        label,
        max,
        disabled,
        _mount: Box::new(handle),
    }
}
