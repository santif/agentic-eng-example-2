---
type: Decision
title: Make publication durable across outages
x-ronda-id: DEC-DURABLE-PUBLICATION
x-ronda-owner: Ronda
---
# Make publication durable across outages

Scheduling commits an outbox record with the workshop. The publisher marks it sent after JetStream confirms the message identifier. Enrollment commits the inbox identifier and local record before acknowledging delivery. A matching identifier after a crash is harmless even outside the broker deduplication window. Retry transient failures with increasing delays. Preserve an invalid event and reason in quarantine before acknowledgment. A corrected replay keeps the original identifier.
