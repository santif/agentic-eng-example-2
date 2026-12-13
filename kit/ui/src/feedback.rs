use leptos::prelude::*;

#[component]
pub fn Text(children: Children) -> impl IntoView {
    view! {<p class="ui-text">{children()}</p>}
}
#[component]
pub fn Heading(children: Children, #[prop(default = 2)] level: u8) -> impl IntoView {
    match level {
        1 => view! {<h1>{children()}</h1>}.into_any(),
        3 => view! {<h3>{children()}</h3>}.into_any(),
        4 => view! {<h4>{children()}</h4>}.into_any(),
        5 => view! {<h5>{children()}</h5>}.into_any(),
        6 => view! {<h6>{children()}</h6>}.into_any(),
        _ => view! {<h2>{children()}</h2>}.into_any(),
    }
}
#[component]
pub fn Badge(children: Children) -> impl IntoView {
    view! {<span class="ui-badge">{children()}</span>}
}
#[component]
pub fn Avatar(#[prop(into)] name: Signal<String>) -> impl IntoView {
    view! {<span role="img" aria-label=move||name.get() class="ui-avatar">{move||name.get().split_whitespace().filter_map(|w|w.chars().next()).take(2).collect::<String>().to_uppercase()}</span>}
}
#[component]
pub fn Card(children: Children) -> impl IntoView {
    view! {<div class="ui-card">{children()}</div>}
}
#[component]
pub fn Table(
    #[prop(into)] caption: Signal<String>,
    headers: Vec<String>,
    #[prop(into)] rows: Signal<Vec<Vec<String>>>,
) -> impl IntoView {
    view! {<div class="ui-table"><table><caption>{move||caption.get()}</caption><thead><tr>{headers.into_iter().map(|h|view!{<th scope="col">{h}</th>}).collect_view()}</tr></thead><tbody>
    {move||rows.get().into_iter().map(|row|view!{<tr>{row.into_iter().map(|cell|view!{<td>{cell}</td>}).collect_view()}</tr>}).collect_view()}
    </tbody></table></div>}
}
#[component]
pub fn Alert(children: Children) -> impl IntoView {
    view! {<div role="alert" class="ui-alert">{children()}</div>}
}
#[component]
pub fn Toast(
    #[prop(into)] message: Signal<String>,
    open: RwSignal<bool>,
    #[prop(default = "Dismiss")] dismiss: &'static str,
) -> impl IntoView {
    view! {<div role="status">{move||open.get().then(||view!{<div class="ui-inline ui-card">{move||message.get()}<button type="button" on:click=move |_|open.set(false)>{dismiss}</button></div>})}</div>}
}
#[component]
pub fn Progress(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<i32>,
    #[prop(default = 100)] max: i32,
) -> impl IntoView {
    view! {<label class="field">{move||label.get()}<progress max=max.max(1) value=move||value.get().clamp(0,max.max(1))></progress></label>}
}
#[component]
pub fn Skeleton(#[prop(default = 3)] lines: u8) -> impl IntoView {
    view! {<div class="ui-stack" aria-hidden="true">{(0..lines).map(|_|view!{<span class="ui-skeleton"></span>}).collect_view()}</div>}
}
#[component]
pub fn Spinner(#[prop(into)] label: Signal<String>) -> impl IntoView {
    view! {<span class="ui-inline" role="status"><span class="ui-spin" aria-hidden="true"></span>{move||label.get()}</span>}
}
