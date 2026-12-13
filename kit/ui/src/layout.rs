//! Layout primitives use logical sizing and inherit the nearest theme.
use leptos::prelude::*;

macro_rules! region {
    ($name:ident,$class:literal) => {
        #[component]
        pub fn $name(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
            view! {<div class=format!("{} {}",$class,class)>{children()}</div>}
        }
    };
}
region!(Box, "ui-box");
region!(Stack, "ui-stack");
region!(Inline, "ui-inline");
region!(Container, "ui-container");
#[component]
pub fn Grid(children: Children, #[prop(default = 14)] min_rem: u16) -> impl IntoView {
    view! {<div class="ui-grid" style=format!("--cell:{}rem",min_rem.max(1))>{children()}</div>}
}
#[component]
pub fn Divider() -> impl IntoView {
    view! {<hr class="ui-divider"/>}
}
#[component]
pub fn ScrollArea(
    #[prop(into)] label: Signal<String>,
    children: Children,
    #[prop(default = 12)] height_rem: u16,
) -> impl IntoView {
    view! {<div role="region" aria-label=move||label.get() tabindex="0" class="ui-scroll" style:max-height=format!("{}rem",height_rem.max(2))>{children()}</div>}
}
#[component]
pub fn AspectRatio(
    children: Children,
    #[prop(default = 16)] width: u16,
    #[prop(default = 9)] height: u16,
) -> impl IntoView {
    view! {<div class="ui-ratio" style:aspect-ratio=format!("{} / {}",width.max(1),height.max(1))>{children()}</div>}
}
