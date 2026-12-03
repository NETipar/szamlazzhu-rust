//! The request that deletes a proforma invoice, and what the client makes of its answer. The
//! fixture of a test's name holds the PHP package's request for the same proforma invoice.

mod common;

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{ProformaLookup, Szamlazzhu};

/// The form field the Számla Agent reads a proforma deletion request from.
const FIELD: &str = "action-szamla_agent_dijbekero_torlese";

/// The answer to a deletion: a body, and no header to read.
fn deleted() -> client::FakeResponse {
    client::response()
        .body("<xmlszamladbkdelvalasz><sikeres>true</sikeres></xmlszamladbkdelvalasz>")
}

#[laravel::test(app = common::create)]
async fn delete_proforma_by_number(app: Application) {
    let http = common::fake_agent(deleted());

    app.resolve::<Szamlazzhu>()
        .await
        .delete_proforma(&ProformaLookup::number("D-TESZT-1"))
        .await
        .expect("the proforma invoice is deleted");

    common::assert_sent_as(&http, FIELD, "delete_proforma_by_number");
}

#[laravel::test(app = common::create)]
async fn delete_proforma_by_order_number(app: Application) {
    let http = common::fake_agent(deleted());

    app.resolve::<Szamlazzhu>()
        .await
        .delete_proforma(&ProformaLookup::order_number("ORDER-1"))
        .await
        .expect("the proforma invoice is deleted");

    common::assert_sent_as(&http, FIELD, "delete_proforma_by_order_number");
}

#[laravel::test(app = common::create)]
async fn a_refused_deletion_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .delete_proforma(&ProformaLookup::number("D-TESZT-1"))
        .await;

    common::assert_refused(result);
}

#[laravel::test(app = common::create)]
async fn a_deletion_refused_in_the_body_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused_in_body());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .delete_proforma(&ProformaLookup::number("D-TESZT-1"))
        .await;

    common::assert_refused_in_body(result);
}
