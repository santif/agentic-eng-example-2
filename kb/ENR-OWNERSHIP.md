---
type: Rule
title: Keep participant records private
x-ronda-id: ENR-OWNERSHIP
x-ronda-owner: Enrollment
---
# Keep participant records private

Only the holder can see and cancel their own entry. The organizer can view the active roster of their workshops. A coordinator who is also a participant retains both capabilities.

## Example visibility

Bruno cannot cancel Ana’s enrollment by supplying its identifier. The operation returns `not_found`. Ana lacks permission to request the roster. Clara sees the active participants in her own workshop and a cancellation removes that participant from the roster.
