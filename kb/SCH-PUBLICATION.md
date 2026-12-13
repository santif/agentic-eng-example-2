---
type: Rule
title: Publish a valid draft once
x-ronda-id: SCH-PUBLICATION
x-ronda-owner: Scheduling
---
# Publish a valid draft once

The organizer chooses a title of 1 to 160 characters after trimming, positive capacity and a start time. Only the organizer can publish, and only before the start. Publication fixes the time and capacity for the single edition.

## Example limits

A one-seat draft with a title of 160 characters is valid. A blank title, a 161-character title or zero seats makes the draft invalid. Publication at the start time is too late. A second publication with a fresh key returns `already_published`.
