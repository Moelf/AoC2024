#pragma once

#include <chrono>
#include <utility>
#include <iostream>

// Primary template for non-void functions
template<typename T>
struct BenchmarkResult {
    T value;
    std::chrono::microseconds duration;
    
    // Allow implicit conversion to the return type
    operator T() const { return value; }
};

template<>
struct BenchmarkResult<void> {
    std::chrono::microseconds duration;
};

namespace detail {
    // Helper to execute and benchmark functions with return values
    template<typename Func>
    auto benchmark_impl(Func&& func) 
        -> std::enable_if_t<!std::is_void_v<decltype(func())>, 
                           BenchmarkResult<decltype(func())>> 
    {
        auto start = std::chrono::high_resolution_clock::now();
        auto result = func();
        auto end = std::chrono::high_resolution_clock::now();
        auto duration = std::chrono::duration_cast<std::chrono::microseconds>(end - start);
        return BenchmarkResult<decltype(result)>{std::forward<decltype(result)>(result), duration};
    }

    // Helper to execute and benchmark void functions
    template<typename Func>
    auto benchmark_impl(Func&& func)
        -> std::enable_if_t<std::is_void_v<decltype(func())>, 
                           BenchmarkResult<void>>
    {
        auto start = std::chrono::high_resolution_clock::now();
        func();
        auto end = std::chrono::high_resolution_clock::now();
        auto duration = std::chrono::duration_cast<std::chrono::microseconds>(end - start);
        return BenchmarkResult<void>{duration};;
    }
}

// Main benchmarking macro
#define BENCHMARK(func) \
    detail::benchmark_impl([&]() -> decltype(auto) { return func; })

// Helper macro to print benchmark results
#define BENCHMARK_PRINT_VOID(func) \
    [&]() { \
        auto result = BENCHMARK(func); \
        std::cout << "Function took " << result.duration.count() << " microseconds\n"; \
    }()

#define BENCHMARK_PRINT(func) \
    [&]() { \
        auto result = BENCHMARK(func); \
        std::cout << "Function took " << result.duration.count() << " microseconds\n"; \
        return result.value; \
    }()
