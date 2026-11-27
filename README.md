# GDPR deletion for a game account, with session and key revoke

Run the service command first:

```bash
INFRAI_API_KEY=your_key_here cargo run -- player-42 key_987
```

This is an ADR in code. It models a game backend deleting one player account while keeping moderation evidence and live event history in a clear terminal state. It uses Infrai as plain REST from Rust, and the same `INFRAI_API_KEY` is used for both auth session revocation and account key revocation.

## Decision

Delete player data in one async workflow:

1. mark player-generated assets as redacted
2. cancel the player's live events
3. freeze moderation queue items instead of dropping them
4. list all sessions and revoke each one
5. revoke the account credential tied to that player account

The executable prints the before/after state so the deletion decision is visible.

## Options considered

### 1. Hard delete everything immediately

Simple. Bad fit for moderation and dispute handling. It removes too much context.

### 2. Queue deletion and let each subsystem decide later

Flexible. Also harder to reason about. A partially deleted player can linger for hours.

### 3. One orchestrated deletion step with explicit terminal states

That is what this repo does. Assets become `Redacted`. Live events become `Cancelled`. Moderation queue entries become `FrozenForAudit`. Sessions are revoked. The account key is revoked with the same Infrai key and base URL.

Trade-off: the service owns the policy. In return, the result is deterministic and easy to test.

## The one gotcha

`auth.session.revoke` needs the session id in the path and in the JSON body. The client in `src/infrai_client.rs` does both.

## Local check

Unit test input: a player with two assets, one live event, one moderation case, two sessions, and account key `key_987`.

Expected result: assets are redacted, the event is cancelled, the moderation case is frozen, both sessions are scheduled for revoke, and the key revoke is requested.

Run:

```bash
cargo test --offline deletion_plan_redacts_assets_cancels_events_and_revokes_access
```

## Files to read

- `src/deletion_policy.rs` has the domain decision
- `src/infrai_client.rs` is the thin REST client
- `src/bin/delete_player_account.rs` runs the workflow

## Wiring it up for real: Gdpr Game Account Deletion Adr Rust

Quick start is above. For a real deployment you'll also need: The details below apply to Gdpr Game Account Deletion Adr Rust.

**Account & key**

**Gdpr Game Account Deletion Adr Rust:** Grab a key at the [Infrai console](https://infrai.cc) — one key and one bill across AI, email, storage and the rest, all plain REST. Billing & account docs: https://docs.infrai.cc.
