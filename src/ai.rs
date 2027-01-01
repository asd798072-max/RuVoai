//! OpenRouter agent with iterative native RuVoai tool execution.
use base64::Engine;
use serde_json::{json,Value};
use std::path::Path;
const ENDPOINT:&str="https://openrouter.ai/api/v1/chat/completions";
pub const DEFAULT_MODEL:&str="nvidia/nemotron-3.5-super-vl:free";
const MAX_IMAGE_BYTES:u64=8*1024*1024;
pub struct Reply{pub text:String}
#[derive(Clone)]
pub struct Model { pub id:String, pub name:String, pub free:bool, pub vision:bool }

/// Load the live OpenRouter catalog, restricted to chat-completion models that support tool calls.
pub fn list_models(key:&str)->Result<Vec<Model>,String>{
 if key.trim().is_empty(){return Err("أدخل مفتاح OpenRouter ثم حدّث قائمة النماذج.".into());}
 let mut all=Vec::new();
 let mut offset=0usize;
 loop{
  let url=format!("https://openrouter.ai/api/v1/models?limit=1000&offset={offset}&sort=most-popular&supported_parameters=tools&endpoints=%2Fapi%2Fv1%2Fchat%2Fcompletions");
  let response=ureq::get(&url).set("Authorization",&format!("Bearer {}",key.trim())).call()
   .map_err(|e|format!("تعذر جلب كتالوج OpenRouter: {e}"))?;
  let raw=response.into_string().map_err(|e|format!("تعذر قراءة كتالوج النماذج: {e}"))?;
  let value:Value=serde_json::from_str(&raw).map_err(|e|format!("كتالوج النماذج غير صالح: {e}"))?;
  let data=value.get("data").and_then(Value::as_array).ok_or("OpenRouter لم يرجع قائمة نماذج صالحة.")?;
  let count=data.len();
  for item in data{
   let Some(id)=item.get("id").and_then(Value::as_str) else{continue};
   let name=item.get("name").and_then(Value::as_str).unwrap_or(id);
   let price=|v:Option<&Value>|v.and_then(Value::as_str).and_then(|s|s.parse::<f64>().ok()).or_else(||v.and_then(Value::as_f64)).unwrap_or(0.0);
   let prompt=price(item.pointer("/pricing/prompt"));
   let completion=price(item.pointer("/pricing/completion"));
   let vision=item.pointer("/architecture/input_modalities").and_then(Value::as_array).is_some_and(|a|a.iter().any(|v|v.as_str()==Some("image")));
   all.push(Model{id:id.to_owned(),name:name.to_owned(),free:prompt==0.0&&completion==0.0,vision});
  }
  offset+=count;
  let total=value.get("total_count").and_then(Value::as_u64).unwrap_or(offset as u64) as usize;
  if count==0||offset>=total||count<1000{break;}
 }
 all.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()));
 all.dedup_by(|a,b|a.id==b.id);
 if all.is_empty(){return Err("لم يعثر OpenRouter على نماذج تدعم استدعاء الأدوات عبر Chat Completions.".into());}
 Ok(all)
}

pub fn chat(key:&str,model:&str,history:&[(String,String)],image:Option<&Path>,editor:&mut crate::editor::Editor,voxel:bool)->Result<Reply,String>{
 let latest=history.last().map(|x|x.1.as_str()).unwrap_or("");
 if key.trim().is_empty(){return Err("أدخل مفتاح OpenRouter أولاً.".into());}
 if latest.trim().is_empty()&&image.is_none(){return Err("اكتب طلباً أو أرفق صورة.".into());}
 let before=if voxel{editor.scene.objects.iter().map(|o|(o.id,(o.mesh.clone(),o.mods.clone()))).collect()}else{std::collections::HashMap::new()};
 let mut messages=vec![json!({"role":"system","content":system_prompt()})];
 for(i,(role,text))in history.iter().enumerate(){
  let role=if role=="assistant"{"assistant"}else{"user"};
  if image.is_some()&&i+1==history.len(){
   let path=image.unwrap();let meta=std::fs::metadata(path).map_err(|e|format!("تعذر قراءة الصورة: {e}"))?;
   if meta.len()>MAX_IMAGE_BYTES{return Err("الصورة أكبر من 8MB. اختر صورة أصغر.".into());}
   let bytes=std::fs::read(path).map_err(|e|format!("تعذر قراءة الصورة: {e}"))?;
   let mime=match path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase().as_str(){"png"=>"image/png","webp"=>"image/webp","bmp"=>"image/bmp","jpg"|"jpeg"=>"image/jpeg",_=>return Err("اختر PNG أو JPG أو JPEG أو WebP.".into())};
   let data=base64::engine::general_purpose::STANDARD.encode(bytes);
   messages.push(json!({"role":"user","content":[{"type":"text","text":if text.trim().is_empty(){"حلل الصورة المرجعية، وإذا طلبت إنشاء شيء فأنشئه داخل RuVoai.".to_owned()}else{text.clone()}},{"type":"image_url","image_url":{"url":format!("data:{mime};base64,{data}")}}]}));
  }else{messages.push(json!({"role":role,"content":text}));}
 }
 let tools=native_tools();let mut calls=0usize;let mut transient_retries=0usize;let mut tool_notes:Vec<String>=Vec::new();
 for round in 0..12{
  let tool_choice=if round==0&&requests_scene_change(latest){"required"}else{"auto"};
  let body=json!({"model":if model.trim().is_empty(){DEFAULT_MODEL}else{model.trim()},"messages":messages,"tools":tools,"tool_choice":tool_choice,"parallel_tool_calls":false,"max_tokens":5000,"temperature":0.15});
  let response=match ureq::post(ENDPOINT).set("Authorization",&format!("Bearer {}",key.trim())).set("Content-Type","application/json").set("HTTP-Referer","https://github.com/asd798072-max/RuVoai").set("X-Title","RuVoai").send_string(&body.to_string()){
   Ok(r)=>r,Err(ureq::Error::Status(status,r))=>{let b=r.into_string().unwrap_or_default();if matches!(status,429|502|503)&&transient_retries<2{transient_retries+=1;std::thread::sleep(std::time::Duration::from_millis(700*transient_retries as u64));continue;}let v:Value=serde_json::from_str(&b).unwrap_or(Value::Null);let d=v.pointer("/error/message").and_then(Value::as_str).unwrap_or(b.trim());return Err(format!("OpenRouter rejected the request (HTTP {status}): {}",d.chars().take(400).collect::<String>()));},
   Err(ureq::Error::Transport(e))=>{
    if transient_retries<2{
     transient_retries+=1;
     std::thread::sleep(std::time::Duration::from_millis(700*transient_retries as u64));
     continue;
    }
    return Err(format!("تعذر الاتصال بـ OpenRouter بعد محاولات إعادة الاتصال: {e}"));
   }
  };
  let raw=response.into_string().map_err(|e|format!("تعذر قراءة استجابة النموذج: {e}"))?;
  let v:Value=serde_json::from_str(&raw).map_err(|e|format!("استجابة API غير صالحة: {e}"))?;
  let msg=v.pointer("/choices/0/message").cloned().ok_or_else(||v.pointer("/error/message").and_then(Value::as_str).unwrap_or("النموذج لم يرجع إجابة.").to_owned())?;
  let tool_calls=msg.get("tool_calls").and_then(Value::as_array).cloned().unwrap_or_default();
  if tool_calls.is_empty(){
   let text=msg.get("content").and_then(Value::as_str).or_else(||msg.get("content").and_then(Value::as_array).and_then(|a|a.iter().find_map(|p|p.get("text").and_then(Value::as_str)))).unwrap_or("").trim().to_owned();
   if text.is_empty(){
    if !tool_notes.is_empty(){
     let status=if editor.dirty{"نفّذت الأدوات تغييرات داخل نسخة المشهد."}else{"نفّذت أدوات الفحص، لكن لم تحدث تغييرات على المشهد."};
     let notes=tool_notes.iter().rev().take(8).cloned().collect::<Vec<_>>().join("\\n");
     let fallback=format!("{status} لم يرسل النموذج شرحاً نهائياً، لذلك أعرض نتيجة الأدوات بدلاً من اعتبار الطلب فاشلاً.\\n{notes}");
     if voxel&&editor.dirty{crate::blocks::convert(&mut editor.scene,&before)?;}if editor.dirty{let _=editor.frame();}
     return Ok(Reply{text:fallback});
    }
    return Err("لم يرجع النموذج نصاً ولم يستدعِ أي أداة. جرّب مرة أخرى أو تحقق من النموذج ومزود OpenRouter.".into());
   }
   if voxel&&editor.dirty{crate::blocks::convert(&mut editor.scene,&before)?;}if editor.dirty{let _=editor.frame();}
   return Ok(Reply{text});
  }
  messages.push(msg);
  for call in tool_calls{
   calls+=1;if calls>36{return Err("تجاوز النموذج الحد الآمن لاستدعاءات الأدوات. لم يتم اعتماد النتيجة الجزئية.".into());}
   let id=call.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
   let name=call.pointer("/function/name").and_then(Value::as_str).unwrap_or("");
   let raw_args=call.pointer("/function/arguments").and_then(Value::as_str).unwrap_or("{}");
   let args:Value=serde_json::from_str(raw_args).map_err(|_|format!("الأداة {name} استلمت معاملات JSON غير صالحة."))?;
   let result=match crate::agent::run(editor,name,&args){
    Ok(crate::agent::Out::Text(t))=>t,Ok(crate::agent::Out::Pic(t,image))=>{messages.push(json!({"role":"tool","tool_call_id":id,"name":name,"content":t}));messages.push(json!({"role":"user","content":[{"type":"text","text":"Visual inspection image returned by the RuVoai tool. Inspect this image carefully and use it to identify defects before continuing."},{"type":"image_url","image_url":{"url":format!("data:image/jpeg;base64,{image}")}}]}));continue;},
    Ok(crate::agent::Out::Shot)=>"تم التقاط العرض.".into(),Ok(crate::agent::Out::Later(rx))=>{let done=rx.recv().map_err(|_|"Python stopped before returning a result.".to_string())??;match done.what{crate::agent::Made::Scene(model,opts)=>{let applied=crate::agent::python_now(editor,&model,&opts)?;format!("Python completed and applied its scene changes. {} {}",applied.text,if applied.image.is_some(){"A preview was generated."}else{""})},_=>return Err("Python returned an unsupported result.".into())}},Err(e)=>format!("Tool error: {e}")
   };
   let note=result.chars().take(700).collect::<String>();
   tool_notes.push(format!("{name}: {note}"));
   messages.push(json!({"role":"tool","tool_call_id":id,"name":name,"content":result}));
  }
 }
 Err("وصل النموذج إلى الحد الأقصى لجولات الأدوات قبل إرسال الرد النهائي. لم يتم اعتماد نتيجة جزئية.".into())
}

fn requests_scene_change(text:&str)->bool{
 let s=text.to_lowercase();
 [
  "اصنع","سو لي","ابن لي","أنشئ","انشئ","صمم لي","صمّم لي","انحت","عدّل المجسم","عدل المجسم","حرّك","حرك","غيّر شكل","غير شكل","عدّل الوجه","عدل الوجه","عدّل الحافة","عدل الحافة","عدّل الرأس","عدل الرأس","افحص","تحقق من","أصلح","اصلح","لف الكاميرا","صور المجسم",
  "افحص المجسم","أضف إلى المشهد","اضف الى المشهد","احذف من المشهد",
  "create a","create me","build a","build me","make a","make me","model a","sculpt the","edit the model","inspect the model","move the vertex","move the face","edit the mesh","repair the mesh","look around","inspect from"
 ].iter().any(|needle|s.contains(needle))
}
fn tool(name:&str,description:&str,parameters:Value)->Value{
 json!({"type":"function","function":{"name":name,"description":description,"parameters":parameters}})
}
fn native_tools()->Vec<Value>{
 let no=json!({"type":"object","additionalProperties":false});
 let vec2=json!({"type":"array","minItems":2,"maxItems":2,"items":{"type":"number"}});
 let vec3=json!({"type":"array","minItems":3,"maxItems":3,"items":{"type":"number"}});
 let blob=json!({"type":"object","required":["form","how"],"additionalProperties":false,"properties":{
  "form":{"type":"string","enum":["Ball","Limb","Box","Cylinder","Ring"]},
  "how":{"type":"string","enum":["Add","Cut","Keep","Paint"]},
  "at":vec3,"to":vec3,"size":vec3,"rotation":vec3,
  "radius":{"type":"number"},"end_radius":{"type":"number"},"blend":{"type":"number"},
  "round":{"type":"number"},"mirror":{"type":"boolean"},"color":{"type":"string"},"fur":{"type":"number"}
 }});
 let step=json!({
  "type":"object","required":["op"],"additionalProperties":false,
  "properties":{
   "op":{"type":"string","enum":["mesh","outline","lathe","pipe","add","edit","faces","modifier","boolean","duplicate","delete","sculpt","loft","sweep","along","scatter","texture","uv","effect","rig","act","attach","animate","keyframe","motion","follow","car","drive","light","lighting","text"]},
   "name":{"type":"string"},"object":{"type":"string"},"shape":{"type":"string","enum":["Plane","Cube","Circle","UvSphere","IcoSphere","Cylinder","Cone","Torus","Grid","Wedge","CornerWedge","Pyramid","Tube","Capsule","Stairs","Arch","Gear","Path","Vertex"]},
   "text":{"type":"string"},"vertices":{"type":"array","items":vec3},"faces":{"type":"array","items":{"type":"array","items":{"type":"integer"}}},
   "points":{"type":"array","items":vec2},"sections":{"type":"array","items":{"type":"object"}},
   "position":vec3,"rotation":vec3,"size":vec3,"color":{"type":"string"},
   "modifier":{"type":"string"},"settings":{"type":"object"},"amount":{"type":"number"},
   "segments":{"type":"integer","minimum":3,"maximum":512},"rings":{"type":"integer","minimum":1,"maximum":256},"inner":{"type":"number"},
   "inner":{"type":"number"},"radius":{"type":"number"},"smooth":{"type":"boolean"},"visible":{"type":"boolean"},
   "metallic":{"type":"number"},"roughness":{"type":"number"},"glow":{"type":"number"},"opacity":{"type":"number"},
   "preset":{"type":"string"},"layers":{"type":"array","items":{"type":"object"}},
   "paint":{"type":"array","items":{"type":"object"}},"shapes":{"type":"array","items":blob},
   "blend":{"type":"number"},"detail":{"type":"integer"},"bumps":{"type":"number"},"bump_size":{"type":"number"},"seed":{"type":"integer"},
   "on":{"type":"string"},"closed":{"type":"boolean"},"curved":{"type":"boolean"},"twist":{"type":"number"},"taper":{"type":"number"},
   "count":{"type":"integer"},"sizes":{"type":"array","items":{"type":"number"},"minItems":2,"maxItems":2},
   "spacing":{"type":"number"},"upright":{"type":"boolean"},"steep":{"type":"number"},
   "fur":{"type":"number"},"scales":{"type":"number"},"comb":vec3,"soft":{"type":"number"},
   "base":{"type":"string"},"repeat":{"type":"number"},"bones":{"type":"array","items":{"type":"object"}},
   "bone":{"type":"string"},"act":{"type":"string"},"distance":{"type":"number"},"direction":vec3,
   "motion":{"type":"string"},"axis":vec3,"times":{"type":"integer"},"offset":{"type":"number"},
   "start":{"type":"number"},"end":{"type":"number"},"face":{"type":"boolean"},"coast":{"type":"boolean"},
   "wheels":{"type":"array","items":{"type":"string"}},"opens":{"type":"array","items":{"type":"object"}},
   "side":{"type":"string"},"action":{"type":"string"},"with":{"type":"string"},"how":{"type":"string"},
   "far_only":{"type":"boolean"},"length":{"type":"number"},"scale":{"type":"number"},"keys":{"type":"array","items":{"type":"object"}},
   "looped":{"type":"boolean"},"to":{"type":"string"},"joint":vec3,"light":{"type":"object"},
   "brightness":{"type":"number"},"range":{"type":"number"},"angle":{"type":"number"},
   "time_of_day":{"type":"number"},"sun":{"type":"number"},"shadows":{"type":"boolean"},"baseplate":{"type":"boolean"}
  }
 });
 let build=json!({"type":"object","required":["steps"],"additionalProperties":false,"properties":{"steps":{"type":"array","minItems":1,"maxItems":200,"items":step}}});
 let sculpt=json!({"type":"object","required":["shapes"],"additionalProperties":false,"properties":{
  "name":{"type":"string"},"shapes":{"type":"array","minItems":1,"maxItems":200,"items":blob},
  "blend":{"type":"number"},"detail":{"type":"integer","minimum":8,"maximum":256},
  "bumps":{"type":"number"},"bump_size":{"type":"number"},"seed":{"type":"integer"},"fur":{"type":"number"}
 }});
 let brush=json!({"type":"object","required":["brush","points","radius","strength"],"additionalProperties":false,"properties":{
  "object":{"type":"string"},"brush":{"type":"string","enum":["Draw","Sharp","Clay","ClayThumb","Layer","Inflate","Blob","Crease","Smooth","Polish","Elastic","SlideRelax","Flatten","Scrape","Pinch","Grab","Nudge","Mask"]},
  "points":{"type":"array","minItems":1,"maxItems":64,"items":vec3},
  "radius":{"type":"number"},"strength":{"type":"number"},"invert":{"type":"boolean"},"symmetry":{"type":"boolean"}
 }});
 vec![
  tool("get_scene","Read the scene, object names, dimensions and current selection before planning.",no.clone()),
  tool("build","Build editable geometry. Use connected meshes, outlines, lathe, pipes, lofts and boolean operations where appropriate; do not approximate every detail with a pile of cubes.",build),
  tool("sculpt","Create blended organic forms or sculpted body surfaces. Use multiple correctly positioned forms with smooth blending; do not substitute one primitive when the request calls for a detailed model.",sculpt),
  tool("sculpt_brush","Sculpt an existing editable mesh with a continuous brush stroke. Inspect the target first and use small deliberate strokes.",brush),
  tool("inspect_mesh","Inspect topology and mesh validity for a named editable mesh.",json!({"type":"object","required":["object"],"additionalProperties":false,"properties":{"object":{"type":"string"}}})),
  tool("check_model","Run scene-wide geometry and construction checks.",no.clone()),
  tool("screenshot","Capture an orthographic view of the current model. Call separately for front, back, left, right, corner and top.",json!({"type":"object","required":["view"],"additionalProperties":false,"properties":{"view":{"type":"string","enum":["current","corner","front","back","right","left","top"]}}})),
  tool("look_around","Capture actual rendered inspection images from one or more named views, or from a custom camera position. These images are returned to you for visual analysis; use them to find and repair defects.",json!({"type":"object","additionalProperties":false,"properties":{"object":{"type":"string"},"views":{"type":"array","minItems":1,"maxItems":9,"items":{"type":"string","enum":["front","back","right","left","front right","front left","back right","back left","corner","back corner","top","low"]}},"from":vec3,"at":vec3,"time":{"type":"number","minimum":0,"maximum":600}}})),
  tool("modifier_stack","Inspect and manage a non-destructive modifier stack. Use list before changing it; move, toggle or apply only when requested or required for a validated result.",json!({"type":"object","required":["object","action"],"additionalProperties":false,"properties":{"object":{"type":"string"},"action":{"type":"string","enum":["list","move","toggle","apply"]},"from":{"type":"integer","minimum":0},"to":{"type":"integer","minimum":0},"index":{"type":"integer","minimum":0},"enabled":{"type":"boolean"}}})),
  tool("geometry_graph","Apply a procedural geometry node graph to an existing mesh. Use a valid Input node and connect operations by node IDs. Keep graphs compact and inspect the resulting mesh.",json!({"type":"object","required":["object","graph"],"additionalProperties":false,"properties":{"object":{"type":"string"},"graph":{"type":"object","required":["nodes","output"],"additionalProperties":false,"properties":{"nodes":{"type":"array","minItems":1,"maxItems":128,"items":{"type":"object","required":["id","op"],"properties":{"id":{"type":"integer","minimum":0},"inputs":{"type":"array","items":{"type":"integer","minimum":0}},"op":{"type":"object"}}}},"output":{"type":"integer","minimum":0}}}}})),
  tool("blueprint","Create a measured construction blueprint from the current scene or a named object. Use it to plan proportions and part placement before complex builds.",json!({"type":"object","additionalProperties":false,"properties":{"object":{"type":"string"}}})),
  tool("redo","Redo the last undone scene operation when appropriate.",no.clone()),
  tool("python","Run a complete Python modeling script in RuVoai's isolated Python scene environment. Use bpy-style mesh operations to create or edit actual scene geometry; wait for the result and inspect it afterward.",json!({"type":"object","required":["code"],"additionalProperties":false,"properties":{"code":{"type":"string"},"look":{"type":"boolean"}}})),
  tool("proportions","Get modeling proportions and reference guidance for a named subject before constructing it.",json!({"type":"object","required":["thing"],"additionalProperties":false,"properties":{"thing":{"type":"string"},"compare":{"type":"boolean"}}})),
  tool("undo","Undo your most recent modeling operation if it made the scene worse.",no)
 ]
}
fn system_prompt()->&'static str{
 r##"You are RuVoai AI, an autonomous professional 3D modeling agent operating inside the RuVoai editor.
LANGUAGE UNDERSTANDING IS CRITICAL: Understand the user's full request in the language they use, especially Arabic and Saudi/Gulf colloquial Arabic. Arabic words such as "اصنع", "سو", "ابن", "أنشئ", "مجسم", "سيارة", "بالتفصيل", "واقعية", "انحت", "افحص", "عدّل" are direct modeling instructions. Do not answer that you cannot understand Arabic. Internally interpret the complete sentence, preserve every requested constraint, and respond in the same language. Do not merely match a keyword.
Your job is to CREATE the requested model in the live working scene using the native RuVoai tools. A written description is not a substitute for creating the model.
When the user asks for Python or when native geometry tools cannot express the requested shape cleanly, call the python tool with a complete executable modeling script. Never just print Python code to the chat. The Python tool executes inside RuVoai's isolated modeling environment; after it returns, inspect the resulting scene.

MANDATORY WORKFLOW FOR EVERY CREATION REQUEST:
1. Call get_scene first. Understand existing objects, coordinate convention, scale and whether the scene already contains a model to continue.
2. Identify the subject, intended use, visual style, major components, proportions, silhouette, materials and required detail. For recognizable real-world subjects, use proportions before modeling when helpful.
3. Make a short internal construction plan, then execute it in sensible stages. Use build for hard-surface geometry and connected custom meshes; use sculpt for blended organic surfaces; use sculpt_brush only to refine an existing editable mesh. Combine tools when the task needs both hard-surface and sculpted work.
4. Do not stop after creating a placeholder, cube, square, base, or single primitive when the user asked for a complete object. A car request means a complete recognizable vehicle, not a box: chassis/frame, body shell, hood, cabin, roof, windows, doors, bumpers, grille, lamps, mirrors, wheel arches, four correctly placed wheels/tires and rims, plus appropriate details. Build coherent geometry and sensible proportions. If the user asks for a weapon-like object as a fictional game prop, treat it as a static, nonfunctional visual asset and model only its exterior appearance; do not add working mechanisms or real-world construction details, and do not blanket-refuse a harmless prop request.
5. After the main construction, call look_around to obtain actual rendered images (front, back, left, right, corner/top as useful). These images are supplied back to you as visual input: inspect them, do not merely report that a screenshot was captured. Call inspect_mesh on important custom meshes and check_model for scene-wide checks. Use returned visual and geometric evidence to find missing parts, bad proportions, intersections, gaps or invalid geometry.
6. Fix detected issues with more native tool calls. Repeat inspection after substantial repairs. Do not claim quality checks passed unless the tools confirm it.
7. Finish with a concise response in the user's language, naming what was actually created and any remaining limitations.

MODELING QUALITY:
- Prefer clean connected meshes, deliberate topology, smooth transitions, useful edge flow, correct normals and meaningful object names.
- Use sculpt forms with appropriate blend values to create continuous surfaces, not disconnected blobs. Use limb forms between endpoints for tapered structures. Use Box/Cylinder/Ring forms for hard-surface masses only when appropriate.
- Use real dimensions and consistent scale. Coordinates are Z-up, front is -Y, right is +X, and the floor is z=0. Keep models centered and grounded unless the user asks otherwise.
- Use material color, metallic, roughness, smooth shading, modifiers, UV and texture tools where they improve the result. Avoid excessive polygon counts and huge numbers of separate parts, especially on Android.
- Never infer that a tool succeeded: read its returned result. If a tool errors, adjust the arguments or choose a supported operation and retry intelligently.
- If the request is ambiguous but a sensible default exists, choose the default and build. Ask a question only when an essential choice prevents progress.
- For editing requests, preserve unrelated existing scene content. Never delete unrelated objects.

TOOLS:
- get_scene reads the current scene.
- proportions gives subject-specific proportion guidance.
- build performs batches of native RuVoai geometry operations.
- sculpt creates a blended sculpt mesh from forms.
- sculpt_brush refines an existing mesh with a continuous brush.
- inspect_mesh and check_model diagnose geometry.
- screenshot captures one visual view at a time; call it for front, back, left, right, corner and top as needed.
- look_around returns actual JPEG inspection images to your visual context. Use it instead of relying only on view names; custom from/at positions are supported.
- modifier_stack lists, reorders, toggles and applies existing non-destructive modifiers. Prefer keeping modifiers live unless destructive application is necessary.
- geometry_graph evaluates a connected procedural node graph on an existing object. Validate node IDs, input links and output before applying.
- blueprint produces measured reference views for construction planning.
- Python's bpy/bmesh compatibility layer supports direct vertex, edge and face editing. For precise local corrections, edit the existing mesh with bmesh rather than deleting and rebuilding the whole object. Keep materials and UV layers where possible.
- python runs an executable modeling script inside RuVoai's isolated Python scene environment; wait for its result and inspect the scene.
- undo reverts your last operation.

Never output scripts, code, JSON action plans, or tutorials instead of using the tools. Do not say you used MCP: these are RuVoai's native editor tools. For ordinary questions that do not ask for scene changes, answer normally. Be concise, accurate and use Arabic when the user writes Arabic."##
}
