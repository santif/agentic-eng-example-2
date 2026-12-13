//! Ronda's small OKF profile uses flat scalar fields and relative concept links.
use anyhow::{Context, Result, ensure};
use contracts::OPS;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

type Map<T> = BTreeMap<String, T>;
type Set = BTreeSet<String>;
#[derive(Debug)]
struct Concept {
    id: String,
    kind: String,
    title: String,
    owner: String,
    links: Set,
    examples: Set,
}
fn parse(text: &str) -> Result<Concept> {
    let (front, body) = text
        .strip_prefix("---\n")
        .context("Missing frontmatter")?
        .split_once("\n---\n")
        .context("Unclosed frontmatter")?;
    let mut fields = Map::new();
    for line in front.lines() {
        let (key, value) = line.split_once(": ").context("Expected a scalar field")?;
        ensure!(
            !value.trim().is_empty() && fields.insert(key.to_owned(), value.to_owned()).is_none(),
            "Invalid or duplicate field {key}"
        );
    }
    let id = fields.remove("x-ronda-id").context("Missing id")?;
    let kind = fields.remove("type").context("Missing type")?;
    let title = fields.remove("title").context("Missing title")?;
    let owner = fields.remove("x-ronda-owner").context("Missing owner")?;
    ensure!(
        id.bytes().all(|b| b.is_ascii_uppercase() || b == b'-'),
        "Invalid id {id}"
    );
    let mut links = Set::new();
    for rest in body.split("](").skip(1) {
        let target = rest.split_once(')').context("Unclosed link")?.0;
        let name = target
            .strip_suffix(".md")
            .context("Expected concept link")?;
        if name != "index" {
            links.insert(name.to_owned());
        }
    }
    let mut examples = Set::new();
    for part in body.split("\n## Example ").skip(1) {
        let (name, sample) = part.split_once('\n').context("Empty example")?;
        ensure!(
            !name.is_empty() && !sample.trim().is_empty(),
            "Empty example in {id}"
        );
        ensure!(
            examples.insert(format!("{id}#{name}")),
            "Duplicate example in {id}"
        );
    }
    ensure!(
        kind != "Rule" || !examples.is_empty(),
        "Rule without examples {id}"
    );
    Ok(Concept {
        id,
        kind,
        title,
        owner,
        links,
        examples,
    })
}

fn collect_tests(items: &[syn::Item], path: &str, tests: &mut Map<Set>) {
    for item in items {
        if let syn::Item::Mod(module) = item
            && let Some((_, children)) = &module.content
        {
            collect_tests(children, path, tests);
        }
        let syn::Item::Fn(f) = item else { continue };
        if !f
            .attrs
            .iter()
            .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test"))
        {
            continue;
        }
        for a in &f.attrs {
            if a.path().is_ident("doc")
                && let syn::Meta::NameValue(n) = &a.meta
                && let syn::Expr::Lit(l) = &n.value
                && let syn::Lit::Str(s) = &l.lit
                && let Some(ids) = s.value().trim().strip_prefix("Covers ")
            {
                for id in ids.split_whitespace() {
                    tests
                        .entry(id.into())
                        .or_default()
                        .insert(format!("[{}](../{path})", f.sig.ident));
                }
            }
        }
    }
}
fn walk(root: &Path, path: &Path, tests: &mut Map<Set>) -> Result<()> {
    for entry in fs::read_dir(path)? {
        let file = entry?.path();
        if file.is_dir() {
            if !matches!(
                file.file_name().and_then(|s| s.to_str()),
                Some("target" | "dist" | "node_modules")
            ) {
                walk(root, &file, tests)?
            }
        } else if file.extension().is_some_and(|x| x == "rs") {
            let code = syn::parse_file(&fs::read_to_string(&file)?)?;
            collect_tests(
                &code.items,
                &file.strip_prefix(root)?.to_string_lossy(),
                tests,
            );
        }
    }
    Ok(())
}

fn normalize(schema: &Value, root: &Value, depth: u8) -> Result<Value> {
    ensure!(depth < 32, "Recursive schema reference");
    if let Some(reference) = schema["$ref"].as_str() {
        let path = reference
            .strip_prefix('#')
            .context("External schema reference")?;
        return normalize(
            root.pointer(path).context("Broken schema reference")?,
            root,
            depth + 1,
        );
    }
    let mut out = schema.clone();
    match &mut out {
        Value::Object(o) => {
            o.remove("$defs");
            o.remove("$schema");
            if o.get("type").is_some_and(|v| v == "object") {
                o.remove("title");
            }
            for v in o.values_mut() {
                *v = normalize(v, root, depth + 1)?;
            }
        }
        Value::Array(a) => {
            for v in a {
                *v = normalize(v, root, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(out)
}
fn compatible(api: &Value, mcp: &Value) -> Result<()> {
    let tools = mcp["tools"].as_array().context("Missing tools")?;
    ensure!(
        tools.len() == OPS.iter().filter(|op| op.tool).count(),
        "Unexpected tool count"
    );
    for op in OPS {
        let operation = &api["paths"][op.path()][op.method().to_lowercase()];
        ensure!(
            operation["operationId"] == op.id
                && operation["x-case"] == op.case
                && operation["x-role"] == op.role
                && operation["x-permission"] == op.permission
                && operation["x-mcp"] == op.tool
                && operation["x-idempotent-intent"] == op.write,
            "Operation mismatch {}",
            op.id
        );
        if !op.tool {
            continue;
        }
        let tool = tools
            .iter()
            .find(|t| t["name"] == op.id)
            .context("Missing tool")?;
        let input = &tool["inputSchema"];
        let output = &tool["outputSchema"];
        let expected = if op.write {
            normalize(
                &operation["requestBody"]["content"]["application/json"]["schema"],
                api,
                0,
            )?
        } else {
            let mut fields = json!({});
            let mut required = Vec::new();
            for p in operation["parameters"]
                .as_array()
                .context("Missing parameters")?
            {
                fields[p["name"].as_str().context("Unnamed parameter")?] = p["schema"].clone();
                if p["required"] == true {
                    required.push(&p["name"])
                }
            }
            let mut schema = json!({"type":"object","additionalProperties":false});
            if fields != json!({}) {
                schema["properties"] = fields
            }
            if !required.is_empty() {
                schema["required"] = json!(required)
            }
            schema
        };
        ensure!(
            normalize(input, input, 0)? == expected
                && output["type"] == "object"
                && output["oneOf"].as_array().is_some_and(|a| a.len() == 2)
                && output["oneOf"][1] == op.tool_output()["oneOf"][1]
                && normalize(&output["oneOf"][0], output, 0)?
                    == normalize(
                        &operation["responses"]["200"]["content"]["application/json"]["schema"],
                        api,
                        0
                    )?,
            "Incompatible tool {}",
            op.id
        );
    }
    Ok(())
}

struct Bundle {
    docs: Map<String>,
    tests: Map<Set>,
    api: Value,
    mcp: Value,
}
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
impl Bundle {
    fn load() -> Result<Self> {
        let base = root();
        let mut docs = Map::new();
        for entry in fs::read_dir(base.join("kb"))? {
            let file = entry?.path();
            if file.extension().is_some_and(|e| e == "md") && file.file_stem().unwrap() != "index" {
                docs.insert(
                    file.file_stem().unwrap().to_string_lossy().into_owned(),
                    fs::read_to_string(file)?,
                );
            }
        }
        let mut tests = Map::new();
        for dir in ["crates", "apps"] {
            walk(&base, &base.join(dir), &mut tests)?;
        }
        Ok(Self {
            docs,
            tests,
            api: serde_json::from_slice(&fs::read(base.join("contracts/openapi.json"))?)?,
            mcp: serde_json::from_slice(&fs::read(base.join("contracts/mcp.json"))?)?,
        })
    }
    fn index(&self) -> Result<String> {
        compatible(&self.api, &self.mcp)?;
        ensure!(
            self.api == contracts::openapi() && self.mcp == contracts::mcp_tools(),
            "Stale generated contract"
        );
        let mut concepts = Map::new();
        for (name, text) in &self.docs {
            let doc = parse(text).with_context(|| name.clone())?;
            ensure!(
                concepts.insert(doc.id.clone(), doc).is_none(),
                "Duplicate id in {name}"
            );
        }
        let mut inverse = Map::<Set>::new();
        let mut examples = Set::new();
        for doc in concepts.values() {
            ensure!(
                self.docs.contains_key(&doc.id),
                "Misnamed concept {}",
                doc.id
            );
            for link in &doc.links {
                ensure!(
                    concepts.contains_key(link),
                    "Broken link {} to {link}",
                    doc.id
                );
                inverse
                    .entry(link.clone())
                    .or_default()
                    .insert(doc.id.clone());
            }
            for example in &doc.examples {
                ensure!(
                    self.tests.contains_key(example),
                    "Untested example {example}"
                );
                examples.insert(example.clone());
            }
            if doc.kind == "Use case" {
                ensure!(
                    OPS.iter().any(|op| op.case == doc.id),
                    "Missing operation for {}",
                    doc.id
                );
            }
        }
        for key in self.tests.keys() {
            ensure!(examples.contains(key), "Unknown example {key}");
        }
        let mut out = include_str!("intro.md").to_owned();
        for doc in concepts.values() {
            let back = inverse
                .get(&doc.id)
                .into_iter()
                .flatten()
                .map(|v| link(v))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                link(&doc.id),
                doc.title,
                doc.owner,
                doc.kind,
                back
            )?;
        }
        out.push_str("\n## Coverage\n\n| Use case | Operation | Channels | Rule | Example | Tests |\n| --- | --- | --- | --- | --- | --- |\n");
        let mut covered = Set::new();
        for op in OPS {
            let case = concepts.get(op.case).context("Missing use case")?;
            ensure!(case.kind == "Use case", "Expected use case {}", op.case);
            let rules = case
                .links
                .iter()
                .map(|id| &concepts[id])
                .filter(|c| c.kind == "Rule")
                .collect::<Vec<_>>();
            ensure!(!rules.is_empty(), "No rules for {}", case.id);
            for rule in rules {
                covered.insert(rule.id.clone());
                for example in &rule.examples {
                    let tests = self.tests[example]
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ");
                    writeln!(
                        out,
                        "| {} | `{}` | {} | {} | {} | {} |",
                        link(op.case),
                        op.id,
                        if op.tool { "REST, MCP" } else { "REST" },
                        link(&rule.id),
                        example.split_once('#').unwrap().1,
                        tests
                    )?;
                }
            }
        }
        for rule in concepts.values().filter(|c| c.kind == "Rule") {
            ensure!(covered.contains(&rule.id), "Unused rule {}", rule.id);
        }
        Ok(out)
    }
}
fn link(id: &str) -> String {
    format!("[{id}]({id}.md)")
}
fn main() -> Result<()> {
    let page = Bundle::load()?.index()?;
    let path = root().join("kb/index.md");
    if std::env::args().nth(1).as_deref() == Some("--write") {
        fs::write(path, page)?;
    } else {
        ensure!(
            fs::read_to_string(path)? == page,
            "Stale index. Run cargo run -p knowledge -- --write"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_index_is_current() -> Result<()> {
        assert_eq!(
            Bundle::load()?.index()?,
            fs::read_to_string(root().join("kb/index.md"))?
        );
        Ok(())
    }

    fn rejects(change: impl FnOnce(&mut Bundle), message: &str) {
        let mut bundle = Bundle::load().unwrap();
        change(&mut bundle);
        let error = format!("{:#}", bundle.index().unwrap_err());
        assert!(error.contains(message), "{error}");
    }

    #[test]
    fn duplicate_id() {
        rejects(
            |b| {
                b.docs
                    .insert("SECOND".into(), b.docs["ENR-CAPACITY"].clone());
            },
            "Duplicate id",
        );
    }
    #[test]
    fn missing_reference() {
        rejects(
            |b| {
                b.docs
                    .get_mut("ENR-ENROLL")
                    .unwrap()
                    .push_str("[missing](NO-RULE.md)")
            },
            "Broken link",
        );
    }
    #[test]
    fn missing_example() {
        rejects(
            |b| {
                let rule = b.docs.get_mut("ENR-CAPACITY").unwrap();
                *rule = rule.replace("## Example seats", "## Seats")
            },
            "Rule without examples",
        );
    }
    #[test]
    fn untested_example() {
        rejects(
            |b| {
                b.docs
                    .get_mut("ENR-QUEUE")
                    .unwrap()
                    .push_str("\n## Example second\n\nA new case.\n")
            },
            "Untested example",
        );
    }
    #[test]
    fn incompatible_tool() {
        for schema in ["inputSchema", "outputSchema"] {
            rejects(
                |b| b.mcp["tools"][0][schema]["type"] = json!("integer"),
                "Incompatible tool",
            );
        }
        rejects(
            |b| b.mcp["tools"][3]["inputSchema"]["properties"]["actor"] = json!({"type":"string"}),
            "Incompatible tool",
        );
    }
    #[test]
    fn a_comment_outside_a_test_is_not_coverage() {
        let mut tests = Map::new();
        let module = syn::parse_file("/// Covers ENR-QUEUE#promotion\nfn ordinary(){}").unwrap();
        collect_tests(&module.items, "fixture.rs", &mut tests);
        assert!(tests.is_empty());
    }
}
