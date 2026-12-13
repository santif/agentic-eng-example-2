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

## Component map

| Group | Families |
| --- | --- |
| Layout | Box, Stack, Inline, Grid, Container, Divider, ScrollArea, AspectRatio |
| Controls | Button, IconButton, Link, Label, Input, Textarea, Checkbox, RadioGroup, Switch, Select, Slider, ToggleGroup |
| Navigation and layers | Tabs, Accordion, Breadcrumb, Menu, Popover, Tooltip, Dialog, Drawer |
| Information and feedback | Text, Heading, Badge, Avatar, Card, Table, Alert, Toast, Progress, Skeleton, Spinner |
| Compositions | FormField, NumberField, DatePicker, Combobox, SearchField, FilterBar, DataTable, Pagination, EmptyState, ErrorSummary, ConfirmDialog, AsyncForm, PageHeader, AppShell |

The 39 primitives and 14 compositions use the nearest theme. Linen uses a local serif heading face, Flat reduces padding and uses tabular figures, and Pulse emphasizes controls and type. The font stacks and text icons work offline with system fonts. Supply an inline vector or glyph to IconButton along with a meaningful label. Set a unique id per control that references a label or popup.

The host owns validation, translations, selection, navigation and asynchronous work. DataTable receives one page of rows. The host handles sort and page callbacks and updates the rows, current page and sort signals together. Pages start at one and column indexes at zero. ErrorSummary accepts a list of messages paired with callbacks to focus the corresponding fields.

## Accessibility checks

The browser suite scans every example with axe and exercises keyboard navigation, focus restoration, pending submission, controlled sorting and pagination. It compares screenshots of the same long label after two passes through all six theme combinations with reduced motion. To review manually, increase browser zoom to 200%, navigate with Tab and Shift+Tab, and check dialogs, errors and changes to busy state with a screen reader. Record browser, assistive technology and findings separately. Automated checks alone cannot establish WCAG conformance.
