//! OpenRouter agent with iterative native RuVoai tool execution.
use base64::Engine;
use serde_json::{json,Value};
use std::path::Path;
const ENDPOINT:&str="https://openrouter.ai/api/v1/chat/completions";
const MODEL:&str="nvidia/nemotron-3.5-super-vl:free";
const MAX_IMAGE_BYTES:u64=8*1024*1024;
pub struct Reply{pub text:String}

pub fn chat(key:&str,history:&[(String,String)],image:Option<&Path>,editor:&mut crate::editor::Editor,voxel:bool)->Result<Reply,String>{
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
 let tools=native_tools();let mut calls=0usize;
 for _ in 0..12{
  let body=json!({"model":MODEL,"messages":messages,"tools":tools,"tool_choice":"auto","parallel_tool_calls":false,"max_tokens":5000,"temperature":0.15});
  let response=match ureq::post(ENDPOINT).set("Authorization",&format!("Bearer {}",key.trim())).set("Content-Type","application/json").set("HTTP-Referer","https://github.com/asd798072-max/RuVoai").set("X-Title","RuVoai").send_string(&body.to_string()){
   Ok(r)=>r,Err(ureq::Error::Status(status,r))=>{let b=r.into_string().unwrap_or_default();let v:Value=serde_json::from_str(&b).unwrap_or(Value::Null);let d=v.pointer("/error/message").and_then(Value::as_str).unwrap_or(b.trim());return Err(format!("رفض OpenRouter الطلب (HTTP {status}): {}",d.chars().take(400).collect::<String>()));},
   Err(ureq::Error::Transport(e))=>return Err(format!("تعذر الاتصال بـ OpenRouter: {e}"))
  };
  let raw=response.into_string().map_err(|e|format!("تعذر قراءة استجابة النموذج: {e}"))?;
  let v:Value=serde_json::from_str(&raw).map_err(|e|format!("استجابة API غير صالحة: {e}"))?;
  let msg=v.pointer("/choices/0/message").cloned().ok_or_else(||v.pointer("/error/message").and_then(Value::as_str).unwrap_or("النموذج لم يرجع إجابة.").to_owned())?;
  let tool_calls=msg.get("tool_calls").and_then(Value::as_array).cloned().unwrap_or_default();
  if tool_calls.is_empty(){
   let text=msg.get("content").and_then(Value::as_str).or_else(||msg.get("content").and_then(Value::as_array).and_then(|a|a.iter().find_map(|p|p.get("text").and_then(Value::as_str)))).unwrap_or("").trim().to_owned();
   if text.is_empty(){return Err("النموذج لم يرجع نصاً أو استدعاء أداة.".into());}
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
    Ok(crate::agent::Out::Text(t))=>t,Ok(crate::agent::Out::Pic(t,_))=>format!("{t}\n[تم إنشاء معاينة داخل RuVoai.]"),
    Ok(crate::agent::Out::Shot)=>"تم التقاط العرض.".into(),Ok(crate::agent::Out::Later(_))=>"بدأت الأداة مهمة غير متزامنة؛ افحص المشهد بعد ذلك.".into(),Err(e)=>format!("Tool error: {e}")
   };
   messages.push(json!({"role":"tool","tool_call_id":id,"name":name,"content":result}));
  }
 }
 Err("وصل النموذج إلى الحد الأقصى لجولات الأدوات قبل إرسال الرد النهائي. لم يتم اعتماد نتيجة جزئية.".into())
}

fn tool(name:&str,description:&str,parameters:Value)->Value{
 json!({"type":"function","function":{"name":name,"description":description,"parameters":parameters}})
}
fn native_tools()->Vec<Value>{
 let no=json!({"type":"object","additionalProperties":false});
 let step=json!({
  "type":"object","required":["op"],"additionalProperties":false,
  "properties":{
   "op":{"type":"string","enum":["mesh","outline","lathe","pipe","add","edit","faces","modifier","boolean","duplicate","delete","sculpt","loft","sweep","along","scatter","texture","uv","effect","rig","act","attach","animate","keyframe","motion","follow","car","drive","light","lighting"]},
   "name":{"type":"string"},"object":{"type":"string"},"shape":{"type":"string"},
   "vertices":{"type":"array"},"faces":{"type":"array"},"points":{"type":"array"},"sections":{"type":"array"},
   "position":{"type":"array","items":{"type":"number"}},"rotation":{"type":"array","items":{"type":"number"}},"size":{"type":"array","items":{"type":"number"}},
   "color":{"type":"string"},"modifier":{"type":"string"},"settings":{"type":"object"},"amount":{"type":"number"},
   "segments":{"type":"integer"},"rings":{"type":"integer"},"smooth":{"type":"boolean"},"metallic":{"type":"number"},"roughness":{"type":"number"},"opacity":{"type":"number"},
   "preset":{"type":"string"},"paint":{"type":"array"},"shapes":{"type":"array"},"blend":{"type":"number"},"detail":{"type":"integer"},"count":{"type":"integer"},
   "on":{"type":"string"},"closed":{"type":"boolean"},"curved":{"type":"boolean"},"wheels":{"type":"array","items":{"type":"string"}},"opens":{"type":"array"}
  }
 });
 let build=json!({"type":"object","required":["steps"],"additionalProperties":false,"properties":{"steps":{"type":"array","minItems":1,"maxItems":200,"items":step}}});
 let sculpt_shape=json!({"type":"object","required":["form","how"],"additionalProperties":false,"properties":{
  "form":{"type":"string","enum":["Ball","Limb","Box","Cylinder","Ring"]},"how":{"type":"string","enum":["Add","Cut","Keep","Paint"]},
  "at":{"type":"array"},"to":{"type":"array"},"size":{"type":"array"},"radius":{"type":"number"},"end_radius":{"type":"number"},
  "color":{"type":"string"},"blend":{"type":"number"},"round":{"type":"number"},"mirror":{"type":"boolean"}
 }});
 let sculpt=json!({"type":"object","required":["shapes"],"additionalProperties":false,"properties":{
  "name":{"type":"string"},"shapes":{"type":"array","minItems":1,"maxItems":200,"items":sculpt_shape},
  "blend":{"type":"number"},"detail":{"type":"integer"},"bumps":{"type":"number"},"fur":{"type":"number"}
 }});
 let brush=json!({"type":"object","required":["brush","points","radius","strength"],"additionalProperties":false,"properties":{
  "object":{"type":"string"},"brush":{"type":"string","enum":["Draw","Sharp","Clay","ClayThumb","Layer","Inflate","Blob","Crease","Smooth","Polish","Elastic","SlideRelax","Flatten","Scrape","Pinch","Grab","Nudge","Mask"]},
  "points":{"type":"array","minItems":1,"maxItems":64,"items":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},
  "radius":{"type":"number"},"strength":{"type":"number"},"invert":{"type":"boolean"},"symmetry":{"type":"boolean"}
 }});
 vec![
  tool("get_scene","Inspect the current scene and objects before editing.",no.clone()),
  tool("build","Create or edit geometry with native RuVoai operations. Prefer connected mesh, loft, outline and pipe geometry over primitive piles.",build),
  tool("sculpt","Create or alter organic geometry using layered native sculpt forms.",sculpt),
  tool("sculpt_brush","Apply a continuous native sculpt stroke to a named mesh.",brush),
  tool("inspect_mesh","Read-only topology diagnostics for a named mesh.",json!({"type":"object","required":["object"],"additionalProperties":false,"properties":{"object":{"type":"string"}}})),
  tool("check_model","Check model construction and geometry quality.",json!({"type":"object","additionalProperties":false,"properties":{"object":{"type":"string"}}})),
  tool("look_around","Capture model views for visual inspection.",json!({"type":"object","required":["views"],"additionalProperties":false,"properties":{"views":{"type":"array","items":{"type":"string","enum":["front","back","right","left","front right","front left","back right","back left","corner","top","low"]}},"object":{"type":"string"}}})),
  tool("undo","Undo the last change made by you in this run.",no)
 ]
}
fn system_prompt()->&'static str{
 r##"You are RuVoai AI, an autonomous 3D modeling agent inside RuVoai.
You have real native tools. MUST use them to create/edit the scene. Never return build scripts, Rhai code, JSON action envelopes or tutorials instead of creating.
For creation: call get_scene first, plan, use native build/sculpt tools, inspect with look_around and inspect_mesh/check_model, fix issues with further calls. Continue until complete or a real tool error stops you.
Tool calls modify an isolated working copy. If the run fails or hits limits, partial work is discarded. Never claim completion unless tool results confirm it.
Use connected geometry, clean topology, correct proportions, fitted editable parts and meaningful names. Avoid crude stacks of primitives. Coordinates are Z-up, front -Y, right +X, floor z=0.
For ordinary questions answer normally. Respond in the user's language, usually Arabic. Be concise and truthful."##
}
