//! The service provider, wired into a host application through the native lifecycle.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Szamlazzhu, SzamlazzhuConfig, SzamlazzhuServiceProvider};

const LIVE_ENDPOINT: &str = "https://www.szamlazz.hu/szamla/";
const ENVIRONMENT_ENDPOINT: &str = "https://environment.example.test/szamla/";
const CUSTOM_ENDPOINT: &str = "https://custom.example.test/szamla/";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SzamlazzhuServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/endpoint", endpoint);
            });
        })
}

fn create() -> Application {
    configure().create()
}

/// A host route that reads the injected client, as an application's handler would.
async fn endpoint(szamlazzhu: Inject<Szamlazzhu>) -> String {
    szamlazzhu.api_url().to_owned()
}

#[laravel::test(app = create)]
async fn the_client_uses_the_live_endpoint_by_default(app: Application) {
    assert_eq!(
        app.config().section::<SzamlazzhuConfig>().api_url,
        LIVE_ENDPOINT
    );

    app.get("/endpoint")
        .await
        .assert_ok()
        .assert_see(LIVE_ENDPOINT);
}

#[laravel::test]
async fn the_environment_selects_the_endpoint() {
    let app = configure()
        .with_env("SZAMLAZZHU_API_URL", ENVIRONMENT_ENDPOINT)
        .create();

    app.get("/endpoint")
        .await
        .assert_ok()
        .assert_see(ENVIRONMENT_ENDPOINT);
}

#[laravel::test]
async fn the_application_config_overrides_the_environment() {
    let app = configure()
        .with_env("SZAMLAZZHU_API_URL", ENVIRONMENT_ENDPOINT)
        .with_config(|config, _| {
            config.section_mut::<SzamlazzhuConfig>().api_url = CUSTOM_ENDPOINT.to_owned();
        })
        .create();

    app.get("/endpoint")
        .await
        .assert_ok()
        .assert_see(CUSTOM_ENDPOINT);
}

#[laravel::test]
async fn the_application_can_replace_the_client() {
    let mut custom = create().config().section::<SzamlazzhuConfig>().clone();
    custom.api_url = CUSTOM_ENDPOINT.to_owned();

    let app = configure()
        .with_services(move |services| {
            services.instance(Szamlazzhu::new(&custom));
        })
        .create();

    assert_eq!(
        app.config().section::<SzamlazzhuConfig>().api_url,
        LIVE_ENDPOINT
    );

    app.get("/endpoint")
        .await
        .assert_ok()
        .assert_see(CUSTOM_ENDPOINT);
}

#[laravel::test]
#[should_panic(expected = "SZAMLAZZHU_RESPONSE_TYPE")]
fn a_malformed_setting_stops_the_startup() {
    configure()
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "3")
        .create();
}

#[laravel::test]
fn the_api_key_never_shows_in_debug_output() {
    let app = configure()
        .with_env("SZAMLAZZHU_API_KEY", "secret-agent-key")
        .create();

    let config = format!("{:?}", app.config().section::<SzamlazzhuConfig>());
    let client = format!(
        "{:?}",
        Szamlazzhu::new(app.config().section::<SzamlazzhuConfig>())
    );

    assert!(config.contains("[REDACTED]"));
    assert!(!config.contains("secret-agent-key"));
    assert!(!client.contains("secret-agent-key"));
}
