# Silo C++ performance test

## Build

These instructions have been tested on Debian GNU/Linux but they should be applicable with minor modifications on any modern UNIX OS.

1. Install a C++ compiler. Both GCC and Clang C++ compilers work. The package names are ***g++*** and ***clang***, respectively.

2. Install [autoconf](https://www.gnu.org/software/autoconf/) and [automake](https://www.gnu.org/software/automake/). The package names are ***autoconf*** and ***automake***, respectively.

3. Install the [autoconf archive](https://www.gnu.org/software/autoconf-archive/). The package name is ***autoconf-archive***. In case you need to install it manually, make sure to put the macros in the directory printed by the command `aclocal --print-ac-dir`.

4. Install [Boost](https://www.boost.org/). The package name is ***libboost-all-dev***.

5. Install [oneAPI Threading Building Blocks](https://uxlfoundation.github.io/oneTBB/). The package name is ***libtbb-dev***.

6. Build and install [BlownQueue](https://github.com/gbrdead/blown_queue) for C++:

`$ git clone https://github.com/gbrdead/blown_queue`  
`$ cd blown_queue`  
`# ./.github/workflows/install_queues.sh /usr/local`  
`$ cd c++`  
`$ autoreconf -s -i`  
`$ ./configure`  
`$ make`  
`# make install`  

7. Build `silo` itself:

`$ cd silo/c++`  
`$ autoreconf -s -i`  
`$ CXXFLAGS="-O3" ./configure`  
`$ make`  

The resulting executable is named `silo`.

## Running the reference test

`silo` must be run from the top directory of the silo project. There is only one command-line parameter, specifying the implementation type:

| Implementation | Queue type | Non-blocking |
|---|---|---|
| `atomic` | [atomic_queue](https://max0x7ba.github.io/atomic_queue/) | mostly (wrapped by `blown_queue`) |
| `concurrent` | [moodycamel::ConcurrentQueue](https://github.com/cameron314/concurrentqueue) | mostly (wrapped by `blown_queue`) |
| `lockfree` | [Boost lock-free queue](https://www.boost.org/doc/libs/release/doc/html/doxygen/classboost_1_1lockfree_1_1queue.html) | mostly (wrapped by `blown_queue`) |
| `michael_scott` | [xenium michael_scott_queue](https://mpoeter.github.io/xenium/classxenium_1_1michael__scott__queue.html) | mostly (wrapped by `blown_queue`) |
| `ramalhete` | [xenium ramalhete_queue](https://mpoeter.github.io/xenium/classxenium_1_1ramalhete__queue.html) | mostly (wrapped by `blown_queue`) |
| `vyukov` | [xenium vyukov_bounded_queue](https://mpoeter.github.io/xenium/structxenium_1_1vyukov__bounded__queue.html) | mostly (wrapped by `blown_queue`) |
| `kirsch_1fifo` | [xenium kirsch_kfifo_queue](https://mpoeter.github.io/xenium/classxenium_1_1kirsch__kfifo__queue.html) with k=1 | mostly (wrapped by `blown_queue`) |
| `kirsch_bounded_1fifo` | [xenium kirsch_bounded_kfifo_queue](https://mpoeter.github.io/xenium/classxenium_1_1kirsch__bounded__kfifo__queue.html) with k=1 | mostly (wrapped by `blown_queue`) |
| `nikolaev` | [xenium nikolaev_queue](https://mpoeter.github.io/xenium/classxenium_1_1nikolaev__queue.html) | mostly (wrapped by `blown_queue`) |
| `nikolaev_bounded` | [xenium nikolaev_bounded_queue](https://mpoeter.github.io/xenium/classxenium_1_1nikolaev__bounded__queue.html) | mostly (wrapped by `blown_queue`) |
| `onetbb` | [oneTBB concurrent_queue](https://oneapi-spec.uxlfoundation.org/specifications/oneapi/latest/elements/onetbb/source/containers/concurrent_queue_cls) | mostly (wrapped by `blown_queue`) |
| `onetbb_bounded` | [oneTBB concurrent_bounded_queue](https://oneapi-spec.uxlfoundation.org/specifications/oneapi/latest/elements/onetbb/source/containers/concurrent_bounded_queue_cls) | mostly (on its own) |
| `textbook` | a simple blocking bounded queue using only the standard C++ library (queue, mutex and condition_variable) | no | 
| `sync_bounded` | [Boost synchronous bounded queue](https://www.boost.org/doc/libs/release/doc/html/thread/sds.html#thread.sds.synchronized_queues.ref.sync_bounded_queue_ref) | no |
| `syncless` | queueless, with no synchronization overhead | yes |
| `serial` | single-threaded | N/A |

## Test results

### Test results per implementation

| Implementation / CPU (hardware parallelism) | Allwinner A64 (4) | Broadcom BCM2711 (4) | Intel Core i5-4210M (4) | Intel Core i5-10210U (8) | AMD Ryzen 6800U (16) | AMD Ryzen 7735HS (16) |
|---|---|---|---|---|---|---|
| `atomic` (% of `syncless`) | 260 (83%) | 651 (72%) | 796 (80%) | 1231 (74%) | 2729 (64%) | 2956 (60%) |
| `ramalhete` (% of `syncless`) | 244 (78%) | 557 (62%) | 692 (69%) | 1032 (62%) | 1959 (46%) | 2105 (42%) |
| `concurrent` (% of `syncless`) | 255 (81%) | 630 (70%) | 792 (79%) | 1198 (72%) | 2389 (56%) | 2674 (54%) |
| `vyukov` (% of `syncless`) | 263 (84%) | 638 (71%) | 810 (81%) | 1227 (74%) | 2537 (59%) | 2877 (58%) |
| `michael_scott` (% of `syncless`) | 220 (70%) | 496 (55%) | 738 (74%) | 1147 (69%) | 2446 (57%) | 2641 (53%) |
| `lockfree` (% of `syncless`) | 240 (76%) | 536 (59%) | 692 (69%) | 1046 (63%) | 1877 (44%) | 2096 (42%) |
| `nikolaev_bounded` (% of `syncless`) | 241 (77%) | 595 (66%) | 762 (76%) | 1175 (71%) | 2689 (63%) | 2910 (59%) |
| `kirsch_1fifo` (% of `syncless`) | 176 (56%) | 405 (45%) | 632 (63%) | 990 (60%) | 1401 (33%) | 1533 (31%) |
| `kirsch_bounded_1fifo` (% of `syncless`) | 220 (70%) | 572 (63%) | 662 (66%) | 980 (59%) | 1706 (40%) | 1910 (38%) |
| `onetbb` (% of `syncless`) | 139 (44%) | 201 (22%) | 336 (33%) | 612 (37%) | 778 (18%) | 989 (20%) |
| `onetbb_bounded` (% of `syncless`) | 138 (44%) | 269 (29%) | 300 (30%) | 540 (32%) | 867 (20%) | 652 (13%) |
| `textbook` (% of `syncless`) | 241 (77%) | 563 (62%) | 661 (66%) | 730 (44%) | 824 (19%) | 993 (20%) |
| `syncless` (% of `syncless`) | 312 (100%) | 898 (100%) | 993 (100%) | 1644 (100%) | 4241 (100%) | 4901 (100%) |
| `serial` (% of `syncless`) | 79 (25%) | 231 (25%) | 413 (41%) | 362 (22%) | 522 (12%) | 621 (12%) |

- `atomic` is the winner among the queues.
- The thread scheduler is very fair. Thus the `syncless` implementation is close to perfect. The most privileged thread finishes its job at more than 99% ot the total job done.
- At first glance, `onetbb_bounded` should work like `blown_queue` - non-blocking most of the time, blocking only on hitting its bounds. But its performance is too low for this to be true.
- The average speeds of the oneTBB queues are inexplicably low. Also, their performance is erratic - the speed varies a lot.
- `nikolaev_queue` has a stopper bug. Frequently it fails to pop an element even when the queue is not empty and this leads to a deadlock. That is why it is not measured.
- `sync_bounded` has a stopper bug. Sometimes it fails to wake up a producer despite that the queue becomes not full and this leads to a deadlock. That is why it is not measured.
- `nikolaev_bounded` has a non-stopper bug. Sometimes it moves the data out of the portion even if the push fails because of a full queue. The portion is always copied as a workaround for this bug.

### Test results per compiler

| Implementation (compiler) / CPU (hardware parallelism) | Allwinner A64 (4) | Broadcom BCM2711 (4) | Intel Core i5-4210M (4) | Intel Core i5-10210U (8) | AMD Ryzen 6800U (16) | AMD Ryzen 7735HS (16) |
|---|---|---|---|---|---|---|
| syncless (GCC) | 312 | 898 | 993 | 1644 | 4241 | 4901 |
| syncless (Clang) | 244 | 640 | 867 | 1608 | 3710 | 4116 |
| syncless (Clang/GCC) | 78% | 71% | 87% | 97% | 87% | 83% |
||
| best_non_blocking (GCC) | 263 | 651 | 810 | 1230 | 2729 | 2956 |
| best_non_blocking (Clang) | 213 | 517 | 737 | 1231 | 2319 | 2587 |
| best_non_blocking (Clang/GCC) | 80% | 79% | 90% | 100% | 84% | 87% |
||
| textbook (GCC) | 241 | 563 | 661 | 587 | 824 | 993 |
| textbook (Clang) | 203 | 473 | 627 | 730 | 652 | 696 |
| textbook (Clang/GCC) | 84% | 84% | 94% | 124% | 79% | 70% |
||
| serial (GCC) | 79 | 231 | 413 | 362 | 522 | 621 |
| serial (Clang) | 62 | 165 | 259 | 348 | 418 | 498 |
| serial (Clang/GCC) | 78% | 71% | 62% | 96% | 80% | 80% |

- Clang uses LLVM for code generation.
- GCC-generated code has a noticeably higher performance than Clang/LLVM-generated code - exactly the opposite of the Rust case.