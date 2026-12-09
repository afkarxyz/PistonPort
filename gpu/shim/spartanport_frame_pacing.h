// SPDX-FileCopyrightText: Copyright 2026 TatsunaKyo
// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <thread>
#if defined(__x86_64__) || defined(_M_X64) || defined(__i386__) || defined(_M_IX86)
#include <immintrin.h>
#endif

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#include <dwmapi.h>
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

// Gently pull `deadline` toward the nearest phase-locked grid point `phase_anchor + k * period`
// by at most `max_step` per frame so presentation lands cleanly inside the safe window before
// the target hardware VBlank without ever straddling a refresh boundary (e.g. 3-3-3-3 on 180 Hz
// instead of 4-2-4-2 judder).
inline Clock::time_point PhaseAdjust(Clock::time_point deadline,
                                     Clock::time_point phase_anchor,
                                     std::chrono::nanoseconds period,
                                     std::chrono::nanoseconds max_step = std::chrono::microseconds{500}) {
    const auto p = period.count();
    if (p <= 0 || max_step.count() <= 0) return deadline;
    auto rem = std::chrono::duration_cast<std::chrono::nanoseconds>(deadline - phase_anchor).count() % p;
    if (rem > p / 2) rem -= p;
    else if (rem < -p / 2) rem += p;
    const auto step = std::clamp(rem, -max_step.count(), max_step.count());
    return deadline - std::chrono::nanoseconds{step};
}

// Queries Windows DWM composition timing to lock integer-divisor frame limits (e.g. 60 FPS on
// 59.94/60/120/180/240 Hz displays) to the actual hardware display refresh period and VBlank phase.
struct DisplayVblankLock {
    bool active = false;
    std::chrono::nanoseconds period{0};
    Clock::time_point phase_anchor{};
    Clock::time_point last_query{};
    std::uint32_t last_limit = 0;

    void Refresh(std::uint32_t frame_limit, Clock::time_point now) {
        if (frame_limit == 0) {
            active = false;
            period = std::chrono::nanoseconds{0};
            last_limit = 0;
            return;
        }
        if (frame_limit == last_limit && last_query != Clock::time_point{} &&
            now - last_query < std::chrono::milliseconds{250}) {
            return;
        }
        last_limit = frame_limit;
        last_query = now;
        active = false;
        period = std::chrono::nanoseconds{0};
#ifdef _WIN32
        using DwmTimingFn = HRESULT(WINAPI*)(HWND, DWM_TIMING_INFO*);
        static const DwmTimingFn dwm_timing = []() -> DwmTimingFn {
            HMODULE mod = GetModuleHandleA("dwmapi.dll");
            if (!mod) mod = LoadLibraryA("dwmapi.dll");
            return mod ? reinterpret_cast<DwmTimingFn>(
                             GetProcAddress(mod, "DwmGetCompositionTimingInfo"))
                       : nullptr;
        }();
        if (!dwm_timing) return;
        LARGE_INTEGER freq{}, qpc_now{};
        if (!QueryPerformanceFrequency(&freq) || freq.QuadPart <= 0) return;
        DWM_TIMING_INFO info{};
        info.cbSize = sizeof(info);
        if (FAILED(dwm_timing(nullptr, &info)) || info.qpcRefreshPeriod == 0) return;
        QueryPerformanceCounter(&qpc_now);
        const auto steady_now = Clock::now();
        const double refresh_ns =
            static_cast<double>(info.qpcRefreshPeriod) * 1e9 / static_cast<double>(freq.QuadPart);
        if (refresh_ns < 2'000'000.0 || refresh_ns > 50'000'000.0) return;
        const double display_hz = 1e9 / refresh_ns;
        const double ratio = display_hz / static_cast<double>(frame_limit);
        const auto divisor = static_cast<std::int64_t>(std::llround(ratio));
        if (divisor < 1 || std::fabs(ratio - static_cast<double>(divisor)) > 0.02 * static_cast<double>(divisor)) {
            return;
        }
        const auto locked_ns =
            static_cast<std::int64_t>(std::llround(refresh_ns * static_cast<double>(divisor)));
        // Target ~1/3 of a display refresh (capped at 2 ms) before the hardware VBlank so
        // SwapThread's blit + vkQueuePresentKHR finishes comfortably inside the safe window.
        const auto lead_ns = std::min<std::int64_t>(
            static_cast<std::int64_t>(std::llround(refresh_ns / 3.0)), 2'000'000LL);
        const auto qpc_delta =
            static_cast<std::int64_t>(info.qpcVBlank) - static_cast<std::int64_t>(qpc_now.QuadPart);
        const auto vblank_offset_ns =
            static_cast<std::int64_t>(std::llround(static_cast<double>(qpc_delta) * 1e9 /
                                                   static_cast<double>(freq.QuadPart)));
        active = true;
        period = std::chrono::nanoseconds{locked_ns};
        phase_anchor = steady_now + std::chrono::nanoseconds{vblank_offset_ns - lead_ns};
#else
        (void)now;
#endif
    }
};
} // namespace SpartanFramePacing
