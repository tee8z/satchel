# Changelog

Notable changes to Satchel. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Before 1.0, a minor version may
rename configuration keys; the entry says so when it does.

## [0.3.9] - 2026-12-19

- Style the test network banner with 5day4cast's yellow diagonal stripes and dark ink so it matches the coordinator site (#38).
- Build and upload the `x86_64-linux` release archive on `master` pushes (without publishing a GitHub Release) so lab auto-deploy can ship passing `master` commits automatically.

## [0.3.8] - 2026-12-18

- Adopt 5day4cast's 70s broadcast weather theme across the wallet and operator pages (`#081230` night canvas, `#1b2f7a` cobalt slabs, warm cream ink and paper inputs, `#ffc93c` gold CTAs, three broadcast stripes, and `tabular-nums`), along with WCAG AA contrast verification, skip links, `:focus-visible` outlines, 44px touch targets, `autocomplete`/`role="alert"` form improvements, and `prefers-reduced-motion` support (#36).
- Harden LND invoice/payment refund handling, Nostr authentication, faucet liability checks, trusted proxy IP extraction, and login rate limits (#35).
- Update Cargo dependencies (including `argon2 0.6` and `secp256k1 0.33`) and GitHub Actions workflow pins (#36).

## [0.3.7] - 2026-12-11

- Update dependencies to patch all RustSec audit advisories and yanked crate warnings: `sqlx` 0.9.1 (`libsqlite3-sys` 0.40.0, RUSTSEC-2026-0459), `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659), `url` 2.5.9 (RUSTSEC-2026-0592), `rustix` 1.1.6 (RUSTSEC-2026-0486), `tokio` 1.54.1 (RUSTSEC-2026-0386), `serde` 1.0.230, and `pin-project-lite` 0.2.19.

## [0.3.6] - 2026-12-11

- Add a phone/tablet **Scan QR code** button on the wallet home screen (opening scanned Lightning invoices, addresses, and LNURLs straight into Send), hide QR scanner controls on desktop screens, and bundle a self-hosted `jsQR` fallback so camera scanning works in iOS/iPadOS Safari and Firefox as well as Chromium.
- Accept and remember a trusted calling app's `return_to` URL (validated against `server.handoff_origins`, with `Referer`/`Origin` fallback) across deep links, handoff sign-ins, login/signup, and payment completion, showing a **Return to \<host\>** link in the top bar and on the payment receipt.

## [0.3.5] - 2026-10-12

- Replace an invoice subscription that LND has not answered within `lnd.invoice_stream_response_timeout_secs` (new, default 600), so a request on a broken connection no longer waits for hours. LND sends nothing until the node has an invoice update, so a quiet node's replacements are counted in `satchel_invoice_stream_resubscribes_total`, not as reconnects.
- Report when the current subscription request was sent and when LND last answered it (`satchel_invoice_stream_attempt_timestamp_seconds`, `satchel_invoice_stream_confirmed_timestamp_seconds`).
- Count settled invoices that reconciliation credited before the stream delivered them (`satchel_invoices_reconciled_total`).

## [0.3.4] - 2026-10-09

- Reserve a password worker before spending a sign-up proof of work, a per-network sign-up slot, or a login attempt, so a busy refusal costs nothing and the same form can be sent again.
- Check a new password before verifying the current one, and verify and hash in one job, when changing a password.
- Show the login, sign-up, settings, and operator login forms again with a busy message (HTTP 503 with `Retry-After`) instead of a plain error page.

## [0.3.3] - 2026-10-09

- Limit all HTTP password checks and hashing to two workers. Excess requests receive HTTP 503 with `Retry-After`.
- Keep worker capacity occupied after a request disconnects until its password work finishes.
- Report admitted and refused password jobs in Prometheus metrics.

## [0.3.2] - 2026-10-09

- Open payment handoffs in the current wallet, or keep the invoice through login and signup.
- Fill and lock fixed invoice amounts when opening, pasting, scanning, or editing a payment; only amountless requests accept a user-entered amount.
- Keep typed amounts in whole sats and round generated receive invoices up to whole sats before checking limits. Lightning Address callbacks reject fractional-sat requests to preserve exact invoice matching.

## [0.3.1] - 2026-10-08

- Distinguish idle invoice subscriptions awaiting a response from disconnected streams.
- Report reconnection counts and reconciliation freshness, including partial failures.
- Document alerts that detect failed reconciliation without alarming on quiet invoice streams.

## [0.3.0] - 2026-10-07

- Open to a compact wallet overview with recent activity and clear Send and Receive actions.
- Move payment forms to dedicated pages, including the full flow without JavaScript.
- Collapse the test-sat faucet until needed.
- Give the wallet, app icons and browser chrome a charcoal-and-amber palette.

## [0.2.0] - 2026-10-07

- Refresh the wallet with a dark layout, a prominent balance, and keyboard-accessible Send/Receive tabs.
- Review the recipient, amount, maximum fee, and total before confirming a payment.
- Keep the payment review and edit flow usable without JavaScript.
- Explain unsupported payment formats and how to replace expired invoices.
- Add `server.network_name` for names such as Mutinynet without changing network validation.
- Add `server.recovery_url` for a separately hosted entry-recovery tool.


## [0.1.0] - not yet released

The first release of Satchel, forked from Koerier 1.2.2: a multi-account
Lightning wallet and Lightning Address server for test networks only.

### Wallet

- Accounts with a username and password (argon2id), or a Nostr key through a
  NIP-07 signer extension; one account can have both.
- A Lightning Address for every account (LUD-06, LUD-12 comments, LUD-16)
  and an LNURL QR code.
- Send to BOLT11 invoices, Lightning Addresses, and LNURLs, with a
  routing-fee budget held while a payment is in flight and the unused part
  returned.
- Receive with invoices and QR codes; invoices are credited once, from LND's
  invoice stream, with reconciliation at startup and every minute.
- Internal transfers between accounts on the same server, settled in the
  ledger without touching Lightning.
- An optional faucet with per-account, per-client-address, and global daily
  caps, never more than the node's channel balance covers.
- QR scanning on the Send form.
- Installable as a web app: a manifest, an SVG icon, PNG icons (192, 512,
  maskable), and an apple-touch-icon.
- A mobile-first stylesheet with dark mode and a visible test-network badge.

### For integrators

- Deep links: `/launch/lightning/{invoice}` and
  `/launch/lightning/{name@host}` open the Send form filled in; the user
  confirms the payment.
- "Open Satchel" handoff sign-in: an app posts a NIP-98 style signed Nostr
  event to `/auth/nostr/handoff`, and Satchel signs the user in, asks them
  to confirm, or offers to create a wallet. Trusted apps are listed in
  `server.handoff_origins`.
- An address lookup API, `GET /api/v1/address`, authenticated with a NIP-98
  signed request, with CORS for `server.handoff_origins`.

### Running in public

- A proof of work for every new account, solved in the browser in the
  background, with a global difficulty that rises with the sign-up rate
  (`[pow]`).
- Rate limits sized for crowds behind one NAT, IPv6 grouped by prefix, and
  global caps on account creation and open invoices.
- Operator IP blocks (IPv4 and IPv6 ranges, with a reason and optional
  expiry) and a view of the busiest client addresses.
- Frozen accounts cannot sign in, send, receive, or use the faucet.

### Operating

- Refuses to start unless LND reports a test network (`testnet`,
  `testnet4`, `signet`, `regtest`, `simnet`); `lnd.expected_network` pins
  one. `lnbc` invoices are always refused.
- An append-only SQLite ledger: triggers reject updates, deletes, and
  negative balances, and every entry has an idempotency key.
- An operator page with its own password and optionally its own origin
  (`server.operator_url`): accounts, balances, liabilities against the
  node's balances, freeze, credit, and IP blocks.
- Prometheus metrics (totals only) and `/healthz`, optionally on a private
  listener.
- Configuration from one TOML file, with `SATCHEL_<SECTION>__<KEY>`
  environment overrides.

### Packaging

- Release archives for x86_64 and aarch64 Linux with OpenSSL linked in, and
  SHA-256 checksums.
- A container image, `ghcr.io/tee8z/satchel`, for `linux/amd64` and
  `linux/arm64`, built from the release archives and published with each
  release.
- A Nix flake with a package and a NixOS module (`services.satchel`).
- A regtest Docker Compose example (`examples/regtest`) with bitcoind, two
  LND nodes, and Satchel.
- Documentation for operating, configuration, Docker, integrating, and
  abuse protection under `docs/`.

[Unreleased]: https://github.com/tee8z/satchel/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/tee8z/satchel/compare/v0.3.0...v0.3.1
[0.1.0]: https://github.com/tee8z/satchel/releases/tag/v0.1.0

[0.2.0]: https://github.com/tee8z/satchel/compare/v0.1.0...v0.2.0
