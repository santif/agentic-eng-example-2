use leptos::prelude::*;
use ronda_ui::*;
fn main() {
    leptos::mount::mount_to_body(|| {
        let draft = RwSignal::new("2".to_owned());
        let value = RwSignal::new(None);
        view! {<main><Button on_press=Callback::new(move|_|draft.set("2".into()))>"Reset"</Button>
        <NumberField id="amount" decrease="Subtract one" increase="Add one" range_message=|min,max|format!("Choose a quantity from {min} to {max}.") label="Quantity".to_owned() min=1 max=10 value=draft on_value=Callback::new(move|v|value.set(v))/>
        <Dialog close_label="Done" title="Summary".to_owned() trigger="Review".to_owned()><p>{move||value.get().map_or("No valid value".into(),|n:i32|n.to_string())}</p></Dialog></main>}
    });
}
