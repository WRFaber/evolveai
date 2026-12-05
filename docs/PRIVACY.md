
# EvolveAI Privacy and Security Policy

## 1. Privacy Commitment

EvolveAI is designed as a local-first application.

User information belongs to the user.

The application must never upload personal system
information, model inventories, preferences, or
evaluation results to external services.

## 2. Information That Must Remain Local

The following information must never be transmitted:

- CPU specifications.
- GPU specifications.
- VRAM information.
- System RAM.
- Storage information.
- Installed model inventories.
- Model storage locations.
- Runtime configurations.
- User goals.
- User preferences.
- Evaluation results.
- Recommendation history.
- Local benchmarking results.

This restriction applies to all providers and application
interfaces.

## 3. Permitted Online Operations

EvolveAI may retrieve publicly available information
from external sources when the user explicitly initiates
discovery or enables scheduled discovery.

Examples:

- Public Hugging Face model metadata.
- Public GitHub release information.
- Public benchmark information.
- Public licensing information.

Public information requests must not include personal
hardware information or user-specific configuration.

## 4. Network Access Requirements

- No telemetry.
- No analytics.
- No automatic cloud synchronization.
- No remote user profiling.
- No background network requests without authorization.
- No automatic upload of diagnostic information.
- No hidden provider communications.

Every network-enabled capability must be documented.

Scheduled online discovery must be separately configurable
from offline scheduled evaluation.

## 5. Offline Operation

The following capabilities must work offline:

- Hardware scanning.
- Local model inventory.
- Local runtime discovery.
- Hardware compatibility assessment using available
  metadata.
- Recommendation generation using cached information.
- Report generation.
- Database access.
- Configuration management.

Missing online metadata must not prevent local operations.

## 6. Network Isolation

The architecture must keep network access out of:

- core
- hardware
- compatibility
- recommendations
- reporting

Online integrations belong in discovery and provider
implementations.

Local evaluation must not require network access.

## 7. Data Storage

User data must be stored locally.

Use a local database for:
- Hardware profiles.
- Model metadata.
- Release history.
- User preferences.
- Recommendations.
- Monitoring history.

Do not introduce remote storage dependencies.

Database files should have appropriate filesystem
permissions.

Sensitive configuration should not be stored in plaintext.

## 8. Transparency

Users must be able to determine:

- Whether discovery is enabled.
- When the last online check occurred.
- Which provider was contacted.
- What public information was requested.
- Where local data is stored.
- Whether scheduled monitoring is enabled.

Network operations should be visible in logs.

Logs must not expose sensitive user information.

## 9. Third-Party Provider Restrictions

Providers must not receive:
- Hardware profiles.
- Installed model inventories.
- User goals.
- Recommendation results.
- Local benchmark results.
- Personal configuration.

Do not introduce automatic provider authentication
unless the feature requires it and the user authorizes it.

Public discovery should work without personal API tokens
where practical.

## 10. Security Requirements

- Validate downloaded metadata.
- Treat provider responses as untrusted input.
- Avoid executing downloaded code.
- Do not automatically execute model repository scripts.
- Avoid arbitrary shell command execution.
- Validate filesystem paths.
- Use safe database access patterns.
- Keep dependencies maintained.
- Review dependencies for security and privacy concerns.

Model downloads and runtime installation must require
explicit user approval.

## 11. Privacy Testing

Tests should verify:

- Hardware scanning makes no network requests.
- Compatibility evaluation makes no network requests.
- Recommendations make no network requests.
- Local database operations make no network requests.
- Discovery cannot access personal profile data.
- Scheduled discovery is disabled by default.
- Network failures do not break offline functionality.

## 12. Privacy Acceptance Criteria

No release is considered privacy-compliant unless:

- Local assessment works offline.
- No telemetry exists.
- No user information is uploaded.
- Network operations are documented.
- Scheduled online access is opt-in.
- Local data remains under user control.
