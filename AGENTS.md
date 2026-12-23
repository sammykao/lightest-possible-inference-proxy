# Engineering rules
Safe Rust only; forbid unsafe application code. RAII, bounded streaming, no unbounded queues, no secret logs or committed credentials. Preserve TLS verification. No production modifications. Mock load only; no live load without explicit approval. Record failed experiments and actual measurements. Keep functions small and testable.
