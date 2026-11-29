// SPDX-FileCopyrightText: Copyright 2026 TatsunaKyo
// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <thread>
#if defined(__x86_64__) || defined(_M_X64) || defined(__i386__) || defined(_M_IX86)
#include <immintrin.h>
#endif

#ifdef _WIN32
extern "C" void compat_sleep_ns(std::uint64_t ns);
#endif

namespace SpartanFramePacing {
using Clock = std::chrono::steady_clock;

// Keep the phase through ordinary timer jitter. Re-basing every wake-up adds the
// timer's lateness to every frame and turns a 75 FPS limit into roughly 73 FPS.
// Genuine stalls start a fresh interval, so queued frames cannot catch up in bursts.
inline std::chrono::nanoseconds WakeTolerance(std::chrono::nanoseconds period) {
    return std::min(period / 8, std::chrono::nanoseconds{1'000'000});
}

inline Clock::time_point NextFlipDeadline(Clock::time_point previous,
                                          Clock::time_point submitted,
                                          std::chrono::nanoseconds period) {
    if (period.count() <= 0) return submitted;
    return (submitted - previous > WakeTolerance(period) ? submitted : previous) + period;
}

inline void SleepFor(std::chrono::nanoseconds remaining) {
    if (remaining.count() <= 0) return;
#ifdef _WIN32
    // Reuse the runtime's high-resolution waitable timer instead of a coarse CRT sleep.
    compat_sleep_ns(static_cast<std::uint64_t>(remaining.count()));
#else
    std::this_thread::sleep_for(remaining);
#endif
}

// Hybrid sleep + spin-wait: OS waitable timers on Windows can overshoot by 0.5-1.5 ms,
// which causes uneven 60 FPS frame pacing / missed DWM refreshes. Sleep until the final
// spin margin, then busy-wait with pause instructions for sub-10 us wakeup precision.
inline void SleepUntil(Clock::time_point deadline) {
    constexpr auto kSpinMargin = std::chrono::microseconds{1500};
    for (;;) {
        const auto now = Clock::now();
        if (now >= deadline) return;
        const auto remaining = std::chrono::duration_cast<std::chrono::nanoseconds>(deadline - now);
        if (remaining > kSpinMargin) {
            SleepFor(remaining - kSpinMargin);
        } else {
#if defined(__x86_64__) || defined(_M_X64) || defined(__i386__) || defined(_M_IX86)
            _mm_pause();
#else
            std::this_thread::yield();
#endif
        }
    }
}
} // namespace SpartanFramePacing
