# Silo SMT performance test

Simultaneous multi-threading (a.k.a. hyper-threading by Intel) is a technology that lets a single CPU core run two (or more) hardware threads. They are represented as two logical CPUs to the software. The two processes running on these two hardware threads are isolated from one another logically but they can run simultaneously only when they don't need the same part of the CPU. For example, they cannot both transfer data from/to memory at the same time.

| CPU / Implementation (SMT) | `syncless` (on) | `syncless` (off) | (off)/(on) | | `best mostly non-blocking` (on) | `best mostly non-blocking` (off) | (off)/(on) | | `textbook (blocking)` (on) | `textbook (blocking)` (off) | (off)/(on) | | `serial` (on) | `serial` (off) | (off)/(on) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| C++ (GCC) |
| **Intel Core i5-4210M** | 993 | 806 | 81% | | 810 | 668 | 82% | | 661 | 687 | 103% | | 413 | 394 | 95% |
| **Intel Core i5-10210U** | 1644 | 1438 | 87% | | 1230 | 1016 | 82% | | 587 | 974 | 165% | | 362 | 361 | 99% |
| **AMD Ryzen 6800U** | 4241 | 3450 | 81% | | 2729 | 2152 | 78% | | 824 | 1082 | 131% | | 522 | 519 | 99% |
| **AMD Ryzen 7735HS** | 4901 | 4143 | 84% | | 2956 | 2401 | 81% | | 993 | 1355 | 136% | | 621 | 622 | 100% |
| Rust |
| **Intel Core i5-4210M** | 829 | 600 | 72% | | 665 | 543 | 81% | | 357 | 373 | 104% | | 317 | 295 | 93% |
| **Intel Core i5-10210U** | 1166 | 1055 | 90% | | 1047 | 861 | 82% | | 455 | 678 | 149% | | 284 | 282 | 99% |
| **AMD Ryzen 6800U** | 3624 | 3172 | 87% | | 2298 | 2033 | 88% | | 419 | 417 | 99% | | 386 | 390 | 101% |
| **AMD Ryzen 7735HS** | 4289 | 3615 | 84% | | 2557 | 2236 | 87% | | 520 | 636 | 122% | | 466 | 466 | 100% |
| Java |
| **Intel Core i5-4210M** | 520 | 475 | 91% | | 502 | 439 | 87% | | 352 | 364 | 103% | | 250 | 250 | 100% |
| **Intel Core i5-10210U** | 855 | 861 | 100% | | 807 | 751 | 93% | | 465 | 455 | 97% | | 226 | 227 | 100% |
| **AMD Ryzen 6800U** | 1816 | 1751 | 96% | | 2062 | 1771 | 85% | | 923 | 638 | 69% | | 319 | 319 | 100% |
| **AMD Ryzen 7735HS** | 1837 | 1883 | 102% | | 2260 | 2018 | 89% | | 1094 | 806 | 73% | | 376 | 376 | 100% |

- SMT gives a noticeable improvement for lock-free algorithms.
- SMT may lower the performance of blocking algorithms.
- SMT does not affect the performance of single-threaded algorithms.

Conclusion: Turning SMT on is usually worth it.
