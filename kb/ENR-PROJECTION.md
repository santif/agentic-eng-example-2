---
type: Reaction
title: Receive a published workshop
x-ronda-id: ENR-PROJECTION
x-ronda-owner: Enrollment
---
# Receive a published workshop

Scheduling emits `WorkshopPublished.v1`. Enrollment uses the workshop identifier, organizer, title, start and capacity to open its [own record](ENR-AVAILABILITY.md). The [delivery decision](DEC-DURABLE-PUBLICATION.md) explains recovery and invalid events.
