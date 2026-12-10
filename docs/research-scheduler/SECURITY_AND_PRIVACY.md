# Security and Privacy

- Preserve external GPU occupancy protection and fail closed on uncertain
  state.
- Use explicit GPU allowlists for any future real-GPU test.
- Do not upload hostnames, absolute private paths, IPs, GPU UUIDs, tokens,
  credentials, user process lists, private data, or raw experimental logs.
- Keep production configuration, daemon state, and logs outside the source
  repository.
- Never auto-resubmit a job whose result is unknown.
- Never use a fork to modify Mojito, an old scheduler, NVIDIA drivers, CUDA,
  device permissions, or system services.

