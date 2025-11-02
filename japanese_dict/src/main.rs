use std::env;
use std::fmt::Write;
use std::fs;

/// 完整的五十音顺序表（包含平假名、片假名、浊音、半浊音、拗音等）
const FULL_GOJUON_ORDER: &str = concat!(
    // 平假名清音
    "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん",
    // 平假名浊音、半浊音
    "がぎぐげござじずぜぞだぢづでどばびぶべぼぱぴぷぺぽ",
    // 平假名小写（拗音）
    "ぁぃぅぇぉゃゅょっ",
    // 片假名清音
    "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン",
    // 片假名浊音、半浊音
    "ガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポ",
    // 片假名小写（拗音）
    "ァィゥェォャュョッ"
);

#[derive(PartialEq, Eq)]
struct Section {
    title: String,
    content: String,
}

fn get_position(c: char) -> usize {
    FULL_GOJUON_ORDER.find(c).unwrap_or(usize::MAX)
}

impl std::fmt::Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "#### {}\n{}\n",
            self.title,
            self.content.trim_end_matches("\n")
        )
    }
}

impl PartialOrd for Section {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Section {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let s_chars = self.title.chars();
        let o_chars = other.title.chars();
        for (s, o) in s_chars.zip(o_chars) {
            let s_pos = get_position(s);
            let o_pos = get_position(o);
            if s_pos != o_pos {
                return s_pos.cmp(&o_pos);
            }
        }
        return self.title.len().cmp(&other.title.len());
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.is_empty() {
        println!("Please give the file path.");
        return;
    }
    let text = fs::read_to_string(&args[1]).expect("Can not read file.");
    let name = args[1].clone();
    fs::write(name + ".bak", &text).expect("Unable to create backup file.");
    let mut prev = String::new();
    let mut title = String::new();
    let mut sections: Vec<Section> = Vec::new();
    for line in text.split('\n') {
        if line.starts_with("#") {
            if !title.is_empty() {
                sections.push(Section {
                    title: title.clone(),
                    content: prev.clone(),
                });
            }
            if line.starts_with("####") {
                title = line.trim_start_matches('#').trim().to_string();
            } else {
                title.clear();
            }
            prev.clear();
        } else {
            prev += line;
            prev += "\n";
        }
    }
    if !title.is_empty() {
        sections.push(Section {
            title: title,
            content: prev,
        });
    }

    sections.sort();

    let mut output = String::new();
    let mut prev = ' ';
    for section in sections {
        let first = section.title.chars().nth(0).unwrap();
        if first != prev {
            writeln!(&mut output, "## {}\n", first).unwrap();
            prev = first;
        }
        writeln!(&mut output, "{}", section).unwrap();
    }

    fs::write(&args[1], output).expect("Unable to write file.");
}
