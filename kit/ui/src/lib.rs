mod compounds;
pub use compounds::*;
mod navigation;
pub use navigation::*;
mod controls;
mod feedback;
mod layout;
pub use controls::*;
pub use feedback::*;
pub use layout::*;
use leptos::{html, prelude::*};

#[component]
pub fn Button(
    children: Children,
    #[prop(optional)] on_press: Option<Callback<()>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] unavailable: Signal<bool>,
    #[prop(optional, into)] accessible_name: Option<String>,
    #[prop(default = "button")] kind: &'static str,
) -> impl IntoView {
    view! {<button type=kind disabled=move||disabled.get() aria-label=accessible_name aria-disabled=move||unavailable.get().then_some("true")
    on:click=move |ev|{if unavailable.get_untracked(){ev.prevent_default();return}if let Some(action)=on_press{action.run(())}}>{children()}</button>}
}

#[component]
pub fn Label(id: String, children: Children) -> impl IntoView {
    view! {<label for=id>{children()}</label>}
}

#[component]
pub fn Input(
    id: String,
    value: RwSignal<String>,
    #[prop(optional, into)] invalid: Signal<bool>,
    #[prop(optional)] description: String,
    #[prop(optional)] inputmode: Option<&'static str>,
    #[prop(optional)] list: Option<String>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<input id=id type=kind inputmode=inputmode list=list prop:value=move||value.get() disabled=move||disabled.get() aria-invalid=move||invalid.get().to_string() aria-describedby=description on:input=move|ev|value.set(event_target_value(&ev))/>}
}
#[component]
pub fn FormField(
    id: String,
    #[prop(into)] label: Signal<String>,
    #[prop(into)] message: Signal<String>,
    children: Children,
) -> impl IntoView {
    let desc = format!("{id}-hint");
    view! {<div class="field"><Label id=id>{move||label.get()}</Label>{children()}<small id=desc aria-live="polite">{move||message.get()}</small></div>}
}
pub fn number(text: &str, min: i32, max: i32) -> Option<i32> {
    text.trim().parse().ok().filter(|v| (min..=max).contains(v))
}
fn default_error(min: i32, max: i32) -> String {
    if max < min {
        "No values are available for this range.".into()
    } else {
        format!("Enter a whole number between {min} and {max}.")
    }
}
#[component]
pub fn NumberField(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    min: i32,
    #[prop(into)] max: Signal<i32>,
    value: RwSignal<String>,
    on_value: Callback<Option<i32>>,
    #[prop(default = "Decrease")] decrease: &'static str,
    #[prop(default = "Increase")] increase: &'static str,
    #[prop(default=default_error)] range_message: fn(i32, i32) -> String,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let valid = Signal::derive(move || number(&value.get(), min, max.get()));
    Effect::new(move |_| on_value.run(valid.get()));
    let step = move |n: i32| {
        Callback::new(move |_| {
            if let Some(v) = valid
                .get_untracked()
                .and_then(|v| v.checked_add(n))
                .filter(|v| (min..=max.get_untracked()).contains(v))
            {
                value.set(v.to_string())
            }
        })
    };
    let hint = Signal::derive(move || {
        if valid.get().is_some() {
            String::new()
        } else {
            range_message(min, max.get())
        }
    });
    let desc = format!("{id}-hint");
    view! {<FormField id=id.clone() label=label message=hint><div class="row">
    <Button disabled=disabled unavailable=Signal::derive(move||valid.get().is_none_or(|n|n<=min)) accessible_name=decrease.to_owned() on_press=step(-1)>"−"</Button>
    <Input id=id inputmode="numeric" value=value description=desc invalid=Signal::derive(move||valid.get().is_none()) disabled=disabled/>
    <Button disabled=disabled unavailable=Signal::derive(move||valid.get().is_none_or(|n|n>=max.get())) accessible_name=increase.to_owned() on_press=step(1)>"+"</Button>
    </div></FormField>}
}
#[component]
pub fn Dialog(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] trigger: Signal<String>,
    #[prop(optional)] drawer: bool,
    #[prop(default = "Close")] close_label: &'static str,
    children: Children,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    on_cleanup(move || {
        if let Some(d) = dialog.get_untracked()
            && d.open()
        {
            d.close();
        }
    });
    let open = Callback::new(move |_| {
        if let Some(d) = dialog.get_untracked() {
            let _ = d.show_modal();
        }
    });
    let close = Callback::new(move |_| {
        if let Some(d) = dialog.get_untracked() {
            d.close();
        }
    });
    view! {<Button on_press=open disabled=disabled>{move||trigger.get()}</Button>
    <dialog class:ui-drawer=drawer node_ref=dialog aria-label=move||title.get()><h2>{move||title.get()}</h2>{children()}<Button on_press=close>{close_label}</Button></dialog>}
}
#[test]
fn draft() {
    assert_eq!(number("12", 1, 10), None);
    assert_eq!(number("2", 1, 10), Some(2));
    assert_eq!(number("", 1, 10), None);
    assert_eq!(number("3", 4, 2), None);
}
