//! Server-rendered pages and the fragments htmx swaps into them. Every form
//! also works without JavaScript: it posts and gets the whole page back.

use maud::{DOCTYPE, Markup, html};

use super::UserSession;
use super::assets;
use super::protect::pow_fields;
use crate::APP_NAME;
use crate::db::{AccountSummary, Totals};
use crate::handoff::ReturnApp;
use crate::ledger::{Invoice, Payment};
use crate::lnd::NodeBalances;
use crate::qr;
use crate::util::{format_msat, format_time, now};
use crate::wallet::{Faucet, PaymentPreview, Wallet};

/// htmx sends requests to this origin only and leaves styling to our stylesheet.
const HTMX_CONFIG: &str = r#"{"mode":"same-origin","defaultTimeout":35000,"includeIndicatorCSS":false}"#;

fn icon(name: &str) -> Markup {
    let path = match name {
        "lightning" => "m13 2-8 12h6l-1 8 9-12h-7z",
        "arrow-right" => "M5 12h14m-6-6 6 6-6 6",
        "send" => "M6 18 18 6M6 6h12v12",
        "receive" => "M18 6 6 18M6 6v12h12",
        "scan" => {
            "M3 7V5a2 2 0 0 1 2-2h2m10 0h2a2 2 0 0 1 2 2v2m0 10v2a2 2 0 0 1-2 2h-2M7 21H5a2 2 0 0 1-2-2v-2M7 12h10"
        }
        _ => "M3 12h4l3-8 4 16 3-8h4",
    };
    html! {
        svg.ui-icon xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
            path d=(path) {}
        }
    }
}

pub(crate) enum Nav<'a> {
    Visitor,
    Member { username: &'a str, csrf: &'a str },
    Operator { csrf: &'a str },
}

pub(crate) struct Ctx<'a> {
    pub(crate) network: &'a str,
    pub(crate) recovery_url: Option<&'a str>,
    pub(crate) nav: Nav<'a>,
    pub(crate) return_to: Option<&'a ReturnApp>,
}

impl<'a> Ctx<'a> {
    pub(crate) fn visitor(wallet: &'a Wallet) -> Self {
        Self {
            network: &wallet.network_name,
            recovery_url: wallet.recovery_url.as_deref(),
            nav: Nav::Visitor,
            return_to: None,
        }
    }

    pub(crate) fn member(wallet: &'a Wallet, session: &'a UserSession) -> Self {
        Self {
            network: &wallet.network_name,
            recovery_url: wallet.recovery_url.as_deref(),
            nav: Nav::Member {
                username: &session.account.username,
                csrf: &session.csrf,
            },
            return_to: None,
        }
    }

    pub(crate) fn operator(wallet: &'a Wallet, csrf: &'a str) -> Self {
        Self {
            network: &wallet.network_name,
            recovery_url: wallet.recovery_url.as_deref(),
            nav: Nav::Operator { csrf },
            return_to: None,
        }
    }

    pub(crate) fn with_return_to(mut self, return_to: Option<&'a ReturnApp>) -> Self {
        self.return_to = return_to;
        self
    }
}

pub(crate) fn layout(ctx: &Ctx<'_>, title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="robots" content="noindex";
                meta name="htmx-config" content=(HTMX_CONFIG);
                title { (title) " - " (APP_NAME) }
                link rel="stylesheet" href=(assets::url("app.css"));
                link rel="manifest" href=(assets::url("manifest.webmanifest"));
                link rel="icon" type="image/svg+xml" href=(assets::url("icon.svg"));
                link rel="apple-touch-icon" href=(assets::url("apple-touch-icon.png"));
                meta name="theme-color" content="#081230";
                script src=(assets::url("htmx.min.js")) defer {}
                script src=(assets::url("app.js")) defer {}
            }
            body class=(if matches!(ctx.nav, Nav::Operator { .. }) { "operator-page" } else { "wallet-site" })
                data-jsqr-src=(assets::url("jsQR.js")) {
                a.skip-link href="#main" { "Skip to content" }
                div.banner role="note" {
                    strong { "Test network only (" (ctx.network) ")." }
                    span { " Test sats. No real bitcoin." }
                }
                header.top {
                    a.brand href="/" { (APP_NAME) }
                    nav aria-label="Primary" {
                        @match ctx.nav {
                            Nav::Visitor => {
                                a href="/login" aria-current=[(title == "Log in").then_some("page")] { "Log in" }
                                a href="/signup" aria-current=[(title.starts_with("Create ")).then_some("page")] { "Sign up" }
                            }
                            Nav::Member { username, csrf } => {
                                a href="/wallet" aria-current=[(title == "Wallet").then_some("page")] { "Wallet" }
                                a href="/settings" title=(username) aria-current=[(title == "Settings").then_some("page")] { "Settings" }
                                form.inline method="post" action="/logout" {
                                    input type="hidden" name="csrf" value=(csrf);
                                    button.link type="submit" { "Log out" }
                                }
                            }
                            Nav::Operator { csrf } => {
                                a href="/admin" aria-current=[(title == "Operator").then_some("page")] { "Accounts" }
                                form.inline method="post" action="/admin/logout" {
                                    input type="hidden" name="csrf" value=(csrf);
                                    button.link type="submit" { "Log out" }
                                }
                            }
                        }
                    }
                }
                @if let Some(return_to) = ctx.return_to {
                    div.return-bar {
                        a.return-link href=(return_to.url) data-return-app {
                            (icon("arrow-right")) "Return to " (return_to.label)
                        }
                    }
                }
                main #main { (content) }
                div #live-status class="sr-only" role="status" aria-live="polite" aria-atomic="true" {}
                footer {
                    p { "Custodial test wallet · Test sats have no value." }
                    p { "Unaudited software. Never send real bitcoin." }
                    @if let Some(url) = ctx.recovery_url {
                        a href=(url) { "Recover 5day4cast entries" }
                    }
                }
            }
        }
    }
}

pub(crate) fn not_found(ctx: &Ctx<'_>) -> Markup {
    layout(
        ctx,
        "Not found",
        html! {
            h1 { "Not found" }
            p { a href="/" { "Go to the start page" } }
        },
    )
}

pub(crate) fn landing(ctx: &Ctx<'_>, domain: &str) -> Markup {
    layout(
        ctx,
        "Test wallet",
        html! {
            section.landing {
                div.hero-icon aria-hidden="true" { (icon("lightning")) }
                p.network-badge { span.status-dot aria-hidden="true" {} (ctx.network) }
                h1 { "Test sats. Real possibilities." }
                p.lead {
                    "Your Lightning wallet for " strong { (ctx.network) } ". "
                    "Pay invoices, try apps, and receive payouts—all from your browser."
                }
                div.address-preview {
                    span.eyebrow { "A Lightning Address of your own" }
                    code { "you@" (domain) }
                }
                div.hero-actions {
                    a.button href="/signup" { "Create a wallet" (icon("arrow-right")) }
                    a.button.secondary href="/login" { "Log in" }
                    p.muted { "Use a password or your Nostr signer." }
                }
            }
        },
    )
}

fn nostr_button(mode: &str, label: &str, csrf: Option<&str>, next: Option<&str>) -> Markup {
    html! {
        div.nostr {
            button.secondary type="button" data-nostr=(mode) data-csrf=[csrf] data-next=[next] { (label) }
            p.nostr-status role="status" {}
        }
    }
}

pub(crate) fn signup(ctx: &Ctx<'_>, domain: &str, error: Option<&str>, username: &str, next: &str) -> Markup {
    signup_with(ctx, domain, error, username, None, next)
}

/// Another app handed over a Nostr key no wallet uses yet. The sign-up form
/// then holds a server-side token for the key instead of a password.
pub(crate) struct HandoffSignup<'a> {
    pub(crate) token: &'a str,
    pub(crate) npub: &'a str,
}

pub(crate) fn signup_with(
    ctx: &Ctx<'_>,
    domain: &str,
    error: Option<&str>,
    username: &str,
    handoff: Option<&HandoffSignup<'_>>,
    next: &str,
) -> Markup {
    let title = if handoff.is_some() {
        "Create your wallet"
    } else {
        "Create a wallet"
    };
    layout(
        ctx,
        title,
        html! {
            h1 { (title) }
            @if let Some(handoff) = handoff {
                p {
                    "No wallet uses your Nostr key " code { (handoff.npub) } " yet. Choose a username for your "
                    "Lightning Address; next time the same key signs you in."
                }
            }
            @if let Some(error) = error { p.error role="alert" { (error) } }
            form.card method="post" action="/signup" {
                input type="hidden" name="next" value=(next);
                label for="username" { "Username" }
                div.with-suffix {
                    input #username name="username" required minlength="3" maxlength="32" value=(username)
                        autocomplete="username" autocapitalize="none" spellcheck="false";
                    span { "@" (domain) }
                }
                @if let Some(handoff) = handoff {
                    input type="hidden" name="handoff" value=(handoff.token);
                } @else {
                    label for="password" { "Password (at least 10 characters)" }
                    input #password type="password" name="password" required minlength="10" autocomplete="new-password";
                    label for="confirm" { "Repeat the password" }
                    input #confirm type="password" name="confirm" required minlength="10" autocomplete="new-password";
                }
                (pow_fields())
                button type="submit" { "Create wallet" }
            }
            @if handoff.is_none() {
                section.card {
                    p { "Or sign up with a Nostr signer extension (NIP-07), using the username above:" }
                    (nostr_button("signup", "Sign up with Nostr", None, Some(next)))
                }
            }
            p { "Already have a wallet? " a href=(auth_link("/login", next)) { "Log in" } }
        },
    )
}

fn auth_link(path: &str, next: &str) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("next", next)
        .finish();
    format!("{path}?{query}")
}

/// `next` is the local path to open after logging in.
pub(crate) fn login(ctx: &Ctx<'_>, error: Option<&str>, username: &str, next: &str) -> Markup {
    layout(
        ctx,
        "Log in",
        html! {
            h1 { "Log in" }
            @if let Some(error) = error { p.error role="alert" { (error) } }
            form.card method="post" action="/login" {
                input type="hidden" name="next" value=(next);
                label for="username" { "Username" }
                input #username name="username" required value=(username) autocomplete="username"
                    autocapitalize="none" spellcheck="false";
                label for="password" { "Password" }
                input #password type="password" name="password" required autocomplete="current-password";
                button type="submit" { "Log in" }
            }
            section.card {
                p { "Linked a Nostr key? Log in with your signer extension:" }
                (nostr_button("login", "Log in with Nostr", None, Some(next)))
            }
            p { "New here? " a href=(auth_link("/signup", next)) { "Create a wallet" } }
        },
    )
}

pub(crate) fn balance(balance_msat: i64, out_of_band: bool) -> Markup {
    html! {
        span #balance hx-swap-oob=[out_of_band.then_some("true")] { (format_msat(balance_msat)) " " span.balance-unit { "sats" } }
    }
}

fn describe(payment: &Payment) -> String {
    let incoming = payment.direction == "in";
    let what = match (payment.kind.as_str(), incoming) {
        ("faucet", _) => "Faucet".to_owned(),
        ("operator", _) => "Credit from the operator".to_owned(),
        ("internal", true) => format!("From {}", payment.counterparty),
        ("internal", false) => format!("To {}", payment.counterparty),
        (_, true) => "Received over Lightning".to_owned(),
        (_, false) if payment.counterparty.is_empty() => "Sent over Lightning".to_owned(),
        (_, false) => format!("Sent to {}", payment.counterparty),
    };
    if payment.memo.is_empty() {
        what
    } else {
        format!("{what}: {}", payment.memo)
    }
}

pub(crate) fn history(payments: &[Payment], out_of_band: bool) -> Markup {
    html! {
        section.card #history hx-swap-oob=[out_of_band.then_some("true")] {
            h2 { "Activity" }
            @if payments.is_empty() {
                div.empty-state {
                    (icon("activity"))
                    p { "Your first payment starts here" }
                    p.muted { "Send or receive test sats to see your activity." }
                }
            } @else {
                ul.history {
                    @for payment in payments {
                        @let incoming = payment.direction == "in";
                        li title=[payment.payment_hash.as_deref()] {
                            span.what { (describe(payment)) }
                            span.amount.in[incoming].out[!incoming] {
                                (if incoming { "+" } else { "-" }) (format_msat(payment.amount_msat))
                            }
                            span.when { (format_time(payment.created_at)) }
                            span.state {
                                @match payment.status.as_str() {
                                    "pending" => { "pending" }
                                    "failed" => { "failed" @if let Some(failure) = &payment.failure { ": " (failure) } }
                                    _ => {
                                        @if payment.fee_msat > 0 { "fee " (format_msat(payment.fee_msat)) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) enum ReceiveState<'a> {
    Form {
        error: Option<&'a str>,
        amount: &'a str,
        memo: &'a str,
    },
    Invoice(&'a Invoice),
}

pub(crate) fn receive_section(csrf: &str, state: &ReceiveState<'_>) -> Markup {
    html! {
        section.card #receive {
            h2 { "Receive sats" }
            @match state {
                ReceiveState::Form { error, amount, memo } => {
                    form method="post" action="/wallet/receive" hx-post="/wallet/receive" hx-target="#receive"
                        hx-swap="outerHTML" hx-disable="find button" {
                        input type="hidden" name="csrf" value=(csrf);
                        label for="receive-amount" { "Amount (sats)" }
                        input #receive-amount name="amount_sat" inputmode="numeric" required value=(amount)
                            placeholder="1000";
                        label for="receive-memo" { "Note (optional)" }
                        input #receive-memo name="memo" maxlength="140" value=(memo);
                        button type="submit" { "Create invoice" }
                    }
                    @if let Some(error) = error { p.error role="alert" { (error) } }
                }
                ReceiveState::Invoice(invoice) => {
                    p { "Invoice for " strong { (format_msat(invoice.amount_msat)) " sats" } }
                    (qr::svg(&format!("lightning:{}", invoice.bolt11).to_uppercase(), "Invoice QR code"))
                    textarea.code readonly rows="4" aria-label="Invoice" { (invoice.bolt11) }
                    p.actions {
                        button.secondary type="button" data-copy=(invoice.bolt11) { "Copy invoice" }
                        a href="/wallet" { "New invoice" }
                    }
                    (invoice_status(invoice))
                }
            }
        }
    }
}

/// Polls every two seconds while the invoice is open; the answer replaces it.
pub(crate) fn invoice_status(invoice: &Invoice) -> Markup {
    html! {
        @match invoice.state.as_str() {
            "settled" => {
                p.ok #invoice-status role="status" { "Paid: " (format_msat(invoice.amount_msat)) " sats received." }
            }
            "canceled" => { p.error #invoice-status role="status" { "This invoice was canceled." } }
            _ if invoice.expires_at <= now() => {
                p.error #invoice-status role="status" { "This invoice expired." }
            }
            _ => {
                p.muted #invoice-status role="status" hx-get=(format!("/wallet/invoice/{}", invoice.payment_hash))
                    hx-trigger="every 2s" hx-swap="outerHTML" {
                    "Waiting for payment. Expires " (format_time(invoice.expires_at)) "."
                }
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct SendValues<'a> {
    pub(crate) destination: &'a str,
    pub(crate) amount: &'a str,
    pub(crate) fixed_amount: bool,
    pub(crate) comment: &'a str,
    /// The amount, description, and expiry supplied by a deep link.
    pub(crate) details: Option<Markup>,
}

pub(crate) fn send_section(
    csrf: &str,
    key: &str,
    values: &SendValues<'_>,
    result: Option<Result<&Payment, &str>>,
    return_to: Option<&ReturnApp>,
) -> Markup {
    if let Some(Ok(payment)) = result {
        return html! {
            section.card.payment-review #send {
                p.eyebrow { "Your payment" }
                h2.review-amount { (format_msat(payment.amount_msat)) " " span { "sats" } }
                (payment_status(payment))
                div.payment-done-actions {
                    @if let Some(ret) = return_to {
                        a.button href=(ret.url) data-return-app {
                            "Return to " (ret.label) (icon("arrow-right"))
                        }
                    }
                    a.button.secondary href="/wallet" { "Back to wallet" }
                }
            }
        };
    }
    html! {
        section.card #send {
            h2 { "Send sats" }
            @if let Some(details) = &values.details { div data-invoice-details { (details) } }
            p.muted { "Paste a payment request. You’ll review the details before sending." }
            form method="post" action="/wallet/send/review" hx-post="/wallet/send/review" hx-target="#send" hx-swap="outerHTML"
                hx-disable="find button" {
                input type="hidden" name="csrf" value=(csrf);
                input type="hidden" name="key" value=(key);
                label for="send-to" { "To" }
                textarea #send-to name="destination" rows="3" required autocapitalize="none" spellcheck="false" {
                    (values.destination)
                }
                (scanner("send-to"))
                p.muted.field-help { "Lightning invoice, name@example.com, or LNURL" }
                label for="send-amount" { "Amount (sats)" }
                input #send-amount name=[(!values.fixed_amount).then_some("amount_sat")] inputmode="numeric" value=(values.amount) readonly[values.fixed_amount]
                    placeholder="Enter an amount" aria-describedby="amount-help";
                p.muted.field-help #amount-help {
                    @if values.fixed_amount { "Amount set by the invoice." }
                    @else { "Enter an amount for an address or an invoice without an amount." }
                }
                label for="send-comment" { "Note to recipient (optional)" }
                input #send-comment name="comment" maxlength="140" value=(values.comment);
                button type="submit" { "Review payment" (icon("arrow-right")) }
            }
            @match result {
                Some(Ok(payment)) => { (payment_status(payment)) }
                Some(Err(message)) => { p.error role="alert" { (message) } }
                None => {}
            }
        }
    }
}

pub(crate) fn send_review(
    csrf: &str,
    key: &str,
    values: &SendValues<'_>,
    preview: &PaymentPreview,
    network: &str,
) -> Markup {
    let sats = |msat| format_msat(i64::try_from(msat).unwrap_or(i64::MAX));
    html! {
        section.card.payment-review #send {
            p.eyebrow { "Review payment" }
            h2.review-amount { (sats(preview.amount_msat)) " " span { "sats" } }
            p.network-badge { span.status-dot aria-hidden="true" {} (network) }
            dl.review-details {
                dt { "To" } dd { (preview.recipient) }
                @if !preview.description.is_empty() { dt { "Note" } dd { (preview.description) } }
                dt { "Maximum fee" } dd { (sats(preview.fee_limit_msat)) " sats" }
                dt { "Maximum total" } dd.total { (sats(preview.amount_msat.saturating_add(preview.fee_limit_msat))) " sats" }
            }
            p.muted {
                @if preview.fee_limit_msat == 0 { "No routing fee will be charged." }
                @else { "The final fee may be lower. Any unused fee allowance stays in your balance." }
            }
            @for (action, label, secondary) in [("/wallet/send", "Confirm and send", false), ("/wallet/send/edit", "Edit payment", true)] {
                form method="post" action=(action) hx-post=(action) hx-target="#send" hx-swap="outerHTML" hx-disable="find button" {
                    input type="hidden" name="csrf" value=(csrf);
                    input type="hidden" name="key" value=(key);
                    input type="hidden" name="destination" value=(values.destination);
                    input type="hidden" name="amount_sat" value=(if values.fixed_amount { "" } else { values.amount });
                    input type="hidden" name="comment" value=(values.comment);
                    input type="hidden" name="max_fee_msat" value=(preview.fee_limit_msat);
                    button.secondary[secondary] type="submit" { (label) }
                }
            }
        }
    }
}

/// A camera QR scanner that fills the field `target`. Shown on phone/tablet
/// screens when `app.js` finds camera support (using `BarcodeDetector` or the
/// bundled `jsQR` fallback).
fn scanner(target: &str) -> Markup {
    html! {
        div.scan hidden data-scanner {
            button.secondary type="button" data-scan=(target) { (icon("scan")) "Scan a QR code" }
            div hidden data-scan-view {
                video.qr playsinline muted aria-label="Camera preview" {}
                button.secondary type="button" data-scan-stop { "Stop scanning" }
            }
            p.muted.scan-status role="status" hidden {}
        }
    }
}

/// A camera QR scanner on the wallet home screen that opens the scanned
/// Lightning invoice, address, or LNURL directly on the Send page.
fn home_scanner() -> Markup {
    html! {
        div.scan.scan-home hidden data-scanner {
            button.secondary.scan-trigger type="button" data-scan-launch="/launch/lightning/" {
                (icon("scan")) "Scan QR code"
            }
            div hidden data-scan-view {
                video.qr playsinline muted aria-label="Camera preview" {}
                button.secondary type="button" data-scan-stop { "Stop scanning" }
            }
            p.muted.scan-status role="status" hidden {}
        }
    }
}

/// Polls every two seconds while the payment is pending.
pub(crate) fn payment_status(payment: &Payment) -> Markup {
    html! {
        @match payment.status.as_str() {
            "succeeded" => {
                p.ok #payment-status role="status" {
                    "Sent " (format_msat(payment.amount_msat)) " sats"
                    @if !payment.counterparty.is_empty() { " to " (payment.counterparty) }
                    @if payment.fee_msat > 0 { " (fee " (format_msat(payment.fee_msat)) " sats)" }
                    "."
                }
            }
            "failed" => {
                p.error #payment-status role="alert" {
                    "Payment failed: " (payment.failure.as_deref().unwrap_or("unknown reason"))
                    " Your sats are back in your balance."
                }
            }
            _ => {
                p.muted #payment-status role="status" hx-get=(format!("/wallet/payment/{}", payment.id))
                    hx-trigger="every 2s" hx-swap="outerHTML" {
                    "Payment in flight: " (format_msat(payment.amount_msat + payment.fee_limit_msat))
                    " sats held, including the fee budget."
                }
            }
        }
    }
}

pub(crate) fn faucet_section(
    csrf: &str,
    key: &str,
    amount_msat: i64,
    result: Option<Result<&Payment, &str>>,
) -> Markup {
    html! {
        section.card #faucet {
            h2 { "Faucet" }
            p { "Get " (format_msat(amount_msat)) " test sats from the operator, a few times a day." }
            form method="post" action="/wallet/faucet" hx-post="/wallet/faucet" hx-target="#faucet" hx-swap="outerHTML"
                hx-disable="find button" {
                input type="hidden" name="csrf" value=(csrf);
                input type="hidden" name="key" value=(key);
                button type="submit" { "Get test sats" }
            }
            @match result {
                Some(Ok(payment)) => {
                    p.ok role="status" { "Added " (format_msat(payment.amount_msat)) " test sats." }
                }
                Some(Err(message)) => { p.error role="alert" { (message) } }
                None => {}
            }
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum WalletView {
    #[default]
    Home,
    Send,
    Receive,
}

pub(crate) struct WalletPage<'a> {
    pub(crate) view: WalletView,
    pub(crate) address: &'a str,
    pub(crate) lnurl: &'a str,
    pub(crate) balance_msat: i64,
    pub(crate) frozen: bool,
    pub(crate) history: &'a [Payment],
    pub(crate) receive: Markup,
    pub(crate) send: Markup,
    pub(crate) faucet: Option<Markup>,
    pub(crate) faucet_open: bool,
}

/// A compact context line on action pages; it also receives balance updates.
pub(crate) fn action_heading(title: &str, balance_msat: i64, frozen: bool) -> Markup {
    html! {
        a.back-link href="/wallet" { (icon("arrow-right")) "Back to wallet" }
        h1 { (title) }
        p.action-balance { "Available: " (balance(balance_msat, false)) }
        @if frozen {
            p.error role="alert" { "This account is frozen: it cannot send or receive. Contact the operator." }
        }
    }
}

fn wallet_address(address: &str, lnurl: &str, show_qr: bool) -> Markup {
    html! {
        p.label { "Your Lightning Address" }
        p.address {
            code { (address) }
            button.secondary type="button" data-copy=(address) { "Copy" }
        }
        @if show_qr {
            details {
                summary { "Show address QR code" }
                (qr::svg(lnurl, "Lightning Address QR code"))
                textarea.code readonly rows="3" aria-label="LNURL" { (lnurl) }
            }
        }
    }
}

pub(crate) fn wallet(ctx: &Ctx<'_>, page: &WalletPage<'_>) -> Markup {
    let title = match page.view {
        WalletView::Home => "Wallet",
        WalletView::Send => "Send",
        WalletView::Receive => "Receive",
    };
    layout(
        ctx,
        title,
        html! {
            @match page.view {
                WalletView::Home => {
                    div.page-heading {
                        h1 { "Your wallet" }
                        p.network-badge { span.status-dot aria-hidden="true" {} (ctx.network) }
                    }
                    section.card.summary {
                        p.label { "Available balance" }
                        p.balance { (balance(page.balance_msat, false)) }
                        @if page.frozen {
                            p.error role="alert" { "This account is frozen: it cannot send or receive. Contact the operator." }
                        }
                        div.wallet-actions role="group" aria-label="Wallet actions" {
                            a.button href="/wallet/send" { (icon("send")) "Send" }
                            a.button.secondary href="/wallet/receive" { (icon("receive")) "Receive" }
                        }
                        (home_scanner())
                        (wallet_address(page.address, page.lnurl, false))
                    }
                    (history(page.history, false))
                    @if let Some(faucet) = &page.faucet {
                        details.faucet-drawer open[page.faucet_open] {
                            summary { "Need test sats?" }
                            (faucet)
                        }
                    }
                }
                WalletView::Send => {
                    (action_heading("Send", page.balance_msat, page.frozen))
                    (page.send)
                }
                WalletView::Receive => {
                    (action_heading("Receive", page.balance_msat, page.frozen))
                    section.card.summary {
                        (wallet_address(page.address, page.lnurl, true))
                    }
                    (page.receive)
                }
            }
        },
    )
}

pub(crate) struct SettingsPage<'a> {
    pub(crate) address: &'a str,
    pub(crate) created_at: i64,
    pub(crate) npub: Option<&'a str>,
    pub(crate) has_password: bool,
    pub(crate) csrf: &'a str,
    pub(crate) message: Option<Result<&'a str, &'a str>>,
}

pub(crate) fn settings(ctx: &Ctx<'_>, page: &SettingsPage<'_>) -> Markup {
    layout(
        ctx,
        "Settings",
        html! {
            h1 { "Settings" }
            @match page.message {
                Some(Ok(message)) => { p.ok role="status" { (message) } }
                Some(Err(message)) => { p.error role="alert" { (message) } }
                None => {}
            }
            section.card {
                h2 { "Account" }
                dl {
                    dt { "Lightning Address" } dd { code { (page.address) } }
                    dt { "Created" } dd { (format_time(page.created_at)) }
                }
            }
            section.card {
                h2 { "Nostr login" }
                @if let Some(npub) = page.npub {
                    p { "Linked key:" }
                    p { code.wrap { (npub) } }
                    @if page.has_password {
                        form method="post" action="/settings/nostr/unlink" {
                            input type="hidden" name="csrf" value=(page.csrf);
                            button.danger type="submit" { "Unlink this key" }
                        }
                    } @else {
                        p.muted { "Set a password below before unlinking Nostr." }
                    }
                } @else {
                    p { "Link a Nostr key to log in with a NIP-07 signer extension." }
                    (nostr_button("link", "Link Nostr signer", Some(page.csrf), None))
                }
            }
            section.card {
                h2 { @if page.has_password { "Change password" } @else { "Set a password" } }
                form method="post" action="/settings/password" {
                    input type="hidden" name="csrf" value=(page.csrf);
                    @if page.has_password {
                        label for="current" { "Current password" }
                        input #current type="password" name="current" required autocomplete="current-password";
                    }
                    label for="new" { "New password (at least 10 characters)" }
                    input #new type="password" name="new" required minlength="10" autocomplete="new-password";
                    label for="confirm" { "Repeat the new password" }
                    input #confirm type="password" name="confirm" required minlength="10" autocomplete="new-password";
                    button type="submit" { "Save password" }
                }
            }
        },
    )
}

pub(crate) fn admin_login(ctx: &Ctx<'_>, error: Option<&str>) -> Markup {
    layout(
        ctx,
        "Operator login",
        html! {
            h1 { "Operator login" }
            @if let Some(error) = error { p.error role="alert" { (error) } }
            form.card method="post" action="/admin/login" {
                label for="password" { "Operator password" }
                input #password type="password" name="password" required autocomplete="current-password";
                button type="submit" { "Log in" }
            }
        },
    )
}

pub(crate) struct AdminPage<'a> {
    pub(crate) csrf: &'a str,
    pub(crate) totals: &'a Totals,
    /// The node's balances and when they were read.
    pub(crate) node: Option<(NodeBalances, i64)>,
    pub(crate) accounts: &'a [AccountSummary],
    pub(crate) search: &'a str,
    pub(crate) faucet: Faucet,
    pub(crate) notice: Option<Result<&'a str, &'a str>>,
    /// Blocks and the busiest client addresses.
    pub(crate) protections: Markup,
}

pub(crate) fn admin_dashboard(ctx: &Ctx<'_>, page: &AdminPage<'_>) -> Markup {
    let totals = page.totals;
    let sats = |msat: u64| format_msat(i64::try_from(msat).unwrap_or(i64::MAX));
    layout(
        ctx,
        "Operator",
        html! {
            h1 { "Operator" }
            @match page.notice {
                Some(Ok(message)) => { p.ok role="status" { (message) } }
                Some(Err(message)) => { p.error role="alert" { (message) } }
                None => {}
            }
            section.card {
                h2 { "Totals" }
                dl {
                    dt { "Accounts" } dd { (totals.accounts) " (" (totals.frozen_accounts) " frozen)" }
                    dt { "Liabilities (sum of balances)" } dd { (format_msat(totals.liabilities_msat)) " sats" }
                    @match page.node {
                        Some((node, read_at)) => {
                            @let cover = i64::try_from(node.channel_local_msat).unwrap_or(i64::MAX) - totals.liabilities_msat;
                            dt { "Node channel balance (local)" } dd { (sats(node.channel_local_msat)) " sats" }
                            dt { "Channel balance minus liabilities" }
                            dd.error[cover < 0] { (format_msat(cover)) " sats" }
                            dt { "Node on-chain (confirmed)" } dd { (format_msat(i64::try_from(node.onchain_confirmed_sat.saturating_mul(1000)).unwrap_or(i64::MAX))) " sats" }
                            dt { "Node balances read" }
                            dd.error[read_at < now() - 300] { (format_time(read_at)) }
                        }
                        None => { dt { "Node balance" } dd.error { "not read yet (checked every minute)" } }
                    }
                    dt { "Pending payments" } dd { (totals.pending_payments) }
                    dt { "Open invoices" } dd { (totals.open_invoices) }
                    dt { "Faucet" }
                    dd {
                        @if page.faucet.enabled {
                            "On: " (sats(page.faucet.amount_msat)) " sats per grant, "
                            (sats(page.faucet.per_account_daily_msat)) " per account, "
                            (sats(page.faucet.per_address_daily_msat)) " per address and "
                            (sats(page.faucet.global_daily_msat)) " overall per 24 h; "
                            (format_msat(totals.faucet_last_day_msat)) " given in the last 24 h."
                        } @else { "Off" }
                    }
                }
            }
            (page.protections)
            form.search method="get" action="/admin" {
                label for="q" { "Find accounts" }
                input #q name="q" value=(page.search) placeholder="username or sign-up address";
                button.secondary type="submit" { "Search" }
            }
            div.table tabindex="0" role="region" aria-label="Accounts" {
                table {
                    thead {
                        tr {
                            th scope="col" { "Account" } th scope="col" { "Balance" } th scope="col" { "Login" } th scope="col" { "Created" } th scope="col" { "Signed up from" }
                            th scope="col" { "Actions" }
                        }
                    }
                    tbody {
                        @for account in page.accounts {
                            tr.frozen[account.frozen] {
                                td { (account.username) @if account.frozen { " (frozen)" } }
                                td.num { (format_msat(account.balance_msat)) }
                                td {
                                    @if account.has_password { "password " }
                                    @if account.has_nostr { "nostr" }
                                }
                                td { (format_time(account.created_at)) }
                                td { code { (account.signup_client.as_deref().unwrap_or("-")) } }
                                td.actions {
                                    form.inline method="post" action=(format!("/admin/accounts/{}/freeze", account.id)) {
                                        input type="hidden" name="csrf" value=(page.csrf);
                                        input type="hidden" name="frozen" value=(if account.frozen { "0" } else { "1" });
                                        @if account.frozen {
                                            button.secondary type="submit" { "Unfreeze" }
                                        } @else {
                                            button.danger type="submit" { "Freeze" }
                                        }
                                    }
                                    form.inline method="post" action=(format!("/admin/accounts/{}/credit", account.id)) {
                                        input type="hidden" name="csrf" value=(page.csrf);
                                        input name="amount_sat" inputmode="numeric" required placeholder="sats" size="7"
                                            aria-label=(format!("Credit {} with sats", account.username));
                                        input name="note" maxlength="140" placeholder="note" size="10" aria-label="Note";
                                        button.secondary type="submit" { "Credit" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

#[cfg(test)]
mod tests {
    const APP_CSS: &str = include_str!("../../assets/app.css");

    fn parse_hex(hex: &str) -> [f64; 3] {
        let hex = hex.trim().strip_prefix('#').expect("hex color");
        assert_eq!(hex.len(), 6, "expected 6-digit hex, got #{hex}");
        let ch = |i| f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
        [ch(0), ch(2), ch(4)]
    }

    fn contrast(a: &str, b: &str) -> f64 {
        let lum = |hex: &str| {
            let [r, g, b] = parse_hex(hex).map(|c| {
                if c <= 0.03928 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (la, lb) = (lum(a), lum(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    fn css_var(name: &str) -> String {
        let start = APP_CSS.find(":root {").expect(":root block");
        let close = APP_CSS[start..].find('}').expect("closing brace");
        for line in APP_CSS[start..start + close].lines() {
            if let Some((k, v)) = line.split_once(':')
                && k.trim() == name
            {
                return v.trim().trim_end_matches(';').to_owned();
            }
        }
        panic!("missing {name} in :root");
    }

    #[test]
    fn seventies_weather_theme_tokens_meet_wcag_aa() {
        let page = css_var("--page");
        let card = css_var("--card");
        let ink = css_var("--ink");
        let muted = css_var("--muted");
        let field = css_var("--field");
        let field_ink = css_var("--field-ink");
        let accent = css_var("--accent");
        let accent_ink = css_var("--accent-ink");
        let sats = css_var("--sats");
        let ok = css_var("--ok");
        let ok_bg = css_var("--ok-bg");
        let error = css_var("--error");
        let error_bg = css_var("--error-bg");
        let danger_fill = css_var("--danger-fill");
        let danger_ink = css_var("--danger-ink");
        let warn_bg = css_var("--warn-bg");
        let warn_ink = css_var("--warn-ink");

        // Coordinator 70s broadcast weather anchors (styles.css + newscast.css)
        assert_eq!(page, "#081230");
        assert_eq!(card, "#1b2f7a");
        assert_eq!(ink, "#fff4dc");
        assert_eq!(accent, "#ffc93c");
        assert_eq!(sats, "#ff9d2b");

        for (label, fg, bg, min) in [
            ("ink on page", &ink, &page, 4.5),
            ("ink on card slab", &ink, &card, 4.5),
            ("muted on page", &muted, &page, 4.5),
            ("muted on card slab", &muted, &card, 4.5),
            ("field-ink on cream field", &field_ink, &field, 4.5),
            ("accent on page", &accent, &page, 4.5),
            ("accent on card slab", &accent, &card, 4.5),
            ("accent-ink on accent", &accent_ink, &accent, 4.5),
            ("sats on card slab", &sats, &card, 4.5),
            ("ok on card slab", &ok, &card, 4.5),
            ("ok on ok-bg", &ok, &ok_bg, 4.5),
            ("error on error-bg", &error, &error_bg, 4.5),
            ("danger-ink on danger-fill", &danger_ink, &danger_fill, 4.5),
            ("warn-ink on warn-bg", &warn_ink, &warn_bg, 4.5),
        ] {
            let ratio = contrast(fg, bg);
            assert!(ratio >= min, "{label} ({fg} on {bg}) contrast {ratio:.2}:1 < {min}:1");
        }
    }
}
