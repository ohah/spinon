use cssparser::SourceLocation;

use super::for_engine;

fn css(source: &str) -> String {
    for_engine(source.to_owned(), false).css
}

#[test]
fn declarations_get_names_that_the_engine_keeps() {
    assert_eq!(
        css("display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical"),
        "--ebkit-display:box;display:list-item  ;--ebkit-line-clamp:2;--ebkit-box-orient:vertical"
    );
    assert_eq!(
        css("DISPLAY: -WEBKIT-BOX !important; -Webkit-Line-Clamp : 3!important"),
        "--ebkit-display:box!important;DISPLAY: list-item   !important; --ebkit-line-clamp : 3!important"
    );
    assert_eq!(
        css("-webkit-box-pack:center;-webkit-box-align:END"),
        "--ebkit-box-pack:center;--ebkit-box-align:END"
    );
    let sheet = "@media (width > 1px) { p { b { display:/* 묶음 */-webkit-box } } }";
    assert_eq!(
        for_engine(sheet.to_owned(), true).css,
        "@media (width > 1px) { p { b { --ebkit-display:box;display:/* 묶음 */list-item   } } }"
    );
}

/// `-webkit-box`를 이긴 선언의 결과가 `list-item`이어도 상자로 보지 않는다.
#[test]
fn a_real_list_item_takes_the_mark_away() {
    for (value, mark) in [
        ("list-item", "item;"),
        ("inline flow list-item", "item;"),
        ("list-item!important", "item!important;"),
        ("revert", "item;"),
        ("inherit", "inherit;"),
        ("inherit !important", "inherit!important;"),
        ("var(--a)", "item;"),
    ] {
        assert_eq!(
            css(&format!("--a:-webkit-box;display:{value}")),
            format!("--a:-webkit-box;--ebkit-display:{mark}display:{value}")
        );
    }
}

#[test]
fn other_declarations_stay() {
    for source in [
        "-webkit-user-select:none;display:block;color:red",
        "display:-webkit-inline-box",
        "display:-webkit-box flex",
        "--display:-webkit-box;content:'-webkit-line-clamp:2'",
        // 이스케이프한 이름은 그대로 둔다.
        "-\\77 ebkit-line-clamp:2;color:-webkit-link",
        "display:-\\77 ebkit-box;color:-webkit-link",
    ] {
        assert_eq!(css(source), source);
    }
}

#[test]
fn values_that_chrome_drops_stay_dropped() {
    for value in ["0", "-1", "1.5", "2px", "auto", "2 3", "2 'x'", ""] {
        let source = format!("-webkit-line-clamp:{value}");
        assert_eq!(css(&source), source);
    }
    for value in [
        "+2",
        "none",
        "calc(1 + 1)",
        "var(--a) 3",
        "inherit",
        "2 !important",
    ] {
        assert_eq!(
            css(&format!("-webkit-line-clamp:{value}")),
            format!("--ebkit-line-clamp:{value}")
        );
    }
    for (value, is_kept) in [
        ("VERTICAL", true),
        ("block-axis", true),
        ("auto", false),
        ("2", false),
    ] {
        let is_custom = css(&format!("-webkit-box-orient:{value}")).starts_with("--ebkit");
        assert_eq!(is_custom, is_kept, "{value}");
    }
}

#[test]
fn places_after_a_longer_declaration_go_back_to_the_source() {
    let source = "a{}\nb{display:-webkit-box;가:1;display:-webkit-box;나:2}\nc{x:1}";
    let engine = for_engine(source.to_owned(), true);
    for (name, line) in [("b{", 1), ("가", 1), ("나", 1), ("c{", 2), ("x:", 2)] {
        let column = |css: &str| {
            let text = css.lines().nth(line).unwrap();
            let before = &text[..text.find(name).unwrap()];
            before.encode_utf16().count() as u32 + 1
        };
        let place = SourceLocation {
            line: line as u32,
            column: column(&engine.css),
        };
        assert_eq!(
            engine.places.original(place).column,
            column(source),
            "{name}"
        );
    }
}

/// 배경을 자르는 `text`만 바꾸고, 끼워 넣은 글자 뒤의 자리는 원문의 자리로 되돌린다.
#[test]
fn text_clips_borrow_an_unused_name() {
    assert_eq!(
        css("background-clip:text;-webkit-background-clip: TEXT , border-box!important"),
        "background-clip:border-area;-webkit-background-clip: border-area , border-box!important"
    );
    assert_eq!(
        css("BACKGROUND: linear-gradient(red,blue) text, url(text) #fff"),
        "BACKGROUND: linear-gradient(red,blue) border-area, url(text) #fff"
    );
    // 작성자가 쓴 `border-area`는 읽지 못하게 한다. 다른 속성과 이스케이프한 이름은 그대로 둔다.
    assert_eq!(
        css("background-clip:border-area;user-select:text;background-clip:t\\65xt"),
        "background-clip:unsupported;user-select:text;background-clip:t\\65xt"
    );
    let engine = for_engine("background-clip:text;color:nonsense".to_owned(), false);
    let color = engine.css.find("color").unwrap() as u32;
    let place = |column| {
        let place = SourceLocation { line: 0, column };
        engine.places.original(place).column
    };
    // 열은 1부터 센다.
    assert_eq!(place(color + 1), 22);
    assert_eq!(place(1), 1);
}

#[test]
fn text_fill_colors_become_a_custom_property() {
    assert_eq!(
        css("-webkit-text-fill-color:transparent;-WEBKIT-TEXT-FILL-COLOR:rgb(1 2 3)!important"),
        "--ebkit-text-fill-color:transparent;--ebkit-text-fill-color:rgb(1 2 3)!important"
    );
    // Chrome이 버리는 값은 읽지 않는다.
    assert_eq!(
        css("-webkit-text-fill-color:3px"),
        "-webkit-text-fill-color:3px"
    );
}
