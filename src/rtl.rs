pub fn shape_for_display(text: &str) -> String {
    text.split('\n').map(|line| {
        let has_arabic = line.chars().any(|c| matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF));
        let has_latin = line.chars().any(|c| c.is_ascii_alphabetic());
        if has_arabic && !has_latin {
            arabic::reshape(line, arabic::Direction::RightToLeft)
        } else {
            line.to_owned()
        }
    }).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shapes_arabic_words_for_ltr_renderers() {
        let shaped = shape_for_display("السلام عليكم");
        assert_ne!(shaped, "السلام عليكم");
        assert!(shaped.chars().any(|c| (c as u32) >= 0xFB50));
    }
}