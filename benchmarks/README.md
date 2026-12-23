# Benchmark protocol
Build with cargo build --release. Record rustc -Vv, uname -a, binary bytes, /proc/PID/smaps_rollup, cgroup memory, startup to health, latency percentiles and throughput. Compare identical mock TLS workloads. Current baseline is uncompiled and does not yet include mock routing, concurrency admission, refresh or Codex compatibility. Never use live providers for stress testing.
