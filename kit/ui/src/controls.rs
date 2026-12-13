use crate::Button;
use leptos::prelude::*;

#[component]
pub fn IconButton(
    #[prop(into)] label: Signal<String>,
    children: Children,
    on_press: Callback<()>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<Button disabled=disabled on_press=on_press><span class="sr-only">{move||label.get()}</span><span aria-hidden="true">{children()}</span></Button>}
}
#[component]
pub fn Link(#[prop(into)] href: String, children: Children) -> impl IntoView {
    view! {<a href=href>{children()}</a>}
}
#[component]
pub fn Textarea(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default = 4)] rows: u16,
) -> impl IntoView {
    view! {<label class="field">{move||label.get()}<textarea rows=rows disabled=move||disabled.get() prop:value=move||value.get() on:input=move|e|value.set(event_target_value(&e))></textarea></label>}
}
macro_rules! check {
 ($name:ident,$role:literal)=>{
 #[component]
 pub fn $name(#[prop(into)] label:Signal<String>,checked:RwSignal<bool>,#[prop(optional,into)] disabled:Signal<bool>)->impl IntoView{
 view!{<label class="ui-choice"><input type="checkbox" role=$role prop:checked=move||checked.get() disabled=move||disabled.get() on:change=move|e|checked.set(event_target_checked(&e)) />{move||label.get()}</label>}
 }
 }
}
check!(Checkbox, "checkbox");
check!(Switch, "switch");

#[component]
pub fn RadioGroup(
    #[prop(into)] name: String,
    #[prop(into)] label: Signal<String>,
    choices: Vec<String>,
    value: RwSignal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<fieldset disabled=move||disabled.get()><legend>{move||label.get()}</legend>
    {choices.into_iter().map(|item|{
    let key=item.clone();let next=item.clone();
    view!{<label class="ui-choice"><input type="radio" name=name.clone() value=item.clone() prop:checked=move||value.get()==key on:change=move |_|value.set(next.clone())/>{item}</label>}
    }).collect_view()}</fieldset>}
}
#[component]
pub fn Select(
    #[prop(into)] label: Signal<String>,
    choices: Vec<String>,
    value: RwSignal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<label class="field">{move||label.get()}<select disabled=move||disabled.get() on:change=move|e|value.set(event_target_value(&e))>
    {choices.into_iter().map(|item|{
    let key=item.clone();
    view!{<option value=item.clone() prop:selected=move||value.get()==key>{item.clone()}</option>}
    }).collect_view()}</select></label>}
}
#[component]
pub fn Slider(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<i32>,
    min: i32,
    max: i32,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<label class="field">{move||label.get()}
    <input type="range" min=min max=max disabled=move||disabled.get()||min.gt(&max) prop:value=move||value.get().to_string() on:input=move|ev|if let Ok(n)=event_target_value(&ev).parse(){value.set(n)}/>
    <span>{move||value.get()}</span></label>}
}
#[component]
pub fn ToggleGroup(
    #[prop(into)] label: Signal<String>,
    choices: Vec<String>,
    selected: RwSignal<Vec<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<div class="ui-inline" role="group" aria-label=move||label.get()>{choices.into_iter().map(|item|{
    let key=item.clone();let next=item.clone();
    view!{<button type="button" disabled=move||disabled.get() aria-pressed=move||selected.get().contains(&key).to_string() on:click=move |_|selected.update(|items|if items.contains(&next){items.retain(|i|i!=&next)}else{items.push(next.clone())})>{item}</button>}
    }).collect_view()}</div>}
}
