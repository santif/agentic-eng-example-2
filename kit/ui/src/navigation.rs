use crate::Dialog;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

fn focus(id: &str) {
    if let Some(element) = document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = element.focus();
    }
}
fn next_index(key: &str, i: usize, n: usize) -> Option<usize> {
    match key {
        "ArrowRight" | "ArrowDown" => Some((i + 1) % n),
        "ArrowLeft" | "ArrowUp" => Some((i + n - 1) % n),
        "Home" => Some(0),
        "End" => Some(n - 1),
        _ => None,
    }
}
#[component]
pub fn Tabs(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    items: Vec<(String, AnyView)>,
    selected: RwSignal<usize>,
) -> impl IntoView {
    let count = items.len();
    let (tabs,panels):(Vec<_>,Vec<_>)=items.into_iter().enumerate().map(|(i,(heading,panel))|{
 let tab_id=format!("{id}-tab-{i}");
 let panel_id=format!("{id}-panel-{i}");
 let group=id.clone();
 let tab=view!{<button role="tab" type="button" id=tab_id.clone() aria-controls=panel_id.clone()
 aria-selected=move||(selected.get()==i).to_string() tabindex=move||if selected.get()==i{0}else{-1}
 on:click=move |_|selected.set(i) on:keydown=move|e|{
 if let Some(next)=next_index(&e.key(),i,count){e.prevent_default();selected.set(next);focus(&format!("{group}-tab-{next}"));}
 }>{heading}</button>};
 let content=view!{<div role="tabpanel" tabindex="0" id=panel_id aria-labelledby=tab_id hidden=move||selected.get()!=i>{panel}</div>};
 (tab,content)
 }).unzip();
    view! {<div class="ui-stack"><div role="tablist" aria-label=move||label.get() class="ui-inline">{tabs}</div>{panels}</div>}
}
#[component]
pub fn Accordion(
    #[prop(into)] heading: Signal<String>,
    children: Children,
    #[prop(optional)] open: bool,
) -> impl IntoView {
    view! {<details class="ui-disclosure" open=open><summary>{move||heading.get()}</summary>{children()}</details>}
}
#[component]
pub fn Breadcrumb(
    #[prop(into)] label: Signal<String>,
    ancestors: Vec<(String, String)>,
    #[prop(into)] current: Signal<String>,
) -> impl IntoView {
    view! {<nav aria-label=move||label.get()><ol class="ui-crumbs">{ancestors.into_iter().map(|(text,url)|view!{<li><a href=url>{text}</a></li>}).collect_view()}
    <li aria-current="page">{move||current.get()}</li></ol></nav>}
}
#[component]
pub fn Popover(
    #[prop(into)] id: String,
    #[prop(into)] trigger: Signal<String>,
    children: Children,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<button type="button" popovertarget=id.clone() disabled=move||disabled.get()>{move||trigger.get()}</button>
    <div class="ui-popover" id=id popover="auto">{children()}</div>}
}
#[component]
pub fn Menu(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    actions: Vec<(String, Callback<()>)>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let count = actions.len();
    let trigger = id.clone();
    let popup = format!("{id}-popup");
    let menu = popup.clone();
    let first = id.clone();
    let first_key = id.clone();
    let close = Callback::new(move |_| {
        open.set(false);
        focus(&trigger)
    });
    let position = RwSignal::new(0usize);
    let show = Callback::new(move |index| {
        position.set(index);
        open.set(true);
    });
    Effect::new(move |_| {
        if open.get() {
            focus(&format!("{first}-{}", position.get()))
        }
    });
    view! {<div class="ui-menu">
    <button id=first_key type="button" aria-haspopup="menu" aria-expanded=move||open.get().to_string() aria-controls=menu disabled=count==0
    on:click=move |_|if open.get_untracked(){close.run(())}else{show.run(0)}
    on:keydown=move|e|match e.key().as_str(){"ArrowDown"=>{e.prevent_default();show.run(0)},"ArrowUp"=>{e.prevent_default();show.run(count-1)},_=>{}}>{move||label.get()}</button>
    <div role="menu" class="ui-float" id=popup hidden=move||!open.get() aria-label=move||label.get()>
    {actions.into_iter().enumerate().map(|(i,(name,callback))|{
    let item=format!("{id}-{i}");
    view!{<button type="button" id=item tabindex="-1" role="menuitem" on:click=move |_|{close.run(());callback.run(())}
    on:keydown=move|e|{match e.key().as_str(){
    "Escape"=>{e.prevent_default();close.run(())},
    "Tab"=>open.set(false),
    key=>if let Some(next)=next_index(key,i,count){e.prevent_default();position.set(next)}
    }}>{name}</button>}
    }).collect_view()}</div></div>}
}
#[component]
pub fn Tooltip(
    #[prop(into)] id: String,
    #[prop(into)] text: Signal<String>,
    children: Children,
    #[prop(optional)] on_press: Option<Callback<()>>,
) -> impl IntoView {
    let visible = RwSignal::new(false);
    view! {<span class="ui-tip" on:mouseenter=move |_|visible.set(true) on:mouseleave=move |_|visible.set(false)>
    <button type="button" aria-describedby=id.clone() on:click=move |_|if let Some(cb)=on_press{cb.run(())}
    on:focus=move |_|visible.set(true) on:blur=move |_|visible.set(false) on:keydown=move|e|if e.key()=="Escape"{visible.set(false)}>{children()}</button>
    <span class="ui-float" role="tooltip" id=id hidden=move||!visible.get()>{move||text.get()}</span></span>}
}
#[component]
pub fn Drawer(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] trigger: Signal<String>,
    children: Children,
    #[prop(default = "Close")] close_label: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<Dialog title=title trigger=trigger disabled=disabled close_label=close_label drawer=true>{children()}</Dialog>}
}
