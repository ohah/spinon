"""고정한 S06 실행 자료를 재검사한다. 기기나 네트워크를 사용하지 않는다."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[2] / "spec/internal/evidence/s06-counter-build-2026-12-27"
FRAMES = [
    # 상태, 세대, 프레임, 입력 순번, 숫자
    ("initial", 1, 1, 0, 0), ("outside", 1, 1, 0, 0),
    ("first", 1, 2, 2, 1), ("second", 1, 3, 3, 2),
    ("resume", 2, 4, 0, 2), ("third", 2, 5, 4, 3), ("finish", 2, 5, 4, 3),
]


def require(ok, name):
    if not ok:
        raise ValueError(name)


def expect_rejection(test, name):
    try:
        test()
    except ValueError as e:
        require(str(e) == name, (name, e))
        return
    raise RuntimeError(f"잘못된 입력을 허용했습니다. {name}")


def verify_scripts(directory, key, mode):
    report = json.loads((directory / "report.json").read_text())
    require(report == json.loads((DATA / f"{key}.json").read_text()), "모듈 보고서")
    inventory = {}
    for line in (DATA / f"{key}-build.txt").read_text().splitlines():
        digest, path = line.split()
        require(path not in inventory, path)
        inventory[path] = digest

    def check_hash(name, contents):
        require(hashlib.sha256(contents).hexdigest() == inventory["scripts/" + name], "스크립트 해시")

    for name in ("web.js", "mobile.js", "renderer.inc"):
        contents = (directory / name).read_bytes()
        check_hash(name, contents)
        expect_rejection(lambda: check_hash(name, contents + b" "), "스크립트 해시")

    rows = [json.loads(line) for line in (DATA / f"{key}-web.txt").read_text().splitlines()]
    require(len(rows) == 3, "웹 반복 횟수")
    for index, row in enumerate(rows, 1):
        require(row["i"] == index and row["mode"] == mode and
                row["sha256"] == report["web"]["sha256"], "웹 실행 대상")
        require(row["values"] == ["0", "0", "1", "2", "3"], "웹 본문")

        def check_names(names):
            require(row["values"] == names, "웹 접근성 이름")

        check_names(row["names"])
        expect_rejection(lambda: check_names(row["names"][:-1] + ["2"]), "웹 접근성 이름")


def verify_trace(lines, platform, width, height):
    pid = lines[0].split()[0]
    require(pid.isdecimal() and int(pid) > 0, "PID")
    u = min(width, height)//100
    bounds = f"{width//2 - 38*u} {height//2 - 20*u} {76*u} {40*u}"
    outside = 77 if platform == "android" else 87
    index = 0

    def take(message):
        nonlocal index
        expected = message if message.startswith(("accessibility ", "pixels ")) else pid + " " + message
        require(index < len(lines) and lines[index] == expected, "이벤트 순서와 값")
        index += 1

    def touch(frame, result, held=False):
        take(f"press {2 if result == 2 else 0} {frame}")
        if held:
            take("confirm 0 1 1")
        x = outside if result == 1 else width//2
        take(f"tap {result} {frame} {x}.00 {height//2}.00")

    def button(state, number):
        take(f"accessibility {state} button {number} {bounds}")

    for name, surface, frame, seq, value in FRAMES:
        if name == "resume":
            take("pause")
        if name in ("initial", "resume"):
            take("surface 0")
        if name not in ("outside", "finish"):
            take(f"frame {surface} {frame} {value+1} {value+1} 1 {seq} {value} {width} {height}")
        take(f"pixels {name} {surface} {frame} {value} controls=3")
        if name == "initial":
            take("accessibility pending hidden")
            touch(1, 2)
            take("confirm 2 1 2")
            touch(1, 2)
            touch(1, 2, held=True)
            button("zero", 0)
            take("confirm 2 1 1")
            touch(1, 1)
        elif name == "outside":
            touch(1, 0)
        elif name == "first":
            take("accessibility before-one hidden")
            take("confirm 2 1 1")
            touch(2, 2)
            take("confirm 0 1 2")
            button("one", 1)
            touch(2, 0)
        elif name == "second":
            take("confirm 0 1 3")
            button("two", 2)
        elif name == "resume":
            take("accessibility before-resume hidden")
            take("confirm 2 1 4")
            touch(4, 2)
            take("confirm 0 2 4")
            button("resumed", 2)
            if platform == "android":
                button("activate", 2)
                take("activate 4")
            touch(4, 0)
        elif name == "third":
            take("confirm 0 2 5")
            button("three", 3)
            touch(5, 1)
    require(lines[index:] == [platform + " ok"], "종료")


def verify_mobile(checker, prefix, platform):
    width, height = (1080, 2400) if platform == "android" else (1206, 2622)
    lines = (DATA / (prefix + ".txt")).read_text().splitlines()
    verify_trace(lines, platform, width, height)
    for marker in ("frame 2 4", "frame 1 2", "accessibility three"):
        changed = lines.copy()
        i = next(i for i, line in enumerate(lines) if marker in line)
        if marker == "frame 2 4":
            changed[i] = "0 " + lines[i].split(" ", 1)[1]
        elif marker == "frame 1 2":
            changed[i], changed[i+1] = lines[i+1], lines[i]
        else:
            changed[i] = changed[i].rsplit(" ", 1)[0] + " 1"
        expect_rejection(lambda: verify_trace(changed, platform, width, height), "이벤트 순서와 값")

    for name, surface, frame, _, value in FRAMES:
        path = DATA / (prefix + ("" if name == "third" else "-" + name) + ".png")

        def pixels(generation, number):
            return subprocess.run([checker, path, *map(str, [width, height, value, generation, number])],
                                  capture_output=True, timeout=10)

        result = pixels(surface, frame)
        require(result.returncode == 0, (path, result.stderr))
        if name == "resume":
            # 복귀 직전과 숫자가 같아도 세대·프레임이 다르다.
            for wrong in [(1, 3), (1, 4), (2, 3)]:
                rejected = pixels(*wrong)
                require(rejected.returncode == 1 and b"!=" in rejected.stderr, (path, wrong))
    print(prefix, "화면 7장과 입력·접근성 순서 일치", flush=True)


def main():
    with tempfile.TemporaryDirectory(prefix="spinon-replay-") as directory:
        temp = Path(directory)
        checker = temp / "check"
        env = os.environ.copy()
        env.pop("IPHONEOS_DEPLOYMENT_TARGET", None)
        subprocess.run(["xcrun", "--sdk", "macosx", "clang++", "-std=c++20", "-O2", HERE / "check.cc",
                        "-framework", "ImageIO", "-framework", "CoreFoundation", "-framework", "CoreGraphics",
                        "-o", checker], env=env, check=True, timeout=60)
        for key, mode in [("dev", "development"), ("prod", "production")]:
            subprocess.run(["node", HERE / "bundle.mjs", temp / key, mode], check=True, timeout=60)
            verify_scripts(temp / key, key, mode)
            for platform in ("android", "ios"):
                verify_mobile(checker, key + "-" + platform, platform)
        print("카운터 실행 자료 비교와 부정 대조 통과")


if __name__ == "__main__":
    main()
