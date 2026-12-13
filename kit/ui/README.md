# Ronda UI

This directory is a standalone Cargo workspace. Copy it to an empty directory to build the components, interactive examples and sample consumer.

Use Rust 1.100.1 with the wasm32-unknown-unknown target, wasm-bindgen-cli 0.2.130, Node 26, npm and Python 3. Install Chromium with `npx playwright install chromium` after installing dependencies or set `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` to a local Chromium executable.

```sh
npm ci
cargo test --workspace --locked
npm run build
npm test
```

Rust generates Storybook CSF modules. Updating controls changes Leptos signals on the mounted instance. Removing the container closes the dialog and drops the mount handle. Find the standalone consumer in `dist/` or `storybook-static/consumer/`.

Use a local path dependency and load `style.css`. Set `data-system` to Linen, Flat or Pulse and `data-mode` to Light or Dark on the container.

- Button takes children, on_press, kind and disabled. Enter and Space activate the native button.
- NumberField takes id, label, min, max, value and on_value. Keep the editable string in value and use the Option from on_value to control submission. The input references its error message.
- Dialog takes title, trigger and children. Escape and Close return focus to the trigger.

See [the catalog](catalog/src/stories.rs) and [the consumer](consumer/src/main.rs) for runnable examples. All packages are private.

The catalog compiles the examples used in each story and shows their source, API and keyboard notes in the canvas. Its build uses release WASM by default. Set `UI_PROFILE=dev` for quicker local iteration. The standalone extraction script in the repository root accepts a Git revision in `REV` and a destination in `STORYBOOK_OUTPUT`.
