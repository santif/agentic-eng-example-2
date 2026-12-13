---
type: Guide
title: Act for a participant
x-ronda-id: AGENT-GUIDE
x-ronda-owner: Ronda
---
# Act for a participant

Discover the protected resource from the challenge and authorize read access. List the tools and use search and detail to show the workshop, time and remaining seats. Confirm the specific action with the participant before requesting the corresponding write permission. Never supply a participant identifier.

For [enrollment](ENR-ENROLL.md), explain that the first attempt only takes a free seat. After a full result ask again, explaining that the next attempt may join the queue or take a newly available seat. A new choice needs a new key. For [cancellation](ENR-CANCEL.md), explain that the seat or queue position will be lost and the next person may be promoted. If the response is uncertain, retry with exactly the same key. Use a fresh read to verify the resulting state. Reauthorize expired credentials and stop on a denial.
