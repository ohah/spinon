use spinon_graph::Snapshot;
use std::collections::HashSet;

const ROOT: &str = "app.css";
const MAX_BYTES: usize = 1_048_576;
const MAX_SHEETS: usize = 32;

fn source<'a>(snapshot: &'a Snapshot, id: &str) -> Result<&'a str, &'static str> {
    let bytes = snapshot.resource(id).ok_or("내장 스타일 누락")?;
    if !(1..=MAX_BYTES).contains(&bytes.len()) {
        return Err("내장 스타일의 크기 오류");
    }
    let css = std::str::from_utf8(bytes).map_err(|_| "내장 스타일의 UTF-8 오류")?;
    if css.contains('\0') || css.to_ascii_lowercase().contains("</style") {
        return Err("내장 스타일의 내용 오류");
    }
    if css.contains('\\') {
        return Err("그래프 스타일의 이스케이프는 지원하지 않습니다");
    }
    let lower = css.to_ascii_lowercase();
    for name in ["url", "image-set", "image", "src"] {
        if lower
            .match_indices(name)
            .any(|(i, _)| lower[i + name.len()..].trim_start().starts_with('('))
        {
            return Err("그래프 스타일에서 URL을 사용할 수 없습니다");
        }
    }
    Ok(css)
}

fn valid_name(id: &str) -> bool {
    id.strip_suffix(".css").is_some_and(|name| {
        (1..=64).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
    })
}

struct Imports<'a> {
    snapshot: &'a Snapshot,
    remaining: HashSet<&'a str>,
    bytes: usize,
    output: String,
    font: Option<&'a str>,
    marker: Option<String>,
}

impl<'a> Imports<'a> {
    // 전체 파일 수가 재귀 깊이의 상한이다. 한 파일은 하나의 부모만 가질 수 있다.
    fn append(&mut self, id: &'a str) -> Result<(), &'static str> {
        if !self.remaining.remove(id) {
            return Err("스타일 순환 또는 중복 참조");
        }
        let mut css = source(self.snapshot, id)?;
        self.bytes += css.len();
        if self.bytes > MAX_BYTES {
            return Err("내장 스타일 전체 크기 초과");
        }
        let mut declares_font = false;
        for (kind, child) in self.snapshot.references(id).ok_or("스타일 참조 누락")? {
            if kind == "asset-url" && self.font == Some(child) {
                self.font = None;
                declares_font = true;
                continue;
            }
            if declares_font || kind != "stylesheet-import" {
                return Err("가져온 스타일의 자원 참조 오류");
            }
            let prefix = format!("@import \"./{child}\";");
            css = css
                .trim_start_matches([' ', '\t', '\n', '\r', '\x0c'])
                .strip_prefix(&prefix)
                .ok_or("스타일 원문과 참조 순서 불일치")?;
            self.append(child)?;
        }
        // 글꼴을 선언한 파일만 가져오기 뒤에 글꼴 참조를 한 번 가져야 한다.
        if let Some(marker) = &self.marker
            && css.matches(marker).count() != usize::from(declares_font)
        {
            return Err("글꼴 선언과 스타일 참조 불일치");
        }
        if css.contains('@') {
            return Err("가져온 스타일에 추가 지시문이 있습니다");
        }
        if !self.output.is_empty() {
            self.output.push('\n');
        }
        self.output.push_str(css);
        Ok(())
    }
}

// 진입 청크는 루트만 한 번 참조한다. 나머지 파일은 해당 스타일의 순서 있는 참조로만 읽는다.
pub(crate) fn app_style(snapshot: &Snapshot) -> Result<Option<String>, &'static str> {
    let mut styles = HashSet::new();
    let mut font = None;
    for (id, kind, mime, _) in snapshot.resources() {
        if kind == "font" || id.starts_with("spinon:///fonts/") {
            if kind != "font"
                || mime != "font/ttf"
                || !id.starts_with("spinon:///fonts/")
                || font.replace(id).is_some()
            {
                return Err("내장 글꼴의 이름 또는 형식 오류");
            }
        } else if id == ROOT || kind == "stylesheet" {
            if kind != "stylesheet"
                || mime != "text/css"
                || !valid_name(id)
                || styles.len() >= MAX_SHEETS
            {
                return Err("내장 스타일의 이름, 개수 또는 형식 오류");
            }
            styles.insert(id);
        }
    }
    if styles.is_empty() && font.is_none() {
        return Ok(None);
    }
    if !styles.contains(ROOT) {
        return Err("내장 스타일 진입점 누락");
    }
    let main = snapshot.entry("main").ok_or("main 기능이 없습니다")?;
    for chunk in snapshot.chunk_ids() {
        let ids = snapshot.chunk_resources(chunk).ok_or("청크 누락")?;
        if ids
            .iter()
            .any(|id| Some(id.as_str()) == font || (id != ROOT && styles.contains(id.as_str())))
            || ids.iter().filter(|id| *id == ROOT).count() != usize::from(chunk == main)
        {
            return Err("내장 스타일의 진입 청크 연결 오류");
        }
    }
    if styles.len() == 1 {
        if !snapshot
            .references(ROOT)
            .ok_or("내장 스타일 누락")?
            .eq(font.map(|id| ("asset-url", id)))
        {
            return Err("내장 스타일의 중복 또는 미지원 참조");
        }
        let css = source(snapshot, ROOT)?;
        if css.to_ascii_lowercase().contains("@import") {
            return Err("스타일 가져오기 참조 누락");
        }
        return Ok(Some(css.to_owned()));
    }
    let mut imports = Imports {
        snapshot,
        font,
        marker: font.map(|id| format!("/* {id} */")),
        remaining: styles,
        bytes: 0,
        output: String::new(),
    };
    imports.append(ROOT)?;
    if !imports.remaining.is_empty() || imports.font.is_some() {
        return Err("스타일 진입점 밖의 참조");
    }
    Ok(Some(imports.output))
}
