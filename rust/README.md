# Silo Rust multi-threading performance test

## Description of the performance test

`unsafe` is not used.

## Build

You need either Cargo or Rustup. The Debian package names are ***cargo*** and ***rustup***.  
Build with the following command:

`$ cargo build --release`

The resulting executable is `target/release/silo`.

## Running the reference test

`silo` must be run from the top directory of the silo project. There is only one command-line parameter, specifying the implementation type:

| Implementation | Queue type | Non-blocking |
|---|---|---|
| `concurrent_bounded` | [concurrent_queue bounded](https://docs.rs/concurrent-queue/latest/concurrent_queue/struct.ConcurrentQueue.html#method.bounded) | mostly (wrapped by `blown_queue`) |
| `concurrent_unbounded` | [concurrent_queue unbounded](https://docs.rs/concurrent-queue/latest/concurrent_queue/struct.ConcurrentQueue.html#method.unbounded) | mostly (wrapped by `blown_queue`) |
| `crossbeam_array` | [crossbeam_queue ArrayQueue](https://docs.rs/crossbeam-queue/latest/crossbeam_queue/struct.ArrayQueue.html) | mostly (wrapped by `blown_queue`) |
| `crossbeam_seg` | [crossbeam_queue SegQueue](https://docs.rs/crossbeam-queue/latest/crossbeam_queue/struct.SegQueue.html) | mostly (wrapped by `blown_queue`) |
| `async_mpmc` | [std::sync::mpmc::channel](https://doc.rust-lang.org/std/sync/mpmc/fn.channel.html) | mostly (wrapped by `blown_queue`) |
| `textbook` | a simple blocking bounded queue using only the standard Rust library (VecDeque, Mutex and Condvar) | no |
| `textbook_pl` | like `textbook` but with Mutex and Condvar from [parking_lot](https://crates.io/crates/parking_lot) | no |
| `sync_mpmc` | [std::sync::mpmc::sync_channel](https://doc.rust-lang.org/std/sync/mpmc/fn.sync_channel.html) | no |
| `syncless` | queueless, with no synchronization overhead | yes |
| `serial` | single-threaded | N/A |

## Test results

### Test results per implementation

| Implementation / CPU (hardware parallelism) | Allwinner A64 (4) | Broadcom BCM2711 (4) | Intel Core i5-4210M (4) | Intel Core i5-10210U (8) | AMD Ryzen 6800U (16) | AMD Ryzen 7735HS (16) |
|---|---|---|---|---|---|---|
| `concurrent_bounded` (% of `syncless`) | 204 (86%) | 531 (80%) | 661 (79%) | 1040 (89%) | 2275 (62%) | 2518 (58%) |
| `concurrent_unbounded` (% of `syncless`) | 204 (86%) | 544 (82%) | 653 (78%) | 1034 (88%) | 2180 (60%) | 2414 (56%) |
| `crossbeam_array` (% of `syncless`) | 205 (87%) | 523 (79%) | 665 (80%) | 1045 (89%) | 2293 (63%) | 2557 (59%) |
| `crossbeam_seg` (% of `syncless`) | 200 (85%) | 521 (78%) | 656 (79%) | 1047 (89%) | 2061 (56%) | 2497 (58%) |
| `async_mpmc` (% of `syncless`) | 203 (86%) | 520 (78%) | 655 (79%) | 1037 (88%) | 2298 (63%) | 2543 (59%) |
| `textbook` (% of `syncless`) | 187 (79%) | 180 (27%) | 357 (43%) | 455 (39%) | 419 (11%) | 520 (12%) |
| `textbook_pl` (% of `syncless`) | 207 (88%) | 524 (79%) | 692 (83%) | 1009 (86%) | 2192 (60%) | 2412 (56%) |
| `sync_mpmc` (% of `syncless`) | 203 (86%) | 515 (77%) | 662 (79%) | 1000 (85%) | 1497 (41%) | 1560 (36%) |
| `syncless` (% of `syncless`) | 235 (100%) | 661 (100%) | 829 (100%) | 1166 (100%) | 3624 (100%) | 4289 (100%) |
| `serial` (% of `syncless`) | 59 (25%) | 170 (25%) | 317 (38%) | 284 (24%) | 386 (10%) | 466 (10%) |

- `crossbeam_array` is the winner among the queues.
- The thread scheduler is very fair. Thus the syncless implementation is close to perfect. The most privileged thread finishes its job at more than 99% of the total job done.
- Do not use Rust if you expect high contention on mutexes and conditions. Rust has its own implementation of synchronization primitives that perform very badly under high contention. The underlying cause is that Condvar does not implement wait morphing, i.e. notifying a condition leads to a ["hurry up and wait"](https://en.cppreference.com/w/cpp/thread/condition_variable/notify_one) situation. Up until version 1.61 (inclusive) Rust used the pthreads library - the latter implements wait morphing and performs much better under high contention (similar to C++). But the pthreads-backed implementation of Condvar seems to be gone for good.

### Test results per compiler backend

| Implementation (backend) / CPU (hardware parallelism) | Intel Core i5-4210M (4) | Intel Core i5-10210U (8) | AMD Ryzen 6800U (16) | AMD Ryzen 7735HS (16) |
|---|---|---|---|---|
| syncless (default) | 829 | 1166 | 3624 | 4289 |
| syncless (GCC) | 563 | 999 | 2630 | 3179 |
| syncless (GCC/Default) | 67% | 85% | 72% | 74% |
||
| best_non_blocking (default) | 665 | 1047 | 2298 | 2557 |
| best_non_blocking (GCC) | 494 | 799 | 1984 | 2181 |
| best_non_blocking (GCC/Default) | 74% | 76% | 86% | 85% |
||
| textbook (default) | 357 | 455 | 419 | 520 |
| textbook (GCC) | 287 | 369 | 374 | 420 |
| textbook (GCC/Default) | 80% | 81% | 89% | 80% |
||
| serial (default) | 317 | 284 | 386 | 466 |
| serial (GCC) | 248 | 214 | 310 | 368 |
| serial (GCC/Default) | 78% | 75% | 80% | 78% |

- The default backend is LLVM - the same as used by Clang.
- The GCC backend is experimental and not officially supported.
- LLVM-generated code is noticeably more performant than GCC-generated code - exactly the opposite of the C++ case.
