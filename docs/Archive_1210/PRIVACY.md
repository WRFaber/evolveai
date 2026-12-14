EvolveAI Privacy Policy
1. Commitment

EvolveAI is a local-first application.

Personal system information and personalized evaluations must never be uploaded to external services.

No telemetry, analytics or automatic cloud synchronization.

2. Information That Must Remain Local
CPU and GPU specifications.
RAM and storage information.
Installed model inventories.
Model storage locations.
Runtime configurations.
User goals and preferences.
Compatibility results.
Recommendation history.
Local benchmarking results.
3. Permitted Network Operations

EvolveAI may retrieve public information when the user explicitly initiates discovery or enables scheduled discovery.

Examples:

Hugging Face model information.
GitHub releases.
Public licensing information.
Public benchmark information.

Requests must not include personal hardware information, installed models or user preferences.

4. Network Restrictions
No telemetry.
No analytics.
No remote user profiling.
No automatic synchronization.
No hidden provider communications.
No background network access without authorization.
No automatic transmission of diagnostic information.

Network-enabled functionality must be documented and transparent.

5. Offline Functionality

The following must remain usable offline:

Hardware detection.
Local runtime detection.
Installed model inventory.
Compatibility evaluation using available metadata.
Recommendation generation using available information.
Local configuration and persistence.

Missing online information must not prevent local operations.

6. Provider Separation

External providers retrieve public information only.

They must never receive:

Hardware profiles.
Installed model inventories.
User preferences.
Compatibility results.
Recommendation results.
Personal configuration.

Keep network operations isolated from hardware, compatibility and recommendation logic.

7. Data Storage

Personal information is stored locally.

Persistence should be introduced only where required.

Database files and configuration should remain under the user's control.

No remote storage dependencies or automatic synchronization.

8. Security
Treat external responses as untrusted input.
Validate downloaded metadata.
Never automatically execute downloaded code.
Never automatically install or download models.
Validate filesystem paths and runtime endpoints.
Use safe database access patterns.
Review dependencies for security and privacy implications.

Model installation, downloads and deletion require explicit user approval.

9. Privacy Acceptance Criteria

A feature must:

Respect local-only data requirements.
Clearly identify network operations.
Require authorization for online discovery.
Avoid transmitting personal user information.
Preserve offline functionality wherever applicable.

Privacy is an architectural requirement, not an optional feature.