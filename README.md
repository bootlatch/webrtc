# webrtc-sctp 0.17.5 with two fixes for stream resets (bootlatch)

The published `webrtc-sctp` 0.17.5 crate (the first commit on this branch: the crates.io tree,
published from webrtc-rs/webrtc `ab3e6def`, path `sctp`), plus two changes. bootlatch uses it through
`[patch.crates-io]` until a webrtc-sctp release has both. The other changes of the branch before it
(`bootlatch/webrtc-sctp-0.17.4`) are in 0.17.5.

The first change: a peer's request to reset a stream can overtake the last data of the stream. It is
then held until the data is in. 0.17.5 performs it at that point, but never resets its own side of the
stream, and closing the stream later does not do it either. The peer's data channel then never
finishes closing (RFC 8831 6.7). Now this side's reset follows, as it does for a request that did
not have to wait. Test: `test_held_reset_is_followed_by_own_reset` in
`src/association/association_internal/association_internal_test.rs`.

The second change: a write checks that the stream is open, splits its data into chunks and then
queues them. If the peer's reset is handled in between, on another thread, 0.17.5 queues the data
behind this side's reset, where the peer takes it for data of the next stream with the same
identifier (the rest of webrtc-rs/webrtc#961). Now the write takes its place in the queue first
and then checks again, so it is either in front of the reset or fails with `ErrStreamClosed`
(`PendingQueue::append_unless_closed`). Test: `test_stream_reset_during_write_refuses_the_data` in
`src/stream/stream_test.rs`. With a writer that never pauses, 3,944 of 20,000 resets had data behind
them with 4-byte messages and 19,978 of 20,000 with 16 KiB, and none with the change. With 20 us
between writes it was none of 20,000 in both.

Both tests fail on 0.17.5 as published. `cargo test --lib` passes otherwise, except
`fuzz_artifact_test`, which fails on the published crate too because it has no fuzz artifacts.

Not proposed upstream yet.

---

<h1 align="center">
 <a href="https://webrtc.rs"><img src="./doc/webrtc.rs.png" alt="WebRTC.rs"></a>
 <br>
</h1>
<p align="center">
 <a href="https://github.com/webrtc-rs/sctp/actions">
  <img src="https://github.com/webrtc-rs/sctp/workflows/cargo/badge.svg">
 </a>
 <a href="https://codecov.io/gh/webrtc-rs/sctp">
  <img src="https://codecov.io/gh/webrtc-rs/sctp/branch/main/graph/badge.svg">
 </a>
 <a href="https://deps.rs/repo/github/webrtc-rs/sctp">
  <img src="https://deps.rs/repo/github/webrtc-rs/sctp/status.svg">
 </a>
 <a href="https://crates.io/crates/webrtc-sctp">
  <img src="https://img.shields.io/crates/v/webrtc-sctp.svg">
 </a>
 <a href="https://docs.rs/webrtc-sctp">
  <img src="https://docs.rs/webrtc-sctp/badge.svg">
 </a>
 <a href="https://doc.rust-lang.org/1.6.0/complement-project-faq.html#why-dual-mitasl2-license">
  <img src="https://img.shields.io/badge/license-MIT%2FApache--2.0-blue" alt="License: MIT/Apache 2.0">
 </a>
 <a href="https://discord.gg/4Ju8UHdXMs">
  <img src="https://img.shields.io/discord/800204819540869120?logo=discord" alt="Discord">
 </a>
</p>
<p align="center">
 A pure Rust implementation of SCTP. Rewrite <a href="https://github.com/pion/sctp/releases/tag/v1.7.12">Pion</a> SCTP in Rust
</p>
