//! Fonts. The built-in Liberation Sans has Latin, Greek, Cyrillic and Hebrew letters and is on
//! every computer. For other scripts a person or an agent chooses an installed font: SolidCraft
//! cannot list a computer's fonts to a plugin, and naming a font that isn't there fails the whole
//! run, so the plugin never guesses one. When the chosen font lacks letters, SolidCraft only
//! warns and draws boxes; the plugin refuses instead, naming the letters and the fonts that
//! usually have them.

/// The built-in font's name, as the dialog's font list shows it.
pub const BUILT_IN_NAME: &str = "Liberation Sans";

/// The font to give `sketch.text`: "" is the built-in font.
pub fn family(font: &str) -> &str {
    if font.eq_ignore_ascii_case(BUILT_IN_NAME) { "" } else { font }
}

/// The font's name as a person reads it.
pub fn shown(font: &str) -> &str {
    if font.is_empty() { BUILT_IN_NAME } else { font }
}

/// The letters a "no glyph" warning of `sketch.text` names, such as "'你', '好'".
pub fn missing(warning: &str) -> Option<String> {
    let rest = warning.split("has no glyph for ").nth(1)?;
    let letters = rest.split(';').next()?.trim();
    (!letters.is_empty()).then(|| letters.to_string())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Script {
    Arabic,
    Chinese,
    Japanese,
    Korean,
    Thai,
    Devanagari,
    Other,
}

fn script(c: char) -> Option<Script> {
    Some(match c as u32 {
        // the quotes, commas and spaces of the warning's list
        0x20 | 0x27 | 0x2C => return None,
        0x600..=0x6FF | 0x750..=0x77F | 0x8A0..=0x8FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => Script::Arabic,
        0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => Script::Japanese,
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF => Script::Korean,
        0x2E80..=0x2FDF | 0x3000..=0x303F | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFF65 => Script::Chinese,
        0xE00..=0xE7F => Script::Thai,
        0x900..=0x97F => Script::Devanagari,
        _ => Script::Other,
    })
}

/// Which fonts usually have `letters`, by script, for the refusal.
pub fn advice(letters: &str) -> String {
    let mut seen: Vec<Script> = Vec::new();
    for s in letters.chars().filter_map(script) {
        if !seen.contains(&s) {
            seen.push(s);
        }
    }
    // Japanese mixes kana with Chinese characters: a Japanese font has both.
    if seen.contains(&Script::Japanese) {
        seen.retain(|s| *s != Script::Chinese);
    }
    let tips: Vec<&str> = seen
        .iter()
        .map(|s| match s {
            Script::Arabic => "for Arabic, Segoe UI or Arial on Windows, Geeza Pro on a Mac, DejaVu Sans or Noto Sans Arabic on Linux",
            Script::Chinese => "for Chinese, Microsoft YaHei on Windows, PingFang SC on a Mac, Noto Sans CJK SC or WenQuanYi Zen Hei on Linux",
            Script::Japanese => "for Japanese, Yu Gothic on Windows, Hiragino Sans on a Mac, Noto Sans CJK JP on Linux",
            Script::Korean => "for Korean, Malgun Gothic on Windows, Apple SD Gothic Neo on a Mac, Noto Sans CJK KR on Linux",
            Script::Thai => "for Thai, Leelawadee UI on Windows, Thonburi on a Mac, Noto Sans Thai on Linux",
            Script::Devanagari => "for Devanagari, Nirmala UI on Windows, Kohinoor Devanagari on a Mac, Noto Sans Devanagari on Linux",
            Script::Other => "a font made for those letters, such as a Noto Sans font",
        })
        .collect();
    tips.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_missing_letters_from_the_warning() {
        let w = "the font Liberation Sans has no glyph for '你', '好'; missing glyphs render as '?' or placeholder";
        assert_eq!(missing(w).as_deref(), Some("'你', '好'"));
        assert_eq!(missing("text runs past the end of the path"), None);
    }

    #[test]
    fn advises_by_script() {
        assert!(advice("'你', '好'").starts_with("for Chinese"));
        let japanese = advice("'こ', '日'");
        assert!(japanese.starts_with("for Japanese") && !japanese.contains("Chinese"));
        let both = advice("'م', '你'");
        assert!(both.starts_with("for Arabic") && both.contains("for Chinese"));
    }

    #[test]
    fn the_built_in_font_by_name() {
        assert_eq!(family("Liberation Sans"), "");
        assert_eq!(family("liberation sans"), "");
        assert_eq!(family("Segoe UI"), "Segoe UI");
        assert_eq!(shown(""), "Liberation Sans");
    }
}
