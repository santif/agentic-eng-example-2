fn main() {
    for (name, label, note) in [
        (
            "Button",
            "Apply",
            "Set on_press to handle activation and disabled to prevent submission. Press Space or Enter to activate.",
        ),
        (
            "NumberField",
            "Quantity",
            "Set min, max and the draft value. Invalid input sends None to on_value. The field links to its message with aria-describedby.",
        ),
        (
            "Dialog",
            "Review selection",
            "Set title, trigger and children. Escape closes the modal and restores focus to the trigger.",
        ),
    ] {
        let template = r#"import init,{mount} from './pkg/ui_catalog.js'
import './style.css'
const ready=init()
let root, demo
export default {title:'Library/NAME', args:{label:'LABEL',max:10,disabled:false},
 argTypes:{label:{control:'text'},max:{control:{type:'number',min:1}},disabled:{control:'boolean'}},
 loaders:[async()=>{await ready;return {}}],
 render:({label,max,disabled},{globals})=>{
   if (!root) {
     const node=document.createElement('section')
     root=node
     demo=mount(node,'NAME')
     const observer=new MutationObserver(()=>{
       if(!node.isConnected){observer.disconnect();node.querySelectorAll('dialog[open]').forEach(d=>d.close());demo.free();root=demo=null}
     })
     observer.observe(document.body,{childList:true,subtree:true})
   }
   root.dataset.system=globals.system
   root.dataset.mode=globals.mode
   demo.update(label,max,disabled)
   return root
 }}
export const Example={}
"#;
        std::fs::write(
            format!("{name}.generated.stories.js"),
            template.replace("NAME", name).replace("LABEL", label),
        )
        .unwrap();
        println!("{name} · {note}");
    }
}
