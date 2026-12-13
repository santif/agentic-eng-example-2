//! One operation registry generates OpenAPI and MCP tools.
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

macro_rules! dto {
 ($name:ident { $( $(#[$attr:meta])* $k:ident:$v:ty),* })=>{
 #[derive(Serialize,Deserialize,JsonSchema,Debug,Clone,PartialEq)]
 #[serde(deny_unknown_fields)]
 pub struct $name {$( $(#[$attr])* pub $k:$v),*}
 }
}
dto!(Search{q:Option<String>, available:Option<bool>,from:Option<i64>,cursor:Option<u32>});
dto!(Workshop {
    #[schemars(length(min = 1))]
    workshop_id: String
});
dto!(Empty {});
dto!(Enroll {
    #[schemars(length(min = 1))]
    workshop_id: String,
    allow_waitlist: bool,
    #[schemars(length(min = 1, max = 128))]
    intent: String
});
dto!(Cancel {
    #[schemars(length(min = 1))]
    enrollment_id: String,
    #[schemars(length(min = 1, max = 128))]
    intent: String
});
dto!(Draft {
    #[schemars(length(min = 1, max = 160))]
    title: String,
    starts_at: i64,
    #[schemars(range(min = 1))]
    capacity: u32,
    #[schemars(length(min = 1, max = 128))]
    intent: String
});
dto!(Publish {
    #[schemars(length(min = 1))]
    workshop_id: String,
    #[schemars(length(min = 1, max = 128))]
    intent: String
});
dto!(Card{workshop_id:String,title:String,starts_at:i64,capacity:u32,available:Option<u32>,published:bool});
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Confirmed,
    Waiting,
    Cancelled,
}
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    InvalidCapacity,
    InvalidDraft,
    Forbidden,
    Closed,
    AlreadyPublished,
    AlreadyEnrolled,
    AlreadyCancelled,
    WorkshopFull,
    NotFound,
    IntentConflict,
    InvalidIntent,
    InvalidRequest,
    Unauthorized,
    RateLimited,
    Unavailable,
}
dto!(Booking{enrollment_id:String,workshop:Card,status:Status,position:Option<u32>});
dto!(Member {
    actor: String,
    booking: Booking
});
dto!(Roster{items:Vec<Member>});
dto!(Page{items:Vec<Card>,cursor:Option<u32>});
dto!(Bookings{items:Vec<Booking>});
dto!(Failure{error:Code,retry_after:Option<u64>});
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "WorkshopPublished.v1")]
pub struct Published {
    #[schemars(length(min = 1), pattern(r"\S"))]
    pub event_id: String,
    #[schemars(extend("const"="WorkshopPublished.v1"))]
    pub version: String,
    #[schemars(length(min = 1), pattern(r"\S"))]
    pub organizer: String,
    #[schemars(length(min = 1), pattern(r"\S"))]
    pub workshop_id: String,
    #[schemars(length(min = 1, max = 160), pattern(r"\S"))]
    pub title: String,
    pub starts_at: i64,
    #[schemars(range(min = 1))]
    pub capacity: u32,
}
impl Published {
    pub fn valid(&self) -> bool {
        self.capacity > 0
            && self.version == "WorkshopPublished.v1"
            && self.title.chars().count() <= 160
            && [
                &self.title,
                &self.workshop_id,
                &self.organizer,
                &self.event_id,
            ]
            .iter()
            .all(|s| !s.trim().is_empty())
    }
}
use schemars::{SchemaGenerator, generate::SchemaSettings};
pub struct Op {
    pub role: &'static str,
    pub errors: &'static [Code],
    pub query: fn(&str) -> Result<Value, Code>,
    pub schemas: fn(&mut SchemaGenerator) -> (Value, Value),
    pub id: &'static str,
    pub case: &'static str,
    pub permission: &'static str,
    pub write: bool,
    pub tool: bool,
    pub about: &'static str,
    pub input: fn() -> Value,
    pub output: fn() -> Value,
}
impl Op {
    fn codes(&self) -> Vec<Code> {
        use Code::*;
        let mut codes = vec![
            Unauthorized,
            Forbidden,
            RateLimited,
            Unavailable,
            InvalidRequest,
        ];
        if self.write {
            codes.extend([IntentConflict, InvalidIntent])
        }
        codes.extend(self.errors);
        codes
    }

    /// Both successful and rejected tool calls carry structured content.
    pub fn tool_output(&self) -> Value {
        let mut success = (self.output)();
        let object = success.as_object_mut().unwrap();
        let defs = object.remove("$defs");
        object.remove("$schema");
        let failure = json!({
            "type":"object","required":["error"],"additionalProperties":false,
            "properties":{"error":{"type":"string","enum":self.codes()},"retry_after":{"type":"integer","minimum":1}}
        });
        let mut schema = json!({"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","oneOf":[success,failure]});
        if let Some(defs) = defs {
            schema["$defs"] = defs;
        }
        schema
    }

    pub fn path(&self) -> String {
        format!("/api/{}", self.id)
    }
    pub fn method(&self) -> &'static str {
        if self.write { "POST" } else { "GET" }
    }
    pub fn scheduling(&self) -> bool {
        self.case.starts_with("SCH-")
    }
}
macro_rules! ops{
 ($($variant:ident($input:ident) -> $out:ident, $id:literal,$case:literal,$perm:literal,$write:literal,$tool:literal,$role:literal,[$($err:ident),*],$about:literal;)*)=>{
 #[derive(Debug,Clone,Serialize,Deserialize)]
 #[serde(tag="operation",content="args")]
 pub enum Request{$(#[serde(rename=$id)] $variant($input)),*}
 pub static OPS:&[Op]=&[$(Op{query:|q|serde_urlencoded::from_str::<$input>(q).map(|v|json!(v)).map_err(|_|Code::InvalidRequest),role:$role,errors:&[$(Code::$err),*],schemas:|g|(if $write{json!(g.subschema_for::<$input>())}else{Value::Null},json!(g.subschema_for::<$out>())),id:$id,case:$case,permission:$perm,write:$write,tool:$tool,about:$about,
 input:||json!(schema_for!($input)),output:||json!(schema_for!($out))}),*];
 impl Request{
 pub fn op(&self)->&'static Op{find(match self{$(Self::$variant(_)=>$id),*}).unwrap()}
 pub fn args(&self)->Value{json!(self)["args"].take()}
 }
 }
}
ops! {
 Search(Search)->Page,"search_workshops","ENR-SEARCH","read",false,true,"participant",[],"Search by title, start time and availability. Use the cursor to fetch the next page.";
 Get(Workshop)->Card,"get_workshop","ENR-DETAIL","read",false,true,"participant",[NotFound],"Get the start time in Unix seconds and current availability.";
 Mine(Empty)->Bookings,"list_my_enrollments","ENR-MINE","read",false,true,"participant",[],"List my enrollments and their current status.";
 Enroll(Enroll)->Booking,"enroll","ENR-ENROLL","enroll",true,true,"participant",[NotFound,AlreadyEnrolled,WorkshopFull,Closed,InvalidCapacity],"Confirm the workshop and time before enrolling. A not_found receipt persists if publication is still pending. Read the workshop again before a new intent. After workshop_full, ask for waitlist consent and use a new intent key. Changing arguments with the same key returns intent_conflict.";
 Cancel(Cancel)->Booking,"cancel_enrollment","ENR-CANCEL","cancel",true,true,"participant",[NotFound,AlreadyCancelled,Closed,InvalidCapacity],"Confirm the workshop, time and loss of the seat before cancelling.";
 Draft(Draft)->Card,"create_draft","SCH-DRAFT","manage",true,false,"coordinator",[InvalidDraft],"Create a draft with a start time in Unix seconds.";
 Publish(Publish)->Card,"publish","SCH-PUBLISH","manage",true,false,"coordinator",[NotFound,AlreadyPublished,Closed],"Publish a draft I own.";
 Managed(Empty)->Page,"list_managed","SCH-LIST","manage",false,false,"coordinator",[],"List the workshops I organize.";
 Roster(Workshop)->Roster,"roster","ENR-ROSTER","manage",false,false,"coordinator",[NotFound],"View the roster for a workshop I organize.";
}
pub fn find(id: &str) -> Option<&'static Op> {
    OPS.iter().find(|o| o.id == id)
}
pub fn parse(id: &str, mut args: Value) -> Result<Request, Code> {
    let o = find(id).ok_or(Code::InvalidRequest)?;
    if o.write {
        let intent = args["intent"].as_str().unwrap_or_default().trim();
        if intent.is_empty() || intent.chars().count() > 128 {
            return Err(Code::InvalidIntent);
        }
        args["intent"] = json!(intent);
    }
    for k in ["workshop_id", "enrollment_id", "title"] {
        if args
            .get(k)
            .and_then(Value::as_str)
            .is_some_and(|v| v.trim().is_empty())
        {
            return Err(Code::InvalidRequest);
        }
    }
    let mut req: Request = serde_json::from_value(json!({"operation":id,"args":args}))
        .map_err(|_| Code::InvalidRequest)?;
    if let Request::Draft(d) = &mut req {
        d.title = d.title.trim().to_owned()
    }
    if let Request::Search(q) = &mut req {
        q.q = q.q.take().map(|s| s.trim().to_lowercase())
    }
    Ok(req)
}
pub fn openapi() -> Value {
    use Code::*;
    let mut settings = SchemaSettings::draft2020_12();
    settings.definitions_path = "/components/schemas".into();
    let mut g = settings.into_generator();
    let mut doc = json!({"openapi":"3.1.0","servers":[{"url":"/"}],"info":{"title":"Ronda","version":"1.0.0"},"paths":{},"components":{"securitySchemes":{"bearer":{"type":"http","scheme":"bearer"}}},"security":[{"bearer":[]}]});
    for o in OPS {
        let (input, output) = (o.schemas)(&mut g);
        let mut operation = json!({"operationId":o.id,"summary":o.about.split('.').next(),"description":o.about,"x-case":o.case,"x-role":o.role,"x-permission":o.permission,"x-idempotent-intent":o.write,"x-mcp":o.tool,
 "responses":{"200":{"description":"Result","content":{"application/json":{"schema":output}}}}});
        if o.write {
            operation["requestBody"] =
                json!({"required":true,"content":{"application/json":{"schema":input}}});
        } else {
            let schema = (o.input)();
            let parameters:Vec<_>=schema["properties"].as_object().into_iter().flatten().map(|(k,s)|json!({"name":k,"in":"query","required":schema["required"].as_array().is_some_and(|a|a.contains(&json!(k))),"schema":s})).collect();
            operation["parameters"] = json!(parameters);
        }
        for code in o.codes() {
            let status = match code {
                InvalidIntent | InvalidRequest => "400",
                Unauthorized => "401",
                Forbidden => "403",
                NotFound => "404",
                InvalidDraft => "422",
                RateLimited => "429",
                Unavailable => "503",
                _ => "409",
            };
            let res = &mut operation["responses"][status];
            if res.is_null() {
                *res = json!({"description":"Rejection","content":{"application/json":{"schema":{"type":"object","required":["error"],"properties":{"error":{"type":"string","enum":[]},"retry_after":{"type":"integer","minimum":1}}}}}})
            }
            res["content"]["application/json"]["schema"]["properties"]["error"]["enum"]
                .as_array_mut()
                .unwrap()
                .push(json!(code));
        }
        doc["paths"][o.path()][o.method().to_lowercase()] = operation;
    }
    doc["components"]["schemas"] = json!(g.take_definitions(true));
    doc
}

/// The operation ID is also the public MCP tool name.
pub fn mcp_tools() -> Value {
    let tools: Vec<_> = OPS.iter().filter(|op| op.tool).map(|op| {
        json!({"name":op.id,"description":op.about,"inputSchema":(op.input)(),"outputSchema":op.tool_output()})
    }).collect();
    json!({"tools": tools})
}
