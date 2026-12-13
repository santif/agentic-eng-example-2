use leptos::prelude::*;
use ronda_ui::*;

pub struct Story {
    pub name: &'static str,
    pub label: &'static str,
    pub controls: &'static [&'static str],
    pub api: &'static str,
    pub accessibility: &'static str,
    pub example: &'static str,
}
macro_rules! catalog{
 ($label:ident,$max:ident,$disabled:ident;
 $($name:ident,$initial:literal,[$($control:literal),*],$api:literal,$access:literal,$example:block;)*)=>{
 pub static STORIES:&[Story]=&[$(Story{name:stringify!($name),label:$initial,controls:&[$($control),*],api:$api,accessibility:$access,example:stringify!($example)}),*];
 pub fn render(name:&str,$label:Signal<String>,$max:Signal<i32>,$disabled:Signal<bool>)->AnyView{
 match name{$(stringify!($name)=>$example.into_any(),)* _=>unreachable!()}
 }
 }
}
catalog! {label,max,disabled;
 Button,"Apply",["label","disabled"],
 "Set children for the visible name and on_press for activation. Use disabled during submission. Set kind to submit inside forms.",
 "Activate with Space or Enter. A temporarily unavailable step remains focusable with aria-disabled.",
 {
 let count=RwSignal::new(0);
 view!{<Button disabled=disabled on_press=Callback::new(move|_|count.update(|v|*v+=1))>{move||label.get()}</Button><output>{move||count.get()}</output>}
 };
 NumberField,"Quantity",["label","max","disabled"],
 "Set id, label, min, max and the editable value. on_value receives None for invalid input. Override decrease, increase and range_message for your audience.",
 "The input references its error. Type an out-of-range number to see the draft preserved. Step buttons keep focus at either limit.",
 {
 let amount=RwSignal::new("2".to_owned());
 let current=RwSignal::new(None::<i32>);
 view!{<NumberField id="number" label=label min=1 max=max value=amount disabled=disabled on_value=Callback::new(move|v|current.set(v))/><output>{move||current.get().map_or("No valid value".to_owned(),|n|n.to_string())}</output>}
 };
 Dialog,"Review selection",["label","disabled"],
 "Set title, trigger, close_label and children. Use disabled to prevent opening the dialog.",
 "Escape closes the modal and restores focus to the trigger. Tab moves between controls in the dialog.",
 {
 view!{<Dialog title=label trigger="Open".to_owned() disabled=disabled><p>"Review your selection before continuing."</p></Dialog>}
 };
 Box,"Highlighted area",["label"],"Pass children and an optional class for a padded surface.","The box adds no landmark. Supply a heading for a named section.",{
 view!{<Box>{move||label.get()}</Box>}
 };
 Stack,"First row",["label"],"Place children in vertical reading order. The class prop adds local styles.","DOM and visual order stay aligned.",{
 view!{<Stack><Box>{move||label.get()}</Box><Box>"Second row"</Box></Stack>}
 };
 Inline,"First item",["label"],"Wrap a row of children with the current gap. Override class for local alignment.","The row wraps when zoomed.",{
 view!{<Inline><Badge>{move||label.get()}</Badge><Badge>"Second item"</Badge></Inline>}
 };
 Grid,"First cell",["label"],"Set min_rem for the preferred column width. Remaining space is shared across columns.","At narrow widths each cell can use its own row.",{
 view!{<Grid min_rem=10><Box>{move||label.get()}</Box><Box>"Second cell"</Box><Box>"Third cell"</Box></Grid>}
 };
 Container,"Reading column",["label"],"Wrap long content in a centered column. Use class for overrides.","Line length is limited for comfortable reading.",{
 view!{<Container><Heading>{move||label.get()}</Heading><Text>"A centered column gives paragraphs room to breathe while keeping each line short enough to follow."</Text></Container>}
 };
 Divider,"New section",["label"],"Place a Divider between related groups of content.","A native horizontal rule conveys a thematic break.",{
 view!{<Text>"Introduction"</Text><Divider/><Text>{move||label.get()}</Text>}
 };
 ScrollArea,"Scrollable list",["label"],"Set height_rem, label and children for a bounded vertical list.","Tab to the named region and use the arrow keys to scroll.",{
 view!{<Heading>{move||label.get()}</Heading><ScrollArea label=label height_rem=6>{(1..=15).map(|i|view!{<Text>{format!("Line {i}")}</Text>}).collect_view()}</ScrollArea>}
 };
 AspectRatio,"Wide preview",["label"],"Set width and height as positive ratio terms. Place media inside.","Provide alternative text for meaningful images.",{
 view!{<div style="max-width:22rem"><AspectRatio width=16 height=9><Box>{move||label.get()}</Box></AspectRatio></div>}
 };
 IconButton,"Add an item",["label","disabled"],"Supply a label, icon children and on_press action. Use disabled when blocked.","Only the descriptive label is announced.",{
 let count=RwSignal::new(0);
 view!{<IconButton label=label disabled=disabled on_press=Callback::new(move|_|count.update(|n|*n+=1))>"+"</IconButton><output>{move||count.get()}</output>}
 };
 Link,"Read the guide",["label"],"Use href and descriptive children for navigation.","Press Enter to follow a link. Reserve buttons for actions.",{
 view!{<Link href="#guide">{move||label.get()}</Link><p id="guide">"Start with a title."</p>}
 };
 Label,"Full name",["label"],"Pass the associated input id and a visible name.","Click the label to focus the field.",{
 let name=RwSignal::new(String::new());
 view!{<Label id="name".into()>{move||label.get()}</Label><Input id="name".into() value=name/>}
 };
 Input,"Message",["label","disabled"],"Bind value to a writable string and set id, kind, disabled or invalid as needed.","Associate a Label and use description for a hint ID.",{
 let value=RwSignal::new("Hello".to_owned());
 view!{<Label id="message".into()>{move||label.get()}</Label><Input id="message".into() disabled=disabled value=value/><output>{move||value.get()}</output>}
 };
 Textarea,"Notes",["label","disabled"],"Set label, rows, disabled and a writable string value.","Newlines are preserved. The visible label names the field.",{
 let value=RwSignal::new(String::new());
 view!{<Textarea label=label rows=3 value=value disabled=disabled/><output>{move||format!("{} characters",value.get().chars().count())}</output>}
 };
 Checkbox,"Include archived files",["label","disabled"],"Bind checked to a boolean signal and provide a label.","Press Space to toggle the native checkbox.",{
 let state=RwSignal::new(false);
 view!{<Checkbox label=label checked=state disabled=disabled/>}
 };
 RadioGroup,"Layout",["label","disabled"],"Provide a unique name, label, choices and one selected value.","Arrow keys move among options in the named fieldset.",{
 let choice=RwSignal::new("List".to_string());
 view!{<RadioGroup name="layout" label=label choices=vec!["List".into(),"Grid".into()] value=choice disabled=disabled/>}
 };
 Switch,"Show guides",["label","disabled"],"Bind checked to the active setting and use disabled to lock it.","The switch exposes its on or off state. Space toggles it.",{
 let checked=RwSignal::new(true);
 view!{<Switch label=label checked=checked disabled=disabled/>}
 };
 Select,"Paper size",["label","disabled"],"Pass a label, choices and a writable string value.","The native picker supports arrow keys and typeahead.",{
 let value=RwSignal::new("A4".to_owned());
 view!{<Select label=label choices=vec!["A4".into(),"A3".into(),"Letter".into()] value=value disabled=disabled/>}
 };
 Slider,"Volume",["label","disabled"],"Set min, max and a numeric value signal. Use disabled to prevent changes.","A visible number accompanies the native keyboard slider.",{
 let volume=RwSignal::new(40);
 view!{<Slider label=label min=0 max=100 value=volume disabled=disabled/>}
 };
 ToggleGroup,"Text formatting",["label","disabled"],"Bind selected to a list of active choices. Each item toggles independently.","Pressed buttons are underlined and expose aria-pressed.",{
 let selection=RwSignal::new(vec!["Bold".to_string()]);
 view!{<ToggleGroup label=label choices=vec!["Bold".into(),"Italic".into()] selected=selection disabled=disabled/>}
 };
 Tabs,"Document sections",["label"],"Set a unique id and label. Supply pairs of tab names and panels with a zero-based selected index.","Arrow keys move focus. Home and End select the first and last panels.",{
 let selected=RwSignal::new(0usize);
 let items=vec![("Summary".into(),view!{<p>"A short overview."</p>}.into_any()),("Notes".into(),view!{<p>"Detailed notes."</p>}.into_any())];
 view!{<Tabs id="document" label=label items=items selected=selected/>}
 };
 Accordion,"Where are files stored?",["label"],"Provide a heading and expandable children. Pass open for an initial expanded state.","Space or Enter toggles the native disclosure.",{
 view!{<Accordion heading=label><Text>"Files stay on this device."</Text></Accordion>}
 };
 Breadcrumb,"Current document",["label"],"Provide a navigation label, ancestor name and URL pairs, and current text.","Only ancestors are links. The last item identifies the current page.",{
 view!{<Breadcrumb label="Path".to_owned() ancestors=vec![("Library".into(),"#library".into())] current=label/>}
 };
 Menu,"Actions",["label"],"Set id, label and name and callback pairs in actions.","Open with arrows, navigate with Home or End, and return with Escape.",{
 let result=RwSignal::new("No selection");
 let actions=vec![("Copy".into(),Callback::new(move|_|result.set("Copied"))),("Save".into(),Callback::new(move|_|result.set("Saved")))];
 view!{<Menu id="actions" label=label actions=actions/><output>{move||result.get()}</output>}
 };
 Popover,"Open options",["label","disabled"],"Choose a unique id and trigger. Add nonmodal content as children.","Click outside or press Escape to dismiss the native popover.",{
 view!{<Popover id="options" trigger=label disabled=disabled><Checkbox label="Show grid".to_owned() checked=RwSignal::new(false)/></Popover>}
 };
 Tooltip,"Keep this item at the top",["label"],"Supply id, descriptive text and visible trigger children. Bind the trigger with on_press.","Hover or focus reveals supplementary text. Escape dismisses it.",{
 let pinned=RwSignal::new(false);
 view!{<Tooltip id="hint" text=label on_press=Callback::new(move|_|pinned.update(|b|*b=!*b))>{move||if pinned.get(){"Unpin"}else{"Pin"}}</Tooltip>}
 };
 Drawer,"Preferences",["label","disabled"],"Pass a title, trigger and panel children. Override close_label when needed.","The side panel is modal. Escape restores focus to the opener.",{
 view!{<Drawer title=label trigger="Show settings".to_owned() disabled=disabled><Switch label="Show labels".to_owned() checked=RwSignal::new(true)/></Drawer>}
 };
 Text,"A readable paragraph",["label"],"Pass inline children for a body paragraph.","Long words wrap within the reading column.",{
 view!{<Text>{move||label.get()}</Text>}
 };
 Heading,"Section title",["label"],"Set level from 1 to 6 and provide a descriptive title.","Choose a level that follows the page outline.",{
 view!{<Heading level=2>{move||label.get()}</Heading>}
 };
 Badge,"Ready",["label"],"Supply a compact text status as children.","Include a word that explains the status independently of color.",{
 view!{<Badge>{move||label.get()}</Badge>}
 };
 Avatar,"Taylor Green",["label"],"Set name to the person's display name. Initials are derived automatically.","The full name remains available to assistive technology.",{
 view!{<Avatar name=label/>}
 };
 Card,"Reading list",["label"],"Group related children in a bordered surface.","Use a heading inside the card to identify its content.",{
 view!{<Card><Heading>{move||label.get()}</Heading><Text>"Three saved articles"</Text></Card>}
 };
 Table,"File inventory",["label"],"Provide a caption, column headers and row strings.","Each column has a scoped header. The table can scroll horizontally.",{
 view!{<Table caption=label headers=vec!["Name".into(),"Size".into()] rows=vec![vec!["Cover".into(),"42 KB".into()]]/>}
 };
 Alert,"Check your connection",["label"],"Use children to explain an urgent problem and recovery action.","The alert role announces changes assertively. Keep the text concise.",{
 view!{<Alert>{move||label.get()}</Alert>}
 };
 Toast,"Changes saved",["label"],"Control open and supply message and dismiss text.","The status region announces updates without taking focus.",{
 let open=RwSignal::new(false);
 view!{<Button on_press=Callback::new(move|_|open.set(true))>"Save"</Button><Toast message=label open=open/>}
 };
 Progress,"Upload",["label"],"Pass label, value and a positive max for determinate progress.","The progress element reports its accessible name and current fraction.",{
 let percent=RwSignal::new(40);
 view!{<Progress label=label value=percent max=100/><Button on_press=Callback::new(move|_|percent.update(|n|*n=(*n+10).min(100)))>"Advance"</Button>}
 };
 Skeleton,"Loading preview",["label"],"Choose the number of placeholder lines. Pair the decorative block with a status.","Only the accompanying message is announced.",{
 view!{<p role="status">{move||label.get()}</p><Skeleton lines=3/>}
 };
 Spinner,"Loading files",["label"],"Provide a label while the operation is in progress.","The status remains readable with reduced motion enabled.",{
 view!{<Spinner label=label/>}
 };
 FormField,"Display name",["label","disabled"],"Pair an id with label, message and a field. Use the generated id-hint suffix for the description.","The live hint conveys guidance and validation feedback.",{
 let value=RwSignal::new(String::new());
 view!{<FormField id="display".into() label=label message="Use your public name.".to_string()><Input id="display".into() description="display-hint".into() value=value disabled=disabled/></FormField>}
 };
 DatePicker,"Due date",["label","disabled"],"Bind a date string to value and supply id and label.","A native date input adapts to the browser locale and keyboard.",{
 let day=RwSignal::new("2030-03-14".to_owned());
 view!{<DatePicker id="day" label=label value=day disabled=disabled/><output>{move||day.get()}</output>}
 };
 Combobox,"Color",["label","disabled"],"Provide a unique id, a writable value and suggested choices. Free text is accepted.","The native suggestions list supports typing and arrow keys.",{
 let value=RwSignal::new(String::new());
 view!{<Combobox id="colors" label=label value=value choices=vec!["Coral".into(),"Indigo".into(),"Olive".into()] disabled=disabled/>}
 };
 SearchField,"Find a file",["label","disabled"],"Provide id, label, value and on_search. Customize the action text.","Submit with Enter or the named search button.",{
 let query=RwSignal::new(String::new());let result=RwSignal::new(String::new());
 view!{<SearchField id="query" label=label value=query disabled=disabled on_search=Callback::new(move|q:String|result.set(format!("Searching for {q}")))/><output>{move||result.get()}</output>}
 };
 FilterBar,"File filters",["label"],"Group filter children under a label and supply on_reset to clear consumer state.","The group has an accessible name. Reset is a keyboard action.",{
 let checked=RwSignal::new(true);
 view!{<Heading>{move||label.get()}</Heading><FilterBar label=label on_reset=Callback::new(move|_|checked.set(false))><Checkbox label="Favorites".to_owned() checked=checked/></FilterBar>}
 };
 DataTable,"Items",["label"],"Provide headers and the current rows. The caller controls the one-based page, page count, sort column and ascending flag via on_page and on_sort.","Sort buttons can be activated from the keyboard. A caption identifies the data.",{
 let page=RwSignal::new(1usize);let sort=RwSignal::new((0usize,true));
 let rows=Signal::derive(move||{
 let mut items=vec![vec!["Map".to_owned(),"1".to_owned()],vec!["Book".into(),"2".into()],vec!["Atlas".into(),"3".into()]];
 let (col,asc)=sort.get();
 items.sort_by(|a,b|a[col].cmp(&b[col]));if !asc{items.reverse()}
 items.into_iter().skip((page.get()-1)*2).take(2).collect::<Vec<_>>()
 });
 view!{<DataTable caption=label headers=vec!["Name".into(),"Count".into()] rows=rows page=page pages=2usize sort=sort on_sort=Callback::new(move|next|sort.set(next)) on_page=Callback::new(move|next|page.set(next))/>}
 };
 Pagination,"Reading progress",["label"],"Provide page, pages and on_page for a controlled one-based index. Override previous, next and label.","At an endpoint the unavailable button retains keyboard focus.",{
 let page=RwSignal::new(1usize);
 view!{<Heading>{move||label.get()}</Heading><Pagination page=page pages=4usize on_page=Callback::new(move|n|page.set(n))/>}
 };
 EmptyState,"No saved files",["label"],"Pass title and explanatory children with a suggested next action.","A heading distinguishes an empty result from an error.",{
 view!{<EmptyState title=label><Text>"Save a file to see it here."</Text></EmptyState>}
 };
 ErrorSummary,"One field needs attention",["label"],"Supply title and pairs of prepared messages and actions.","Activate each message to move focus to the relevant field.",{
 let field=NodeRef::<leptos::html::Input>::new();
 let errors=vec![("Enter a name".to_owned(),Callback::new(move|_|{if let Some(input)=field.get_untracked(){let _=input.focus();}}))];
 view!{<ErrorSummary title=label errors=errors/><label>"Name"<input node_ref=field required/></label>}
 };
 ConfirmDialog,"Discard changes?",["label","disabled"],"Set title, trigger, message, confirm, cancel and on_confirm. Only the explicit confirm action invokes the callback.","Escape and Cancel close without confirming. The effect is stated in the message.",{
 let changed=RwSignal::new(false);
 view!{<ConfirmDialog title=label trigger="Discard".to_owned() message="This clears your edits.".to_owned() confirm="Clear edits".to_owned() disabled=disabled on_confirm=Callback::new(move|_|changed.set(true))/><output>{move||if changed.get(){"Edits cleared"}else{"Unsaved"}}</output>}
 };
 AsyncForm,"Save",["label"],"Bind pending to request state and provide action, progress and on_submit. This example separates completion from submission.","Repeated submission is blocked while pending. The form reports aria-busy.",{
 let pending=RwSignal::new(false);
 view!{<AsyncForm action=label pending=pending progress="Saving…".to_owned() on_submit=Callback::new(move|_|pending.set(true))><label>"Title"<input/></label></AsyncForm><Button on_press=Callback::new(move|_|pending.set(false))>"Finish request"</Button>}
 };
 PageHeader,"Files",["label"],"Provide a page title and pass actions or links as children.","Use one page heading to orient readers.",{
 view!{<PageHeader title=label><Link href="#help">"Help"</Link></PageHeader>}
 };
 AppShell,"Workspace",["label"],"Supply title, navigation children, nav_label and main content.","The navigation landmark and main element support quick traversal.",{
 view!{<AppShell title=label navigation=Box::new(||view!{<Link href="#recent">"Recent"</Link>}.into_any())><section id="recent"><Heading>"Recent files"</Heading></section></AppShell>}
 };
}
#[test]
fn complete_catalog() {
    let names = STORIES
        .iter()
        .map(|s| s.name)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names.len(), 53);
    assert_eq!(STORIES.len(), names.len());
    for story in STORIES {
        assert!(
            !story.api.is_empty() && !story.accessibility.is_empty() && !story.controls.is_empty()
        );
        assert!(story.example.contains(story.name), "{}", story.name);
    }
}
