use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use reqwest::header::HeaderMap;
use shopify_client::RequestCallbacks;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

#[derive(Clone, Default)]
struct EventLog {
    lines: Arc<Mutex<Vec<String>>>,
}

struct LineVisitor {
    line: String,
}

impl Visit for LineVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.line
            .push_str(&format!("{}={:?} ", field.name(), value));
    }
}

impl Subscriber for EventLog {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut visitor = LineVisitor {
            line: String::new(),
        };
        event.record(&mut visitor);
        self.lines.lock().unwrap().push(visitor.line);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

fn record_lines(run: impl FnOnce()) -> Vec<String> {
    let log = EventLog::default();
    tracing::subscriber::with_default(log.clone(), run);
    let lines = log.lines.lock().unwrap().clone();
    lines
}

#[test]
fn should_log_the_url_and_size_when_a_request_goes_out_and_comes_back() {
    let callbacks = RequestCallbacks::none();
    let lines = record_lines(|| {
        callbacks.call_before(
            "https://s.myshopify.com/graphql",
            Some("{}"),
            &HeaderMap::new(),
        );
        callbacks.call_after(
            "https://s.myshopify.com/graphql",
            "{\"a\":1}",
            &HeaderMap::new(),
        );
    });
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("Shopify request"));
    assert!(lines[0].contains("bytes=2"));
    assert!(lines[1].contains("Shopify response"));
    assert!(lines[1].contains("bytes=7"));
}

#[test]
fn should_never_log_the_request_body() {
    let callbacks = RequestCallbacks::none();
    let lines = record_lines(|| {
        callbacks.call_before(
            "https://s.myshopify.com/graphql",
            Some("customer-access-token"),
            &HeaderMap::new(),
        );
    });
    assert!(!lines[0].contains("customer-access-token"));
}
