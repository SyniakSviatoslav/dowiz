# processes: movements inside the Worker

One job: one card per movement that crosses the Worker's own parts.

| Process | Movement |
|---|---|
| [run-in-venue-object](run-in-venue-object.md) | a request is carried whole into the venue's Durable Object and handled there |

Money movements are in [money-and-cart](../../money-and-cart/processes/CONTEXT.md): placing an order, taking a
payment.

Not mapped: sign-in through the platform object, the nightly and the object alarms (`workers/api/src/cron.rs`),
log rotation and off-site backup (`workers/api/src/hubstore.rs:1039`, `workers/api/src/cloud.rs`), the outbox
(`workers/api/src/outbox.rs`), the live socket (`workers/api/src/live.rs`). None was walked.
