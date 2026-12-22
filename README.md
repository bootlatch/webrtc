# dtls 0.17.4 with a limit on early records (bootlatch)

The published `dtls` 0.17.4 crate (the first commit on this branch: the crates.io tree, published
from webrtc-rs/webrtc `e3bc8a6`, path `dtls`), plus one change. bootlatch uses it through
`[patch.crates-io]` until a dtls release has it.

The change: records that arrive before their keys are made wait in a queue until the handshake
is done. 0.17.4 put no limit on it, so a peer that never did the handshake could fill the memory.
Now at most 64 records and 128 KiB of them are kept (`queue_early_packet` in `src/conn/mod.rs`)
and further ones are dropped, as if they had been lost on the way. webrtc-rs/rtc has the same kind
of limit since `1cc463d`. Test: `test_early_records_are_bounded` in `src/conn/conn_test.rs`.

---

<h1 align="center">
 <a href="https://webrtc.rs"><img src="./doc/webrtc.rs.png" alt="WebRTC.rs"></a>
 <br>
</h1>
<p align="center">
 <a href="https://github.com/webrtc-rs/dtls/actions">
  <img src="https://github.com/webrtc-rs/dtls/workflows/cargo/badge.svg">
 </a>
 <a href="https://codecov.io/gh/webrtc-rs/dtls">
  <img src="https://codecov.io/gh/webrtc-rs/dtls/branch/main/graph/badge.svg">
 </a>
 <a href="https://deps.rs/repo/github/webrtc-rs/dtls">
  <img src="https://deps.rs/repo/github/webrtc-rs/dtls/status.svg">
 </a>
 <a href="https://crates.io/crates/dtls">
  <img src="https://img.shields.io/crates/v/dtls.svg">
 </a>
 <a href="https://docs.rs/dtls">
  <img src="https://docs.rs/dtls/badge.svg">
 </a>
 <a href="https://doc.rust-lang.org/1.6.0/complement-project-faq.html#why-dual-mitasl2-license">
  <img src="https://img.shields.io/badge/license-MIT%2FApache--2.0-blue" alt="License: MIT/Apache 2.0">
 </a>
 <a href="https://discord.gg/4Ju8UHdXMs">
  <img src="https://img.shields.io/discord/800204819540869120?logo=discord" alt="Discord">
 </a>
</p>
<p align="center">
 A pure Rust implementation of DTLS. Rewrite <a href="https://github.com/pion/dtls/releases/tag/v2.0.0">Pion</a> DTLS in Rust
</p>
