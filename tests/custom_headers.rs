//! The headers an application adds to the client's requests.

mod common;

use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Error, Invoice, Szamlazzhu, SzamlazzhuConfig};

/// A host application that replaces the package's client with one that sends a header of its
/// own.
fn with_a_header_on_the_injected_client() -> Application {
    common::configure()
        .with_services(|services| {
            services.singleton(async |app| {
                let config = app.config().section::<SzamlazzhuConfig>();

                Ok(Szamlazzhu::new(config).with_header("X-Partner", "acme"))
            });
        })
        .create()
}

/// A copy of the package's client with a header of its own.
async fn client_with(app: &Application, name: &str, value: &str) -> Szamlazzhu {
    app.resolve::<Szamlazzhu>().await.with_header(name, value)
}

#[laravel::test(app = common::create)]
async fn a_custom_header_goes_along_with_the_clients_own(app: Application) {
    let http = common::fake_agent(common::created());

    client_with(&app, "X-Partner", "acme")
        .await
        .generate_invoice(&Invoice::new())
        .await
        .expect("the invoice is created");

    let request = common::sent_request(&http);

    assert_eq!(request.header("x-partner"), Some("acme"));
    assert_eq!(request.header("charset"), Some("UTF-8"));
    assert_eq!(request.header("api"), Some("2.0"));
}

#[laravel::test(app = common::create)]
async fn a_custom_header_replaces_the_clients_own(app: Application) {
    let http = common::fake_agent(common::created());

    client_with(&app, "API", "3.0")
        .await
        .generate_invoice(&Invoice::new())
        .await
        .expect("the invoice is created");

    let request = common::sent_request(&http);
    let sent: Vec<_> = request.headers().get_all("api").iter().collect();

    assert_eq!(sent, ["3.0"]);
}

#[laravel::test(app = common::create)]
async fn the_packages_client_sends_no_header_of_the_application(app: Application) {
    let http = common::fake_agent(common::created());

    // The header belongs to the copy, not to the client the application injects.
    let _copy = client_with(&app, "X-Partner", "acme").await;

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(common::sent_request(&http).header("x-partner"), None);
}

#[laravel::test(app = with_a_header_on_the_injected_client)]
async fn the_application_sets_the_headers_of_the_injected_client(app: Application) {
    let http = common::fake_agent(common::created());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(
        common::sent_request(&http).header("x-partner"),
        Some("acme")
    );
}

#[laravel::test(app = common::create)]
async fn a_header_http_cannot_carry_fails_the_request(app: Application) {
    let http = common::fake_agent(common::created());

    let error = client_with(&app, "X Partner", "acme")
        .await
        .generate_invoice(&Invoice::new())
        .await
        .expect_err("the request is not sent");

    assert!(matches!(error, Error::Connection(_)));
    assert!(http.sent().is_empty());
}

#[laravel::test(app = common::create)]
async fn the_debug_output_names_a_header_without_its_value(app: Application) {
    let client = client_with(&app, "X-Partner-Token", "secret-token").await;
    let output = format!("{client:?}");

    assert!(output.contains("X-Partner-Token"), "{output}");
    assert!(!output.contains("secret-token"), "{output}");
    assert!(!output.contains(common::API_KEY), "{output}");
}
