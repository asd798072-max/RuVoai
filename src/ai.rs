//! OpenRouter multimodal assistant and in-scene creation planner.
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

fn is_shas_request(history: &[(String, String)]) -> bool {
    let q = history.iter().rev().find(|(r, _)| r == "user").map(|x| x.1.to_lowercase()).unwrap_or_default();
    q.contains("شاص") || q.contains("land cruiser 70") || q.contains("landcruiser 70") || q.contains("shas")
}

fn shas_reply() -> Reply {
    Reply {
        text: "لم يستجب مزود الذكاء الاصطناعي؛ استخدمت المولّد المحلي لإنشاء نموذج شاص قابل للتعديل.".into(),
        build_code: Some(crate::shas::code()),
    }
}

const ENDPOINT: &str = "https://openrouter.ai/api/v1/chat/completions";
const MODEL: &str = "nvidia/nemotron-3.5-super-vl:free";
const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reply {
    pub text: String,
    pub build_code: Option<String>,
}

pub fn chat(key: &str, history: &[(String,String)], image: Option<&Path>) -> Result<Reply, String> {
    let latest = history.last().map(|x| x.1.as_str()).unwrap_or("");
    let is_shas = is_shas_request(history);
    // The built-in Shas generator must not depend on network/model availability.
    if is_shas { return Ok(shas_reply()); }
    if key.trim().is_empty() { return Err("أدخل مفتاح OpenRouter أولاً.".into()); }
    if latest.trim().is_empty() && image.is_none() { return Err("اكتب طلباً أو أرفق صورة.".into()); }
    let mut messages = vec![json!({"role":"system","content":system_prompt()})];
    for (i,(role,text)) in history.iter().enumerate() {
        let role = if role == "assistant" { "assistant" } else { "user" };
        if image.is_some() && i + 1 == history.len() {
            let path = image.unwrap();
            let meta = std::fs::metadata(path).map_err(|e| format!("تعذر قراءة الصورة: {e}"))?;
            if meta.len() > MAX_IMAGE_BYTES { return Err("الصورة أكبر من 8MB. اختر صورة أصغر.".into()); }
            let bytes = std::fs::read(path).map_err(|e| format!("تعذر قراءة الصورة: {e}"))?;
            let mime = match path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
                "png" => "image/png", "webp" => "image/webp", "bmp" => "image/bmp", "jpg" | "jpeg" => "image/jpeg",
                _ => return Err("اختر PNG أو JPG أو JPEG أو WebP.".into())
            };
            let data = base64::engine::general_purpose::STANDARD.encode(bytes);
            messages.push(json!({"role":"user","content":[
                {"type":"text","text":if text.trim().is_empty() {"حلل الصورة المرجعية، وإذا طلبت إنشاء شيء فأنشئه داخل RuVoai.".to_owned()}else{text.clone()}},
                {"type":"image_url","image_url":{"url":format!("data:{mime};base64,{data}")}}
            ]}));
        } else {
            messages.push(json!({"role":role,"content":text}));
        }
    }
    let body = json!({
        "model": MODEL,
        "messages": messages,
        "max_tokens": 4200,
        "temperature": 0.2,
    });
    let response = match ureq::post(ENDPOINT)
        .set("Authorization", &format!("Bearer {}", key.trim()))
        .set("Content-Type", "application/json")
        .set("HTTP-Referer", "https://github.com/asd798072-max/RuVoai")
        .set("X-Title", "RuVoai")
        .send_string(&body.to_string()) {
        Ok(response) => response,
        Err(ureq::Error::Status(status, response)) => {
            let body = response.into_string().unwrap_or_default();
            let value: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let detail = value.pointer("/error/message").and_then(Value::as_str).unwrap_or(body.trim());
            return if is_shas { Ok(shas_reply()) } else {
                Err(format!("رفض OpenRouter الطلب (HTTP {status}): {}", detail.chars().take(400).collect::<String>()))
            };
        }
        Err(ureq::Error::Transport(error)) => {
            return if is_shas { Ok(shas_reply()) } else { Err(format!("تعذر الاتصال بـ OpenRouter: {error}")) };
        }
    };
    let raw = response.into_string().map_err(|e| format!("تعذر قراءة استجابة النموذج: {e}"))?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| format!("استجابة API غير صالحة: {e}"))?;
    let content_value = value.pointer("/choices/0/message/content");
    let content = content_value.and_then(Value::as_str).map(str::to_owned).or_else(|| {
        content_value.and_then(Value::as_array).map(|parts| parts.iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>().join("\n"))
    });
    let Some(content) = content else {
        let detail = value.pointer("/error/message").and_then(Value::as_str).unwrap_or("النموذج لم يرجع إجابة.");
        return if is_shas { Ok(shas_reply()) } else { Err(detail.to_owned()) };
    };
    let cleaned = content.trim();
    let parsed: Value = match serde_json::from_str(cleaned) {
        Ok(value) => value,
        Err(_) => return if is_shas { Ok(shas_reply()) } else { Err("النموذج أرسل تنسيقاً غير مفهوم. أعد المحاولة.".into()) },
    };
    let text = parsed.get("message").and_then(Value::as_str).or_else(|| parsed.get("text").and_then(Value::as_str)).unwrap_or("").to_owned();
    let action = parsed.get("action").and_then(Value::as_str).unwrap_or("chat");
    if is_shas && action != "build" { return Ok(shas_reply()); }
    let build_code = if action == "build" {
        match parsed.get("code").and_then(Value::as_str).filter(|code| !code.trim().is_empty()) {
            Some(code) => Some(code.to_owned()),
            None if is_shas => return Ok(shas_reply()),
            None => return Err("طلب الإنشاء لم يتضمن كود البناء.".into()),
        }
    } else { None };
    Ok(Reply { text, build_code })
}

fn system_prompt() -> &'static str {
    r##"You are RuVoai AI, the native 3D creation agent INSIDE the RuVoai modeling studio. You are not an outside chatbot. You can create and modify the current scene by returning a safe RuVoai build script. Never merely explain how to make an object when the user uses an imperative such as make, create, build, اصنع, أنشئ, سوّ, ابنِ. CREATE IT directly.
Return ONLY one JSON object:
For ordinary discussion: {"action":"chat","message":"..."}
For scene creation or modification: {"action":"build","message":"Short status in the user's language","code":"Rhai build script"}
The build script runs in RuVoai's restricted scene DSL. It has no filesystem, network, shell, or external access. It can only call step(map) and print(). Each step is a map such as:
step(#{op:"add",shape:"Cube",name:"Chassis",position:[0.0,0.0,0.8],size:[4.2,1.8,0.7]});
Use only supported native steps. For an object use op:"add", shape one of Cube, UvSphere, IcoSphere, Cylinder, Cone, Torus, Plane, name, position:[x,y,z], size:[x,y,z], and color:"#RRGGBB" when a color is needed. Keep every coordinate and size finite. Keep the scene organized and avoid overlapping parts where possible.
For a car request, make an actual recognizable complete stylized 3D car in one build: long low chassis/body, hood, cabin/roof, front and rear bumpers, four separate dark tires positioned at the corners, four hubs, windows, headlights and tail lights, mirrors, grille and trim. Use sensible proportions, wheel spacing, and ground contact. Use roughly 25-45 steps, not one cube. Each step must contain only Step fields supported by RuVoai: op, shape, name, position, size, rotation, color, metallic, roughness, smooth, segments, rings. Use exact shape names Cube, UvSphere, IcoSphere, Cylinder, Cone, Torus, Plane. Do not invent property names. Use shape:"Cylinder" for tires and orient the cylinder axis across the car width with rotation in degrees. Use color as a hex string such as "#20242A", never an RGB array. Add details as separate editable objects with descriptive names. Do not output a tutorial.
If the user asks for something that is unsafe or disallowed, refuse and do not create it.
Answer Arabic when the user writes Arabic; retain technical names as needed. Be honest: only claim creation after the host confirms the script succeeded.
The output JSON must be valid and the code must be a single escaped JSON string."##
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shas_request_uses_local_builder_without_api_key() {
        let history = vec![("user".to_owned(), "اصنع سيارة شاص".to_owned())];
        let reply = chat("", &history, None).unwrap();
        assert!(reply.build_code.as_deref().unwrap_or("").contains("Shas chassis"));
        assert!(reply.build_code.as_deref().unwrap_or("").matches("step(#{").count() >= 35);
    }
}
