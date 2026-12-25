//! The szamlazz.hu session id, kept between requests.

mod common;

use laravel::cache;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::Invoice;

use common::{Broken, created_with_session};

/// The cache key of the session: the prefix and the SHA-256 hash of `common::API_KEY`.
const SESSION_KEY: &str =
    "szamlazzhu_session_4c806362b613f7496abf284146efd31da90e4b16169fe001841ca17290f427c4";

fn without_session() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_SESSION_DRIVER", "none")
        .create()
}

fn with_an_unreadable_session() -> Application {
    common::with_broken_session_store(Broken::Reading)
}

fn with_an_unwritable_session() -> Application {
    common::with_broken_session_store(Broken::Writing)
}

#[laravel::test(app = common::create)]
async fn the_session_id_is_kept_and_continued_by_the_next_request(app: Application) {
    let http = common::fake_agent(created_with_session());

    for _ in 0..2 {
        common::generate_invoice(&app, &Invoice::new())
            .await
            .expect("the invoice is created");
    }

    let [first, second] = http.sent().try_into().expect("two requests are sent");

    assert_eq!(first.header("cookie"), None);
    assert_eq!(second.header("cookie"), Some("JSESSIONID=session-from-api"));
}

#[laravel::test(app = common::create)]
async fn the_session_id_is_kept_under_the_hash_of_the_api_key(
    app: Application,
) -> laravel::Result<()> {
    let _http = common::fake_agent(created_with_session());

    common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(
        cache::get::<String>(SESSION_KEY).await?.as_deref(),
        Some("session-from-api")
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_kept_session_id_is_sent_with_the_request(app: Application) -> laravel::Result<()> {
    let http = common::fake_agent(common::created());

    cache::put(SESSION_KEY, "stored-session", 10.minutes()).await?;

    common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(
        common::sent_request(&http).header("cookie"),
        Some("JSESSIONID=stored-session")
    );

    Ok(())
}

#[laravel::test(app = without_session)]
async fn the_null_driver_keeps_no_session(app: Application) -> laravel::Result<()> {
    let http = common::fake_agent(created_with_session());

    for _ in 0..2 {
        common::generate_invoice(&app, &Invoice::new()).await?;
    }

    assert!(
        http.sent()
            .iter()
            .all(|request| request.header("cookie").is_none())
    );
    assert!(!cache::has(SESSION_KEY).await?);

    Ok(())
}

/// The invoice exists at szamlazz.hu by then: an error would hide its number, and a second try
/// would create a second invoice.
#[laravel::test(app = with_an_unwritable_session)]
async fn a_created_invoice_is_returned_when_its_session_cannot_be_kept(app: Application) {
    let _http = common::fake_agent(created_with_session());

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
}

#[laravel::test(app = with_an_unreadable_session)]
async fn a_session_that_cannot_be_read_does_not_stop_the_request(app: Application) {
    let http = common::fake_agent(created_with_session());

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(common::sent_request(&http).header("cookie"), None);
}
