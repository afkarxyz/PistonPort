// SPDX-License-Identifier: GPL-2.0-or-later
// spartanport: the full-screen fade of Cars 3 (CUSA07027), drawn over the finished picture when a
// car is put back on the track. Pixel shader 6aaca685, 32 bytes of constants:
//
//   [0..3] colour    [4] progress, 0 to 1    [6] softness of the edge, 0.1    [7] 0
//   [5]    -1: the whole screen fades; 0 and up: the colour wipes in from that angle
//
// On the first frame (progress 0) the game sometimes has not set the angle yet and writes 0. The
// shader then draws a wipe whose edge is in the middle of the screen: the upper half is black for
// one frame. Without progress nothing should be covered, which is what a fade draws.

#pragma once

#include <cstdint>

namespace SpartanScreenFade {

inline constexpr std::uint64_t Shader = 0x6aaca685ull;
inline constexpr std::uint32_t ConstantWords = 8;
inline constexpr std::uint32_t ConstantBytes = ConstantWords * 4;

/// Whether a stage's buffer is the fade's constants.
inline bool IsFade(std::uint64_t pgm_hash, std::uint32_t buffer_index, std::uint64_t size) {
    return pgm_hash == Shader && buffer_index == 0 && size == ConstantBytes;
}

/// Turns a wipe without progress into a fade. False when nothing had to change.
inline bool Correct(float* constants) {
    if (constants[4] != 0.0f || !(constants[5] >= 0.0f)) {
        return false;
    }
    constants[5] = -1.0f;
    return true;
}

} // namespace SpartanScreenFade
