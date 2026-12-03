# Számlák

A `generate_invoice` számlát készít a szamlazz.hu-n, és minden más bizonylatot, amelyet a szamlazz.hu a számlához hasonlóan állít ki: előlegszámlát, végszámlát, helyesbítő számlát, díjbekérőt és szállítólevelet.

## Számla készítése

Injektáld a klienst egy handlerbe, építsd fel a bizonylatot, és küldd el:

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use netipar_szamlazzhu::{
    Buyer, Currency, Invoice, InvoiceItem, Language, PaymentMethod, Szamlazzhu, VatRate,
};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let invoice = Invoice::new()
        .issue_date(date(2026, 2, 9))
        .fulfillment_date(date(2026, 2, 9))
        .payment_due(date(2026, 2, 17))
        .payment_method(PaymentMethod::BankTransfer)
        .currency(Currency::Huf)
        .language(Language::Hungarian)
        .buyer(
            Buyer::new()
                .name("Customer Kft.")
                .zip_code("1234")
                .city("Budapest")
                .address("Main Street 1.")
                .tax_number("12345678-1-42"),
        )
        .item(
            InvoiceItem::new()
                .name("Product name")
                .quantity(2)
                .quantity_unit("db")
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(20000)
                .vat_amount(5400)
                .gross_amount(25400),
        );

    let created = szamlazzhu.generate_invoice(&invoice).await?;

    Ok(created.invoice_number().unwrap_or_default().to_owned())
}
```

A bizonylat builder: minden setter átveszi a bizonylatot, és visszaadja, így a hívások láncolhatók. Amit nem állítasz be, az nem megy el.

A Számla Agent sémája megköveteli a bizonylat teljesítési dátumát, fizetési határidejét, fizetési módját, pénznemét és nyelvét, a vevő nevét, irányítószámát, települését és címét, valamint a tétel nevét, mennyiségét, mennyiségi egységét, áfakulcsát és minden összegét.

## A bizonylatfajták

Minden fajtának saját konstruktora van, a mezői pedig megegyeznek a számláéval:

| Konstruktor | Bizonylat | Ami a számla mezőin felül kell hozzá |
| --- | --- | --- |
| `Invoice::new()` | Számla. | |
| `Invoice::prepayment()` | Előlegszámla. | |
| `Invoice::final_invoice()` | Végszámla. | `prepayment_invoice_number`: az előlegszámla, amelyet lezár. |
| `Invoice::corrective()` | Helyesbítő számla. | `corrected_invoice_number`: a számla, amelyet módosít. |
| `Invoice::proforma()` | Díjbekérő. | |
| `Invoice::delivery_note()` | Szállítólevél. | |

```rust
use netipar_szamlazzhu::{Invoice, InvoiceKind};

let final_invoice = Invoice::final_invoice().prepayment_invoice_number("E-TESZT-2026-001");
let corrective = Invoice::corrective().corrected_invoice_number("E-TESZT-2026-002");

assert_eq!(final_invoice.kind(), InvoiceKind::Final);
assert_eq!(corrective.kind(), InvoiceKind::Corrective);
```

A díjbekérőt követő számla a `proforma_number` mezőben nevezi meg a díjbekérőt. A sztornó számla külön kérés: lásd [További számlakérések](tovabbi-szamlakeresek.md#számla-sztornózása).

## A fejléc mezői

| Setter | Mit állít be |
| --- | --- |
| `issue_date`, `fulfillment_date`, `payment_due` | A bizonylat dátumai. |
| `payment_method` | A fizetés módja: egy `PaymentMethod`. |
| `currency` | Az összegek pénzneme: egy `Currency`. |
| `language` | A bizonylat nyelve: egy `Language`. |
| `comment` | A bizonylatra nyomtatott megjegyzés. |
| `exchange_bank`, `exchange_rate` | A deviza árfolyamát adó bank és az árfolyam. |
| `order_number` | A rendelés száma, amelyhez a bizonylat tartozik. Később ez alapján is lekérdezheted a bizonylatot. |
| `proforma_number` | A díjbekérő, amelyet a bizonylat követ. |
| `prepayment_invoice_number` | Az előlegszámla, amelyet a végszámla lezár. |
| `corrected_invoice_number` | A számla, amelyet a helyesbítő számla módosít. |
| `prefix` | A bizonylatszám előtagja. |
| `extra_logo` | A szamlazz.hu-fiókodba feltöltött extra logó fájlneve. |
| `correction_to_pay` | A fizetendő összeg korrekciója. |
| `paid` | Ki van-e már fizetve a bizonylat. |
| `eu_vat` | Magyarországon kívüli EU-s adóalany-e a vevő. |
| `template` | A számlakép elrendezése: egy `InvoiceTemplate`. |
| `preview_pdf` | Csak előnézeti PDF-et készítsen-e a szamlazz.hu a bizonylat kiállítása helyett. |
| `simple_items` | Egyszerűsített tételeket mutasson-e a számlakép. |

Szállítólevélen és helyesbítő számlán nem lehet egyszerűsített tétel. Az ilyen bizonylatot a kliens `Error::SimpleItemsNotAllowed` hibával utasítja el, mielőtt bármit elküldene.

### Dátumok és összegek

A dátum `laravel::time::civil::Date`, az összeg `laravel::numeric::Decimal`, így egyetlen összeg sem megy át lebegőpontos számon. Az egész szám magától konvertálódik, a tört szövegből olvasható be:

```rust
use laravel::numeric::Decimal;
use laravel::time::civil::date;
use netipar_szamlazzhu::{Currency, Invoice, InvoiceItem};

let invoice = Invoice::new()
    .issue_date(date(2026, 2, 9))
    .currency(Currency::Eur)
    .exchange_bank("MNB")
    .exchange_rate("395.25".parse::<Decimal>()?)
    .item(
        InvoiceItem::new()
            .quantity(2)
            .net_unit_price("9.99".parse::<Decimal>()?),
    );
# let _ = invoice;
# Ok::<_, laravel::Error>(())
```

### A fizetési mód

A `PaymentMethod` a szamlazz.hu által ismert módokat nevezi meg. A szamlazz.hu a szöveget úgy nyomtatja a bizonylatra, ahogy kapja, ezért a `PaymentMethod::Custom` bármilyen más módot elvisz:

```rust
use netipar_szamlazzhu::PaymentMethod;

assert_eq!(PaymentMethod::BankTransfer.as_str(), "átutalás");
assert_eq!(PaymentMethod::CashOnDelivery.as_str(), "utánvét");
assert_eq!(PaymentMethod::Custom("Revolut".to_owned()).as_str(), "Revolut");
```

## Az eladó

Az eladó adatait a fiókod tartalmazza, ezért a bizonylathoz nem kell `Seller`. A `Seller` egy bizonylatra felülír közülük néhányat: a bankot és a bankszámlaszámot, az aláírót, valamint az értesítő e-mail válaszcímét, tárgyát és szövegét.

```rust
use netipar_szamlazzhu::{Invoice, Seller};

let invoice = Invoice::new().seller(
    Seller::new()
        .bank_name("OTP Bank")
        .bank_account_number("11111111-22222222-33333333")
        .email_reply_to("billing@example.com")
        .email_subject("Your invoice")
        .email_content("Thank you for your order."),
);
# let _ = invoice;
```

## A vevő

A szamlazz.hu-nak legalább a vevő neve és címe kell. Ha azt szeretnéd, hogy a szamlazz.hu e-mailben elküldje a bizonylatot a vevőnek, add meg a címét, és kapcsold be a küldést:

```rust
use netipar_szamlazzhu::Buyer;

let buyer = Buyer::new()
    .name("Customer Kft.")
    .country("Magyarország")
    .zip_code("1234")
    .city("Budapest")
    .address("Main Street 1.")
    .tax_number("12345678-1-42")
    .email("customer@example.com")
    .send_email(true)
    .phone_number("+36201234567");
# let _ = buyer;
```

A többi mező: az EU-s adószám (`tax_number_eu`), a csoportazonosító szám (`group_id`), a Számla Agent adóalany-kódja (`tax_payer`), a külön postázási cím (`postal_name`, `postal_country`, `postal_zip_code`, `postal_city`, `postal_address`), a vevő azonosítója a saját nyilvántartásodban (`id`), az aláíró (`signatory_name`), a megjegyzés és a főkönyvi adatok (`ledger`, egy `BuyerLedger`).

## A tételek

A szamlazz.hu nem számol: minden sorhoz küldd el a nettó értéket, az áfa összegét és a bruttó értéket is, a mennyiség és az egységár mellett.

```rust
use netipar_szamlazzhu::{InvoiceItem, InvoiceItemLedger, VatRate};

let item = InvoiceItem::new()
    .name("Consulting")
    .id("SKU-1")
    .quantity(3)
    .quantity_unit("hour")
    .net_unit_price(20000)
    .vat(VatRate::percent(27))
    .net_price(60000)
    .vat_amount(16200)
    .gross_amount(76200)
    .comment("January")
    .ledger(
        InvoiceItemLedger::new()
            .revenue_ledger_number("911")
            .vat_ledger_number("467"),
    );
# let _ = item;
```

Az `Invoice::item` egy sort ad hozzá, az `Invoice::items` tetszőleges számút.

### Az áfakulcs

A kulcs vagy százalék, vagy egy olyan kód, amelyet a szamlazz.hu a százalék nélküli sorokra ismer:

```rust
use netipar_szamlazzhu::VatRate;

assert_eq!(VatRate::percent(27).to_string(), "27");
assert_eq!(VatRate::percent(5).to_string(), "5");
assert_eq!(VatRate::Aam.to_string(), "AAM");
assert_eq!(VatRate::Tam.to_string(), "TAM");
assert_eq!(VatRate::Eu.to_string(), "EU");
```

A kódok: `Tam`, `Aam`, `Eu`, `Euk`, `Maa`, `FAfa`, `KAfa`, `Akk`, `Tahk`, `Eut`, `Eukt`, `Kbaet`, `Kbauk`, `Eam`, `Atk`, `Eufad37`, `Eufade`, `Eue` és `Ho`.

## Fuvarlevél

Ha a bizonylathoz fuvarlevél tartozik, a szamlazz.hu kinyomtatja. Minden futárszolgálatnak saját adatai vannak:

```rust
use netipar_szamlazzhu::{Invoice, MplWaybill, Waybill};

let invoice = Invoice::new().waybill(
    Waybill::mpl(
        MplWaybill::new()
            .buyer_code("0000012345")
            .weight("2.5")
            .insured_value(25400),
    )
    .destination("Budapest")
    .barcode("PNTM0000012345"),
);
# let _ = invoice;
```

A futárszolgálatok: MPL (`Waybill::mpl`), Pick Pack Pont (`Waybill::ppp`), Sprinter (`Waybill::sprinter`) és Transoflex (`Waybill::transoflex`).

## Csatolmányok

A számlához csatolt fájlokat a szamlazz.hu a számlaértesítő e-maillel együtt küldi el. Egy számlához legfeljebb öt fájl csatolható, úgy, ahogy a keretrendszer HTTP-kliense egy fájlt leír: a lemezről vagy a memóriából.

```rust
use laravel::http::client::Attachment;
use netipar_szamlazzhu::Invoice;

let invoice = Invoice::new()
    .attachment(Attachment::from_path("storage/app/private/terms.pdf"))
    .attachment(Attachment::from_data("Thank you for your order.", "note.txt"));
# let _ = invoice;
```

A relatív útvonal az alkalmazás alapkönyvtárához képest értendő, a fájlt a kliens a kérés küldésekor olvassa be. Tárolólemezen lévő fájl csatolásához olvasd be, és a tartalmát add át az `Attachment::from_data`-nak. A hatodik csatolmány `Error::TooManyAttachments`, a beolvashatatlan fájl `Error::Connection` hibával buktatja el a kérést; a szamlazz.hu-hoz egyik esetben sem jut el semmi.

## A válasz

A `generate_invoice` egy `InvoiceResponse`-t ad vissza:

| Metódus | Mit ad |
| --- | --- |
| `invoice_number()` | A bizonylat száma. |
| `invoice_id()` | A bizonylat azonosítója a szamlazz.hu-n. |
| `net_total()`, `gross_total()` | A bizonylat végösszegei. |
| `receivables()` | A vevő fennálló tartozása. |
| `buyer_account_url()` | A cím, ahol a vevő a szamlazz.hu-fiókjában eléri a bizonylatot. |
| `pdf()` | A PDF bájtokként, ha a `SZAMLAZZHU_DOWNLOAD_PDF` be van kapcsolva. |
| `stored_pdf()` | A PDF útvonala a tárolólemezen, ha a kliens [eltárolta](mentett-fajlok.md). |
| `notification_failed()` | Elkészült-e úgy a bizonylat, hogy a szamlazz.hu nem tudta e-mailben elküldeni a vevőnek. |

A szamlazz.hu által elutasított kérés `Error::Agent` hibával áll meg. Lásd: [Válaszok és hibák](valaszok-es-hibak.md).

## Előnézet

A `preview_pdf(true)` hatására a szamlazz.hu úgy készíti el a bizonylat PDF-jét, hogy a bizonylatot nem állítja ki. Így megmutathatod a bizonylatot, mielőtt végleges lenne:

```rust
use netipar_szamlazzhu::Invoice;

let preview = Invoice::new().preview_pdf(true);
# let _ = preview;
```

Az előnézetre adott válasz a PDF-et és a végösszegeket tartalmazza, számlaszámot nem: az `invoice_number()` értéke `None`. Az előnézet PDF-jét a kliens nem tárolja el, mert a mentett PDF a számáról kapja a nevét.
