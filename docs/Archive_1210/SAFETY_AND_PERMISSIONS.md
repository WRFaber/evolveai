# Safety and Permissions

## Objective

EvolveAI is designed to improve its capabilities over time without
giving an LLM unrestricted control over the host machine.

## Permission Levels

### Level 1: Read Only

Examples:
- Hardware discovery.
- Model inventory.
- Model metadata.
- System diagnostics.
- Web research.

These operations do not intentionally modify system state.

### Level 2: Recommendations

Examples:
- Model comparisons.
- Hardware suitability analysis.
- Configuration proposals.
- Improvement plans.

No changes are performed.

### Level 3: Approved Execution

Examples:
- Downloading a model.
- Updating application configuration.
- Installing supported components.
- Applying a proposed repository change.

Requires explicit authorization.

### Level 4: Restricted Operations

Examples:
- Deleting existing models.
- Removing application components.
- Modifying security settings.
- Executing arbitrary system commands.

These operations require additional safeguards and should not be
available as unrestricted autonomous tools.

## Approval Requirements

The LLM cannot grant itself permission.

Approval must come from the user through an application-controlled
authorization mechanism.

## Execution Records

Every modification should record:
- Requesting agent.
- Requested operation.
- User approval.
- Execution time.
- Result.
- Files or resources affected.

## Rollback

Where practical, modifications should support:
- Previous configuration backups.
- Download cleanup.
- Reversible changes.
- Recovery instructions.

## Trust Boundaries

LLM-generated content is untrusted input.

Web research is untrusted input.

Tool arguments must be validated independently of model reasoning.

No tool should receive unrestricted filesystem or process access merely
because the LLM requested it.
