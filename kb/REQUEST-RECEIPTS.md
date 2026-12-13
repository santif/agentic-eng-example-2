---
type: Rule
title: An intent has one outcome
x-ronda-id: REQUEST-RECEIPTS
x-ronda-owner: Ronda
---
# An intent has one outcome

The same authorized person repeating an operation with the same key and normalized arguments receives the original outcome. A change in arguments needs a fresh key. Other people may choose the same key independently. Retry a temporary failure with the original arguments and key.

## Example consent

A request without waitlist consent returns `workshop_full`. Adding consent while reusing its key returns `intent_conflict`. After consent, a new key can yield a waiting receipt. Even after promotion, repeating the request returns the waiting receipt. A fresh read reports confirmation.

## Example delayed

Enrollment attempted before a published workshop reaches Enrollment returns a final `not_found` receipt. A retry with the same key always returns that receipt. Refresh workshop details and authorize a fresh intent after the workshop appears.
