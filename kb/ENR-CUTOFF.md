---
type: Rule
title: Changes close at the start time
x-ronda-id: ENR-CUTOFF
x-ronda-owner: Enrollment
---
# Changes close at the start time

Check the time when the workshop becomes available for the decision, even if the request arrived earlier. The same cutoff applies to enrollment and cancellation.

## Example boundary

For a workshop beginning at 10:00:00, both changes are allowed at 09:59:59. A new change at 10:00:00 or 10:00:01 returns `closed` and leaves the list unchanged. A retry of a successful cancellation still returns the previous receipt.
