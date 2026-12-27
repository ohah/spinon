#[cfg(any(target_os = "ios", target_os = "android"))]
#[path = "confirmed_button/fixtures.rs"]
mod fixtures;

#[cfg(any(target_os = "ios", target_os = "android"))]
fn main() {
    fixtures::run_example();
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn main() {
    eprintln!("이 예제는 iOS 시뮬레이터 또는 Android용 내장 V8 빌드가 필요합니다.");
    std::process::exit(1);
}
