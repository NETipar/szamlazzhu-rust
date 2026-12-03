//! The taxpayer query, and what the client makes of its answer. The fixture of the first test's
//! name holds the PHP package's request for the same tax number.

mod common;

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Error, Szamlazzhu};

/// The form field the Számla Agent reads a taxpayer query from.
const FIELD: &str = "action-szamla_agent_taxpayer";

/// The answer about a tax number without a valid taxpayer.
const NOT_VALID_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<QueryTaxpayerResponse>
  <header>
    <requestId>131450_test123</requestId>
    <timestamp>2026-02-09T23:13:59.570Z</timestamp>
    <requestVersion>3.0</requestVersion>
    <headerVersion>1.0</headerVersion>
  </header>
  <result>
    <funcCode>OK</funcCode>
  </result>
  <taxpayerValidity>false</taxpayerValidity>
</QueryTaxpayerResponse>"#;

/// The answer about a valid taxpayer, with the namespaces the tax authority uses.
const VALID_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<ns2:QueryTaxpayerResponse xmlns="http://schemas.nav.gov.hu/NTCA/1.0/common" xmlns:ns2="http://schemas.nav.gov.hu/OSA/3.0/api" xmlns:ns3="http://schemas.nav.gov.hu/OSA/3.0/base">
  <header>
    <requestId>131450_test124</requestId>
    <timestamp>2026-02-09T23:14:01.120Z</timestamp>
    <requestVersion>3.0</requestVersion>
  </header>
  <result>
    <funcCode>OK</funcCode>
  </result>
  <ns2:taxpayerValidity>true</ns2:taxpayerValidity>
  <ns2:taxpayerData>
    <ns2:taxpayerName>Teszt Kft.</ns2:taxpayerName>
  </ns2:taxpayerData>
</ns2:QueryTaxpayerResponse>"#;

/// The answer to a refused query. The error code is a word.
const REFUSED_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<QueryTaxpayerResponse>
  <result>
    <funcCode>ERROR</funcCode>
    <errorCode>INVALID_REQUEST</errorCode>
    <message>Hibás kérés</message>
  </result>
</QueryTaxpayerResponse>"#;

fn answer(xml: &str) -> client::FakeResponse {
    client::response()
        .header("content-type", "application/xml")
        .body(xml.to_owned())
}

#[laravel::test(app = common::create)]
async fn taxpayer(app: Application) {
    let http = common::fake_agent(answer(NOT_VALID_XML));

    // Only the first eight characters of the tax number go to the Számla Agent.
    let taxpayer = app
        .resolve::<Szamlazzhu>()
        .await
        .taxpayer("12345678-1-42")
        .await
        .expect("the query is answered");

    common::assert_sent_as(&http, FIELD, "taxpayer");

    assert!(!taxpayer.is_valid());
    assert!(!taxpayer.has_data());
    assert_eq!(taxpayer.request_id(), Some("131450_test123"));
    assert_eq!(taxpayer.timestamp(), Some("2026-02-09T23:13:59.570Z"));
    assert_eq!(taxpayer.request_version(), Some("3.0"));
    assert_eq!(taxpayer.xml(), NOT_VALID_XML);
}

#[laravel::test(app = common::create)]
async fn a_valid_taxpayer_comes_with_its_data_whatever_the_namespaces(app: Application) {
    let _http = common::fake_agent(answer(VALID_XML));

    let taxpayer = app
        .resolve::<Szamlazzhu>()
        .await
        .taxpayer("12345678")
        .await
        .expect("the query is answered");

    assert!(taxpayer.is_valid());
    assert!(taxpayer.has_data());
    assert_eq!(taxpayer.request_id(), Some("131450_test124"));
}

#[laravel::test(app = common::create)]
async fn a_refused_query_fails_with_the_error_of_the_answer(app: Application) {
    let _http = common::fake_agent(answer(REFUSED_XML));

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .taxpayer("12345678")
        .await
        .expect_err("the query is refused");

    assert!(matches!(&error, Error::TaxpayerQuery { code, .. } if code == "INVALID_REQUEST"));
    assert_eq!(
        error.to_string(),
        "Agent hiba: [INVALID_REQUEST], Hibás kérés"
    );
}

#[laravel::test(app = common::create)]
async fn an_unreadable_answer_is_refused(app: Application) {
    let _http = common::fake_agent(answer("<QueryTaxpayerResponse><result>"));

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .taxpayer("12345678")
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::ResponseXml(_)));
}
