use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use chrono::Utc;
use futures::executor::block_on;

use super::*;
use crate::schema::ClientContext;

struct RecordingSink {
    calls: AtomicUsize,
    fail: AtomicBool,
}

impl RecordingSink {
    fn new(fail: bool) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            fail: AtomicBool::new(fail),
        }
    }
}

impl TelemetrySink for RecordingSink {
    fn send_batch<'a>(
        &'a self,
        _batch: &'a BatchRequest,
        _auth: &'a TelemetryAuth,
    ) -> SinkFuture<'a, Result<(), TelemetryError>> {
        box_sink_future(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.fail.load(Ordering::SeqCst) {
                Err(TelemetryError::Permanent {
                    status: None,
                    message: "boom".to_string(),
                })
            } else {
                Ok(())
            }
        })
    }
}

fn sample_batch() -> BatchRequest {
    BatchRequest::new(ClientContext::default(), Vec::new(), 0, Utc::now())
}

#[test]
fn noop_sink_returns_ok() {
    let result = block_on(NoopSink.send_batch(&sample_batch(), &TelemetryAuth::anonymous()));
    assert!(result.is_ok());
}

#[test]
fn fanout_sink_calls_shadow_even_when_primary_fails() {
    let primary = Arc::new(RecordingSink::new(true));
    let shadow = Arc::new(RecordingSink::new(false));
    let fanout = FanoutSink::new(primary.clone(), shadow.clone());

    let result = block_on(fanout.send_batch(&sample_batch(), &TelemetryAuth::anonymous()));
    assert!(result.is_err());
    assert_eq!(primary.calls.load(Ordering::SeqCst), 1);
    assert_eq!(shadow.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn fanout_sink_returns_ok_when_only_shadow_fails() {
    let primary = Arc::new(RecordingSink::new(false));
    let shadow = Arc::new(RecordingSink::new(true));
    let fanout = FanoutSink::new(primary.clone(), shadow.clone());

    let result = block_on(fanout.send_batch(&sample_batch(), &TelemetryAuth::anonymous()));
    assert!(result.is_ok());
    assert_eq!(primary.calls.load(Ordering::SeqCst), 1);
    assert_eq!(shadow.calls.load(Ordering::SeqCst), 1);
}
