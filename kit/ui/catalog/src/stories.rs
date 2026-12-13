use leptos::prelude::*;
use ronda_ui::*;

pub struct Story {
    pub name: &'static str,
    pub label: &'static str,
    pub controls: &'static [&'static str],
    pub api: &'static str,
    pub accessibility: &'static str,
    pub example: &'static str,
}
macro_rules! catalog{
 ($label:ident,$max:ident,$disabled:ident;
 $($name:ident,$initial:literal,[$($control:literal),*],$api:literal,$access:literal,$example:block;)*)=>{
 pub static STORIES:&[Story]=&[$(Story{name:stringify!($name),label:$initial,controls:&[$($control),*],api:$api,accessibility:$access,example:stringify!($example)}),*];
 pub fn render(name:&str,$label:Signal<String>,$max:Signal<i32>,$disabled:Signal<bool>)->AnyView{
 match name{$(stringify!($name)=>$example.into_any(),)* _=>unreachable!()}
 }
 }
}
catalog! {label,max,disabled;
 Button,"Apply",["label","disabled"],
 "Set children for the visible name and on_press for activation. Use disabled during submission. Set kind to submit inside forms.",
 "Activate with Space or Enter. A temporarily unavailable step remains focusable with aria-disabled.",
 {
 let count=RwSignal::new(0);
 view!{<Button disabled=disabled on_press=Callback::new(move|_|count.update(|v|*v+=1))>{move||label.get()}</Button><output>{move||count.get()}</output>}
 };
 NumberField,"Quantity",["label","max","disabled"],
 "Set id, label, min, max and the editable value. on_value receives None for invalid input. Override decrease, increase and range_message for your audience.",
 "The input references its error. Type an out-of-range number to see the draft preserved. Step buttons keep focus at either limit.",
 {
 let amount=RwSignal::new("2".to_owned());
 let current=RwSignal::new(None::<i32>);
 view!{<NumberField id="number" label=label min=1 max=max value=amount disabled=disabled on_value=Callback::new(move|v|current.set(v))/><output>{move||current.get().map_or("No valid value".to_owned(),|n|n.to_string())}</output>}
 };
 Dialog,"Review selection",["label","disabled"],
 "Set title, trigger, close_label and children. Use disabled to prevent opening the dialog.",
 "Escape closes the modal and restores focus to the trigger. Tab moves between controls in the dialog.",
 {
 view!{<Dialog title=label trigger="Open".to_owned() disabled=disabled><p>"Review your selection before continuing."</p></Dialog>}
 };
}
