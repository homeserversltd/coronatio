![Coronatio — One Fast Rust Front Door for Your Whole House](assets/hero.png)

# Coronatio

**One fast Rust front door for your whole HomeServer.**

Coronatio is the web crown for [HOMESERVER LLC](https://arpaservers.com) **HomeServer**. It brings every service, portal, backup, drive, and loadable Xenia cartridge onto one unified page at `home.arpa` — server-rendered in Rust with Axum and Maud, updated live over SSE with zero browser polling, and guarded by a single-PIN Admin Mode.

---

## How it works

![How Coronatio Serves Your House — Collect, Render, Push, Extend](assets/how-it-works.png)

- **Collect:** Reads live appliance state and service status from [Caduceus](https://github.com/homeserversltd/caduceus) into one typed projection.
- **Render:** Server-renders clean HTML with Maud and themed styles from [xenia-kit](https://github.com/homeserversltd/xenia-kit).
- **Push:** Sends short SSE state pokes so the browser pulls fresh data only when something changes.
- **Extend:** Discovers and mounts loadable **Xenia** cartridges as native tabs without rebuilding the crown.

See [docs/architecture.md](docs/architecture.md) and [docs/cartridges.md](docs/cartridges.md) for the cartridge registry and projection design.

---

## Run locally

```bash
cargo run
```

Open `http://127.0.0.1:8090` (override with `CORONATIO_PORT`). For local development outside an appliance, point read-only config and cartridge discovery at local files:

```bash
CORONATIO_HOMESERVER_JSON=/path/to/config.json \
CORONATIO_CARTRIDGES_JSON=/path/to/cartridges.json \
cargo run
```

---

## Part of the Sovereign 3

Coronatio is one piece of the [HOMESERVER LLC](https://arpaservers.com) Sovereign 3 appliance stack:

- **[Harmonia](https://github.com/homeserversltd/harmonia)** — Self-healing transactional Rust update engine
- **[Noesis](https://github.com/homeserversltd/noesis)** — Rust web face for HomeSI
- **[Caduceus](https://github.com/homeserversltd/caduceus)** — Single-door Rust control plane and CLI/HTTP API
- **[Rebis](https://github.com/homeserversltd/rebis)** — Zero-dependency Rust fail-closed network posture engine
- **[Keyman](https://github.com/homeserversltd/keyman)** — Zeroizing encrypted credential vault and offline Ed25519 signing

## License

Licensed under the **Business Source License 1.1**, automatically converting to **GNU Affero General Public License v3.0 (AGPL v3.0)** three years after each version's release. See [license](license). For commercial licensing or upfitter inquiries, contact `owner@arpaservers.com`.
