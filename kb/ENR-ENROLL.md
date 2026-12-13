---
type: Use case
title: Enroll in a workshop
x-ronda-id: ENR-ENROLL
x-ronda-owner: Enrollment
---
# Enroll in a workshop

The signed-in participant picks an open workshop. The [capacity rule](ENR-CAPACITY.md) determines the result.

After `workshop_full`, ask the participant whether they want to join the waitlist. Send a new intent key with `allow_waitlist=true` only after consent. Reusing the original key with different arguments returns `intent_conflict`. An identical retry returns the original receipt. Read the current enrollment to check for a promotion.

A second active entry for the same participant and workshop returns `already_enrolled`. After cancellation the participant may enroll again. If they accept the waitlist, they join at the back of the queue.

Check the [cutoff](ENR-CUTOFF.md) and [queue order](ENR-QUEUE.md). The [receipt policy](REQUEST-RECEIPTS.md) applies to every attempt.
