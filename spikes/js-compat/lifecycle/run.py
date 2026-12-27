"""새로 부팅한 전용 시뮬레이터에서 타이머 전환 순서를 확인한다."""
import pathlib
import re
import subprocess
import sys
import time

platform, device, output = sys.argv[1:]
root = pathlib.Path(output)
package = "dev.spinon.j02"
ios = platform == "ios"
if platform not in ("ios", "android"):
    raise ValueError(platform)


def call(*args):
    result = subprocess.run(args, text=True, capture_output=True, timeout=40)
    if result.returncode:
        raise RuntimeError(result.stderr or result.stdout)
    return result.stdout.strip()


def adb(*args):
    return call("adb", "-s", device, *args)


def sim(action, *args):
    return call("xcrun", "simctl", action, device, *args)


def foreground():
    if ios:
        return sim("launch", package).split()[-1]
    adb("shell", "am", "start", "-W", "-n", package + "/.TimerActivity")
    return adb("shell", "pidof", package)


def read():
    if ios:
        if not log.is_file():
            return []
        return log.read_text().splitlines()
    text = adb("logcat", "-d", "-v", "raw", "--pid=" + pid, "-s", "SpinonTimer:I")
    return [pid + " " + line for line in text.splitlines() if not line.startswith("-----")]


def expect(message):
    expected.append(pid + " " + message)
    deadline = time.monotonic() + 12
    while True:
        lines = read()
        if lines == expected:
            print(lines[-1], flush=True)
            return
        if lines != expected[:len(lines)] or time.monotonic() >= deadline:
            raise RuntimeError((expected, lines))
        time.sleep(0.15)


if ios:
    if not re.fullmatch(r"[0-9A-Fa-f-]{36}", device):
        raise ValueError(device)
    if package in sim("listapps"):
        raise RuntimeError("기존 시험 앱이 있습니다")
    sim("install", root / "Timer.app")
else:
    if not re.fullmatch(r"emulator-\d+", device):
        raise ValueError(device)
    if adb("shell", "pm", "list", "packages", package):
        raise RuntimeError("기존 시험 앱이 있습니다")
    if "Success" not in adb("install", root / "Timer.apk"):
        raise RuntimeError("설치 실패")

try:
    expected = []
    if ios:
        log = pathlib.Path(sim("get_app_container", package, "data")) / "Documents/transitions.txt"
    pid = foreground()
    if not pid.isdecimal():
        raise RuntimeError(pid)
    expect("launch ready" if ios else "onResume ready")
    for count in range(1, 4):
        if ios:
            sim("launch", "com.apple.Preferences")
        else:
            adb("shell", "input", "keyevent", "KEYCODE_HOME")
        expect("background held" if ios else "onPause held")
        time.sleep(0.5)
        if foreground() != pid:
            raise RuntimeError("프로세스가 바뀌었습니다")
        expect(("foreground" if ios else "onResume") + " resumed-" + str(count) + " scheduler-ok")
    time.sleep(0.25)
    if read() != expected:
        raise RuntimeError("추가 콜백이 있습니다")
finally:
    if ios:
        sim("uninstall", package)
    else:
        adb("uninstall", package)
