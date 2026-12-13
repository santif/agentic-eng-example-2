use contracts::{Booking, Bookings, Card, Page, Roster, Status, find};
use gloo_net::http::Request;
use leptos::{prelude::*, task::spawn_local};
use ronda_ui::{Button, Dialog, Input, NumberField};
use serde_json::{Value, json};
use wasm_bindgen::JsValue;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Explore,
    Mine,
    Manage,
}
#[derive(Clone, Copy)]
struct Model {
    user: RwSignal<Value>,
    tab: RwSignal<Tab>,
    data: RwSignal<Value>,
    busy: RwSignal<bool>,
    notice: RwSignal<String>,
    query: RwSignal<String>,
    only_free: RwSignal<bool>,
    offset: RwSignal<u32>,
    generation: RwSignal<u32>,
    retry: RwSignal<Option<(&'static str, Value)>>,
    details: RwSignal<Value>,
}
fn uuid() -> String {
    window().crypto().unwrap().random_uuid()
}
fn date(seconds: i64, zone: &str) -> String {
    let options = js_sys::Object::new();
    for (k, v) in [
        ("timeZone", zone),
        ("dateStyle", "medium"),
        ("timeStyle", "short"),
    ] {
        let _ = js_sys::Reflect::set(&options, &k.into(), &v.into());
    }
    js_sys::Date::new(&JsValue::from_f64(seconds as f64 * 1000.))
        .to_locale_string("en-US", &options)
        .into()
}
async fn api(id: &str, args: Value, csrf: &str) -> Value {
    let error = || json!({"error":"unavailable"});
    let (path, write) = find(id)
        .map(|op| (op.path(), op.write))
        .unwrap_or_else(|| (format!("/{id}"), id == "logout"));
    let req = if write {
        Request::post(&path).header("x-csrf", csrf).json(&args)
    } else {
        let pairs = args
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, v)| !v.is_null())
            .collect::<Vec<_>>();
        Request::get(&format!(
            "{path}?{}",
            serde_urlencoded::to_string(pairs).unwrap()
        ))
        .header("x-csrf", csrf)
        .build()
    };
    let Ok(req) = req else { return error() };
    let Ok(resp) = req.send().await else {
        return error();
    };
    if resp.status() == 204 {
        return json!({});
    }
    resp.json().await.unwrap_or_else(|_| error())
}
fn message(code: &str) -> &'static str {
    match code {
        "workshop_full" => "This workshop is full. You can join the waitlist.",
        "closed" => "This workshop has already started.",
        "already_enrolled" => "You are already enrolled in this workshop.",
        "forbidden" => "You do not have permission to do that.",
        "intent_conflict" => "The request changed. Check your entries.",
        "invalid_draft" | "invalid_request" => "Check the title, start time and capacity.",
        "rate_limited" => "Too many requests.",
        "not_found" => "This item is unavailable. Refresh before trying again.",
        _ => "We could not complete your request. Please try again.",
    }
}
impl Model {
    fn clear(self) {
        self.generation.update(|n| *n += 1);
        self.user.set(Value::Null);
        self.data.set(Value::Null);
        self.details.set(Value::Null);
        self.retry.set(None);
        self.query.set(String::new());
        self.offset.set(0);
        self.only_free.set(false);
        self.busy.set(false);
        self.notice.set(String::new());
    }
    fn init(self) {
        spawn_local(async move {
            let s = api("session", json!({}), "").await;
            if !s["csrf"].is_null() {
                self.user.set(s);
                self.load(Tab::Explore)
            } else {
                self.clear();
                if s["error"] == "unavailable" {
                    self.notice.set(message("unavailable").into());
                }
            }
        })
    }
    fn load(self, tab: Tab) {
        if self.tab.get_untracked() != tab {
            self.data.set(Value::Null);
            self.tab.set(tab);
            self.details.set(Value::Null);
            self.notice.set(String::new());
        }
        let (id, args) = match tab {
            Tab::Explore => (
                "search_workshops",
                json!({"q":self.query.get_untracked(),"available":self.only_free.get_untracked(),"cursor":self.offset.get_untracked()}),
            ),
            Tab::Mine => ("list_my_enrollments", json!({})),
            Tab::Manage => ("list_managed", json!({})),
        };
        self.run(id, args)
    }
    fn run(self, id: &'static str, args: Value) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        let generation = self.generation.get_untracked();
        let csrf = self.user.get_untracked()["csrf"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        spawn_local(async move {
            let mut result = api(id, args.clone(), &csrf).await;
            if id == "list_managed"
                && let Some(items) = result["items"].as_array_mut()
            {
                // Never issue follow-up reads for an earlier account.
                let current = api("session", json!({}), "").await;
                if self.generation.get_untracked() != generation {
                    return;
                }
                if current["error"] == "unavailable" {
                    self.busy.set(false);
                    self.retry.set(Some((id, args)));
                    self.notice.set(message("unavailable").into());
                    return;
                }
                if current["csrf"] != csrf {
                    self.clear();
                    return;
                }
                for item in items.iter_mut().filter(|c| c["published"] == true) {
                    let v = api(
                        "get_workshop",
                        json!({"workshop_id":item["workshop_id"]}),
                        &csrf,
                    )
                    .await;
                    if v["error"] == "unauthorized" {
                        self.clear();
                        return;
                    }
                    item["availability"] = json!(match v["error"].as_str() {
                        None => "Enrollment open",
                        Some("not_found") => "Published · Enrollment pending",
                        _ => "Availability unverified",
                    });
                }
            }
            if self.generation.get_untracked() != generation {
                return;
            }
            if (id == "logout" && result["error"].is_null()) || result["error"] == "unauthorized" {
                self.clear();
                return;
            }
            if result["error"] != "unavailable" {
                let current = api("session", json!({}), "").await;
                if self.generation.get_untracked() != generation {
                    return;
                }
                if current["error"] == "unavailable" {
                    result = json!({"error":"unavailable"});
                } else if current["csrf"] != csrf {
                    self.clear();
                    return;
                }
            }
            self.busy.set(false);
            if let Some(code) = result["error"].as_str() {
                let mut text = message(code).to_owned();
                if let Some(t) = result["retry_after"].as_u64() {
                    text.push_str(&format!(" Try again in {t} seconds."))
                }
                self.notice.set(text);
                if matches!(code, "unavailable" | "rate_limited") {
                    self.retry.set(Some((id, args.clone())));
                } else {
                    self.retry.set(None);
                }
                if code == "workshop_full" {
                    self.details.set(json!({"full":args["workshop_id"]}));
                }
                return;
            }
            self.retry.set(None);
            match id {
                "roster" => {
                    result["for"] = args["workshop_id"].clone();
                    self.details.set(result)
                }
                "get_workshop" => self.details.set(result),
                "list_managed" | "search_workshops" | "list_my_enrollments" => {
                    self.data.set(result)
                }
                _ => {
                    self.details.set(Value::Null);
                    self.notice.set(
                        match id {
                            "publish" => "Workshop published.",
                            "create_draft" => "Draft saved.",
                            "cancel_enrollment" => "Enrollment cancelled.",
                            _ if result["status"] == "waiting" => "You joined the waitlist.",
                            _ => "Enrollment confirmed.",
                        }
                        .into(),
                    );
                    self.load(self.tab.get_untracked())
                }
            }
        })
    }
    fn action(self, id: &'static str, body: Value) -> Callback<()> {
        Callback::new(move |_| {
            let mut args = body.clone();
            args["intent"] = json!(uuid());
            self.run(id, args)
        })
    }
    fn disabled(self) -> Signal<bool> {
        Signal::derive(move || self.busy.get() || self.retry.get().is_some())
    }
    fn when(self, t: i64) -> String {
        date(
            t,
            self.user.get_untracked()["zone"].as_str().unwrap_or("UTC"),
        )
    }
}
#[component]
fn Draft(m: Model) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let start = RwSignal::new(String::new());
    let capacity = RwSignal::new("1".to_owned());
    let valid = RwSignal::new(Some(1i32));
    let disabled = m.disabled();
    let save = Callback::new(move |_| {
        let ms = js_sys::Date::parse(&start.get_untracked());
        if !ms.is_finite() || title.get_untracked().trim().is_empty() {
            m.notice.set("Enter a title and a date.".into());
            return;
        }
        m.run("create_draft",json!({"title":title.get_untracked(),"capacity":valid.get_untracked(),"starts_at":(ms/1000.) as i64,"intent":uuid()}))
    });
    view! {<details class="draft"><summary>"New workshop"</summary><div class="form">
    <label for="title">"Title"</label><Input id="title".into() value=title/>
    <label for="start">"Start time on this device"</label><Input id="start".into() value=start kind="datetime-local"/>
    <NumberField id="capacity" label="Capacity".to_owned() min=1 max=i32::MAX value=capacity on_value=Callback::new(move|v|valid.set(v))/>
    <Button on_press=save disabled=Signal::derive(move||valid.get().is_none()||disabled.get())>"Save draft"</Button>
    </div></details>}
}
#[component]
fn Item(m: Model, card: Card, info: String) -> impl IntoView {
    let w = card.workshop_id;
    let data = json!({"workshop_id":w});
    let schedule = m.when(card.starts_at);
    let publish = m.action("publish", data.clone());
    let inspect = Callback::new(move |_| {
        m.run(
            if m.tab.get_untracked() == Tab::Manage {
                "roster"
            } else {
                "get_workshop"
            },
            data.clone(),
        )
    });
    let enroll = m.action("enroll", json!({"workshop_id":w,"allow_waitlist":false}));
    let wait = m.action("enroll", json!({"workshop_id":w,"allow_waitlist":true}));
    let available = card.available.unwrap_or_default();
    let wid = w.clone();
    let state = if card.published { info } else { "Draft".into() };
    view! {<article><p class="date">{schedule}</p><h2>{card.title}</h2>
    {if m.tab.get_untracked()==Tab::Manage{
    view!{<p>{state}</p>{if card.published{view!{<Button on_press=inspect disabled=m.disabled()>"View roster"</Button>}.into_any()}else{view!{<Button on_press=publish disabled=m.disabled()>"Publish"</Button>}.into_any()}}
    {move||{let v=m.details.get();(v["for"]==wid).then(||{
    let roster=serde_json::from_value::<Roster>(v).unwrap();
    view!{<ul>{roster.items.into_iter().map(|a|view!{<li>{a.actor}" · "{status(a.booking.status)}</li>}).collect_view()}</ul>}
    })}}}.into_any()
    }else{
    view!{<p>{format!("{available} of {} seats available",card.capacity)}</p><div class="actions"><Button on_press=inspect disabled=m.disabled()>"Details"</Button>
    <Button on_press=enroll disabled=m.disabled()>"Enroll"</Button></div>
    {move||{let v=m.details.get();(v["workshop_id"]==w).then(||view!{<p>{format!("Capacity {} · Available now {}",v["capacity"],v["available"])}</p>})}}
    {move||(m.details.get()["full"]==wid).then(||view!{<Button on_press=wait disabled=m.disabled()>"Join waitlist"</Button>})}}.into_any()
    }}
    </article>}
}
fn status(s: Status) -> &'static str {
    match s {
        Status::Confirmed => "Confirmed",
        Status::Waiting => "On the waitlist",
        Status::Cancelled => "Cancelled",
    }
}
fn booking(m: Model, b: Booking) -> impl IntoView {
    let title = b.workshop.title;
    let schedule = m.when(b.workshop.starts_at);
    let label = format!("Cancel · {title}");
    let cancel = m.action(
        "cancel_enrollment",
        json!({"enrollment_id":b.enrollment_id}),
    );
    view! {<article><p class="date">{schedule.clone()}</p><h2>{title}</h2><p>{status(b.status)}{b.position.map(|n|format!(" · Position {n}"))}</p>
    {(b.status!=Status::Cancelled).then(||view!{<Dialog title=label trigger="Cancel".to_owned()><p>{schedule}" · You will lose your place."</p><Button on_press=cancel disabled=m.disabled()>"Confirm cancellation"</Button></Dialog>})}
    </article>}
}
fn pref(key: &str, default: &str) -> RwSignal<String> {
    let store = window().local_storage().ok().flatten();
    let value = RwSignal::new(
        store
            .and_then(|s| s.get_item(key).ok().flatten())
            .unwrap_or(default.into()),
    );
    let k = key.to_owned();
    Effect::new(move |_| {
        if let Ok(Some(s)) = window().local_storage() {
            let _ = s.set_item(&k, &value.get());
        }
    });
    value
}
fn main() {
    leptos::mount::mount_to_body(|| {
        let m = Model {
            user: RwSignal::new(Value::Null),
            data: RwSignal::new(Value::Null),
            tab: RwSignal::new(Tab::Explore),
            busy: RwSignal::new(true),
            notice: RwSignal::new(String::new()),
            generation: RwSignal::new(0),
            retry: RwSignal::new(None),
            details: RwSignal::new(Value::Null),
            query: RwSignal::new(String::new()),
            only_free: RwSignal::new(false),
            offset: RwSignal::new(0),
        };
        let system = pref("system", "Linen");
        let mode = pref("mode", "Light");
        m.busy.set(false);
        m.init();
        let reload = Callback::new(move |_| m.load(m.tab.get_untracked()));
        let retry = Callback::new(move |_| {
            if let Some((id, args)) = m.retry.get_untracked() {
                m.run(id, args)
            }
        });
        let logout = Callback::new(move |_| m.run("logout", json!({})));
        let active = move || !m.user.get()["csrf"].is_null();
        let select = move |tab| Callback::new(move |_| m.load(tab));
        let page = move |offset| {
            Callback::new(move |_| {
                m.offset.set(offset);
                m.load(Tab::Explore)
            })
        };
        view! {<div class="shell" data-system=move||system.get() data-mode=move||mode.get()>
        <header><a class="brand" href="/">"◒ Ronda"</a>
        <div class="actions"><details class="prefs"><summary>"Preferences"</summary><div class="panel">
        <label>"System"<select prop:value=move||system.get() on:change=move|e|system.set(event_target_value(&e))><option>"Linen"</option><option>"Flat"</option><option>"Pulse"</option></select></label>
        <label>"Mode"<select prop:value=move||mode.get() on:change=move|e|mode.set(event_target_value(&e))><option>"Light"</option><option>"Dark"</option></select></label>
        </div></details>{move||active().then(||view!{<Button on_press=logout disabled=m.busy>"Sign out"</Button>})}</div></header>
        <main>
        <div role="status">{move||m.notice.get()}{move||m.busy.get().then_some(" · Loading…")}</div>
        {move||m.retry.get().is_some().then(||view!{<Button on_press=retry disabled=m.busy>"Retry"</Button>})}
        {move||if !active(){view!{<section class="intro"><p class="eyebrow">"OPEN WORKSHOPS"</p><h1>"Learn together."</h1><p>"Browse upcoming workshops and book a seat."</p><a class="cta" href="/login">"Sign in →"</a></section>}.into_any()}
        else{view!{
        <nav><Button on_press=select(Tab::Explore) disabled=m.disabled()>"Explore"</Button>
        <Button on_press=select(Tab::Mine) disabled=m.disabled()>"My enrollments"</Button>
        {move||(m.user.get()["manage"]==true).then(||view!{<Button on_press=select(Tab::Manage) disabled=m.disabled()>"Manage workshops"</Button>})}</nav>
        <h1>{move||match m.tab.get(){Tab::Explore=>"Workshop calendar",Tab::Mine=>"My enrollments",Tab::Manage=>"My workshops"}}</h1>
        <p class="date">{move||m.user.get()["zone"].as_str().unwrap_or_default().to_owned()}</p>
        <div class="actions">
        {move||(m.tab.get()==Tab::Explore).then(||view!{
        <label>"Search by title "<Input id="query".into() value=m.query kind="search"/></label>
        <label><input type="checkbox" prop:checked=move||m.only_free.get() on:change=move|ev|m.only_free.set(event_target_checked(&ev))/>" Open seats only"</label>
        <Button on_press=page(0) disabled=m.disabled()>"Search"</Button>
        })}
        <Button on_press=reload disabled=m.disabled()>"Refresh"</Button>
        </div>
        {move||(m.tab.get()==Tab::Manage).then(||view!{<Draft m=m/>})}
        {move||{
        let data=m.data.get(); if data.is_null(){return ().into_any()}
        if data["items"].as_array().is_some_and(|a|a.is_empty()){return view!{<p>"No results yet."</p>}.into_any()}
        if m.tab.get()==Tab::Mine{
        let bookings=serde_json::from_value::<Bookings>(data).unwrap();
        view!{<div class="tiles">{bookings.items.into_iter().map(|b|booking(m,b)).collect_view()}</div>}.into_any()
        }else{
        let cards=serde_json::from_value::<Page>(data.clone().without_info()).unwrap();
        let offset=m.offset.get_untracked();
        view!{<div class="tiles">{cards.items.into_iter().enumerate().map(|(i,c)|view!{<Item m=m card=c info=data["items"][i]["availability"].as_str().unwrap_or_default().to_owned()/>}).collect_view()}</div>
        <div class="actions">{(offset>0&&m.tab.get()==Tab::Explore).then(||view!{<Button on_press=page(offset.saturating_sub(12)) disabled=m.disabled()>"Previous"</Button>})}
        {cards.cursor.map(|n|view!{<Button on_press=page(n) disabled=m.disabled()>"Next"</Button>})}</div>}.into_any()
        }
        }}
        }.into_any()}}
        </main></div>}
    });
}
trait Strip {
    fn without_info(self) -> Self;
}
impl Strip for Value {
    fn without_info(mut self) -> Self {
        if let Some(items) = self["items"].as_array_mut() {
            for c in items {
                c.as_object_mut().unwrap().remove("availability");
            }
        }
        self
    }
}
