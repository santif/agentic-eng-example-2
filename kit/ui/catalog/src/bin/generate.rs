use ui_catalog::STORIES;
fn main() {
    for story in STORIES {
        let mut args = vec![];
        let mut controls = vec![];
        for key in story.controls {
            let (value, kind) = match *key {
                "label" => (format!("{:?}", story.label), "'text'"),
                "disabled" => ("false".into(), "'boolean'"),
                "max" => ("10".into(), "'number'"),
                _ => panic!("unsupported control"),
            };
            args.push(format!("{key}:{value}"));
            controls.push(format!("{key}:{{control:{kind}}}"));
        }
        let template = r#"import init,{mount} from './pkg/ui_catalog.js'
import './style.css'
const ready=init()
const instances=new WeakMap()
export default {title:'Library/NAME', args:{ARGS},argTypes:{CONTROLS},
 loaders:[async()=>{await ready;return {}}],
 render:({label='',max=10,disabled=false},{globals,canvasElement})=>{
   let instance=instances.get(canvasElement)
   if (!instance) {
     const root=document.createElement('section')
     const demo=mount(root,'NAME')
     instance={root,demo}
     instances.set(canvasElement,instance)
     const observer=new MutationObserver(()=>{
       if(!root.isConnected){
         observer.disconnect()
         demo.free()
         instances.delete(canvasElement)
       }
     })
     observer.observe(document.body,{childList:true,subtree:true})
   }
   instance.root.dataset.system=globals.system
   instance.root.dataset.mode=globals.mode
   instance.demo.update(label,max,disabled)
   return instance.root
 }}
export const Example={}
"#;
        std::fs::write(
            format!("{}.generated.stories.js", story.name),
            template
                .replace("NAME", story.name)
                .replace("ARGS", &args.join(","))
                .replace("CONTROLS", &controls.join(",")),
        )
        .unwrap();
    }
}
