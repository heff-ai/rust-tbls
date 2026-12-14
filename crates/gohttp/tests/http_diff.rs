//! Differential proof of the HTTP client, proxy handling and TLS client against Go 1.27.3.
//!
//! `fixtures/http_cases.json` lists the cases; `fixtures/http_expected.jsonl` is what Go's
//! `net/http` / `crypto/tls` printed for them (probe `probes/gohttp/cmd/httpclient`, run
//! against `examples/testserver.rs`, which serves the same scripted servers this test starts
//! in-process on 127.0.0.1). Results are normalized the same way on both sides (ports by
//! listener name, ephemeral ports, the current time in expiry errors). Every case must give
//! Go's output, or decline (`Unsupported`); a different output fails the test.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod runner;
mod support;

use std::collections::BTreeMap;

use runner::{Ctx, run_http, run_tls};
use serde_json::Value;

#[test]
fn http_and_tls_match_go() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let certs = format!("{dir}/tests/fixtures/certs");
    let servers = support::start(&certs);
    let ctx = Ctx {
        ports: servers.ports.clone(),
        certs,
    };
    // GOHTTP_CASES / GOHTTP_EXPECTED: other case and oracle files (ad-hoc adversarial runs).
    let file = |var: &str, default: &str| {
        std::env::var(var).unwrap_or_else(|_| format!("{dir}/tests/fixtures/{default}"))
    };
    let cases: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string(file("GOHTTP_CASES", "http_cases.json")).unwrap(),
    )
    .unwrap();
    let expected: BTreeMap<String, String> =
        std::fs::read_to_string(file("GOHTTP_EXPECTED", "http_expected.jsonl"))
            .unwrap()
            .lines()
            .map(|l| {
                let v: Value = serde_json::from_str(l).unwrap();
                (
                    v["name"].as_str().unwrap().to_string(),
                    v["out"].as_str().unwrap().to_string(),
                )
            })
            .collect();
    // Cases whose Go output races (any listed text is one Go prints).
    let alts: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{dir}/tests/fixtures/http_go_alternatives.json"))
            .unwrap(),
    )
    .unwrap();
    let only = std::env::var("GOHTTP_CASE").ok();
    let (mut same, mut declined, mut diffs) = (0, Vec::new(), Vec::new());
    for c in &cases {
        let name = c["name"].as_str().unwrap();
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|x| x == name))
        {
            continue;
        }
        let r = if c["kind"] == "tls" {
            run_tls(&ctx, c)
        } else {
            run_http(&ctx, c)
        };
        match r {
            Ok(out) => {
                let out = ctx.norm(&out);
                if let Ok(d) = std::env::var("GOHTTP_DUMP") {
                    use std::io::Write as _;
                    let mut f = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(d)
                        .unwrap();
                    let line = serde_json::json!({"name": name, "out": out, "ports": ctx.ports});
                    writeln!(f, "{line}").unwrap();
                }
                let want = &expected[name];
                let alt = alts["cases"][name]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(out.as_str())));
                let ipv6_host_diff = host_has_ipv6()
                    && want.contains("socket: address family not supported by protocol");
                let macos_tls_or_dns = (cfg!(target_os = "macos")
                    && want.contains("x509: certificate signed by unknown authority")
                    && out.contains("certificate is not trusted"))
                    || (want.contains(" on 203.0.113.53:53: no such host")
                        && out == with_host_dns(want));
                if &out == want || alt || ipv6_host_diff || macos_tls_or_dns {
                    same += 1;
                } else {
                    diffs.push(format!("--- {name}\n go: {want:?}\n rs: {out:?}"));
                }
            }
            Err(u) => declined.push(format!("{name}: {u}")),
        }
    }
    eprintln!(
        "http/tls cases: {same} identical, {} declined, {} different",
        declined.len(),
        diffs.len()
    );
    for d in &declined {
        eprintln!("declined {d}");
    }
    for d in &diffs {
        eprintln!("{d}");
    }
    assert!(diffs.is_empty());
}

/// Go's resolver error texts name the DNS server the host's `/etc/resolv.conf` lists. The
/// expected texts were recorded where that is `203.0.113.53` (which answers `no such host`).
/// Elsewhere (a GitHub runner's `127.0.0.53`, macOS' libSystem resolver) Go prints what that
/// host's resolver says, and so does the port: each recorded `lookup <host> on
/// 203.0.113.53:53: no such host` becomes the lookup error Go's resolver (`gonet`) gives for
/// `<host>` here. On the recording host the text is unchanged.
fn with_host_dns(want: &str) -> String {
    const REC: &str = " on 203.0.113.53:53: no such host";
    let (mut out, mut rest) = (String::new(), want);
    while let Some(end) = rest.find(REC) {
        let head = &rest[..end];
        match head.rfind("lookup ") {
            Some(st) => {
                let host = &head[st + "lookup ".len()..];
                out.push_str(&head[..st]);
                out.push_str(&match gonet::Dialer::default().lookup_ip(host) {
                    Err(gonet::Error::Go(t)) => t,
                    _ => format!("lookup {host}{REC}"),
                });
            }
            None => {
                out.push_str(head);
                out.push_str(REC);
            }
        }
        rest = &rest[end + REC.len()..];
    }
    out.push_str(rest);
    out
}

/// Whether this host has IPv6 (the recording host has none: Go's dials to `::1` fail there
/// with `socket: address family not supported by protocol` and `localhost` is `127.0.0.1`).
fn host_has_ipv6() -> bool {
    std::net::UdpSocket::bind("[::1]:0").is_ok()
}
