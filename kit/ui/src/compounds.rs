use crate::{Alert, Button, Card, Dialog, Heading, Inline, Input, Label, Stack, Table, Text};
use leptos::prelude::*;

#[component]
pub fn DatePicker(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<Stack><Label id=id.clone()>{move||label.get()}</Label><Input id=id kind="date" value=value disabled=disabled/></Stack>}
}
#[component]
pub fn Combobox(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    choices: Vec<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let list = format!("{id}-choices");
    view! {<Stack><Label id=id.clone()>{move||label.get()}</Label><Input id=id value=value list=list.clone() disabled=disabled/>
    <datalist id=list>{choices.into_iter().map(|v|view!{<option value=v></option>}).collect_view()}</datalist></Stack>}
}
#[component]
pub fn SearchField(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    on_search: Callback<String>,
    #[prop(default = "Search")] action: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<form role="search" on:submit=move|e|{e.prevent_default();if !disabled.get_untracked(){on_search.run(value.get_untracked())}}>
    <Inline><Label id=id.clone()>{move||label.get()}</Label><Input id=id kind="search" value=value disabled=disabled/><Button kind="submit" disabled=disabled>{action}</Button></Inline></form>}
}
#[component]
pub fn FilterBar(
    #[prop(into)] label: Signal<String>,
    children: Children,
    on_reset: Callback<()>,
    #[prop(default = "Clear filters")] reset: &'static str,
) -> impl IntoView {
    view! {<div role="group" aria-label=move||label.get()><Inline>{children()}<Button on_press=on_reset>{reset}</Button></Inline></div>}
}
#[component]
pub fn Pagination(
    #[prop(into)] page: Signal<usize>,
    #[prop(into)] pages: Signal<usize>,
    on_page: Callback<usize>,
    #[prop(default = "Pages")] label: &'static str,
    #[prop(default = "Previous")] previous: &'static str,
    #[prop(default = "Next")] next: &'static str,
) -> impl IntoView {
    let back = Callback::new(move |_| {
        if page.get_untracked() > 1 {
            on_page.run(page.get_untracked() - 1)
        }
    });
    let forward = Callback::new(move |_| {
        if page.get_untracked() < pages.get_untracked() {
            on_page.run(page.get_untracked() + 1)
        }
    });
    view! {<nav aria-label=label><Inline>
    <Button unavailable=Signal::derive(move||page.get()<=1) on_press=back>{previous}</Button>
    <output>{move||format!("{} / {}",page.get().min(pages.get()),pages.get())}</output>
    <Button unavailable=Signal::derive(move||page.get()>=pages.get()) on_press=forward>{next}</Button></Inline></nav>}
}
#[component]
pub fn DataTable(
    #[prop(into)] caption: Signal<String>,
    headers: Vec<String>,
    #[prop(into)] rows: Signal<Vec<Vec<String>>>,
    #[prop(into)] page: Signal<usize>,
    #[prop(into)] pages: Signal<usize>,
    on_page: Callback<usize>,
    #[prop(into)] sort: Signal<(usize, bool)>,
    on_sort: Callback<(usize, bool)>,
    #[prop(default = "Sort by")] sort_label: &'static str,
) -> impl IntoView {
    let controls = headers.clone();
    view! {<Stack><div role="group" aria-label=sort_label><Inline>{sort_label}
    {controls.into_iter().enumerate().map(|(i,name)|{
    let toggle=Callback::new(move|_|{let (col,asc)=sort.get_untracked();on_sort.run((i,col!=i||!asc));});
    view!{<Button on_press=toggle>{name}{move||match sort.get(){(n,true) if n==i=>" ↑",(n,false) if n==i=>" ↓",_=>""}}</Button>}
    }).collect_view()}</Inline></div>
    <Table caption=caption headers=headers rows=rows/><Pagination page=page pages=pages on_page=on_page/></Stack>}
}
#[component]
pub fn EmptyState(#[prop(into)] title: Signal<String>, children: Children) -> impl IntoView {
    view! {<Card><Heading>{move||title.get()}</Heading>{children()}</Card>}
}
#[component]
pub fn ErrorSummary(
    #[prop(into)] title: Signal<String>,
    errors: Vec<(String, Callback<()>)>,
) -> impl IntoView {
    view! {<Alert><Heading>{move||title.get()}</Heading>
    <ul>{errors.into_iter().map(|(text,action)|view!{<li><Button on_press=action>{text}</Button></li>}).collect_view()}</ul></Alert>}
}
#[component]
pub fn ConfirmDialog(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] trigger: Signal<String>,
    #[prop(into)] message: Signal<String>,
    #[prop(into)] confirm: Signal<String>,
    on_confirm: Callback<()>,
    #[prop(default = "Cancel")] cancel: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<Dialog title=title trigger=trigger close_label=cancel disabled=disabled>
    <Text>{move||message.get()}</Text>
    <form method="dialog" on:submit=move |_|if !disabled.get_untracked(){on_confirm.run(())}><Button kind="submit" disabled=disabled>{move||confirm.get()}</Button></form>
    </Dialog>}
}
#[component]
pub fn AsyncForm(
    #[prop(into)] action: Signal<String>,
    #[prop(into)] pending: Signal<bool>,
    #[prop(into)] progress: Signal<String>,
    children: Children,
    on_submit: Callback<()>,
) -> impl IntoView {
    view! {<form aria-busy=move||pending.get().to_string() on:submit=move|e|{e.prevent_default();if !pending.get_untracked(){on_submit.run(())}}>
    <Stack>{children()}<Button kind="submit" unavailable=pending>{move||if pending.get(){progress.get()}else{action.get()}}</Button></Stack></form>}
}
#[component]
pub fn PageHeader(#[prop(into)] title: Signal<String>, children: Children) -> impl IntoView {
    view! {<header><Inline><Heading level=1>{move||title.get()}</Heading>{children()}</Inline></header>}
}
#[component]
pub fn AppShell(
    #[prop(into)] title: Signal<String>,
    navigation: Children,
    children: Children,
    #[prop(default = "Main")] nav_label: &'static str,
) -> impl IntoView {
    view! {<Stack><PageHeader title=title><nav aria-label=nav_label>{navigation()}</nav></PageHeader><main>{children()}</main></Stack>}
}
