// SPDX-License-Identifier: GPL-2.0-or-later
// Small copies queued by one thread must be done when another thread has waited for copies: the
// GPU command thread submits work whose copies the draw recording thread queued. When they were
// not, the GPU drew from memory not yet copied (single black or garbled frames).
#include "common/thread.h"
#include "spartanport_copy.h"
#include <atomic>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <thread>

extern "C" std::uint64_t runtime_disabled_optimizations;
std::uint64_t runtime_disabled_optimizations = 0;

void Common::SetCurrentThreadName(const char*) {}

static std::atomic<unsigned> copied{0};

static SpartanCopy::Item CountedCopy() {
    return {.run = [](const SpartanCopy::Item&) { copied.fetch_add(1); },
            .context = nullptr,
            .source = 0,
            .destination = 0,
            .size = 64,
            .extra = 0};
}

/// Runs `wait` while a thread that queued `count` copies is alive and does nothing.
template <typename Wait>
static void QueuedElsewhere(unsigned count, Wait&& wait) {
    copied = 0;
    std::atomic<bool> queued{false}, leave{false};
    std::thread recorder([&] {
        for (unsigned i = 0; i < count; ++i) {
            SpartanCopy::QueueCopy(CountedCopy());
        }
        queued = true;
        while (!leave) {
            std::this_thread::yield();
        }
    });
    while (!queued) {
        std::this_thread::yield();
    }
    wait();
    const unsigned seen = copied;
    leave = true;
    recorder.join();
    if (seen != count) {
        std::printf("%u of %u copies done after the wait\n", seen, count);
    }
    assert(seen == count);
}

int main() {
    for (unsigned round = 0; round < 2000; ++round) {
        const unsigned count = 1 + round * 7 % 600; // below, at and above one batch
        QueuedElsewhere(count, [] { SpartanCopy::WaitAsync(); });
        QueuedElsewhere(count, [] {
            std::atomic<unsigned> seen{~0u};
            SpartanCopy::FlushBatches();
            SpartanCopy::AfterCopies([&] { seen = copied.load(); });
            while (seen == ~0u) {
                std::this_thread::yield();
            }
            copied = seen.load();
        });
    }
    // Two threads waiting at once: the one that finds the batches empty still waits.
    for (unsigned round = 0; round < 2000; ++round) {
        QueuedElsewhere(200, [] {
            std::thread other([] { SpartanCopy::WaitAsync(); });
            SpartanCopy::WaitAsync();
            const unsigned seen = copied;
            other.join();
            assert(seen == 200);
        });
    }
    std::puts("copy batches: ok");
}
