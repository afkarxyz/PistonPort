// SPDX-License-Identifier: GPL-2.0-or-later
#include "spartanport_screen_fade.h"
#include <cassert>
#include <cstdio>

int main() {
    using namespace SpartanScreenFade;
    assert(IsFade(Shader, 0, 32) && !IsFade(Shader, 1, 32) && !IsFade(Shader, 0, 80) && !IsFade(1, 0, 32));

    // As recorded in Heartland Countryside Dash (2026-12-23): the first frame without an angle.
    float first[8] = {0, 0, 0, 0, 0, 0, 0.1f, 0};
    assert(Correct(first));
    assert(first[4] == 0.0f && first[5] == -1.0f && first[6] == 0.1f);
    assert(!Correct(first));

    // Fades and wipes in progress stay as the game wrote them.
    float fade[8] = {0, 0, 0, 0, 0.064f, -1, 0.1f, 0};
    float wipe[8] = {0, 0, 0, 0, 0.5f, 1.57f, 0.1f, 0};
    assert(!Correct(fade) && fade[5] == -1.0f);
    assert(!Correct(wipe) && wipe[5] == 1.57f);
    std::puts("screen fade: ok");
}
