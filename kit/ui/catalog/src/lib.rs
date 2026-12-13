use leptos::prelude::*;
use ronda_ui::*;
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
        let amount = RwSignal::new("2".to_owned());
        let current = RwSignal::new(None::<i32>);
        let count = RwSignal::new(0);
        match name.as_str(){
 "Button"=>view!{<Button disabled=disabled on_press=Callback::new(move|_|count.update(|v|*v+=1))>{move||label.get()}</Button><output>{move||count.get()}</output>}.into_any(),
 "NumberField"=>view!{<NumberField id="number" label=label min=1 max=max value=amount disabled=disabled on_value=Callback::new(move|v|current.set(v))/><output>{move||current.get().map_or("No valid value".to_owned(),|n|n.to_string())}</output>}.into_any(),
 "Dialog"=>view!{<Dialog title=label trigger="Open".to_owned() disabled=disabled><p>"Review your selection before continuing."</p></Dialog>}.into_any(),
 _=>unreachable!()
 }
    });
    Demo {
        label,
        max,
        disabled,
        _mount: Box::new(handle),
    }
}
