//! OpenRouter-backed multimodal assistant. API credentials remain in memory only.
use base64::Engine;
use serde_json::json;
use std::path::Path;

const ENDPOINT: &str = "https://openrouter.ai/api/v1/chat/completions";
const MODEL: &str = "nvidia/nemotron-3.5-super-vl:free";
const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;

pub fn chat(key: &str, prompt: &str, image: Option<&Path>) -> Result<String, String> {
    if key.trim().is_empty() { return Err("Paste your OpenRouter API key first.".into()); }
    if prompt.trim().is_empty() && image.is_none() { return Err("Write a message or attach an image.".into()); }
    let content = if let Some(path) = image {
        let meta = std::fs::metadata(path).map_err(|e| format!("Cannot read image: {e}"))?;
        if meta.len() > MAX_IMAGE_BYTES { return Err("Image is larger than 10 MB. Choose a smaller image.".into()); }
        let bytes = std::fs::read(path).map_err(|e| format!("Cannot read image: {e}"))?;
        let mime = match path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
            "png" => "image/png", "webp" => "image/webp", "bmp" => "image/bmp", "jpg" | "jpeg" => "image/jpeg",
            _ => return Err("Choose a PNG, JPG, JPEG, or WebP image.".into())
        };
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        json!([
            {"type":"text","text": if prompt.trim().is_empty() { "حلّل هذه الصورة من منظور النمذجة ثلاثية الأبعاد في RuVoai.".to_owned() } else { prompt.to_owned() }},
            {"type":"image_url","image_url":{"url":format!("data:{mime};base64,{data}")}}
        ])
    } else {
        json!(prompt)
    };
    let body = json!({
        "model": MODEL,
        "messages": [
            {"role":"system","content":"أنت مساعد RuVoai المتخصص في النمذجة ثلاثية الأبعاد. أجب بالعربية عند استخدام العربية. حلل الصور بدقة، وقدم خطوات عملية تخص النمذجة والنحت والخامات والهندسة. لا تدّع تنفيذ أي تعديل داخل المشروع؛ أنت حالياً في وضع التحليل والمحادثة فقط."},
            {"role":"user","content":content}
        ],
        "max_tokens": 1800,
        "temperature": 0.35
    });
    let response = ureq::post(ENDPOINT)
        .set("Authorization", &format!("Bearer {}", key.trim()))
        .set("Content-Type", "application/json")
        .set("HTTP-Referer", "https://github.com/asd798072-max/RuVoai")
        .set("X-Title", "RuVoai")
        .send_string(&body.to_string())
        .map_err(|e| format!("OpenRouter request failed: {e}"))?;
    let raw = response.into_string().map_err(|e| format!("Could not read API response: {e}"))?;
    let value: serde_json::Value = serde_json::from_str(&raw).map_err(|e| format!("Invalid API response: {e}"))?;
    value.pointer("/choices/0/message/content").and_then(|v| v.as_str()).map(str::to_owned)
        .ok_or_else(|| value.pointer("/error/message").and_then(|v| v.as_str()).unwrap_or("The model returned no text.").to_owned())
}
