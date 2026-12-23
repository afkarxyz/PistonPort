// SPDX-License-Identifier: GPL-2.0-or-later
#include "spartanport_incomplete_frames.h"
#include <cassert>
#include <cstdio>

using namespace std::chrono_literals;
using SpartanIncompleteFrames::Clock;
using SpartanIncompleteFrames::Holder;

int main() {
    const auto start = Clock::time_point{} + 1h;
    {
        // A loading screen ends: missing draws as recorded on a first run (2026-12-23).
        Holder holder;
        auto now = start;
        const unsigned missing[] = {0, 501, 109, 20, 2, 0};
        const bool held[] = {false, true, true, true, false, false};
        for (unsigned i = 0; i < 6; ++i, now += 16ms) {
            assert(holder.Hold(missing[i], now) == held[i]);
        }
    }
    {
        // Single objects while driving never hold the picture.
        Holder holder;
        auto now = start;
        for (unsigned i = 0; i < 1000; ++i, now += 16ms) {
            assert(!holder.Hold(i % 8, now));
        }
    }
    {
        // Never longer than the limits, and shown until the scene is complete.
        Holder holder;
        auto now = start;
        unsigned held = 0;
        for (unsigned i = 0; i < 1000; ++i, now += 10ms) {
            held += holder.Hold(500, now);
        }
        assert(held == 100);
        assert(!holder.Hold(0, now));
        held = 0;
        for (unsigned i = 0; i < 1000; ++i, now += 10ms) {
            held += holder.Hold(20, now);
        }
        assert(held == 25);
    }
    {
        // The main menu on a slow processor: held while most of the scene is missing, not for its
        // last few draws.
        Holder holder;
        auto now = start;
        for (unsigned i = 0; i < 40; ++i, now += 10ms) {
            assert(holder.Hold(190 - i * 4, now));
        }
        assert(!holder.Hold(28, now));
        assert(!holder.Hold(13, now + 10ms));
    }
    {
        // Draws that never get their shaders: a few holds, then none.
        Holder holder;
        auto now = start;
        unsigned held = 0;
        for (unsigned i = 0; i < 1000; ++i, now += 5s) {
            held += holder.Hold(500, now);
            assert(!holder.Hold(500, now + 1100ms));
            assert(!holder.Hold(0, now + 1200ms));
        }
        assert(held == SpartanIncompleteFrames::MaxTimeouts);
    }
    {
        // A hold that ended well clears earlier timeouts.
        Holder holder;
        auto now = start;
        for (unsigned i = 0; i < 100; ++i, now += 10s) {
            assert(holder.Hold(500, now));
            assert(holder.Hold(500, now + 16ms));
            if (i % 2) {
                assert(!holder.Hold(500, now + 1100ms));
            }
            assert(!holder.Hold(0, now + 1200ms));
        }
    }
    std::puts("incomplete frames: ok");
}
