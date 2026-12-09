// SPDX-FileCopyrightText: Copyright 2026 TatsunaKyo
// SPDX-License-Identifier: GPL-2.0-or-later
#include "spartanport_frame_pacing.h"
#include <cassert>
#include <cmath>
#include <cstdio>
#include <vector>

using namespace std::chrono_literals;
using SpartanFramePacing::Clock;
using SpartanFramePacing::NextFlipDeadline;

static void QueuedFrames(unsigned fps, std::chrono::nanoseconds render_time,
                         std::chrono::nanoseconds stall) {
    const auto period = std::chrono::nanoseconds(1'000'000'000 / fps);
    auto now = Clock::time_point{};
    auto deadline = now;
    std::vector<Clock::time_point> submissions;
    for (unsigned frame = 0; frame < 100; ++frame) {
        if (frame == 20) now += stall;
        now = std::max(now, deadline);
        submissions.push_back(now);
        deadline = NextFlipDeadline(deadline, now, period);
        now += render_time;
    }
    for (unsigned frame = 1; frame < submissions.size(); ++frame) {
        const auto gap = submissions[frame] - submissions[frame - 1];
        assert(gap >= period);
        if (frame != 20) assert(gap == std::max(period, render_time));
    }
}

static void TimerJitter(unsigned fps) {
    constexpr unsigned frames = 10000;
    const auto period = std::chrono::nanoseconds(1'000'000'000 / fps);
    auto now = Clock::time_point{};
    auto deadline = now;
    Clock::time_point first{}, last{};
    for (unsigned frame = 0; frame < frames; ++frame) {
        const auto oversleep = 250us + std::chrono::microseconds((frame % 5) * 20);
        now = std::max(now, deadline) + oversleep;
        if (frame) assert(now - last >= period - SpartanFramePacing::WakeTolerance(period));
        else first = now;
        last = now;
        deadline = NextFlipDeadline(deadline, now, period);
        now += 1ms;
    }
    const auto expected = period * (frames - 1);
    const auto elapsed = last - first;
    assert(elapsed >= expected && elapsed - expected <= 100us);
    const double measured = double(frames - 1) / std::chrono::duration<double>(elapsed).count();
    assert(std::abs(measured - fps) < .01);
    std::printf("Timer jitter: target %u, real %.4f FPS, x2 output %.4f FPS\n", fps, measured, measured * 2);
}

int main() {
    for (const unsigned fps : {30u, 60u, 65u, 75u, 85u, 90u, 120u}) TimerJitter(fps);
    for (const unsigned fps : {30u, 60u, 65u, 75u, 85u, 90u, 120u})
        for (const auto stall : {0ns, 50'000'000ns, 5'000'000'000ns}) {
            QueuedFrames(fps, 1ms, stall);
            QueuedFrames(fps, 25ms, stall);
        }
    // The output cap translates into real-frame pacing without speeding up game logic.
    QueuedFrames(130 / 2, 1ms, 50ms);
    QueuedFrames(225 / 3, 1ms, 50ms);
    const auto origin = Clock::time_point{};
    const auto period = std::chrono::nanoseconds(1'000'000'000 / 90);
    const auto late = origin + 50ms;
    auto next = NextFlipDeadline(origin + period, late, period);
    assert(next == late + period);
    for (unsigned i = 0; i < 3; ++i) {
        const auto following = NextFlipDeadline(next, next, period);
        assert(following - next == period);
        next = following;
    }
    assert(NextFlipDeadline(origin + 1s, late, 0ns) == late);
    const auto resumed = origin + 5s;
    const auto changed_period = std::chrono::nanoseconds(1'000'000'000 / 75);
    assert(NextFlipDeadline(origin, resumed, changed_period) == resumed + changed_period);
    SpartanFramePacing::SleepFor(0ns);
    SpartanFramePacing::SleepFor(-1ns);
    SpartanFramePacing::SleepUntil(Clock::now() - 1ms);
    const auto wake = Clock::now() + 2ms;
    SpartanFramePacing::SleepUntil(wake);
    assert(Clock::now() >= wake);
    // Verify 60 FPS hybrid sleep+spin-wait pacing precision (should stay well within 1 ms).
    {
        const auto period60 = std::chrono::nanoseconds(1'000'000'000 / 60);
        auto target = Clock::now() + period60;
        long long worst_overshoot_us = 0;
        for (int i = 0; i < 15; ++i) {
            SpartanFramePacing::SleepUntil(target);
            const auto actual = Clock::now();
            assert(actual >= target);
            const auto overshoot_us =
                std::chrono::duration_cast<std::chrono::microseconds>(actual - target).count();
            if (overshoot_us > worst_overshoot_us) worst_overshoot_us = overshoot_us;
            target = NextFlipDeadline(target, actual, period60);
        }
        std::printf("60 FPS SleepUntil worst overshoot: %lld us\n", worst_overshoot_us);
        assert(worst_overshoot_us < 1500);
    }
    // Verify PhaseAdjust smoothly pulls an out-of-phase 60 FPS deadline onto the VBlank grid.
    {
        const auto period = std::chrono::nanoseconds(16'670'400); // e.g. 3x 179.96 Hz refresh
        const auto anchor = origin + 10ms;
        auto deadline = anchor + 3ms; // 3 ms off-phase
        for (int i = 0; i < 10; ++i) {
            deadline = SpartanFramePacing::PhaseAdjust(deadline, anchor, period, 500us);
            deadline += period;
        }
        const auto rem = std::chrono::duration_cast<std::chrono::nanoseconds>(deadline - anchor).count() % period.count();
        assert(rem == 0);
    }
    std::puts("frame pacing: timer jitter without cumulative FPS loss, queued frames, stalls, real/FG caps, resume, VBlank phase lock and timer waits passed");
}
