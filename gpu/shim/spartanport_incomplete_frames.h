// SPDX-License-Identifier: GPL-2.0-or-later
// Draws whose shaders are still compiling are left out of the frame. After a loading screen or a
// camera cut that can be most of the scene: black scenery, a car without its body. Such frames are
// not shown: the picture before them stays for the few frames the compiler needs. The game and the
// compiler threads keep running, so nothing waits.
#pragma once

#include <chrono>
#include <cstdint>

namespace SpartanIncompleteFrames {
using Clock = std::chrono::steady_clock;

/// A frame missing this many draws is not shown. Fewer is a small object appearing a moment late,
/// which nobody sees; a held picture would be the bigger disturbance.
constexpr std::uint32_t StartMissing = 8;
/// Frames are shown again once fewer than this many draws are missing.
constexpr std::uint32_t KeepMissing = 3;
/// The longest a picture is held.
constexpr auto Longest = std::chrono::milliseconds{250};
/// With this many draws still missing the scene is mostly black: entering the main menu or a race on
/// a slow processor. The picture is held longer then; it is usually a loading screen.
constexpr std::uint32_t ManyMissing = 32;
constexpr auto LongestMany = std::chrono::milliseconds{1000};
/// Holds in a row that ran into these limits before holding stops: draws that never get their shaders
/// must not freeze the picture again and again.
constexpr std::uint32_t MaxTimeouts = 3;

class Holder {
public:
    /// Every finished frame, in order: true when it should not be shown.
    bool Hold(std::uint32_t missing, Clock::time_point now) {
        if (missing < (state == State::Showing ? StartMissing : KeepMissing)) {
            if (state == State::Holding) {
                timeouts = 0;
            }
            state = State::Showing;
            return false;
        }
        if (state == State::Showing) {
            if (timeouts >= MaxTimeouts) {
                return false;
            }
            state = State::Holding;
            since = now;
        } else if (state == State::Holding &&
                   now - since >= (missing >= ManyMissing ? LongestMany : Longest)) {
            state = State::GaveUp;
            ++timeouts;
        }
        return state == State::Holding;
    }

private:
    /// GaveUp: held too long, shown as it is until the scene is complete.
    enum class State { Showing, Holding, GaveUp };
    State state = State::Showing;
    Clock::time_point since{};
    std::uint32_t timeouts = 0;
};

} // namespace SpartanIncompleteFrames
