# webrtc-sctp 0.17.4 with a fix for the answer to a stream reset (bootlatch)

The published `webrtc-sctp` 0.17.4 crate (the first commit on this branch: the crates.io
tree, published from webrtc-rs/webrtc `e3bc8a6`, path `sctp`), plus one change. bootlatch uses
it through `[patch.crates-io]` until a webrtc-sctp release has a fix for
webrtc-rs/webrtc#961 (open upstream, reported by someone else, same defect).

The change: when the peer resets a stream (closes a data channel), this side answers with its
own Outgoing SSN Reset Request (RFC 8831 6.7). 0.17.4 sent that answer at once, with Sender's
Last Assigned TSN `my_next_tsn - 1`, while messages already written to the stream could still
sit in the pending queue. They got their TSNs later, above the answer's, so the peer counted
them to the stream after the reset (RFC 6525 5.2.2): a browser that reused the closed
channel's id for its next data channel received an old message there. In bootlatch, the
server's libp2p reset of a refused stream arrived on the browser's next stream, which then
failed after the server had already unlocked (bootlatch/bootlatch#627).

Now `reset_streams_if_any` shuts the stream's write side first and, if data of the stream is
still pending, queues the answer behind it as the same zero-length marker `Stream::shutdown`
uses (`PendingQueue::try_push_answer_reset`; when a writer holds the queue's lock, a task
queues it with `push_answer_reset`, since the association lock is held there). A write that
passed `prepare_write` just before the reset is checked again under the queue's lock
(`PendingQueue::append_unless_closed`) and fails with `ErrStreamClosed` instead of landing
behind the answer. The answer queued this way carries no Re-configuration Response Sequence
Number; the separate Reconfiguration Response still answers the peer's request.

A request for a stream this side already reset itself (`Stream::shutdown` queued or sent its
reset, `reset_handled`) is the peer's answer to that reset and gets no answer of its own.
0.17.4 answered it with a second reset, which the peer could receive after it had already
reused the id.

Tests in `src/association/association_test.rs`: `test_assoc_reset_answer_waits_for_queued_data`,
after the one in webrtc-rs/webrtc#961 (0 of 30 runs pass on 0.17.4 as published, 30 of 30 with
the change), and `test_assoc_no_answer_to_the_answer_of_own_reset` (fails on 0.17.4, 3 of 3
runs, passes 20 of 20 with the change). `cargo test --lib` otherwise as on 0.17.4:
`fuzz_artifact_test` fails because the published crate has no fuzz artifacts, and
`test_assoc_unreliable_rexmit_unordered_fragment` failed once in 25 full runs both with and
without the change.

The branch is `bootlatch/webrtc-sctp-0.17.4`, without the old project name the other fork
branches still carry.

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
