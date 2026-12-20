import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

test('C12.5 iOS에서 교체된 환경과 폐기된 표본만 구분해 처리한다', {
  skip: process.platform !== 'darwin',
}, () => {
  const source = readFileSync(new URL('../../platforms/ios/Sources/C0410RuntimeGpuDemo.swift', import.meta.url), 'utf8');
  function section(start, end, from = 0) {
    const a = source.indexOf(start, from);
    const b = source.indexOf(end, a);
    assert.ok(a >= from && b > a, start);
    return source.slice(a, b);
  }
  // 실제 Swift 분기와 상태 필드를 실행한다. 시뮬레이터에서 따로 확인하는 GPU 호출은 생략한다.
  const environment = section('        if c125StickyFixtureRequested && report?.hasPrefix("status=-12 ")', '#endif',
    source.indexOf('    private func applyLatestEnvironment()'));
  const current = section('    private func isCurrentPresentation(', '    private func retryRendererCreation(');
  const state = section('    private var c125MetalPixelRequestIssued', '#endif');
  const retry = section('    private func handleC125SupersededReadback(', '    private func requestC125StickyMetalPixelReadback(');
  const script = `
import Foundation
import CoreGraphics
enum C0410LatestTaskLaneError: Error { case operationFailed(String) }
final class Check {
    let presentationUpdateLock = NSLock()
    let stateLock = NSLock()
    var closing = false
    var surfaceGeneration: UInt64 = 1
    var presentationSequence: UInt64 = 10
    var c125StickyFixtureRequested = true
    var events: [String] = []
    func log(_ value: String) { events.append(value) }
${state}
${current}
${retry}
    func submit(_ report: String?, _ generation: UInt64, _ sequence: UInt64) {
${environment}
        log("forward")
    }
    func run() throws {
        submit("status=-12 replaced", 1, 8)
        submit("status=-12 replaced", 0, 10)
        precondition(events.count == 2 && events.allSatisfy { $0.hasPrefix("SPINON_C125_ENVIRONMENT_SUPERSEDED ") })
        events.removeAll()
        submit("status=-12 current", 1, 10)
        submit("status=-120 other", 1, 8)
        submit("status=-1 error", 1, 8)
        submit(nil, 1, 8)
        submit("status=0 ok", 1, 10)
        c125StickyFixtureRequested = false
        submit("status=-12 replaced", 1, 8)
        precondition(events == Array(repeating: "forward", count: 6))
        c125MetalPixelRequestIssued = true
        c125MetalPixelRequestGeneration = 1
        c125MetalPixelRequestPresentationSequence = 10
        c125MetalPixelRequestDrawableSize = CGSize(width: 1080, height: 780)
        c125MetalPixelRequestFormat = "Bgra8Unorm"
        try handleC125SupersededReadback(result: "status=-12 pending", generation: 1)
        precondition(c125MetalPixelRequestIssued && c125MetalPixelRequestPresentationSequence == 10)
        let discarded = "status=-12 readback=discarded stale"
        try handleC125SupersededReadback(result: discarded, generation: 1)
        precondition(!c125MetalPixelRequestIssued && c125MetalPixelRequestPresentationSequence == nil)
        precondition(c125MetalPixelRequestGeneration == nil && c125MetalPixelRequestDrawableSize == .zero)
        precondition(c125MetalPixelRequestFormat.isEmpty && !c125MetalPixelReadbackFinished)
        c125MetalPixelRequestIssued = true
        c125MetalPixelRequestGeneration = 1
        try handleC125SupersededReadback(result: "status=-12 pending", generation: 1)
        do {
            try handleC125SupersededReadback(result: discarded, generation: 1)
            fatalError("연속 취소가 한도를 넘었습니다")
        } catch { precondition(c125MetalPixelReadbackFinished && c125MetalPixelRetryCount == 3) }
        c125MetalPixelRetryCount = 0
        c125MetalPixelReadbackFinished = false
        do {
            try handleC125SupersededReadback(result: discarded, generation: 2)
            fatalError("표면 세대 교체를 놓쳤습니다")
        } catch { precondition(c125MetalPixelReadbackFinished && c125MetalPixelRetryCount == 0) }
    }
}
try Check().run()
print("C12.5 OK")
`;
  const run = spawnSync('xcrun', ['swift', '-'], { input: script, encoding: 'utf8', timeout: 60000 });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.stdout.trim(), 'C12.5 OK');
});
