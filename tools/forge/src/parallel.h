// forge: tiny work-stealing-free parallel for. Results never depend on the thread count:
// every work item writes only its own output.
#pragma once
#include <atomic>
#include <thread>
#include <vector>

template <class F>
void parallelFor(int n, int threads, F&& f) {
    if (n <= 0) return;
    threads = std::max(1, std::min(threads, n));
    if (threads == 1) {
        for (int i = 0; i < n; i++) f(i);
        return;
    }
    std::atomic<int> next{0};
    std::vector<std::thread> pool;
    for (int t = 0; t < threads; t++)
        pool.emplace_back([&] {
            for (int i; (i = next.fetch_add(1)) < n;) f(i);
        });
    for (auto& th : pool) th.join();
}
