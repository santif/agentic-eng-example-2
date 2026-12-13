---
okf_version: "0.3"
title: Ronda
---
# Ronda

- **Understand the business** through the [vocabulary](TERMS.md), [capacity rule](ENR-CAPACITY.md) and [agent experience](AGENT-GUIDE.md).
- **Change behavior** with the [change guide](CHANGE-GUIDE.md) and the coverage table below.
- **Verify a change** with `cargo test --locked` and `scripts/check.sh` from a clean checkout with the services running.

The profile uses stable file names, scalar frontmatter and relative Markdown links. Rule examples have a named heading. A Rust test declares each example it exercises in a Covers doc comment. Run `cargo run --locked -p knowledge -- --write` to rebuild this page. Only a human reviewer can approve editorial changes.

## Concepts and backlinks

| ID | Title | Owner | Type | Referenced by |
| --- | --- | --- | --- | --- |
| [AGENT-GUIDE](AGENT-GUIDE.md) | Act for a participant | Ronda | Guide |  |
| [CHANGE-GUIDE](CHANGE-GUIDE.md) | Change a rule | Ronda | Guide |  |
| [DEC-DURABLE-PUBLICATION](DEC-DURABLE-PUBLICATION.md) | Make publication durable across outages | Ronda | Decision | [ENR-PROJECTION](ENR-PROJECTION.md) |
| [ENR-AVAILABILITY](ENR-AVAILABILITY.md) | Show workshops after publication reaches Enrollment | Enrollment | Rule | [ENR-DETAIL](ENR-DETAIL.md), [ENR-PROJECTION](ENR-PROJECTION.md), [ENR-SEARCH](ENR-SEARCH.md), [SCH-LIST](SCH-LIST.md) |
| [ENR-CANCEL](ENR-CANCEL.md) | Cancel my enrollment | Enrollment | Use case | [AGENT-GUIDE](AGENT-GUIDE.md) |
| [ENR-CAPACITY](ENR-CAPACITY.md) | Confirmed seats cannot exceed capacity | Enrollment | Rule | [ENR-CANCEL](ENR-CANCEL.md), [ENR-DETAIL](ENR-DETAIL.md), [ENR-ENROLL](ENR-ENROLL.md) |
| [ENR-CUTOFF](ENR-CUTOFF.md) | Changes close at the start time | Enrollment | Rule | [CHANGE-GUIDE](CHANGE-GUIDE.md), [ENR-CANCEL](ENR-CANCEL.md), [ENR-ENROLL](ENR-ENROLL.md) |
| [ENR-DETAIL](ENR-DETAIL.md) | Read workshop details | Enrollment | Use case |  |
| [ENR-ENROLL](ENR-ENROLL.md) | Enroll in a workshop | Enrollment | Use case | [AGENT-GUIDE](AGENT-GUIDE.md) |
| [ENR-MINE](ENR-MINE.md) | Read my current enrollments | Enrollment | Use case |  |
| [ENR-OWNERSHIP](ENR-OWNERSHIP.md) | Keep participant records private | Enrollment | Rule | [ENR-CANCEL](ENR-CANCEL.md), [ENR-MINE](ENR-MINE.md), [ENR-ROSTER](ENR-ROSTER.md) |
| [ENR-PROJECTION](ENR-PROJECTION.md) | Receive a published workshop | Enrollment | Reaction | [SCH-PUBLISH](SCH-PUBLISH.md) |
| [ENR-QUEUE](ENR-QUEUE.md) | Promote the first person still waiting | Enrollment | Rule | [ENR-CANCEL](ENR-CANCEL.md), [ENR-ENROLL](ENR-ENROLL.md), [ENR-MINE](ENR-MINE.md), [ENR-ROSTER](ENR-ROSTER.md) |
| [ENR-ROSTER](ENR-ROSTER.md) | Review my workshop roster | Enrollment | Use case |  |
| [ENR-SEARCH](ENR-SEARCH.md) | Explore the schedule | Enrollment | Use case |  |
| [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | An intent has one outcome | Ronda | Rule | [ENR-CANCEL](ENR-CANCEL.md), [ENR-ENROLL](ENR-ENROLL.md), [SCH-DRAFT](SCH-DRAFT.md), [SCH-PUBLISH](SCH-PUBLISH.md) |
| [SCH-DRAFT](SCH-DRAFT.md) | Create a workshop draft | Scheduling | Use case |  |
| [SCH-LIST](SCH-LIST.md) | List workshops I organize | Scheduling | Use case |  |
| [SCH-PUBLICATION](SCH-PUBLICATION.md) | Publish a valid draft once | Scheduling | Rule | [SCH-DRAFT](SCH-DRAFT.md), [SCH-LIST](SCH-LIST.md), [SCH-PUBLISH](SCH-PUBLISH.md) |
| [SCH-PUBLISH](SCH-PUBLISH.md) | Publish my workshop | Scheduling | Use case |  |
| [TERMS](TERMS.md) | Workshops and enrollments | Ronda | Vocabulary |  |

## Coverage

| Use case | Operation | Channels | Rule | Example | Tests |
| --- | --- | --- | --- | --- | --- |
| [ENR-SEARCH](ENR-SEARCH.md) | `search_workshops` | REST, MCP | [ENR-AVAILABILITY](ENR-AVAILABILITY.md) | projection | [cross_context_receipts_and_cutoff](../apps/services/src/memory.rs), [recover_after_commit_before_ack](../apps/services/src/postgres.rs), [search_excludes_started_workshops_and_reset_clears_test_data](../apps/services/src/memory.rs) |
| [ENR-DETAIL](ENR-DETAIL.md) | `get_workshop` | REST, MCP | [ENR-AVAILABILITY](ENR-AVAILABILITY.md) | projection | [cross_context_receipts_and_cutoff](../apps/services/src/memory.rs), [recover_after_commit_before_ack](../apps/services/src/postgres.rs), [search_excludes_started_workshops_and_reset_clears_test_data](../apps/services/src/memory.rs) |
| [ENR-DETAIL](ENR-DETAIL.md) | `get_workshop` | REST, MCP | [ENR-CAPACITY](ENR-CAPACITY.md) | seats | [enrollment_capacity](../crates/enrollment/src/lib.rs), [examples_and_codes](../crates/contracts/tests/contract.rs) |
| [ENR-MINE](ENR-MINE.md) | `list_my_enrollments` | REST, MCP | [ENR-OWNERSHIP](ENR-OWNERSHIP.md) | visibility | [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs) |
| [ENR-MINE](ENR-MINE.md) | `list_my_enrollments` | REST, MCP | [ENR-QUEUE](ENR-QUEUE.md) | promotion | [fifo](../crates/enrollment/src/lib.rs), [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [ENR-ENROLL](ENR-ENROLL.md) | `enroll` | REST, MCP | [ENR-CAPACITY](ENR-CAPACITY.md) | seats | [enrollment_capacity](../crates/enrollment/src/lib.rs), [examples_and_codes](../crates/contracts/tests/contract.rs) |
| [ENR-ENROLL](ENR-ENROLL.md) | `enroll` | REST, MCP | [ENR-CUTOFF](ENR-CUTOFF.md) | boundary | [cross_context_receipts_and_cutoff](../apps/services/src/memory.rs), [cutoff](../crates/enrollment/src/lib.rs), [cutoff_after_blocking_and_duplicate_submissions](../apps/services/src/postgres.rs) |
| [ENR-ENROLL](ENR-ENROLL.md) | `enroll` | REST, MCP | [ENR-QUEUE](ENR-QUEUE.md) | promotion | [fifo](../crates/enrollment/src/lib.rs), [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [ENR-ENROLL](ENR-ENROLL.md) | `enroll` | REST, MCP | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | consent | [no_request_without_approval_and_new_key_for_waiting](../crates/participant-client/src/lib.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [ENR-ENROLL](ENR-ENROLL.md) | `enroll` | REST, MCP | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | delayed | [early_enrollment_keeps_its_missing_workshop_receipt](../apps/services/src/memory.rs) |
| [ENR-CANCEL](ENR-CANCEL.md) | `cancel_enrollment` | REST, MCP | [ENR-CAPACITY](ENR-CAPACITY.md) | seats | [enrollment_capacity](../crates/enrollment/src/lib.rs), [examples_and_codes](../crates/contracts/tests/contract.rs) |
| [ENR-CANCEL](ENR-CANCEL.md) | `cancel_enrollment` | REST, MCP | [ENR-CUTOFF](ENR-CUTOFF.md) | boundary | [cross_context_receipts_and_cutoff](../apps/services/src/memory.rs), [cutoff](../crates/enrollment/src/lib.rs), [cutoff_after_blocking_and_duplicate_submissions](../apps/services/src/postgres.rs) |
| [ENR-CANCEL](ENR-CANCEL.md) | `cancel_enrollment` | REST, MCP | [ENR-OWNERSHIP](ENR-OWNERSHIP.md) | visibility | [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs) |
| [ENR-CANCEL](ENR-CANCEL.md) | `cancel_enrollment` | REST, MCP | [ENR-QUEUE](ENR-QUEUE.md) | promotion | [fifo](../crates/enrollment/src/lib.rs), [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [ENR-CANCEL](ENR-CANCEL.md) | `cancel_enrollment` | REST, MCP | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | consent | [no_request_without_approval_and_new_key_for_waiting](../crates/participant-client/src/lib.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [ENR-CANCEL](ENR-CANCEL.md) | `cancel_enrollment` | REST, MCP | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | delayed | [early_enrollment_keeps_its_missing_workshop_receipt](../apps/services/src/memory.rs) |
| [SCH-DRAFT](SCH-DRAFT.md) | `create_draft` | REST | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | consent | [no_request_without_approval_and_new_key_for_waiting](../crates/participant-client/src/lib.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [SCH-DRAFT](SCH-DRAFT.md) | `create_draft` | REST | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | delayed | [early_enrollment_keeps_its_missing_workshop_receipt](../apps/services/src/memory.rs) |
| [SCH-DRAFT](SCH-DRAFT.md) | `create_draft` | REST | [SCH-PUBLICATION](SCH-PUBLICATION.md) | limits | [rules](../crates/scheduling/src/lib.rs) |
| [SCH-PUBLISH](SCH-PUBLISH.md) | `publish` | REST | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | consent | [no_request_without_approval_and_new_key_for_waiting](../crates/participant-client/src/lib.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
| [SCH-PUBLISH](SCH-PUBLISH.md) | `publish` | REST | [REQUEST-RECEIPTS](REQUEST-RECEIPTS.md) | delayed | [early_enrollment_keeps_its_missing_workshop_receipt](../apps/services/src/memory.rs) |
| [SCH-PUBLISH](SCH-PUBLISH.md) | `publish` | REST | [SCH-PUBLICATION](SCH-PUBLICATION.md) | limits | [rules](../crates/scheduling/src/lib.rs) |
| [SCH-LIST](SCH-LIST.md) | `list_managed` | REST | [ENR-AVAILABILITY](ENR-AVAILABILITY.md) | projection | [cross_context_receipts_and_cutoff](../apps/services/src/memory.rs), [recover_after_commit_before_ack](../apps/services/src/postgres.rs), [search_excludes_started_workshops_and_reset_clears_test_data](../apps/services/src/memory.rs) |
| [SCH-LIST](SCH-LIST.md) | `list_managed` | REST | [SCH-PUBLICATION](SCH-PUBLICATION.md) | limits | [rules](../crates/scheduling/src/lib.rs) |
| [ENR-ROSTER](ENR-ROSTER.md) | `roster` | REST | [ENR-OWNERSHIP](ENR-OWNERSHIP.md) | visibility | [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs) |
| [ENR-ROSTER](ENR-ROSTER.md) | `roster` | REST | [ENR-QUEUE](ENR-QUEUE.md) | promotion | [fifo](../crates/enrollment/src/lib.rs), [only_active_waiters_count_and_only_the_organizer_sees_them](../apps/services/src/memory.rs), [promotion_and_race](../apps/gateway/tests/channels.rs), [workshop_journey](../apps/gateway/tests/browser.rs) |
