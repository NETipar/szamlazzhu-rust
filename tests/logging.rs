//! What the client writes to the application's log.

mod common;

use std::fmt::{self, Write as _};
use std::sync::{Arc, Mutex};

use laravel::testing::prelude::*;
use netipar_szamlazzhu::Invoice;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::DefaultGuard;
use tracing::{Event, Level, Metadata, Subscriber};

/// Keeps the events of the package, each as its level and its fields in one line.
#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<(Level, String)>>>);

impl Recorder {
    /// Records the events of the current thread until the guard is dropped.
    fn start() -> (Self, DefaultGuard) {
        let recorder = Self::default();
        let guard = tracing::subscriber::set_default(recorder.clone());

        (recorder, guard)
    }

    fn events(&self) -> Vec<(Level, String)> {
        self.0.lock().expect("the events").clone()
    }

    /// The lines of the events of the given level.
    fn lines(&self, level: Level) -> Vec<String> {
        self.events()
            .into_iter()
            .filter(|(recorded, _)| *recorded == level)
            .map(|(_, line)| line)
            .collect()
    }
}

impl Subscriber for Recorder {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target().starts_with("netipar_szamlazzhu")
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut line = Line(String::new());

        event.record(&mut line);

        self.0
            .lock()
            .expect("the events")
            .push((*event.metadata().level(), line.0));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        write!(self.0, "{}={value:?} ", field.name()).expect("writing to a String cannot fail");
    }
}

fn with_an_unreadable_session() -> Application {
    common::with_broken_session_store(common::Broken::Reading)
}

fn with_an_unwritable_session() -> Application {
    common::with_broken_session_store(common::Broken::Writing)
}

fn on_a_missing_disk() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_SAVE_PDF", "true")
        .with_env("SZAMLAZZHU_STORAGE_DISK", "nowhere")
        .create()
}

#[laravel::test(app = common::create)]
async fn a_request_is_logged_without_the_api_key(app: Application) {
    let (log, _guard) = Recorder::start();
    let _http = common::fake_agent(common::created_with_session());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    let lines = log.lines(Level::DEBUG);

    assert!(
        lines
            .iter()
            .any(|line| line.contains("request=\"action-xmlagentxmlfile\"")),
        "{lines:?}"
    );

    for (_, line) in log.events() {
        assert!(!line.contains(common::API_KEY), "{line}");
        assert!(!line.contains("session-from-api"), "{line}");
    }
}

#[laravel::test(app = common::create)]
async fn a_failed_notification_is_a_warning(app: Application) {
    let (log, _guard) = Recorder::start();
    let _http = common::fake_agent(
        common::created()
            .header("szlahu_error_code", "56")
            .header("szlahu_error", "Az+%C3%A9rtes%C3%ADt%C5%91+nem+ment+ki"),
    );

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    let [warning] = log.lines(Level::WARN).try_into().expect("one warning");

    assert!(warning.contains("E-TESZT-2026-001"), "{warning}");
}

#[laravel::test(app = on_a_missing_disk)]
async fn a_pdf_that_cannot_be_stored_is_an_error(app: Application) {
    let (log, _guard) = Recorder::start();
    let _http = common::fake_agent(common::created());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    let [error] = log.lines(Level::ERROR).try_into().expect("one error");

    assert!(
        error.contains("szamlazzhu/pdf/E-TESZT-2026-001.pdf"),
        "{error}"
    );
}

#[laravel::test(app = with_an_unreadable_session)]
async fn a_session_that_cannot_be_read_is_a_warning(app: Application) {
    let (log, _guard) = Recorder::start();
    let _http = common::fake_agent(common::created());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    let [warning] = log.lines(Level::WARN).try_into().expect("one warning");

    assert!(warning.contains("the cache is unreachable"), "{warning}");
}

#[laravel::test(app = with_an_unwritable_session)]
async fn a_session_that_cannot_be_kept_is_a_warning_without_the_session_id(app: Application) {
    let (log, _guard) = Recorder::start();
    let _http = common::fake_agent(common::created_with_session());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    let [warning] = log.lines(Level::WARN).try_into().expect("one warning");

    assert!(warning.contains("cannot store"), "{warning}");
    assert!(!warning.contains("session-from-api"), "{warning}");
}
