fn main() {
    for (name, value) in [
        ("openapi", contracts::openapi()),
        ("mcp", contracts::mcp_tools()),
        (
            "WorkshopPublished.v1.schema",
            serde_json::json!(schemars::schema_for!(contracts::Published)),
        ),
    ] {
        std::fs::write(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../contracts/{name}.json")),
            serde_json::to_string_pretty(&value).unwrap() + "\n",
        )
        .unwrap();
    }
}
