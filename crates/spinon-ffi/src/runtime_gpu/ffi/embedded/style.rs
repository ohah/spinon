use spinon_graph::Snapshot;
use std::collections::HashSet;

const ROOT: &str = "app.css";
const MAX_BYTES: usize = 1_048_576;
const MAX_SHEETS: usize = 32;
const IMAGES: &str = "spinon:///images/";

fn image_edge(kind: &str, id: &str) -> bool {
    kind == "asset-url" && id.starts_with(IMAGES)
}

// CSS 원문에 처음 등장한 주소 순서와 참조 목록이 일치해야 한다.
// 상대 주소, 외부 URL, 숨은 참조와 빈 참조는 실행 전에 거부한다.
fn check_images(snapshot: &Snapshot, id: &str, css: &str, lower: &str) -> Result<(), &'static str> {
    let mut edges = snapshot
        .references(id)
        .ok_or("스타일 참조 누락")?
        .filter(|(kind, id)| image_edge(kind, id))
        .map(|(_, id)| id);
    let mut seen = HashSet::new();
    let mut cursor = 0;
    for (at, _) in lower.match_indices("url") {
        if !lower[at + 3..].trim_start().starts_with('(') {
            continue;
        }
        // 빌드에서 주소로 바꾸지 않는 문자열이나 주석을 참조로 위장할 수 없다.
        // 역슬래시는 source에서 거부하므로 여는 따옴표의 다음 같은 문자가 끝이다.
        let before = &css[cursor..at];
        let mut rest = before;
        while let Some(index) = rest.find(['\'', '"', '/']) {
            rest = &rest[index..];
            let close = match rest.as_bytes()[0] {
                b'\'' => "'",
                b'"' => "\"",
                _ if rest.starts_with("/*") => "*/",
                _ => {
                    rest = &rest[1..];
                    continue;
                }
            };
            rest = rest[if close == "*/" { 2 } else { 1 }..]
                .split_once(close)
                .ok_or("문자열 또는 주석 안의 PNG 참조")?
                .1;
        }
        if before.ends_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
            return Err("배경 PNG의 함수 이름 오류");
        }
        let path = css[at..]
            .strip_prefix("url(\"")
            .and_then(|s| s.split_once("\")"))
            .map(|(path, _)| path)
            .ok_or("배경 PNG의 주소 표기 오류")?;
        cursor = at + "url(\"\")".len() + path.len();
        let valid = path
            .strip_prefix(IMAGES)
            .and_then(|s| s.strip_suffix(".png"))
            .is_some_and(|key| {
                key.len() == 64
                    && key
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            });
        if !valid || (seen.insert(path) && edges.next() != Some(path)) {
            return Err("스타일의 배경 PNG 주소와 참조가 다릅니다");
        }
    }
    if edges.next().is_some() {
        return Err("스타일에 없는 배경 PNG 참조");
    }
    Ok(())
}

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
    check_images(snapshot, id, css, &lower)?;
    for name in ["image-set", "image", "src"] {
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
        let mut has_image = false;
        for (kind, child) in self.snapshot.references(id).ok_or("스타일 참조 누락")? {
            if kind == "asset-url" && self.font == Some(child) {
                self.font = None;
                declares_font = true;
                continue;
            }
            if !declares_font && image_edge(kind, child) {
                has_image = true;
                continue;
            }
            if declares_font || has_image || kind != "stylesheet-import" {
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

pub(crate) struct DocumentStyles {
    pub(crate) initial: Option<String>,
    pub(crate) deferred: std::collections::HashMap<String, String>,
}

// JS에 직접 연결한 루트는 지연 청크끼리 공유할 수 있다. @import 자식은
// 전체 스냅샷에서 한 번만 방문하고, 모든 묶음을 실행 전에 검사한다.
pub(crate) fn document_styles(snapshot: &Snapshot) -> Result<DocumentStyles, &'static str> {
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
        } else if id.starts_with(IMAGES) {
            if kind != "image" || mime != "image/png" {
                return Err("배경 PNG 자원 형식 오류");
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

    let mut result = DocumentStyles {
        initial: None,
        deferred: Default::default(),
    };
    if styles.is_empty() && font.is_none() {
        return Ok(result);
    }
    let main = snapshot.entry("main").ok_or("main 기능이 없습니다")?;
    let has_root = styles.contains(ROOT);
    let mut roots = Vec::new();
    let mut seen = HashSet::new();
    let mut eager: HashSet<_> = snapshot.entries().map(|(_, chunk)| chunk).collect();
    let mut lazy = HashSet::new();
    for (_, kind, _, to) in snapshot.imports() {
        if kind == "dynamic" {
            lazy.insert(to);
        } else {
            eager.insert(to);
        }
    }
    for chunk in snapshot.chunk_ids() {
        let ids = snapshot.chunk_resources(chunk).ok_or("청크 누락")?;
        if ids.iter().filter(|id| *id == ROOT).count() != usize::from(chunk == main && has_root) {
            return Err("내장 스타일의 진입 청크 연결 오류");
        }
        let mut local = HashSet::new();
        for id in ids.iter().map(String::as_str) {
            if Some(id) == font {
                return Err("글꼴은 스타일에서 참조하세요");
            }
            if id == ROOT || !styles.contains(id) {
                continue;
            }
            if eager.contains(chunk) || !lazy.contains(chunk) || !local.insert(id) {
                return Err("지연 스타일의 청크 연결 오류");
            }
            if seen.insert(id) {
                roots.push(id);
            }
        }
    }
    if has_root && styles.len() == 1 {
        if !snapshot
            .references(ROOT)
            .ok_or("내장 스타일 누락")?
            .skip_while(|(kind, id)| image_edge(kind, id))
            .eq(font.map(|id| ("asset-url", id)))
        {
            return Err("내장 스타일의 중복 또는 미지원 참조");
        }
        let css = source(snapshot, ROOT)?;
        if css.to_ascii_lowercase().contains("@import") {
            return Err("스타일 가져오기 참조 누락");
        }
        result.initial = Some(css.to_owned());
        return Ok(result);
    }
    let mut imports = Imports {
        snapshot,
        font,
        marker: font.map(|id| format!("/* {id} */")),
        remaining: styles,
        bytes: 0,
        output: String::new(),
    };
    if has_root {
        imports.append(ROOT)?;
        result.initial = Some(std::mem::take(&mut imports.output));
    }
    for id in roots {
        imports.append(id)?;
        result
            .deferred
            .insert(id.to_owned(), std::mem::take(&mut imports.output));
    }
    if !imports.remaining.is_empty() || imports.font.is_some() {
        return Err("스타일 진입점 밖의 참조");
    }
    Ok(result)
}
