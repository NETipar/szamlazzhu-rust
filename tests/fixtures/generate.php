<?php

// Generates the request fixtures under `requests/` from the PHP reference package, so the Rust
// port is checked against the XML that `netipar/szamlazzhu` puts on the wire.
//
// Usage: php tests/fixtures/generate.php /path/to/netipar/szamlazzhu
//
// The package directory needs its Composer dependencies installed. Every scenario here has a
// test of the same name in `src/request/tests.rs` that builds the same document in Rust.

declare(strict_types=1);

use NETipar\Szamlazzhu\Client;
use NETipar\Szamlazzhu\Document\CorrectiveInvoice;
use NETipar\Szamlazzhu\Document\DeliveryNote;
use NETipar\Szamlazzhu\Document\Document;
use NETipar\Szamlazzhu\Document\FinalInvoice;
use NETipar\Szamlazzhu\Document\Invoice;
use NETipar\Szamlazzhu\Document\PrePaymentInvoice;
use NETipar\Szamlazzhu\Document\Proforma;
use NETipar\Szamlazzhu\Entity\Buyer;
use NETipar\Szamlazzhu\Entity\BuyerLedger;
use NETipar\Szamlazzhu\Entity\Seller;
use NETipar\Szamlazzhu\Enums\Currency;
use NETipar\Szamlazzhu\Enums\InvoiceTemplate;
use NETipar\Szamlazzhu\Enums\Language;
use NETipar\Szamlazzhu\Enums\PaymentMethod;
use NETipar\Szamlazzhu\Enums\RequestType;
use NETipar\Szamlazzhu\Enums\VatRate;
use NETipar\Szamlazzhu\Item\InvoiceItem;
use NETipar\Szamlazzhu\Ledger\InvoiceItemLedger;
use NETipar\Szamlazzhu\Session\SessionManager;
use NETipar\Szamlazzhu\Support\XmlBuilder;
use NETipar\Szamlazzhu\Waybill\MplWaybill;
use NETipar\Szamlazzhu\Waybill\PppWaybill;
use NETipar\Szamlazzhu\Waybill\SprinterWaybill;
use NETipar\Szamlazzhu\Waybill\TransoflexWaybill;

$package = $argv[1] ?? '';

if (! is_file($package.'/vendor/autoload.php')) {
    fwrite(STDERR, "Usage: php tests/fixtures/generate.php /path/to/netipar/szamlazzhu\n");

    exit(1);
}

require $package.'/vendor/autoload.php';

const DEFAULT_CONFIG = [
    'api_key' => 'test-api-key',
    'download_pdf' => true,
    'response_type' => 1,
    'aggregator' => '',
    'session' => ['driver' => 'null'],
];

/**
 * The XML the PHP package sends for a document, built the way `Client::sendRequest()` builds it.
 *
 * @param  array<string, mixed>  $config
 */
function requestXml(RequestType $type, Document $document, array $config): string
{
    $client = new Client($config, new SessionManager($config));

    $settings = (new ReflectionMethod($client, 'buildSettings'))->invoke($client, $type, $document, $config);
    $data = (new ReflectionMethod($client, 'buildXmlData'))->invoke($client, $type, $document, $settings);

    $mapping = XmlBuilder::getSchemaMapping()[$type->value];
    $schema = $mapping['schema'];

    return (new XmlBuilder)->buildXml(
        $schema,
        $data,
        XmlBuilder::getXmlNs($schema),
        XmlBuilder::getSchemaLocation($schema, $mapping['xsdDir']),
    );
}

function simpleItem(): InvoiceItem
{
    return (new InvoiceItem)
        ->setName('Tanácsadás')
        ->setQuantity(1.0)
        ->setQuantityUnit('óra')
        ->setNetUnitPrice(10000.0)
        ->setVat(VatRate::Percent27->value)
        ->setNetPrice(10000.0)
        ->setVatAmount(2700.0)
        ->setGrossAmount(12700.0);
}

function simpleBuyer(): Buyer
{
    return new Buyer(
        name: 'Vevő Kft.',
        zipCode: '1011',
        city: 'Budapest',
        address: 'Fő utca 1.',
    );
}

/**
 * Fills in every part the agent XSD requires, so that the document validates against it.
 *
 * @template T of Invoice
 *
 * @param  T  $invoice
 * @return T
 */
function complete(Invoice $invoice): Invoice
{
    $invoice->header
        ->setIssueDate('2026-02-09')
        ->setFulfillment('2026-02-09')
        ->setPaymentDue('2026-02-17')
        ->setPaymentMethod(PaymentMethod::BankTransfer)
        ->setCurrency(Currency::HUF)
        ->setLanguage(Language::Hungarian);

    return $invoice->setSeller(new Seller)->setBuyer(simpleBuyer())->addItem(simpleItem());
}

/** @return array<string, array{RequestType, Document, array<string, mixed>}> */
function scenarios(): array
{
    $scenarios = [];

    $scenarios['invoice_minimal'] = [RequestType::GenerateInvoice, new Invoice, []];

    $full = new Invoice;
    $full->header
        ->setIssueDate('2026-02-09')
        ->setFulfillment('2026-02-10')
        ->setPaymentDue('2026-02-17')
        ->setPaymentMethod(PaymentMethod::BankTransfer)
        ->setCurrency(Currency::EUR)
        ->setLanguage(Language::English)
        ->setComment('Megjegyzés & <jel> "idézet"')
        ->setExchangeBank('MNB')
        ->setExchangeRate(385.5)
        ->setOrderNumber('ORDER-1')
        ->setProformaNumber('D-TESZT-1')
        ->setExtraLogo('logo.png')
        ->setPrefix('TESZT')
        ->setCorrectionToPay(-5.0)
        ->setPaid(true)
        ->setEuVat(true)
        ->setInvoiceTemplate(InvoiceTemplate::Traditional)
        ->setPreviewPdf(true)
        ->setSimpleItems(true);
    $full->setSeller(new Seller(
        bankName: 'OTP Bank',
        bankAccountNumber: '11111111-22222222-33333333',
        emailReplyTo: 'szamla@example.com',
        emailSubject: 'Számla értesítő',
        emailContent: 'Köszönjük a vásárlást!',
        signatoryName: 'Eladó Elek',
    ));
    $full->setBuyer(new Buyer(
        name: 'Vevő Kft.',
        country: 'Magyarország',
        zipCode: '1011',
        city: 'Budapest',
        address: 'Fő utca 1.',
        email: 'vevo@example.com',
        sendEmail: true,
        taxNumber: '12345678-1-42',
        groupId: '17780000-5-44',
        taxNumberEu: 'HU12345678',
        postalName: 'Vevő Kft. iroda',
        postalCountry: 'Magyarország',
        postalZipCode: '1022',
        postalCity: 'Budapest',
        postalAddress: 'Posta utca 2.',
        signatoryName: 'Vevő Vilma',
        phoneNumber: '+36 1 234 5678',
        comment: 'Vevő megjegyzés',
        ledgerData: new BuyerLedger(
            bookingDate: '2026-02-09',
            buyerId: 'B-1',
            buyerLedgerNumber: '311',
            continuedFulfillment: true,
            settlementPeriodStart: '2026-02-01',
            settlementPeriodEnd: '2026-02-28',
        ),
        taxPayer: 1,
        id: 'CUST-1',
    ));

    $ledger = new InvoiceItemLedger('ESEMENY', 'AFA-ESEMENY', '911', '467');
    $ledger->settlementPeriodStart = '2026-02-01';
    $ledger->settlementPeriodEnd = '2026-02-28';

    $first = (new InvoiceItem)
        ->setName('Termék')
        ->setId('SKU-1')
        ->setQuantity(2.0)
        ->setQuantityUnit('db')
        ->setNetUnitPrice(10000.0)
        ->setVat(VatRate::Percent27->value)
        ->setNetPrice(20000.0)
        ->setVatAmount(5400.0)
        ->setGrossAmount(25400.0)
        ->setComment('Tétel megjegyzés')
        ->setDataDeletionCode(3);
    $first->ledgerData = $ledger;

    $second = (new InvoiceItem)
        ->setName('Szolgáltatás')
        ->setQuantity(1.5)
        ->setQuantityUnit('óra')
        ->setNetUnitPrice(99.99)
        ->setVat(VatRate::AAM->value)
        ->setNetPrice(149.99)
        ->setVatAmount(0.0)
        ->setGrossAmount(149.99);

    $full->addItem($first)->addItem($second);
    $scenarios['invoice_full'] = [RequestType::GenerateInvoice, $full, []];

    $xmlResponse = new Invoice;
    $xmlResponse->header
        ->setIssueDate('2026-02-09')
        ->setPaymentMethod('Stripe')
        ->setCurrency(Currency::HUF);
    $scenarios['invoice_xml_response_settings'] = [RequestType::GenerateInvoice, $xmlResponse, [
        'download_pdf' => false,
        'response_type' => 2,
        'aggregator' => 'WooCommerce',
    ]];

    $empty = new Invoice;
    $empty->setSeller(new Seller)->setBuyer(new Buyer)->addItem(new InvoiceItem);
    $scenarios['invoice_empty_parts'] = [RequestType::GenerateInvoice, $empty, []];

    $prePayment = complete(new PrePaymentInvoice);
    $prePayment->header->setOrderNumber('ORDER-1');
    $scenarios['prepayment_invoice'] = [RequestType::GeneratePrePaymentInvoice, $prePayment, []];

    $final = complete(new FinalInvoice);
    $final->header->setOrderNumber('ORDER-1')->setPrePaymentInvoiceNumber('E-TESZT-2026-1');
    $scenarios['final_invoice'] = [RequestType::GenerateFinalInvoice, $final, []];

    $corrective = complete(new CorrectiveInvoice);
    $corrective->header->setCorrectivedNumber('E-TESZT-2026-2');
    $scenarios['corrective_invoice'] = [RequestType::GenerateCorrectiveInvoice, $corrective, []];

    $scenarios['proforma'] = [RequestType::GenerateProforma, complete(new Proforma), []];

    $scenarios['delivery_note'] = [RequestType::GenerateDeliveryNote, complete(new DeliveryNote), []];

    $mpl = new MplWaybill('Budapest', '1234567890', 'Törékeny');
    $mpl->buyerCode = 'VEVO-1';
    $mpl->weight = '2.5';
    $mpl->service = 'K-TEL';
    $mpl->insuredValue = 1500.5;
    $scenarios['invoice_waybill_mpl'] = [RequestType::GenerateInvoice, complete(new Invoice)->setWaybill($mpl), []];

    $ppp = new PppWaybill('Szeged', '2345678901', 'Csomagpont');
    $ppp->barcodePrefix = 'PPP';
    $ppp->barcodePostfix = '001';
    $scenarios['invoice_waybill_ppp'] = [RequestType::GenerateInvoice, complete(new Invoice)->setWaybill($ppp), []];

    $sprinter = new SprinterWaybill('Debrecen', '3456789012', 'Reggel');
    $sprinter->id = 'SPR-1';
    $sprinter->senderId = 'FELADO-1';
    $sprinter->shipmentZip = '4000';
    $sprinter->packetNumber = 2;
    $sprinter->barcodePostfix = '002';
    $sprinter->shippingTime = '1 nap';
    $scenarios['invoice_waybill_sprinter'] = [RequestType::GenerateInvoice, complete(new Invoice)->setWaybill($sprinter), []];

    $transoflex = new TransoflexWaybill('Győr', '4567890123', 'Raklap');
    $transoflex->id = 'TOF-1';
    $transoflex->shippingId = 'SHIP-1';
    $transoflex->packetNumber = 3;
    $transoflex->countryCode = 'HU';
    $transoflex->zip = '9000';
    $transoflex->service = 'EXPRESS';
    $scenarios['invoice_waybill_transoflex'] = [RequestType::GenerateInvoice, complete(new Invoice)->setWaybill($transoflex), []];

    $scenarios['invoice_waybill_empty'] = [RequestType::GenerateInvoice, complete(new Invoice)->setWaybill(new PppWaybill), []];

    return $scenarios;
}

$directory = __DIR__.'/requests';

if (! is_dir($directory)) {
    mkdir($directory, 0o755, true);
}

foreach (scenarios() as $name => [$type, $document, $config]) {
    file_put_contents("{$directory}/{$name}.xml", requestXml($type, $document, [...DEFAULT_CONFIG, ...$config]));

    echo "{$name}.xml\n";
}
