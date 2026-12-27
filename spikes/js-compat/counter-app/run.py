"""전용 가상 기기의 OS 입력과 화면 캡처만 사용한다. 확인 파일은 입력을 만들지 않는다."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

platform, device, build, output = sys.argv[1:]
ios = platform == "ios"
root, out = Path(build), Path(output)
package = "dev.spinon.counter"
out.mkdir()
sim = ["xcrun", "simctl"]
adb = ["adb", "-s", device]
if ios:
    sim += ["--set", os.environ["SPINON_SIM_DEVICE_SET"]]
    companion = [os.environ["IDB"], "--companion", os.environ["IDB_SOCKET"]]
if platform not in ("ios", "android") or not __debug__:
    raise ValueError(platform)


def call(*args):
    result = subprocess.run(args, text=True, capture_output=True, timeout=40)
    if result.returncode:
        raise RuntimeError(result.stderr or result.stdout)
    return result.stdout.strip()


def foreground():
    if ios:
        return call(*sim, "launch", device, package).split()[-1]
    call(*adb, "shell", "am", "start", "-W", "-n", package + "/.CounterActivity")
    return call(*adb, "shell", "pidof", package)


def trace():
    if ios:
        return (docs / "trace.txt").read_text().splitlines() if (docs / "trace.txt").exists() else []
    return call(*adb, "shell", f"run-as {package} sh -c 'if test -e files/trace.txt; then cat files/trace.txt; fi'").splitlines()


def expect(event, *expected):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        lines = trace()
        assert lines[:len(seen)] == seen, lines
        if len(lines) > len(seen):
            line = lines[len(seen)]
            print(line, flush=True)
            fields = line.split()
            prefix = [pid, event, *map(str, expected)]
            assert fields[:len(prefix)] == prefix, line
            seen.append(line)
            return fields[len(prefix):]
        time.sleep(0.12)
    raise TimeoutError((event, expected, lines))


def frame(surface, number, sequence, value):
    global width, height
    doc, render, node, seq, count, width, height = map(int, expect("frame", surface, number))
    assert seq == sequence and count == value
    if not initial:
        initial.extend([doc, render, node, width, height])
    assert [doc-value, render-value, node, width, height] == initial, initial


def capture(surface, number, value, name):
    path = out / (name + ".png")
    check = [root / "check", path, str(width), str(height)]
    deadline = time.monotonic() + 12
    while True:
        if ios:
            call(*sim, "io", device, "screenshot", "--type=png", path)
        else:
            path.write_bytes(subprocess.check_output([*adb, "exec-out", "screencap", "-p"], timeout=20))
        result = subprocess.run([*check, str(value), str(surface), str(number)], capture_output=True)
        if result.returncode == 0:
            break
        if time.monotonic() > deadline:
            raise RuntimeError((path, width, height, result.returncode, result.stderr))
        time.sleep(0.15)
    # 같은 PNG에서 잘못된 숫자·세대·프레임이 각각 거부되는지 확인한다.
    for wrong in [((value+1)%4, surface, number), (value, surface+1, number), (value, surface, number+1)]:
        result = subprocess.run([*check, *map(str, wrong)], capture_output=True)
        assert result.returncode == 1 and b"!=" in result.stderr
    print("pixels", name, surface, number, value, "controls=3")
    observed.add((surface, number))


def accessibility(name, value, activate=False):
    # 화면과 별도로 OS 트리를 읽는다. 표시 직후 비동기 등록만 잠시 기다린다.
    deadline = time.monotonic() + 6
    while True:
        if ios:
            raw = call(*companion, "ui", "describe-all", "--json")
            tree = json.loads(raw)
            assert tree and tree[0]["role"] == "AXApplication"
            assert tree[0]["AXLabel"] == "스피논 카운터 시험"
            buttons = [n for n in tree if n["role"] == "AXButton"]
            if len(buttons) == 1:
                button = buttons[0]
                rect = [round(button["frame"][key]*scale) for key in ("x", "y", "width", "height")]
                label = button["AXLabel"]
                assert button["enabled"]
            count = len(buttons)
        else:
            flags = ["-e", "activate", str(value)] if activate else []
            raw = call(*adb, "shell", "am", "instrument", "-w", "-r", *flags, package+".inspect/.Inspector")
            match = re.search(r"tree=buttons (\d+)(.*)", raw)
            assert match and "INSTRUMENTATION_CODE: 0" in raw, raw
            count = int(match[1])
            if count == 1:
                fields = match[2].split()
                label, rect = fields[0], list(map(int, fields[1:5]))
                assert fields[5:] == ["true", "true"] + (["action=true"] if activate else []), raw
        (out / (name+".txt")).write_text(raw+"\n")
        if count or value is None or time.monotonic() >= deadline or activate:
            break
        time.sleep(0.15)
    if value is None:
        assert count == 0, raw
        print("accessibility", name, "hidden")
        return
    assert count == 1 and label == str(value), raw
    u = min(width, height)//100
    expected = [width//2 - 38*u, height//2 - 20*u, 76*u, 40*u]
    assert all(abs(a-b) <= int(ios) for a, b in zip(rect, expected)), (raw, expected)
    print("accessibility", name, "button", label, *rect)


def proof(surface, number, status=0):
    if not status:
        assert (surface, number) in observed
    body = f"{surface} {number}"
    if ios:
        tmp = docs / "proof.tmp"
        tmp.write_text(body)
        tmp.replace(docs / "proof")
    else:
        call(*adb, "shell", f"run-as {package} sh -c 'echo {body} > files/tmp && mv files/tmp files/proof'")
    assert not expect("confirm", status, surface, number)


def touch(number, status, outside=False):
    x, y = width//2, height//2
    if outside:
        x = width//14
    if ios:
        call(*companion, "ui", "tap", str(round(x/scale)), str(round(y/scale)))
    else:
        call(*adb, "shell", "input", "tap", str(x), str(y))
    assert not expect("press", 2 if status == 2 else 0, number)
    px, py = map(float, expect("tap", status, number))
    assert abs(px-x) <= 3 and abs(py-y) <= 3, (px, py, x, y)


def hold_until_confirmed(surface, number):
    # 화면 확인이 누르기와 떼기 사이에 끼어도 클릭으로 승격하지 않는다.
    x, y = width//2, height//2
    if ios:
        command = [*companion, "ui", "tap", "--duration", "2", str(round(x/scale)), str(round(y/scale))]
    else:
        command = [*adb, "shell", "input", "swipe", str(x), str(y), str(x), str(y), "2000"]
    with subprocess.Popen(command) as held:
        assert not expect("press", 2, number)
        proof(surface, number)
        assert held.wait(timeout=8) == 0
    px, py = map(float, expect("tap", 2, number))
    assert abs(px-x) <= 3 and abs(py-y) <= 3


if ios:
    assert re.fullmatch(r"[0-9A-Fa-f-]{36}", device)
    info = call(*companion, "describe")
    assert device in info and "SIMULATOR" in info, info
    scale = float(re.search(r"density=([0-9.]+)", info)[1])
    assert package not in call(*sim, "listapps", device)
    call(*sim, "install", device, root / "Counter.app")
else:
    assert re.fullmatch(r"emulator-\d+", device)
    assert call(*adb, "shell", "getprop", "ro.kernel.qemu") == "1"
    assert not call(*adb, "shell", "pm", "list", "packages", package)
    assert "Success" in call(*adb, "install", root / "Counter.apk")

installed_inspector = False
try:
    if not ios:
        assert "Success" in call(*adb, "install", root / "Inspector.apk")
        installed_inspector = True
    if ios:
        docs = Path(call(*sim, "get_app_container", device, package, "data")) / "Documents"
    seen, observed, initial = [], set(), []
    pid = foreground()
    assert pid.isdecimal(), pid
    expect("surface", 0)
    frame(1, 1, 0, 0)
    capture(1, 1, 0, "initial")
    accessibility("pending", None)
    touch(1, 2)
    proof(1, 2, 2)
    touch(1, 2)
    hold_until_confirmed(1, 1)
    accessibility("zero", 0)
    proof(1, 1, 2)
    touch(1, 1, outside=True)
    capture(1, 1, 0, "outside")
    touch(1, 0)
    # 바깥 탭도 등록부에서 순번 하나를 쓴다.
    frame(1, 2, 2, 1)
    capture(1, 2, 1, "first")
    accessibility("before-one", None)
    proof(1, 1, 2)
    touch(2, 2)
    proof(1, 2)
    accessibility("one", 1)
    touch(2, 0)
    frame(1, 3, 3, 2)
    capture(1, 3, 2, "second")
    proof(1, 3)
    accessibility("two", 2)
    if ios:
        call(*sim, "launch", device, "com.apple.Preferences")
    else:
        call(*adb, "shell", "input", "keyevent", "KEYCODE_HOME")
    expect("pause")
    time.sleep(0.7)
    assert foreground() == pid
    expect("surface", 0)
    frame(2, 4, 0, 2)
    capture(2, 4, 2, "resume")
    accessibility("before-resume", None)
    proof(1, 4, 2)
    touch(4, 2)
    proof(2, 4)
    accessibility("resumed", 2)
    if not ios and os.environ.get("SPINON_ANDROID_ACCESSIBILITY_CLICK") == "1":
        accessibility("activate", 2, activate=True)
        expect("activate", 4)
        expect("press", 0, 4)
        assert list(map(float, expect("tap", 0, 4))) == [width//2, height//2]
    else:
        touch(4, 0)
    frame(2, 5, 4, 3)
    capture(2, 5, 3, "third")
    proof(2, 5)
    accessibility("three", 3)
    touch(5, 1, outside=True)
    capture(2, 5, 3, "finish")
    assert trace() == seen
    print(platform, "ok")
finally:
    if ios:
        call(*sim, "uninstall", device, package)
    else:
        try:
            if installed_inspector:
                call(*adb, "uninstall", package+".inspect")
        finally:
            call(*adb, "uninstall", package)
