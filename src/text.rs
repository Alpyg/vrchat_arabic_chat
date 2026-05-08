use unicode_bidi::{BidiInfo, Level};

fn is_rtl_char(c: char) -> bool {
    matches!(c,
        '\u{0600}'..='\u{06FF}' |
        '\u{0750}'..='\u{077F}' |
        '\u{08A0}'..='\u{08FF}' |
        '\u{FB50}'..='\u{FDFF}' |
        '\u{FE70}'..='\u{FEFF}' |
        '\u{10E60}'..='\u{10E7F}' |
        '\u{0590}'..='\u{05FF}' |
        '\u{FB00}'..='\u{FB4F}' |
        '\u{0780}'..='\u{07BF}' |
        '\u{07C0}'..='\u{07FF}' |
        '\u{0800}'..='\u{083F}' |
        '\u{0840}'..='\u{085F}'
    )
}

pub fn text_is_rtl(text: &str) -> bool {
    let rtl = text.chars().filter(|c| is_rtl_char(*c)).count();
    let ltr = text
        .chars()
        .filter(|c| c.is_alphabetic() && !is_rtl_char(*c))
        .count();
    rtl > ltr
}

pub fn process_rtl(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }

    let reshaped = arabic_reshaper::arabic_reshape(text);

    let bidi = BidiInfo::new(&reshaped, None);
    if bidi.paragraphs.is_empty() {
        return reshaped;
    }

    let para = &bidi.paragraphs[0];
    let levels = &bidi.levels;
    let para_start = para.range.start;

    let char_levels: Vec<(Level, char)> = reshaped
        .char_indices()
        .filter_map(|(byte_off, ch)| levels.get(para_start + byte_off).map(|&lvl| (lvl, ch)))
        .collect();

    if char_levels.is_empty() {
        return reshaped;
    }

    let (mut cur_lvl, first_ch) = char_levels[0];
    let mut cur_chars = vec![first_ch];
    let mut runs: Vec<(Level, Vec<char>)> = Vec::new();

    for &(lvl, ch) in &char_levels[1..] {
        if lvl == cur_lvl {
            cur_chars.push(ch);
        } else {
            runs.push((cur_lvl, cur_chars.clone()));
            cur_chars.clear();
            cur_lvl = lvl;
            cur_chars.push(ch);
        }
    }
    runs.push((cur_lvl, cur_chars));

    if para.level.is_rtl() {
        runs.reverse();
    }

    let mut result = String::new();
    for (lvl, mut run_chars) in runs {
        if lvl.is_rtl() {
            run_chars.reverse();
        }
        result.extend(run_chars);
    }
    result
}
